"""URL unfurl, redirect chain, phishing heuristics."""

from __future__ import annotations

import argparse
import re
import ssl
import urllib.error
import urllib.parse
import urllib.request
from typing import Any, Dict, List, Optional

from .common import Colors, Finding, add_common_args, emit, envelope, safe_print

TOOL = "cybersec-urlx"
VERSION = "1.1.0"

SUSPICIOUS_TLDS = {".zip", ".mov", ".tk", ".ml", ".ga", ".cf", ".gq", ".xyz", ".top", ".buzz"}
BRAND_WORDS = ("paypal", "apple", "microsoft", "google", "amazon", "bank", "login", "secure", "verify", "update")


def unfurl(url: str) -> Dict[str, Any]:
    if "://" not in url:
        url = "https://" + url
    p = urllib.parse.urlparse(url)
    qs = urllib.parse.parse_qs(p.query, keep_blank_values=True)
    return {
        "scheme": p.scheme,
        "netloc": p.netloc,
        "hostname": p.hostname,
        "port": p.port,
        "path": p.path,
        "params": p.params,
        "query": p.query,
        "query_params": {k: v for k, v in qs.items()},
        "fragment": p.fragment,
        "username": p.username,
        "password": "***" if p.password else None,
    }


def phishing_heuristics(url: str, parts: Dict[str, Any]) -> List[Finding]:
    findings: List[Finding] = []
    host = (parts.get("hostname") or "").lower()
    full = url.lower()

    if parts.get("username") or parts.get("password"):
        findings.append(Finding(title="Credentials in URL", severity="high", description="Userinfo present in URL", remediation="Never put secrets in URLs", cwe="CWE-598"))
    if "@" in url.split("://", 1)[-1].split("/", 1)[0]:
        findings.append(Finding(title="Userinfo / @ trick", severity="high", description="Possible phishing @ redirect", remediation="Educate users; block odd userinfo URLs"))
    for tld in SUSPICIOUS_TLDS:
        if host.endswith(tld):
            findings.append(Finding(title=f"Suspicious TLD {tld}", severity="medium", description=host, remediation="Extra scrutiny for rare TLDs"))
    if re.search(r"\d{1,3}(?:\.\d{1,3}){3}", host or ""):
        findings.append(Finding(title="IP-literal host", severity="medium", description=host, remediation="Prefer DNS names for legitimate services"))
    if host.count("-") >= 3 or host.count(".") >= 4:
        findings.append(Finding(title="Noisy hostname", severity="low", description=host, remediation="Check for brand impersonation"))
    for brand in BRAND_WORDS:
        if brand in host and not host.endswith(f"{brand}.com") and brand not in host.split(".")[0:1]:
            if brand in host.replace("-", ""):
                findings.append(Finding(title=f"Possible brand bait ({brand})", severity="medium", description=host, remediation="Compare to official domain"))
                break
    if len(full) > 200:
        findings.append(Finding(title="Very long URL", severity="low", description=f"{len(full)} chars", remediation="Long URLs often hide redirects"))
    # look for nested URLs in query
    for vals in (parts.get("query_params") or {}).values():
        for v in vals:
            if v.startswith("http://") or v.startswith("https://"):
                findings.append(Finding(title="Embedded redirect URL in query", severity="medium", description=v[:120], remediation="Validate open redirects"))
    return findings


def follow_redirects(url: str, *, timeout: float = 8.0, insecure: bool = False, max_hops: int = 10) -> Dict[str, Any]:
    if "://" not in url:
        url = "https://" + url
    ctx = ssl.create_default_context()
    if insecure:
        ctx.check_hostname = False
        ctx.verify_mode = ssl.CERT_NONE

    chain: List[Dict[str, Any]] = []
    current = url
    for _ in range(max_hops):
        req = urllib.request.Request(current, method="GET", headers={"User-Agent": f"CyberSecOS-Urlx/{VERSION}"})
        try:
            opener = urllib.request.build_opener(urllib.request.HTTPRedirectHandler())
            # manual hop tracking
            class NoRedirect(urllib.request.HTTPRedirectHandler):
                def redirect_request(self, req, fp, code, msg, headers, newurl):  # noqa: N802
                    return None

            opener = urllib.request.build_opener(NoRedirect)
            try:
                with opener.open(req, timeout=timeout, context=ctx if current.startswith("https") else None) as resp:
                    chain.append({"url": current, "status": resp.status, "final": True})
                    break
            except urllib.error.HTTPError as e:
                loc = e.headers.get("Location")
                chain.append({"url": current, "status": e.code, "location": loc})
                if e.code in (301, 302, 303, 307, 308) and loc:
                    current = urllib.parse.urljoin(current, loc)
                    continue
                break
        except Exception as exc:
            chain.append({"url": current, "error": str(exc)})
            break
    return {"start": url, "hops": chain, "final": chain[-1]["url"] if chain else url}


def analyze(url: str, *, follow: bool = True, timeout: float = 8.0, insecure: bool = False) -> Dict[str, Any]:
    parts = unfurl(url)
    findings = phishing_heuristics(url, parts)
    data: Dict[str, Any] = {"url": url, "parts": parts}
    if follow:
        data["redirects"] = follow_redirects(url, timeout=timeout, insecure=insecure)
    return envelope(TOOL, data, ok=True, findings=findings, version=VERSION)


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="URL unfurl + redirect + phishing heuristics")
    parser.add_argument("url")
    parser.add_argument("--no-follow", action="store_true")
    parser.add_argument("--insecure", action="store_true")
    add_common_args(parser)
    args = parser.parse_args(argv)
    colors = Colors(enabled=not args.no_color)

    result = analyze(args.url, follow=not args.no_follow, timeout=args.timeout or 8.0, insecure=args.insecure)
    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)

    p = result["data"]["parts"]
    safe_print(f"{colors.BOLD}{p.get('scheme')}://{p.get('netloc')}{p.get('path')}{colors.NC}")
    for f in result["findings"]:
        safe_print(f"  [{f['severity']}] {f['title']}")
    if "redirects" in result["data"]:
        for hop in result["data"]["redirects"]["hops"]:
            safe_print(f"  -> {hop}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
