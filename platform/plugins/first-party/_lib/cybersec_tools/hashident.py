"""Hash identification with confidence ranking and ambiguity groups."""

from __future__ import annotations

import argparse
import re
from typing import Any, Dict, List, Optional, Tuple

from .common import Colors, add_common_args, emit, envelope, safe_print

TOOL = "cybersec-hashident"
VERSION = "1.1.0"

# name, pattern, hashcat, john, description, ambiguity_group, base_confidence
HASH_PATTERNS: List[Tuple] = [
    ("Bcrypt", r"^\$2[aby]?\$\d{2}\$.{53}$", 3200, "bcrypt", "Blowfish crypt", None, 98),
    ("Argon2", r"^\$argon2(id?|d)\$", None, "argon2", "Argon2 password hash", None, 98),
    ("scrypt", r"^\$scrypt\$", None, "scrypt", "scrypt KDF", None, 97),
    ("yescrypt", r"^\$y\$", None, "yescrypt", "yescrypt", None, 97),
    ("SHA-512 Crypt", r"^\$6\$.{1,16}\$.{86}$", 1800, "sha512crypt", "Unix SHA-512 crypt", None, 96),
    ("SHA-256 Crypt", r"^\$5\$.{1,16}\$.{43}$", 7400, "sha256crypt", "Unix SHA-256 crypt", None, 96),
    ("MD5 Crypt", r"^\$1\$.{1,8}\$.{22}$", 500, "md5crypt", "Unix MD5 crypt", None, 96),
    ("Apache MD5", r"^\$apr1\$.{1,8}\$.{22}$", 1600, "md5apr1", "Apache APR1 MD5", None, 96),
    ("PHPass", r"^\$[PH]\$", 400, "phpass", "PHPass / WordPress", None, 94),
    ("Drupal 7+", r"^\$S\$", None, "drupal7", "Drupal 7+ password hash", None, 94),
    ("DES Crypt", r"^[./A-Za-z0-9]{13}$", 1500, "descrypt", "Traditional DES crypt", None, 85),
    ("JWT", r"^eyJ[A-Za-z0-9_-]+\.eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]*$", None, None, "JSON Web Token", "token", 95),
    ("AWS Access Key", r"^AKIA[0-9A-Z]{16}$", None, None, "AWS access key id (secret-like)", "secret", 92),
    ("GitHub PAT", r"^gh[pousr]_[A-Za-z0-9_]{36,}$", None, None, "GitHub personal access token", "secret", 93),
    ("GCP API Key", r"^AIza[0-9A-Za-z_-]{35}$", None, None, "Google API key", "secret", 90),
    ("MySQL 4.1+", r"^\*[A-Fa-f0-9]{40}$", 300, "mysql-sha1", "MySQL 4.1+", None, 97),
    ("PostgreSQL MD5", r"^md5[a-f0-9]{32}$", None, "postgres", "PostgreSQL MD5", None, 97),
    ("NTLM", r"^[A-Fa-f0-9]{32}$", 1000, "nt", "Windows NTLM", "32hex", 55),
    ("LM", r"^[A-Fa-f0-9]{32}$", 3000, "lm", "Windows LM", "32hex", 40),
    ("MD4", r"^[a-fA-F0-9]{32}$", 900, "Raw-MD4", "MD4 digest", "32hex", 50),
    ("MD5", r"^[a-fA-F0-9]{32}$", 0, "Raw-MD5", "MD5 digest", "32hex", 70),
    ("SHA-1", r"^[a-fA-F0-9]{40}$", 100, "Raw-SHA1", "SHA-1 digest", "40hex", 75),
    ("RIPEMD-160", r"^[a-fA-F0-9]{40}$", 6000, "ripemd-160", "RIPEMD-160", "40hex", 45),
    ("SHA-224", r"^[a-fA-F0-9]{56}$", None, "Raw-SHA224", "SHA-224", None, 80),
    ("SHA-256", r"^[a-fA-F0-9]{64}$", 1400, "Raw-SHA256", "SHA-256", "64hex", 80),
    ("Keccak-256", r"^[a-fA-F0-9]{64}$", 17800, "Raw-Keccak-256", "Keccak-256 / SHA3-ish", "64hex", 45),
    ("SHA-384", r"^[a-fA-F0-9]{96}$", 10800, "Raw-SHA384", "SHA-384", None, 85),
    ("SHA-512", r"^[a-fA-F0-9]{128}$", 1700, "Raw-SHA512", "SHA-512", "128hex", 80),
    ("SHA3-512", r"^[a-fA-F0-9]{128}$", 17600, "Raw-SHA3", "SHA3-512", "128hex", 50),
    ("Whirlpool", r"^[a-fA-F0-9]{128}$", 6100, "whirlpool", "Whirlpool", "128hex", 45),
    ("SipHash-ish", r"^[a-fA-F0-9]{16}$", None, None, "16-hex (SipHash/CRC64-ish)", None, 40),
    ("SHA-256 Base64", r"^[A-Za-z0-9+/]{43}=$", None, None, "Base64 SHA-256", None, 70),
    ("SHA-512 Base64", r"^[A-Za-z0-9+/]{86}==$", None, None, "Base64 SHA-512", None, 70),
    ("MD5 Salted", r"^[a-fA-F0-9]{32}:[a-fA-F0-9]+$", 10, "dynamic_4", "MD5 with salt", None, 85),
    ("SHA-256 Salted", r"^[a-fA-F0-9]{64}:[a-fA-F0-9]+$", 1410, "dynamic_61", "SHA-256 with salt", None, 85),
    ("SHA-512 Salted", r"^[a-fA-F0-9]{128}:[a-fA-F0-9]+$", 1710, "dynamic_82", "SHA-512 with salt", None, 85),
    ("CRC32", r"^[a-fA-F0-9]{8}$", None, None, "CRC32 checksum", "8hex", 60),
]


