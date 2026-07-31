#!/usr/bin/env python3
"""
CyberSec Hash Identifier — Fast Multi-Hash Identification & Analysis Tool
Part of the CyberSec Tools Suite v3.0

Features:
  - Identifies 30+ hash types by length, character set, and prefix patterns
  - Supports MD5, SHA1, SHA256, SHA512, NTLM, Bcrypt, Argon2, Unix crypt,
    JWT tokens, MySQL, PostgreSQL, and more
  - Batch mode for processing hash files
  - Colored terminal and JSON output
"""

import argparse
import re
import sys
import json

# ── Colors ──────────────────────────────────────────────────────────────────

class C:
    RED    = "\033[0;31m"
    GREEN  = "\033[0;32m"
    YELLOW = "\033[1;33m"
    BLUE   = "\033[0;34m"
    CYAN   = "\033[0;36m"
    BOLD   = "\033[1m"
    DIM    = "\033[2m"
    NC     = "\033[0m"

# ── Hash Definitions ───────────────────────────────────────────────────────

HASH_PATTERNS = [
    # (name, regex_pattern, hashcat_mode, john_format, description)

    # ── Prefix-based (check first) ──
    ("Bcrypt",          r"^\$2[aby]?\$\d{2}\$.{53}$",  3200,  "bcrypt",      "Blowfish crypt (60 chars)"),
    ("Argon2",          r"^\$argon2(id?|d)\$",          None,  "argon2",      "Argon2 password hash"),
    ("SHA-512 Crypt",   r"^\$6\$.{8,16}\$.{86}$",      1800,  "sha512crypt", "Unix SHA-512 crypt"),
    ("SHA-256 Crypt",   r"^\$5\$.{8,16}\$.{43}$",      7400,  "sha256crypt", "Unix SHA-256 crypt"),
    ("MD5 Crypt",       r"^\$1\$.{8}\$.{22}$",         500,   "md5crypt",    "Unix MD5 crypt"),
    ("Apache MD5",      r"^\$apr1\$.{8}\$.{22}$",      1600,  "md5apr1",     "Apache APR1 MD5"),
    ("PHPass",          r"^\$[PH]\$",                   400,   "phpass",      "PHPass / WordPress / Joomla"),
    ("DES Crypt",       r"^[./A-Za-z0-9]{13}$",        1500,  "descrypt",    "Traditional DES crypt"),

    # ── JWT ──
    ("JWT",             r"^eyJ[A-Za-z0-9_-]+\.eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+$", None, None, "JSON Web Token"),

    # ── Database hashes ──
    ("MySQL 4.1+",      r"^\*[A-Fa-f0-9]{40}$",        300,   "mysql-sha1",  "MySQL 4.1+ password hash"),
    ("PostgreSQL MD5",  r"^md5[a-f0-9]{32}$",          None,  "postgres",    "PostgreSQL MD5"),

    # ── NTLM / LM ──
    ("NTLM",            r"^[A-Fa-f0-9]{32}$",          1000,  "nt",          "Windows NTLM hash (or MD5)"),
    ("LM",              r"^[A-Fa-f0-9]{32}$",          3000,  "lm",          "Windows LM hash"),

    # ── Length-based hex hashes ──
    ("MD4",             r"^[a-fA-F0-9]{32}$",          900,   "Raw-MD4",     "MD4 message digest (32 hex)"),
    ("MD5",             r"^[a-fA-F0-9]{32}$",          0,     "Raw-MD5",     "MD5 message digest (32 hex)"),
    ("MD5 (Uppercase)", r"^[A-F0-9]{32}$",             0,     "Raw-MD5",     "MD5 (uppercase hex)"),

    ("SHA-1",           r"^[a-fA-F0-9]{40}$",          100,   "Raw-SHA1",    "SHA-1 message digest (40 hex)"),
    ("RIPEMD-160",      r"^[a-fA-F0-9]{40}$",          6000,  "ripemd-160",  "RIPEMD-160 (40 hex)"),

    ("SHA-224",         r"^[a-fA-F0-9]{56}$",          None,  "Raw-SHA224",  "SHA-224 message digest (56 hex)"),

    ("SHA-256",         r"^[a-fA-F0-9]{64}$",          1400,  "Raw-SHA256",  "SHA-256 message digest (64 hex)"),

    ("SHA-384",         r"^[a-fA-F0-9]{96}$",          10800, "Raw-SHA384",  "SHA-384 message digest (96 hex)"),

    ("SHA-512",         r"^[a-fA-F0-9]{128}$",         1700,  "Raw-SHA512",  "SHA-512 message digest (128 hex)"),
    ("SHA3-512",        r"^[a-fA-F0-9]{128}$",         17600, "Raw-SHA3",    "SHA3-512 (128 hex)"),
    ("Whirlpool",       r"^[a-fA-F0-9]{128}$",         6100,  "whirlpool",   "Whirlpool (128 hex)"),

    # ── Base64 encoded ──
    ("SHA-256 Base64",  r"^[A-Za-z0-9+/]{43}=$",       None,  None,          "Base64-encoded SHA-256 (44 chars)"),
    ("SHA-512 Base64",  r"^[A-Za-z0-9+/]{86}==$",      None,  None,          "Base64-encoded SHA-512 (88 chars)"),

    # ── Salted patterns ──
    ("SHA-256 Salted",  r"^[a-fA-F0-9]{64}:[a-fA-F0-9]+$", 1410, "dynamic_61", "SHA-256 with salt"),
    ("SHA-512 Salted",  r"^[a-fA-F0-9]{128}:[a-fA-F0-9]+$", 1710, "dynamic_82", "SHA-512 with salt"),
    ("MD5 Salted",      r"^[a-fA-F0-9]{32}:[a-fA-F0-9]+$", 10, "dynamic_4", "MD5 with salt"),

    # ── CRC ──
    ("CRC32",           r"^[a-fA-F0-9]{8}$",           None,  None,          "CRC32 checksum (8 hex)"),
    ("CRC32B",          r"^[a-fA-F0-9]{8}$",           None,  None,          "CRC32B checksum (8 hex)"),
]

