"""Auth surface discovery — login forms, WWW-Authenticate, common auth paths (non-brute)."""

from __future__ import annotations

import argparse
import re
from typing import Any, Dict, List, Optional
from urllib.parse import urlparse

from .common import Colors, Finding, add_common_args, emit, envelope, safe_print
from .http_client import http_request, normalize_url, require_authorized

TOOL = "cybersec-authprobe"
VERSION = "1.2.0"
UA = f"CyberSecOS-Authprobe/{VERSION}"

AUTH_PATHS = (
    "/login",
    "/signin",
    "/sign-in",
    "/auth",
    "/auth/login",
    "/oauth",
    "/oauth/authorize",
    "/api/auth",
    "/api/login",
    "/account/login",
    "/user/login",
    "/wp-login.php",
    "/admin/login",
    "/session/new",
)

LOGIN_FORM_RE = re.compile(
    r"<form[^>]*>[\s\S]{0,4000}?(?:type=[\"']password[\"']|name=[\"']password[\"'])[\s\S]{0,2000}?</form>",
    re.IGNORECASE,
)
PASSWORD_INPUT_RE = re.compile(r"type=[\"']password[\"']", re.IGNORECASE)


def _cookie_flags(set_cookies: List[str], *, https: bool) -> List[Finding]:
    findings: List[Finding] = []
    for ck in set_cookies:
        lower = ck.lower()
        if https and "secure" not in lower:
            findings.append(
                Finding(
                    title="Auth cookie missing Secure",
                    severity="medium",
                    description=ck[:100],
                    remediation="Add Secure flag on auth cookies",
                    cwe="CWE-614",
                )
            )
        if "httponly" not in lower:
            findings.append(
                Finding(
                    title="Auth cookie missing HttpOnly",
                    severity="medium",
                    description=ck[:100],
                    remediation="Add HttpOnly on session cookies",
                    cwe="CWE-1004",
                )
            )
        if "samesite" not in lower:
            findings.append(
                Finding(
                    title="Auth cookie missing SameSite",
                    severity="low",
                    description=ck[:100],
                    remediation="Set SameSite=Lax or Strict",
                )
            )
    return findings


def probe(target: str, *, timeout: float = 10.0, insecure: bool = False, authorized: bool = False) -> Dict[str, Any]:
    err = require_authorized(authorized, TOOL)
    if err:
        return envelope(TOOL, {"target": target}, ok=False, errors=[err], version=VERSION, meta={"authorized": False})

    base = normalize_url(target)
    parsed = urlparse(base)
    root = f"{parsed.scheme}://{parsed.netloc}"
    https = parsed.scheme == "https"
    findings: List[Finding] = []
    surfaces: List[Dict[str, Any]] = []

    # Root page
    root_resp = http_request(base, method="GET", timeout=timeout, insecure=insecure, user_agent=UA, max_body=128_000)
    www_auth = root_resp.header("WWW-Authenticate")
    if www_auth:
        surfaces.append({"path": "/", "kind": "www-authenticate", "detail": www_auth[:200], "status": root_resp.status})
        findings.append(
            Finding(
                title="WWW-Authenticate challenge",
                severity="info",
                description=www_auth[:160],
                remediation="Confirm expected auth scheme; prefer modern SSO where applicable",
            )
        )
    if not root_resp.error and PASSWORD_INPUT_RE.search(root_resp.text):
        surfaces.append({"path": parsed.path or "/", "kind": "login-form", "status": root_resp.status})
        findings.append(
            Finding(
                title="Login form detected on landing page",
                severity="info",
                description="password input found in HTML",
                remediation="Ensure MFA, rate limits, and secure cookies",
            )
        )
        findings.extend(_cookie_flags(root_resp.set_cookies, https=https))

    for path in AUTH_PATHS:
        url = root + path
        resp = http_request(url, method="GET", timeout=timeout, insecure=insecure, user_agent=UA, max_body=64_000)
        if resp.error:
            continue
        if resp.status in (404, 410, 0):
            continue
        kind = None
        detail = ""
        if resp.header("WWW-Authenticate"):
            kind = "www-authenticate"
            detail = resp.header("WWW-Authenticate")[:200]
        elif PASSWORD_INPUT_RE.search(resp.text) or LOGIN_FORM_RE.search(resp.text):
            kind = "login-form"
        elif resp.status in (200, 301, 302, 307, 308, 401, 403):
            # soft: path exists and looks auth-related
            loc = resp.header("Location")
            if resp.status in (301, 302, 307, 308) and loc:
                kind = "auth-redirect"
                detail = loc[:200]
            elif resp.status in (401, 403):
                kind = "auth-protected"
            elif resp.status == 200 and len(resp.body) > 200:
                kind = "auth-path"
        if not kind:
            continue
        surfaces.append({"path": path, "kind": kind, "status": resp.status, "detail": detail})
        sev = "info"
        if kind == "login-form":
            findings.append(
                Finding(
                    title=f"Login form at {path}",
                    severity=sev,
                    description=f"HTTP {resp.status}",
                    remediation="Harden auth: MFA, lockout, secure session cookies",
                )
            )
            findings.extend(_cookie_flags(resp.set_cookies, https=https))
        elif kind == "www-authenticate":
            findings.append(
                Finding(
                    title=f"HTTP auth challenge at {path}",
                    severity=sev,
                    description=detail or f"HTTP {resp.status}",
                )
            )
        else:
            findings.append(
                Finding(
                    title=f"Auth-related path {path}",
                    severity="low" if resp.status in (401, 403) else "info",
                    description=f"HTTP {resp.status} ({kind})",
                    remediation="Confirm intended exposure; protect with WAF/rate limits",
                )
            )

    # de-dupe findings by title
    seen: set[str] = set()
    uniq: List[Finding] = []
    for f in findings:
        if f.title in seen:
            continue
        seen.add(f.title)
        uniq.append(f)

    data = {
        "target": base,
        "authorized": True,
        "surfaces": surfaces,
        "surface_count": len(surfaces),
    }
    return envelope(TOOL, data, ok=True, findings=uniq, version=VERSION, meta={"insecure": insecure, "authorized": True})


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="Auth surface discovery (non-brute)")
    parser.add_argument("target", help="URL or host")
    parser.add_argument("--insecure", action="store_true")
    parser.add_argument("--i-am-authorized", action="store_true", help="Confirm authorized testing (required)")
    add_common_args(parser)
    args = parser.parse_args(argv)

    if not args.i_am_authorized:
        msg = require_authorized(False, TOOL)
        if args.json or args.output:
            emit(
                envelope(TOOL, {"target": args.target}, ok=False, errors=[msg], version=VERSION),
                as_json=True,
                output=args.output,
            )
            return 2
        safe_print(f"error: {msg}")
        return 2

    result = probe(args.target, timeout=args.timeout or 10.0, insecure=args.insecure, authorized=True)
    colors = Colors(enabled=not args.no_color)
    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)

    safe_print(f"{colors.BOLD}{TOOL}{colors.NC} {result['data'].get('target')}")
    for s in result["data"].get("surfaces", []):
        safe_print(f"  {s.get('path')} [{s.get('kind')}] status={s.get('status')}")
    for f in result["findings"]:
        safe_print(f"  [{f['severity']}] {f['title']}")
    return emit(result, as_json=False)
