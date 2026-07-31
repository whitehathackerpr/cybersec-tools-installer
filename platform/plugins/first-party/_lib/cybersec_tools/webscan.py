"""Modular authorized web assessment scanner (cors/redirect/methods/surface/tech/paths)."""

from __future__ import annotations

import argparse
import re
import urllib.parse
from typing import Any, Dict, List, Optional, Sequence, Set

from .common import Colors, Finding, add_common_args, emit, envelope, safe_print
from .http_client import http_request, normalize_url, require_authorized

TOOL = "cybersec-webscan"
VERSION = "1.2.0"
UA = f"CyberSecOS-Webscan/{VERSION}"

ALL_MODULES = ("cors", "redirect", "methods", "surface", "tech", "paths")

SENSITIVE_PATHS = (
    "/.env",
    "/.env.local",
    "/.git/config",
    "/.git/HEAD",
    "/admin",
    "/administrator",
    "/api",
    "/api/v1",
    "/graphql",
    "/graphiql",
    "/swagger.json",
    "/swagger-ui.html",
    "/openapi.json",
    "/wp-login.php",
    "/wp-admin/",
    "/phpinfo.php",
    "/server-status",
    "/debug",
    "/.well-known/openid-configuration",
    "/actuator",
    "/actuator/health",
    "/config.json",
    "/backup.zip",
    "/backup.sql",
)

SURFACE_PATHS = (
    "/robots.txt",
    "/sitemap.xml",
    "/.well-known/security.txt",
    "/security.txt",
    "/.well-known/change-password",
    "/humans.txt",
)

REDIRECT_PARAMS = ("url", "next", "return", "redirect", "redirect_uri", "redir", "continue", "dest", "destination", "returnUrl", "return_to")

TECH_SIGNATURES = (
    ("Vercel", ("server",), ("vercel",), ("x-vercel-id", "x-vercel-cache")),
    ("Next.js", ("x-nextjs-prerender", "x-matched-path"), ("__next", "_next/static"), ()),
    ("WordPress", (), ("wp-content", "wp-includes", "wordpress"), ()),
    ("nginx", ("server",), (), ()),
    ("Apache", ("server",), (), ()),
    ("Cloudflare", ("cf-ray", "cf-cache-status"), (), ()),
    ("Django", (), ("csrfmiddlewaretoken",), ("x-frame-options",)),
    ("Express", ("x-powered-by",), (), ()),
    ("PHP", ("x-powered-by",), (), ()),
)


def _parse_modules(only: Optional[str]) -> List[str]:
    if not only:
        return list(ALL_MODULES)
    wanted = [m.strip().lower() for m in only.split(",") if m.strip()]
    bad = [m for m in wanted if m not in ALL_MODULES]
    if bad:
        raise ValueError(f"unknown modules: {', '.join(bad)}; choose from {', '.join(ALL_MODULES)}")
    return wanted


def _interesting_status(code: int) -> bool:
    return code in (200, 201, 204, 301, 302, 307, 308, 401, 403) or (200 <= code < 400)


def scan_cors(base: str, *, timeout: float, insecure: bool) -> Dict[str, Any]:
    findings: List[Finding] = []
    probes = []
    origins = [
        "https://evil.example",
        "null",
        "https://attacker.cybersec-os.test",
    ]
    for origin in origins:
        resp = http_request(
            base,
            method="GET",
            headers={"Origin": origin},
            timeout=timeout,
            insecure=insecure,
            user_agent=UA,
            max_body=4096,
        )
        acao = resp.header("Access-Control-Allow-Origin")
        acac = resp.header("Access-Control-Allow-Credentials").lower()
        entry = {
            "origin": origin,
            "status": resp.status,
            "acao": acao,
            "acac": acac,
            "error": resp.error,
        }
        probes.append(entry)
        if resp.error:
            continue
        if acao == "*":
            sev = "high" if acac in ("true", "1") else "medium"
            findings.append(
                Finding(
                    title="CORS Access-Control-Allow-Origin is *",
                    severity=sev,
                    description=f"ACAO=* with Origin={origin}; credentials={acac or 'unset'}",
                    remediation="Reflect only trusted origins; never combine * with credentials",
                    cwe="CWE-942",
                    mitre="T1190",
                )
            )
        elif acao and acao == origin and origin != "null":
            findings.append(
                Finding(
                    title="CORS reflects arbitrary Origin",
                    severity="high",
                    description=f"Server reflected Origin={origin} in ACAO",
                    remediation="Allowlist trusted origins only",
                    cwe="CWE-942",
                    mitre="T1190",
                )
            )
        elif acao == "null" or (acao and origin == "null" and acao == "null"):
            findings.append(
                Finding(
                    title="CORS allows null Origin",
                    severity="medium",
                    description="ACAO allows null (sandboxed/file origins)",
                    remediation="Do not allow Origin: null",
                    cwe="CWE-942",
                )
            )
    return {"probes": probes, "findings": findings}


