"""Hardened reconnaissance library + CLI."""

from __future__ import annotations

import argparse
import json
import socket
import ssl
import sys
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
from typing import Any, Dict, List, Optional, Set

from .common import Colors, Finding, add_common_args, emit, envelope, safe_print

TOOL = "cybersec-recon"
VERSION = "1.1.0"

TOP_PORTS = [
    21, 22, 23, 25, 53, 80, 110, 111, 135, 139, 143, 443, 445, 993, 995,
    1723, 3306, 3389, 5432, 5900, 6379, 8000, 8080, 8443, 8888, 9090, 9200, 27017,
]
COMMON_SERVICES = {
    21: "FTP", 22: "SSH", 23: "Telnet", 25: "SMTP", 53: "DNS", 80: "HTTP",
    110: "POP3", 111: "RPCBind", 135: "MSRPC", 139: "NetBIOS", 143: "IMAP",
    443: "HTTPS", 445: "SMB", 993: "IMAPS", 995: "POP3S", 1723: "PPTP",
    3306: "MySQL", 3389: "RDP", 5432: "PostgreSQL", 5900: "VNC", 6379: "Redis",
    8000: "HTTP-Alt", 8080: "HTTP-Proxy", 8443: "HTTPS-Alt", 8888: "HTTP-Alt2",
    9090: "Web-Console", 9200: "Elasticsearch", 27017: "MongoDB",
}
SECURITY_HEADERS = [
    "Strict-Transport-Security", "Content-Security-Policy", "X-Content-Type-Options",
    "X-Frame-Options", "X-XSS-Protection", "Referrer-Policy", "Permissions-Policy",
    "Cross-Origin-Opener-Policy", "Cross-Origin-Resource-Policy", "Cross-Origin-Embedder-Policy",
]


def _dns_query_dnspython(target: str) -> Dict[str, Any]:
    import dns.resolver  # type: ignore

    out: Dict[str, Any] = {}
    for rtype in ("A", "AAAA", "MX", "NS", "TXT", "CNAME", "SOA"):
        try:
            answers = dns.resolver.resolve(target, rtype)
            out[rtype] = [r.to_text() for r in answers]
        except Exception:
            out[rtype] = []
    return out


def resolve_dns(target: str) -> Dict[str, Any]:
    try:
        return _dns_query_dnspython(target)
    except ImportError:
        pass

    results: Dict[str, Any] = {"A": [], "AAAA": [], "MX": [], "NS": [], "TXT": [], "CNAME": [], "SOA": [], "PTR": None}
    try:
        addrs = socket.getaddrinfo(target, None, socket.AF_INET, socket.SOCK_STREAM)
        results["A"] = sorted(set(a[4][0] for a in addrs))
    except OSError:
        pass
    try:
        addrs = socket.getaddrinfo(target, None, socket.AF_INET6, socket.SOCK_STREAM)
        results["AAAA"] = sorted(set(a[4][0] for a in addrs))
    except OSError:
        pass
    try:
        if results["A"]:
            host, _, _ = socket.gethostbyaddr(results["A"][0])
            results["PTR"] = host
    except OSError:
        pass
    results["_note"] = "Install dnspython for MX/NS/TXT/CNAME/SOA via DNS"
    return results


def grab_banner(host: str, port: int, timeout: float = 2.0) -> Optional[str]:
    try:
        with socket.create_connection((host, port), timeout=timeout) as sock:
            sock.settimeout(timeout)
            if port in (80, 8080, 8000, 8888):
                sock.sendall(b"HEAD / HTTP/1.0\r\nHost: %s\r\n\r\n" % host.encode())
            data = sock.recv(256)
            return data.decode("utf-8", errors="replace").strip() or None
    except OSError:
        return None


def scan_port(host: str, port: int, timeout: float = 2.0) -> Optional[Dict[str, Any]]:
    try:
        with socket.create_connection((host, port), timeout=timeout):
            return {
                "port": port,
                "state": "open",
                "service": COMMON_SERVICES.get(port, "unknown"),
                "banner": grab_banner(host, port, timeout),
            }
    except OSError:
        return None


def scan_ports(host: str, ports: List[int], threads: int = 50, timeout: float = 2.0) -> List[Dict[str, Any]]:
    open_ports: List[Dict[str, Any]] = []
    with ThreadPoolExecutor(max_workers=threads) as pool:
        futs = {pool.submit(scan_port, host, p, timeout): p for p in ports}
        for fut in as_completed(futs):
            r = fut.result()
            if r:
                open_ports.append(r)
    return sorted(open_ports, key=lambda x: x["port"])