# ── Identification Engine ──────────────────────────────────────────────────

def identify_hash(hash_string):
    """Identify possible hash types for a given string."""
    hash_string = hash_string.strip()
    if not hash_string:
        return []

    matches = []
    seen = set()

    for name, pattern, hashcat_mode, john_format, description in HASH_PATTERNS:
        if re.match(pattern, hash_string):
            if name not in seen:
                seen.add(name)
                match = {
                    "type": name,
                    "description": description,
                    "hashcat_mode": hashcat_mode,
                    "john_format": john_format,
                    "confidence": calculate_confidence(name, hash_string),
                }
                matches.append(match)

    # Sort by confidence descending
    matches.sort(key=lambda x: x["confidence"], reverse=True)
    return matches

def calculate_confidence(hash_type, hash_string):
    """Calculate confidence score based on hash characteristics."""
    length = len(hash_string)
    confidence = 50  # base

    # Exact length matches boost confidence
    length_map = {
        "MD5": 32, "NTLM": 32, "MD4": 32,
        "SHA-1": 40, "RIPEMD-160": 40,
        "SHA-224": 56,
        "SHA-256": 64,
        "SHA-384": 96,
        "SHA-512": 128, "SHA3-512": 128, "Whirlpool": 128,
    }

    if hash_type in length_map and length == length_map[hash_type]:
        confidence += 20

    # Prefix-based hashes get high confidence
    prefix_types = ["Bcrypt", "Argon2", "SHA-512 Crypt", "SHA-256 Crypt",
                    "MD5 Crypt", "Apache MD5", "PHPass", "JWT",
                    "MySQL 4.1+", "PostgreSQL MD5"]
    if hash_type in prefix_types:
        confidence = 95

    # All lowercase hex is more likely MD5/SHA than NTLM
    if hash_type in ("MD5", "SHA-1", "SHA-256", "SHA-512") and hash_string == hash_string.lower():
        confidence += 10

    # NTLM is usually uppercase
    if hash_type == "NTLM" and hash_string == hash_string.upper():
        confidence += 15

    return min(confidence, 99)