def scan_redirect(base: str, *, timeout: float, insecure: bool) -> Dict[str, Any]:
    findings: List[Finding] = []
    probes = []
    evil = "https://evil.example/cybersec-os-open-redirect"
    parsed = urllib.parse.urlparse(base)
    root = f"{parsed.scheme}://{parsed.netloc}"
    for param in REDIRECT_PARAMS:
        test_url = f"{root}/?{param}={urllib.parse.quote(evil, safe='')}"
        resp = http_request(
            test_url,
            method="GET",
            timeout=timeout,
            insecure=insecure,
            follow_redirects=False,
            user_agent=UA,
            max_body=2048,
        )
        loc = resp.header("Location")
        entry = {"param": param, "status": resp.status, "location": loc, "error": resp.error}
        probes.append(entry)
        if loc and "evil.example" in loc:
            findings.append(
                Finding(
                    title=f"Possible open redirect via ?{param}=",
                    severity="high",
                    description=f"Location redirected to external host: {loc[:160]}",
                    remediation="Validate redirect targets against an allowlist",
                    cwe="CWE-601",
                    mitre="T1566",
                )
            )
    return {"probes": probes, "findings": findings}


def scan_methods(base: str, *, timeout: float, insecure: bool) -> Dict[str, Any]:
    findings: List[Finding] = []
    results = []
    for method in ("OPTIONS", "TRACE", "PUT", "DELETE", "PATCH", "GET", "HEAD"):
        resp = http_request(
            base,
            method=method,
            timeout=timeout,
            insecure=insecure,
            user_agent=UA,
            max_body=2048,
        )
        allow = resp.header("Allow") or resp.header("Access-Control-Allow-Methods")
        results.append(
            {
                "method": method,
                "status": resp.status,
                "allow": allow,
                "error": resp.error,
            }
        )
        if method == "TRACE" and resp.status and resp.status < 400 and not resp.error:
            findings.append(
                Finding(
                    title="HTTP TRACE enabled",
                    severity="medium",
                    description=f"TRACE returned {resp.status}",
                    remediation="Disable TRACE to mitigate XST",
                    cwe="CWE-16",
                )
            )
        if method in ("PUT", "DELETE") and resp.status in (200, 201, 204):
            findings.append(
                Finding(
                    title=f"HTTP {method} appears allowed",
                    severity="medium",
                    description=f"{method} returned {resp.status} on {base}",
                    remediation="Restrict dangerous methods at the edge/app",
                    cwe="CWE-650",
                )
            )
    return {"methods": results, "findings": findings}


def scan_surface(base: str, *, timeout: float, insecure: bool) -> Dict[str, Any]:
    findings: List[Finding] = []
    found = []
    parsed = urllib.parse.urlparse(normalize_url(base))
    root = f"{parsed.scheme}://{parsed.netloc}"
    for path in SURFACE_PATHS:
        url = root + path
        resp = http_request(url, method="GET", timeout=timeout, insecure=insecure, user_agent=UA, max_body=32_000)
        if resp.error or not _interesting_status(resp.status):
            continue
        snippet = resp.text[:200].replace("\n", " ")
        item = {"path": path, "status": resp.status, "snippet": snippet}
        found.append(item)
        if path.endswith("security.txt") and resp.status == 200:
            findings.append(
                Finding(
                    title="security.txt present",
                    severity="info",
                    description=path,
                    remediation="Keep contact/policy up to date",
                )
            )
        if path == "/robots.txt" and resp.status == 200:
            disallows = re.findall(r"(?i)disallow:\s*(\S+)", resp.text)
            if any(d for d in disallows if d not in ("", "/")):
                findings.append(
                    Finding(
                        title="robots.txt discloses paths",
                        severity="low",
                        description=", ".join(disallows[:12]),
                        remediation="Avoid leaking sensitive paths in robots.txt",
                        cwe="CWE-200",
                    )
                )
    return {"resources": found, "findings": findings}


def scan_tech(base: str, *, timeout: float, insecure: bool) -> Dict[str, Any]:
    findings: List[Finding] = []
    resp = http_request(base, method="GET", timeout=timeout, insecure=insecure, user_agent=UA, max_body=64_000)
    if resp.error:
        return {"technologies": [], "headers": {}, "error": resp.error, "findings": findings}

    header_l = {k.lower(): v for k, v in resp.headers.items()}
    body_l = resp.text.lower()
    techs: List[str] = []
    for name, header_keys, body_needles, _extra in TECH_SIGNATURES:
        hit = False
        for hk in header_keys:
            if hk in header_l:
                val = header_l[hk].lower()
                if name.lower() in val or hk.startswith("x-vercel") or hk.startswith("x-nextjs") or hk == "cf-ray":
                    hit = True
                    break
                if name == "Express" and "express" in val:
                    hit = True
                    break
                if name == "PHP" and "php" in val:
                    hit = True
                    break
                if name in ("nginx", "Apache") and name.lower() in val:
                    hit = True
                    break
                if name == "Cloudflare" and hk in header_l:
                    hit = True
                    break
                if name == "Next.js" and hk in header_l:
                    hit = True
                    break
                if name == "Vercel" and ("vercel" in val or hk.startswith("x-vercel")):
                    hit = True
                    break
        if not hit:
            for needle in body_needles:
                if needle.lower() in body_l:
                    hit = True
                    break
        if hit and name not in techs:
            techs.append(name)

    server = header_l.get("server", "")
    powered = header_l.get("x-powered-by", "")
    if server:
        findings.append(
            Finding(
                title="Server header disclosed",
                severity="info",
                description=server[:120],
                remediation="Minimize server fingerprinting where practical",
            )
        )
    if powered:
        findings.append(
            Finding(
                title="X-Powered-By disclosed",
                severity="low",
                description=powered[:120],
                remediation="Remove X-Powered-By",
                cwe="CWE-200",
            )
        )
    return {
        "technologies": techs,
        "server": server,
        "x_powered_by": powered,
        "status": resp.status,
        "findings": findings,
    }