def analyze_http(target: str, timeout: float = 5.0, insecure: bool = False) -> Dict[str, Any]:
    urls = [f"https://{target}", f"http://{target}"]
    ctx = ssl.create_default_context()
    if insecure:
        ctx.check_hostname = False
        ctx.verify_mode = ssl.CERT_NONE

    last_err = "HTTP unreachable"
    for url in urls:
        try:
            req = urllib.request.Request(url, method="HEAD", headers={"User-Agent": f"CyberSecOS-Recon/{VERSION}"})
            with urllib.request.urlopen(req, timeout=timeout, context=ctx if url.startswith("https") else None) as resp:
                headers = {k: v for k, v in resp.headers.items()}
                sec = {}
                for h in SECURITY_HEADERS:
                    val = headers.get(h)
                    sec[h] = {"present": bool(val), "value": val or ""}
                techs = []
                server = headers.get("Server")
                if server:
                    techs.append(server)
                powered = headers.get("X-Powered-By")
                if powered:
                    techs.append(powered)
                return {
                    "url": url,
                    "status_code": resp.status,
                    "server": server,
                    "technologies": techs,
                    "security_headers": sec,
                    "headers": headers,
                }
        except Exception as exc:
            last_err = str(exc)
            continue
    return {"error": last_err}


def inspect_tls(host: str, port: int = 443, timeout: float = 5.0, insecure: bool = False) -> Dict[str, Any]:
    ctx = ssl.create_default_context()
    if insecure:
        ctx.check_hostname = False
        ctx.verify_mode = ssl.CERT_NONE
    try:
        with socket.create_connection((host, port), timeout=timeout) as raw:
            with ctx.wrap_socket(raw, server_hostname=None if insecure else host) as ssock:
                cert = ssock.getpeercert()
                cipher = ssock.cipher()
                san = []
                for typ, val in cert.get("subjectAltName", []) if cert else []:
                    if typ == "DNS":
                        san.append(val)
                subject = {k: v for tup in cert.get("subject", []) for k, v in tup} if cert else {}
                issuer = {k: v for tup in cert.get("issuer", []) for k, v in tup} if cert else {}
                return {
                    "subject": subject,
                    "issuer": issuer,
                    "not_before": cert.get("notBefore") if cert else None,
                    "not_after": cert.get("notAfter") if cert else None,
                    "protocol": ssock.version(),
                    "cipher": cipher,
                    "san": san,
                    "verified": not insecure,
                }
    except Exception as exc:
        return {"error": str(exc)}


def rdap_lookup(target: str, timeout: float = 8.0) -> Dict[str, Any]:
    # Domain RDAP bootstrap via rdap.org redirector
    url = f"https://rdap.org/domain/{target}"
    try:
        req = urllib.request.Request(url, headers={"Accept": "application/rdap+json", "User-Agent": f"CyberSecOS/{VERSION}"})
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            data = json.loads(resp.read().decode("utf-8", errors="replace"))
            return {
                "handle": data.get("handle"),
                "ldhName": data.get("ldhName"),
                "status": data.get("status"),
                "nameservers": [n.get("ldhName") for n in data.get("nameservers", []) if n.get("ldhName")],
                "events": data.get("events", [])[:8],
                "raw_keys": list(data.keys())[:20],
            }
    except Exception as exc:
        return {"error": str(exc)}


def parse_ports(spec: Optional[str]) -> List[int]:
    if not spec:
        return list(TOP_PORTS)
    ports: Set[int] = set()
    for part in spec.split(","):
        part = part.strip()
        if "-" in part:
            a, b = part.split("-", 1)
            ports.update(range(int(a), int(b) + 1))
        elif part:
            ports.add(int(part))
    return sorted(p for p in ports if 1 <= p <= 65535)


def header_findings(http: Dict[str, Any]) -> List[Finding]:
    findings: List[Finding] = []
    sec = http.get("security_headers") or {}
    for name, info in sec.items():
        if not info.get("present"):
            findings.append(
                Finding(
                    title=f"Missing security header: {name}",
                    severity="medium" if name in ("Strict-Transport-Security", "Content-Security-Policy") else "low",
                    description=f"{name} is not set on {http.get('url')}",
                    remediation=f"Configure {name} according to OWASP Secure Headers guidance",
                    cwe="CWE-693",
                    mitre="T1190",
                )
            )
    return findings