# ── Output ──────────────────────────────────────────────────────────────────

def print_identification(hash_string, matches, index=None):
    """Print hash identification results."""
    prefix = f"[{index}] " if index is not None else ""
    print(f"\n{C.CYAN}{'─' * 60}{C.NC}")
    print(f"  {C.BOLD}{prefix}Input:{C.NC} {hash_string[:80]}")
    print(f"  {C.DIM}Length: {len(hash_string)} chars{C.NC}")
    print(f"{C.CYAN}{'─' * 60}{C.NC}")

    if not matches:
        print(f"  {C.RED}✗ No matching hash type found{C.NC}")
        return

    print(f"\n  {C.BOLD}Possible Hash Types:{C.NC}\n")
    for i, m in enumerate(matches):
        conf = m["confidence"]
        if conf >= 80:
            color = C.GREEN
            icon = "●"
        elif conf >= 50:
            color = C.YELLOW
            icon = "◐"
        else:
            color = C.RED
            icon = "○"

        print(f"  {color}{icon}{C.NC}  {C.BOLD}{m['type']}{C.NC}")
        print(f"     {C.DIM}{m['description']}{C.NC}")
        print(f"     Confidence: {color}{conf}%{C.NC}", end="")

        extras = []
        if m["hashcat_mode"] is not None:
            extras.append(f"hashcat -m {m['hashcat_mode']}")
        if m["john_format"]:
            extras.append(f"john --format={m['john_format']}")
        if extras:
            print(f"  │  {C.DIM}{' │ '.join(extras)}{C.NC}")
        else:
            print()
        print()

# ── Main ────────────────────────────────────────────────────────────────────

def main():
    parser = argparse.ArgumentParser(
        prog="cybersec-hashident",
        description="CyberSec Hash Identifier — Fast Multi-Hash Identification & Analysis",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  cybersec-hashident 5f4dcc3b5aa765d61d8327deb882cf99
  cybersec-hashident '$2b$12$LJ3m4ysP...'
  cybersec-hashident -f hashes.txt
  cybersec-hashident -f hashes.txt --json
  echo 'hash1\\nhash2' | cybersec-hashident --stdin
        """,
    )
    parser.add_argument("hash", nargs="?", help="Hash string to identify")
    parser.add_argument("-f", "--file", help="File containing hashes (one per line)")
    parser.add_argument("--stdin", action="store_true", help="Read hashes from stdin")
    parser.add_argument("--json", action="store_true", help="Output as JSON")
    parser.add_argument("--top", type=int, default=5, help="Show top N matches (default: 5)")

    args = parser.parse_args()

    hashes = []

    if args.hash:
        hashes.append(args.hash)
    elif args.file:
        try:
            with open(args.file) as f:
                hashes = [line.strip() for line in f if line.strip()]
        except FileNotFoundError:
            print(f"{C.RED}[-] File not found: {args.file}{C.NC}")
            sys.exit(1)
    elif args.stdin or not sys.stdin.isatty():
        hashes = [line.strip() for line in sys.stdin if line.strip()]
    else:
        parser.print_help()
        sys.exit(0)

    if not hashes:
        print(f"{C.RED}[-] No hashes provided{C.NC}")
        sys.exit(1)

    all_results = []

    for i, h in enumerate(hashes):
        matches = identify_hash(h)[:args.top]

        if args.json:
            all_results.append({
                "hash": h,
                "length": len(h),
                "matches": matches,
            })
        else:
            print_identification(h, matches, index=i + 1 if len(hashes) > 1 else None)

    if args.json:
        print(json.dumps(all_results, indent=2))

    if not args.json and len(hashes) > 1:
        print(f"\n{C.CYAN}{'═' * 60}{C.NC}")
        print(f"  {C.BOLD}Processed {len(hashes)} hash(es){C.NC}")
        print(f"{C.CYAN}{'═' * 60}{C.NC}\n")

if __name__ == "__main__":
    main()