def scan_paths(base: str, *, timeout: float, insecure: bool) -> Dict[str, Any]:
    findings: List[Finding] = []
    hits = []
    parsed = urllib.parse.urlparse(normalize_url(base))
    root = f"{parsed.scheme}://{parsed.netloc}"
    for path in SENSITIVE_PATHS:
        url = root + path
        resp = http_request(url, method="HEAD", timeout=timeout, insecure=insecure, user_agent=UA, max_body=1024)
        # some hosts reject HEAD — fall back to GET
        if resp.error or resp.status in (0, 405, 501):
            resp = http_request(url, method="GET", timeout=timeout, insecure=insecure, user_agent=UA, max_body=2048)
        if resp.error:
            continue
        if resp.status in (200, 201, 204, 301, 302, 307, 308, 401, 403):
            hits.append({"path": path, "status": resp.status})
            sev = "high" if path in ("/.env", "/.env.local", "/.git/config", "/.git/HEAD", "/backup.sql", "/phpinfo.php") and resp.status == 200 else "medium"
            if resp.status in (401, 403):
                sev = "low"
            findings.append(
                Finding(
                    title=f"Interesting path {path}",
                    severity=sev,
                    description=f"HTTP {resp.status} at {path}",
                    remediation="Remove or protect sensitive endpoints; block at WAF/edge",
                    cwe="CWE-200",
                    mitre="T1190",
                )
            )
    return {"hits": hits, "findings": findings}


MODULE_RUNNERS = {
    "cors": scan_cors,
    "redirect": scan_redirect,
    "methods": scan_methods,
    "surface": scan_surface,
    "tech": scan_tech,
    "paths": scan_paths,
}


def analyze(
    target: str,
    *,
    modules: Optional[Sequence[str]] = None,
    timeout: float = 10.0,
    insecure: bool = False,
    authorized: bool = False,
) -> Dict[str, Any]:
    err = require_authorized(authorized, TOOL)
    if err:
        return envelope(TOOL, {"target": target}, ok=False, errors=[err], version=VERSION, meta={"authorized": False})

    base = normalize_url(target)
    mods = list(modules) if modules is not None else list(ALL_MODULES)
    data: Dict[str, Any] = {"target": base, "modules": mods, "authorized": True}
    findings: List[Finding] = []
    errors: List[str] = []

    for name in mods:
        runner = MODULE_RUNNERS[name]
        try:
            part = runner(base, timeout=timeout, insecure=insecure)
        except Exception as exc:
            errors.append(f"{name}: {exc}")
            data[name] = {"error": str(exc)}
            continue
        mod_findings = part.pop("findings", [])
        data[name] = part
        findings.extend(mod_findings)

    ok = not errors or bool(data.get("tech") or data.get("cors") or data.get("paths"))
    return envelope(
        TOOL,
        data,
        ok=ok if not errors else True,
        errors=errors,
        findings=findings,
        version=VERSION,
        meta={"insecure": insecure, "authorized": True},
    )


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="Authorized modular web assessment scanner")
    parser.add_argument("target", help="URL or host")
    parser.add_argument("--only", help=f"Comma modules: {','.join(ALL_MODULES)}")
    parser.add_argument("--insecure", action="store_true")
    parser.add_argument("--i-am-authorized", action="store_true", help="Confirm authorized testing (required)")
    add_common_args(parser)
    args = parser.parse_args(argv)

    try:
        modules = _parse_modules(args.only)
    except ValueError as exc:
        safe_print(f"error: {exc}")
        return 2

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

    result = analyze(
        args.target,
        modules=modules,
        timeout=args.timeout or 10.0,
        insecure=args.insecure,
        authorized=True,
    )
    colors = Colors(enabled=not args.no_color)
    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)

    safe_print(f"{colors.BOLD}{TOOL}{colors.NC} {result['data'].get('target')}")
    for f in result["findings"]:
        safe_print(f"  [{f['severity']}] {f['title']}")
    if not result["findings"]:
        safe_print("  (no findings)")
    return emit(result, as_json=False)