def run_recon(
    target: str,
    *,
    ports: Optional[str] = None,
    threads: int = 50,
    timeout: float = 3.0,
    only: Optional[Set[str]] = None,
    insecure: bool = False,
    authorized: bool = False,
) -> Dict[str, Any]:
    only = only or {"dns", "ports", "http", "tls", "whois"}
    host = target
    try:
        socket.inet_aton(target)
        ip = target
    except OSError:
        ip = None
        try:
            ip = socket.gethostbyname(target)
        except OSError:
            ip = target

    data: Dict[str, Any] = {"target": target, "resolved_ip": ip, "authorized": authorized}
    findings: List[Finding] = []
    errors: List[str] = []

    if "dns" in only:
        data["dns"] = resolve_dns(target)
    if "ports" in only and ip:
        data["ports"] = scan_ports(ip, parse_ports(ports), threads=threads, timeout=timeout)
    if "http" in only:
        data["http"] = analyze_http(target, timeout=timeout, insecure=insecure)
        if "security_headers" in data["http"]:
            findings.extend(header_findings(data["http"]))
        if data["http"].get("error"):
            errors.append(data["http"]["error"])
    if "tls" in only:
        data["tls"] = inspect_tls(target if not ip or ip == target else target, timeout=timeout, insecure=insecure)
        if data["tls"].get("error"):
            errors.append(str(data["tls"]["error"]))
    if "whois" in only:
        data["whois"] = rdap_lookup(target, timeout=max(timeout, 5))

    ok = not (errors and not data.get("dns") and not data.get("ports"))
    return envelope(TOOL, data, ok=True, errors=errors, findings=findings, version=VERSION, meta={"insecure": insecure})


def print_human(result: Dict[str, Any], colors: Colors) -> None:
    data = result["data"]
    safe_print(f"\n{colors.CYAN}{'=' * 60}{colors.NC}")
    safe_print(f"  {colors.BOLD}CyberSec Recon Report{colors.NC}")
    safe_print(f"  {colors.DIM}Target: {data.get('target')}  IP: {data.get('resolved_ip')}{colors.NC}")
    safe_print(f"{colors.CYAN}{'=' * 60}{colors.NC}")
    if "dns" in data:
        safe_print(f"\n{colors.BOLD}DNS{colors.NC}")
        for k, v in data["dns"].items():
            if k.startswith("_"):
                continue
            safe_print(f"  {k}: {v}")
    if "ports" in data:
        safe_print(f"\n{colors.BOLD}Open ports ({len(data['ports'])}){colors.NC}")
        for p in data["ports"]:
            safe_print(f"  {p['port']}/tcp {p['service']} {p.get('banner') or ''}")
    if result.get("findings"):
        safe_print(f"\n{colors.BOLD}Findings ({len(result['findings'])}){colors.NC}")
        for f in result["findings"]:
            safe_print(f"  [{f['severity']}] {f['title']}")
    safe_print()


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="CyberSec Recon — hardened multi-module recon")
    parser.add_argument("target", help="Domain or IP")
    parser.add_argument("--ports", default=None)
    parser.add_argument("--threads", type=int, default=50)
    parser.add_argument("--only", default="dns,ports,http,tls,whois", help="Comma modules")
    parser.add_argument("--insecure", action="store_true", help="Disable TLS verification")
    parser.add_argument("--i-am-authorized", action="store_true", help="Confirm authorized testing")
    add_common_args(parser)
    args = parser.parse_args(argv)
    colors = Colors(enabled=not args.no_color)

    if not args.i_am_authorized and not args.json:
        safe_print(f"{colors.YELLOW}Reminder: use only on systems you are authorized to test. Pass --i-am-authorized to acknowledge.{colors.NC}")

    only = {x.strip() for x in args.only.split(",") if x.strip()}
    result = run_recon(
        args.target,
        ports=args.ports,
        threads=args.threads,
        timeout=args.timeout or 3.0,
        only=only,
        insecure=args.insecure,
        authorized=args.i_am_authorized,
    )
    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)
    print_human(result, colors)
    if args.output:
        emit(result, as_json=True, output=args.output)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