def _adjust_confidence(name: str, base: int, value: str) -> int:
    conf = base
    if name == "MD5" and value == value.lower():
        conf += 12
    if name == "NTLM" and value == value.upper() and re.fullmatch(r"[A-F0-9]{32}", value):
        conf += 20
    if name == "LM" and value == value.upper():
        conf += 5
    if name in ("SHA-256", "SHA-1", "SHA-512") and value == value.lower():
        conf += 8
    return min(conf, 99)


def identify_hash(hash_string: str) -> List[Dict[str, Any]]:
    value = hash_string.strip()
    if not value:
        return []
    matches: List[Dict[str, Any]] = []
    seen = set()
    for name, pattern, hashcat, john, desc, group, base in HASH_PATTERNS:
        if name in seen:
            continue
        if re.match(pattern, value):
            seen.add(name)
            conf = _adjust_confidence(name, base, value)
            entry = {
                "type": name,
                "description": desc,
                "confidence": conf,
                "ambiguity_group": group,
                "hashcat": {"mode": hashcat, "cmd": f"hashcat -m {hashcat} hash.txt wordlist.txt" if hashcat is not None else None},
                "john": {"format": john, "cmd": f"john --format={john} hash.txt" if john else None},
            }
            if group == "secret":
                entry["hint"] = "Looks like a secret/token — consider cybersec-secrets"
            matches.append(entry)
    matches.sort(key=lambda x: x["confidence"], reverse=True)
    return matches


def run_identify(hashes: List[str], *, best: bool = False) -> Dict[str, Any]:
    results = []
    for h in hashes:
        matches = identify_hash(h)
        if best and matches:
            matches = matches[:1]
        results.append({"hash": h, "matches": matches, "best": matches[0] if matches else None})
    return envelope(TOOL, {"results": results}, ok=True, version=VERSION, meta={"count": len(results)})


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="Identify hash / token types with ranked confidence")
    parser.add_argument("hash", nargs="?", help="Hash string")
    parser.add_argument("-f", "--file", help="File with one hash per line")
    parser.add_argument("--best", action="store_true", help="Top match only")
    parser.add_argument("--all", action="store_true", help="Full ranked list (default)")
    add_common_args(parser)
    args = parser.parse_args(argv)
    colors = Colors(enabled=not args.no_color)

    hashes: List[str] = []
    if args.file:
        with open(args.file, encoding="utf-8", errors="replace") as fh:
            hashes.extend(line.strip() for line in fh if line.strip())
    if args.hash:
        hashes.append(args.hash)
    if not hashes:
        from .common import read_stdin

        stdin = read_stdin().strip()
        if stdin:
            hashes.extend(line.strip() for line in stdin.splitlines() if line.strip())
    if not hashes:
        parser.error("provide a hash, --file, or stdin")

    result = run_identify(hashes, best=args.best)
    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)

    for item in result["data"]["results"]:
        safe_print(f"\n{colors.BOLD}{item['hash'][:64]}{colors.NC}")
        if not item["matches"]:
            safe_print(f"  {colors.YELLOW}No matches{colors.NC}")
            continue
        for m in item["matches"]:
            safe_print(f"  [{m['confidence']:2d}%] {m['type']} — {m['description']}")
            if m["hashcat"]["mode"] is not None:
                safe_print(f"         hashcat -m {m['hashcat']['mode']}")
    safe_print()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
