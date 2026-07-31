"""Deep HTTP security header and cookie flag auditor."""

from __future__ import annotations

import argparse
import ssl
import urllib.request
from typing import Any, Dict, List, Optional
from urllib.parse import urlparse

from .common import Colors, Finding, add_common_args, emit, envelope, safe_print

TOOL = "cybersec-headers"
VERSION = "1.1.0"

CHECKS = {
    "Strict-Transport-Security": ("high", "Enable HSTS with sufficient max-age"),
    "Content-Security-Policy": ("high", "Define a restrictive CSP"),
    "X-Content-Type-Options": ("medium", "Set nosniff"),
    "X-Frame-Options": ("medium", "Set DENY or SAMEORIGIN (or CSP frame-ancestors)"),
    "Referrer-Policy": ("low", "Set a restrictive Referrer-Policy"),
    "Permissions-Policy": ("low", "Limit powerful browser features"),
    "Cross-Origin-Opener-Policy": ("low", "Consider same-origin COOP"),
    "Cross-Origin-Resource-Policy": ("low", "Consider CORP"),
}


def audit_url(url: str, *, timeout: float = 10.0, insecure: bool = False) -> Dict[str, Any]:
    if "://" not in url:
        url = "https://" + url
    ctx = ssl.create_default_context()
    if insecure:
        ctx.check_hostname = False
        ctx.verify_mode = ssl.CERT_NONE

    req = urllib.request.Request(url, method="GET", headers={"User-Agent": f"CyberSecOS-Headers/{VERSION}"})
    findings: List[Finding] = []
    try:
        with urllib.request.urlopen(req, timeout=timeout, context=ctx if url.startswith("https") else None) as resp:
            headers = {k: v for k, v in resp.headers.items()}
            status = resp.status
            set_cookies = resp.headers.get_all("Set-Cookie") if hasattr(resp.headers, "get_all") else []
            if not set_cookies:
                raw = resp.headers.get("Set-Cookie")
                set_cookies = [raw] if raw else []
    except Exception as exc:
        return envelope(TOOL, {"url": url}, ok=False, errors=[str(exc)], version=VERSION)

    present = {}
    for name, (sev, rem) in CHECKS.items():
        val = headers.get(name)
        present[name] = {"present": bool(val), "value": val or ""}
        if not val:
            findings.append(
                Finding(
                    title=f"Missing {name}",
                    severity=sev,
                    description=f"{name} not set on {url}",
                    remediation=rem,
                    cwe="CWE-693",
                    mitre="T1190",
                )
            )

    cookie_issues = []
    for ck in set_cookies:
        lower = ck.lower()
        issue = {"raw": ck[:200], "flags": {}}
        for flag in ("secure", "httponly", "samesite"):
            issue["flags"][flag] = flag in lower
        if url.startswith("https") and not issue["flags"]["secure"]:
            findings.append(Finding(title="Cookie missing Secure", severity="medium", description=ck[:80], remediation="Add Secure flag", cwe="CWE-614"))
        if not issue["flags"]["httponly"]:
            findings.append(Finding(title="Cookie missing HttpOnly", severity="medium", description=ck[:80], remediation="Add HttpOnly", cwe="CWE-1004"))
        if not issue["flags"]["samesite"]:
            findings.append(Finding(title="Cookie missing SameSite", severity="low", description=ck[:80], remediation="Set SameSite=Lax or Strict"))
        cookie_issues.append(issue)

    # HTTPS downgrade hint
    if urlparse(url).scheme == "http":
        findings.append(
            Finding(
                title="Plain HTTP",
                severity="high",
                description="Audited over HTTP",
                remediation="Serve over HTTPS and redirect",
                cwe="CWE-319",
            )
        )

    score = max(0, 100 - sum({"critical": 25, "high": 15, "medium": 8, "low": 3, "info": 0}.get(f.severity, 5) for f in findings))
    data = {
        "url": url,
        "status_code": status,
        "headers": headers,
        "security_headers": present,
        "cookies": cookie_issues,
        "score": score,
    }
    return envelope(TOOL, data, ok=True, findings=findings, version=VERSION)


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="HTTP security header & cookie auditor")
    parser.add_argument("url", help="URL or host")
    parser.add_argument("--insecure", action="store_true")
    add_common_args(parser)
    args = parser.parse_args(argv)
    colors = Colors(enabled=not args.no_color)

    result = audit_url(args.url, timeout=args.timeout or 10.0, insecure=args.insecure)
    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)

    if not result["ok"]:
        safe_print(f"{colors.RED}{result['errors']}{colors.NC}")
        return 1
    safe_print(f"{colors.BOLD}Score: {result['data']['score']}/100{colors.NC}  {result['data']['url']}")
    for f in result["findings"]:
        safe_print(f"  [{f['severity']}] {f['title']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
