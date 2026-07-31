"""JWT decode/inspect — alg=none, kid quirks, expiry, roles."""

from __future__ import annotations

import argparse
import base64
import json
import time
from typing import Any, Dict, List, Optional

from .common import Colors, Finding, add_common_args, emit, envelope, read_stdin, safe_print

TOOL = "cybersec-jwt"
VERSION = "1.1.0"


def _b64url_decode(segment: str) -> bytes:
    pad = "=" * ((4 - len(segment) % 4) % 4)
    return base64.urlsafe_b64decode(segment + pad)


def inspect_jwt(token: str) -> Dict[str, Any]:
    parts = token.strip().split(".")
    findings: List[Finding] = []
    errors: List[str] = []
    data: Dict[str, Any] = {"parts": len(parts), "header": None, "payload": None, "signature_present": False}

    if len(parts) < 2:
        return envelope(TOOL, data, ok=False, errors=["Not a JWT (need header.payload[.sig])"], version=VERSION)

    try:
        header = json.loads(_b64url_decode(parts[0]))
        data["header"] = header
    except Exception as exc:
        errors.append(f"header decode: {exc}")
        header = {}

    try:
        payload = json.loads(_b64url_decode(parts[1]))
        data["payload"] = payload
    except Exception as exc:
        errors.append(f"payload decode: {exc}")
        payload = {}

    data["signature_present"] = len(parts) >= 3 and bool(parts[2])
    data["signature_b64"] = parts[2] if len(parts) >= 3 else ""

    alg = (header or {}).get("alg", "")
    if str(alg).lower() == "none":
        findings.append(
            Finding(
                title="JWT alg=none",
                severity="critical",
                description="Token uses the 'none' algorithm which disables signature verification",
                remediation="Reject alg=none; enforce HS256/RS256/ES256 as appropriate",
                cwe="CWE-347",
                mitre="T1550",
            )
        )
    if not data["signature_present"]:
        findings.append(
            Finding(
                title="Missing JWT signature",
                severity="high",
                description="Token has no signature segment",
                remediation="Require signed JWTs",
                cwe="CWE-347",
            )
        )

    kid = (header or {}).get("kid")
    if kid is not None:
        data["kid"] = kid
        sk = str(kid)
        if "../" in sk or sk.startswith("/") or "\\" in sk:
            findings.append(
                Finding(
                    title="Suspicious JWT kid",
                    severity="high",
                    description=f"kid looks path-like: {sk}",
                    remediation="Treat kid as opaque id; never map to filesystem paths",
                    cwe="CWE-22",
                )
            )
        if len(sk) > 200:
            findings.append(
                Finding(
                    title="Oversized JWT kid",
                    severity="medium",
                    description="kid exceeds 200 characters",
                    remediation="Validate kid length and charset",
                )
            )

    now = int(time.time())
    for claim, label in (("exp", "expired"), ("nbf", "not yet valid"), ("iat", "issued-at")):
        if claim in payload:
            try:
                val = int(payload[claim])
                data[claim] = val
                data[f"{claim}_iso"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(val))
                if claim == "exp" and val < now:
                    findings.append(
                        Finding(
                            title="JWT expired",
                            severity="medium",
                            description=f"exp={val} is in the past",
                            remediation="Reject expired tokens; refresh via secure flow",
                        )
                    )
                if claim == "nbf" and val > now + 60:
                    findings.append(
                        Finding(
                            title="JWT not yet valid",
                            severity="low",
                            description=f"nbf={val} is in the future",
                            remediation="Check clock skew / reject early use",
                        )
                    )
            except (TypeError, ValueError, OSError):
                errors.append(f"invalid {claim}")

    roles = []
    for key in ("roles", "role", "groups", "permissions", "scope", "scp"):
        if key in payload:
            val = payload[key]
            if isinstance(val, list):
                roles.extend(str(x) for x in val)
            else:
                roles.extend(str(val).split())
    data["roles"] = roles
    if any(r.lower() in ("admin", "root", "superuser", "administrator") for r in roles):
        findings.append(
            Finding(
                title="Privileged role claim",
                severity="info",
                description=f"Token carries privileged roles: {roles}",
                remediation="Verify authorization server issued these claims",
            )
        )

    ok = not errors
    return envelope(TOOL, data, ok=ok, errors=errors, findings=findings, version=VERSION)


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="Decode and inspect JWTs (no crypto verify)")
    parser.add_argument("token", nargs="?", help="JWT string")
    parser.add_argument("--file", help="Read token from file")
    add_common_args(parser)
    args = parser.parse_args(argv)
    colors = Colors(enabled=not args.no_color)

    token = args.token
    if args.file:
        token = open(args.file, encoding="utf-8").read().strip()
    if not token:
        token = read_stdin().strip()
    if not token:
        parser.error("provide a JWT")

    result = inspect_jwt(token)
    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)

    h, p = result["data"].get("header"), result["data"].get("payload")
    safe_print(f"{colors.BOLD}Header{colors.NC}\n{json.dumps(h, indent=2)}")
    safe_print(f"{colors.BOLD}Payload{colors.NC}\n{json.dumps(p, indent=2)}")
    for f in result.get("findings", []):
        safe_print(f"  [{f['severity']}] {f['title']}")
    return 0 if result.get("ok") else 1


if __name__ == "__main__":
    raise SystemExit(main())
