"""Password entropy, policy checks, optional HIBP k-anonymity."""

from __future__ import annotations

import argparse
import getpass
import hashlib
import math
import re
import urllib.request
from typing import Any, Dict, List, Optional

from .common import Colors, Finding, add_common_args, emit, envelope, read_stdin, safe_print

TOOL = "cybersec-passcheck"
VERSION = "1.1.0"

COMMON = {
    "password", "password1", "123456", "12345678", "qwerty", "abc123", "letmein",
    "admin", "welcome", "monkey", "dragon", "master", "login", "passw0rd",
}


def charset_size(pw: str) -> int:
    size = 0
    if re.search(r"[a-z]", pw):
        size += 26
    if re.search(r"[A-Z]", pw):
        size += 26
    if re.search(r"[0-9]", pw):
        size += 10
    if re.search(r"[^a-zA-Z0-9]", pw):
        size += 33
    return max(size, 1)


def entropy_bits(pw: str) -> float:
    return len(pw) * math.log2(charset_size(pw))


def policy_check(pw: str, *, min_len: int = 12) -> List[Finding]:
    findings: List[Finding] = []
    if len(pw) < min_len:
        findings.append(Finding(title="Too short", severity="high", description=f"length {len(pw)} < {min_len}", remediation=f"Use at least {min_len} characters"))
    if pw.lower() in COMMON or pw in COMMON:
        findings.append(Finding(title="Common password", severity="critical", description="Matches common password list", remediation="Choose a unique passphrase"))
    if not re.search(r"[a-z]", pw):
        findings.append(Finding(title="No lowercase", severity="low", description="", remediation="Mix character classes"))
    if not re.search(r"[A-Z]", pw):
        findings.append(Finding(title="No uppercase", severity="low", description="", remediation="Mix character classes"))
    if not re.search(r"[0-9]", pw):
        findings.append(Finding(title="No digit", severity="low", description="", remediation="Mix character classes"))
    if not re.search(r"[^a-zA-Z0-9]", pw):
        findings.append(Finding(title="No symbol", severity="info", description="", remediation="Symbols increase charset size"))
    if re.search(r"(.)\1{2,}", pw):
        findings.append(Finding(title="Repeated characters", severity="low", description="", remediation="Avoid aaa / 111 runs"))
    if re.search(r"(0123|1234|2345|3456|4567|5678|6789|abcd|bcde|qwer|asdf)", pw.lower()):
        findings.append(Finding(title="Sequential pattern", severity="medium", description="", remediation="Avoid keyboard/sequence patterns"))
    return findings


def hibp_check(pw: str, timeout: float = 8.0) -> Dict[str, Any]:
    digest = hashlib.sha1(pw.encode("utf-8")).hexdigest().upper()
    prefix, suffix = digest[:5], digest[5:]
    url = f"https://api.pwnedpasswords.com/range/{prefix}"
    req = urllib.request.Request(url, headers={"User-Agent": f"CyberSecOS-Passcheck/{VERSION}", "Add-Padding": "true"})
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        body = resp.read().decode("utf-8", errors="replace")
    count = 0
    for line in body.splitlines():
        parts = line.split(":")
        if len(parts) == 2 and parts[0].strip().upper() == suffix:
            count = int(parts[1].strip())
            break
    return {"checked": True, "sha1_prefix": prefix, "pwned": count > 0, "count": count}


def analyze(pw: str, *, check_hibp: bool = False, timeout: float = 8.0, min_len: int = 12) -> Dict[str, Any]:
    findings = policy_check(pw, min_len=min_len)
    bits = entropy_bits(pw)
    if bits < 40:
        strength = "very_weak"
        findings.append(Finding(title="Very low entropy", severity="high", description=f"{bits:.1f} bits", remediation="Use a longer random passphrase"))
    elif bits < 60:
        strength = "weak"
        findings.append(Finding(title="Low entropy", severity="medium", description=f"{bits:.1f} bits", remediation="Increase length/complexity"))
    elif bits < 80:
        strength = "moderate"
    else:
        strength = "strong"

    hibp: Dict[str, Any] = {"checked": False}
    if check_hibp:
        try:
            hibp = hibp_check(pw, timeout=timeout)
            if hibp.get("pwned"):
                findings.append(
                    Finding(
                        title="Password seen in breaches",
                        severity="critical",
                        description=f"HIBP count={hibp.get('count')}",
                        remediation="Do not use; rotate everywhere this password was reused",
                        cwe="CWE-521",
                    )
                )
        except Exception as exc:
            hibp = {"checked": False, "error": str(exc)}

    data = {
        "length": len(pw),
        "entropy_bits": round(bits, 2),
        "charset_size": charset_size(pw),
        "strength": strength,
        "hibp": hibp,
        # never echo password
    }
    return envelope(TOOL, data, ok=True, findings=findings, version=VERSION, meta={"hibp": check_hibp})


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="Password strength & optional HIBP check")
    parser.add_argument("password", nargs="?", help="Password (prefer --prompt or stdin)")
    parser.add_argument("--prompt", action="store_true", help="Read password without echo")
    parser.add_argument("--hibp", action="store_true", help="Check Have I Been Pwned (k-anonymity)")
    parser.add_argument("--min-length", type=int, default=12)
    add_common_args(parser)
    args = parser.parse_args(argv)
    colors = Colors(enabled=not args.no_color)

    if args.prompt:
        pw = getpass.getpass("Password: ")
    elif args.password:
        pw = args.password
    else:
        pw = read_stdin().rstrip("\n")
    if not pw:
        parser.error("provide password, --prompt, or stdin")

    result = analyze(pw, check_hibp=args.hibp, timeout=args.timeout or 8.0, min_len=args.min_length)
    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)

    d = result["data"]
    safe_print(f"{colors.BOLD}Strength: {d['strength']}{colors.NC}  entropy={d['entropy_bits']} bits  len={d['length']}")
    for f in result["findings"]:
        safe_print(f"  [{f['severity']}] {f['title']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
