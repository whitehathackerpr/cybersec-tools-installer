"""TLS certificate chain, protocol summary, expiry risk."""

from __future__ import annotations

import argparse
import socket
import ssl
from datetime import datetime, timezone
from typing import Any, Dict, List, Optional

from .common import Colors, Finding, add_common_args, emit, envelope, safe_print

TOOL = "cybersec-tls"
VERSION = "1.1.0"


def _parse_cert_time(value: Optional[str]) -> Optional[datetime]:
    if not value:
        return None
    for fmt in ("%b %d %H:%M:%S %Y %Z", "%Y%m%d%H%M%SZ"):
        try:
            return datetime.strptime(value, fmt).replace(tzinfo=timezone.utc)
        except ValueError:
            continue
    return None


def inspect_host(host: str, port: int = 443, *, timeout: float = 8.0, insecure: bool = False) -> Dict[str, Any]:
    findings: List[Finding] = []
    ctx = ssl.create_default_context()
    if insecure:
        ctx.check_hostname = False
        ctx.verify_mode = ssl.CERT_NONE

    try:
        with socket.create_connection((host, port), timeout=timeout) as raw:
            with ctx.wrap_socket(raw, server_hostname=None if insecure else host) as ssock:
                cert = ssock.getpeercert()
                cipher = ssock.cipher()
                proto = ssock.version()
                der = ssock.getpeercert(binary_form=True)
    except Exception as exc:
        return envelope(TOOL, {"host": host, "port": port}, ok=False, errors=[str(exc)], version=VERSION)

    subject = {k: v for tup in (cert or {}).get("subject", []) for k, v in tup}
    issuer = {k: v for tup in (cert or {}).get("issuer", []) for k, v in tup}
    san = [v for t, v in (cert or {}).get("subjectAltName", []) if t == "DNS"]
    not_before = _parse_cert_time((cert or {}).get("notBefore"))
    not_after = _parse_cert_time((cert or {}).get("notAfter"))
    now = datetime.now(timezone.utc)
    days_left = (not_after - now).days if not_after else None

    if days_left is not None:
        if days_left < 0:
            findings.append(Finding(title="Certificate expired", severity="critical", description=str(not_after), remediation="Renew certificate immediately", cwe="CWE-295"))
        elif days_left < 14:
            findings.append(Finding(title="Certificate expiring soon", severity="high", description=f"{days_left} days left", remediation="Renew before expiry"))
        elif days_left < 30:
            findings.append(Finding(title="Certificate expiry < 30 days", severity="medium", description=f"{days_left} days left", remediation="Plan renewal"))

    if proto in ("TLSv1", "TLSv1.1", "SSLv3", "SSLv2"):
        findings.append(Finding(title=f"Weak protocol {proto}", severity="high", description="Legacy TLS/SSL negotiated", remediation="Disable TLS < 1.2", cwe="CWE-326"))

    if insecure:
        findings.append(Finding(title="Verification disabled", severity="info", description="--insecure used", remediation="Use verified TLS in production"))

    data = {
        "host": host,
        "port": port,
        "protocol": proto,
        "cipher": {"name": cipher[0] if cipher else None, "protocol": cipher[1] if cipher else None, "bits": cipher[2] if cipher else None},
        "subject": subject,
        "issuer": issuer,
        "san": san,
        "not_before": not_before.isoformat() if not_before else None,
        "not_after": not_after.isoformat() if not_after else None,
        "days_remaining": days_left,
        "verified": not insecure,
        "der_len": len(der) if der else 0,
    }
    return envelope(TOOL, data, ok=True, findings=findings, version=VERSION)


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="TLS certificate and protocol inspector")
    parser.add_argument("host")
    parser.add_argument("--port", type=int, default=443)
    parser.add_argument("--insecure", action="store_true")
    add_common_args(parser)
    args = parser.parse_args(argv)
    colors = Colors(enabled=not args.no_color)

    result = inspect_host(args.host, args.port, timeout=args.timeout or 8.0, insecure=args.insecure)
    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)

    if not result["ok"]:
        safe_print(f"{colors.RED}{result['errors']}{colors.NC}")
        return 1
    d = result["data"]
    safe_print(f"{colors.BOLD}{d['host']}:{d['port']}{colors.NC} {d['protocol']} days_left={d['days_remaining']}")
    safe_print(f"  subject={d['subject']} issuer={d['issuer']}")
    for f in result["findings"]:
        safe_print(f"  [{f['severity']}] {f['title']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
