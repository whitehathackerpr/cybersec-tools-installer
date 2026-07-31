#!/usr/bin/env python3
"""
CyberSec Encoder — Multi-Format Encoding/Decoding Utility
Part of the CyberSec Tools Suite v3.0

Features:
  - Base64 encode/decode
  - Hex encode/decode
  - URL encode/decode
  - HTML entity encode/decode
  - ROT13 / ROT47
  - XOR with custom key
  - JWT decoder (no verification)
  - Binary / Octal / Decimal conversions
  - Reverse string
  - Shellcode hex formatter
"""

import argparse
import base64
import binascii
import html
import json
import sys
import urllib.parse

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

# ── Encoding Functions ─────────────────────────────────────────────────────

def base64_encode(data):
    return base64.b64encode(data.encode()).decode()

def base64_decode(data):
    # Add padding if missing
    padding = 4 - len(data) % 4
    if padding != 4:
        data += "=" * padding
    return base64.b64decode(data).decode("utf-8", errors="replace")

def base64url_encode(data):
    return base64.urlsafe_b64encode(data.encode()).decode().rstrip("=")

def base64url_decode(data):
    padding = 4 - len(data) % 4
    if padding != 4:
        data += "=" * padding
    return base64.urlsafe_b64decode(data).decode("utf-8", errors="replace")

def hex_encode(data):
    return data.encode().hex()

def hex_decode(data):
    data = data.replace("0x", "").replace(" ", "").replace("\\x", "")
    return bytes.fromhex(data).decode("utf-8", errors="replace")

def url_encode(data):
    return urllib.parse.quote(data, safe="")

def url_decode(data):
    return urllib.parse.unquote(data)

def html_encode(data):
    return html.escape(data, quote=True)

def html_decode(data):
    return html.unescape(data)

def rot13(data):
    result = []
    for ch in data:
        if "a" <= ch <= "z":
            result.append(chr((ord(ch) - ord("a") + 13) % 26 + ord("a")))
        elif "A" <= ch <= "Z":
            result.append(chr((ord(ch) - ord("A") + 13) % 26 + ord("A")))
        else:
            result.append(ch)
    return "".join(result)

def rot47(data):
    result = []
    for ch in data:
        o = ord(ch)
        if 33 <= o <= 126:
            result.append(chr(33 + (o - 33 + 47) % 94))
        else:
            result.append(ch)
    return "".join(result)

def xor_encode(data, key):
    if not key:
        raise ValueError("XOR key is required")
    key_bytes = key.encode()
    result = bytearray()
    for i, b in enumerate(data.encode()):
        result.append(b ^ key_bytes[i % len(key_bytes)])
    return result.hex()

def xor_decode(data, key):
    if not key:
        raise ValueError("XOR key is required")
    raw = bytes.fromhex(data.replace(" ", ""))
    key_bytes = key.encode()
    result = bytearray()
    for i, b in enumerate(raw):
        result.append(b ^ key_bytes[i % len(key_bytes)])
    return result.decode("utf-8", errors="replace")

def to_binary(data):
    return " ".join(format(b, "08b") for b in data.encode())

def from_binary(data):
    bits = data.replace(" ", "")
    if len(bits) % 8 != 0:
        bits = bits.zfill(len(bits) + (8 - len(bits) % 8))
    chars = [chr(int(bits[i:i+8], 2)) for i in range(0, len(bits), 8)]
    return "".join(chars)

def to_octal(data):
    return " ".join(format(b, "03o") for b in data.encode())

def to_decimal(data):
    return " ".join(str(b) for b in data.encode())

def reverse_string(data):
    return data[::-1]

def to_shellcode(data):
    """Convert string to \\x hex shellcode format."""
    return "".join(f"\\x{b:02x}" for b in data.encode())

def from_shellcode(data):
    """Decode \\xNN shellcode format."""
    cleaned = data.replace("\\x", "").replace("0x", "").replace(" ", "")
    return bytes.fromhex(cleaned).decode("utf-8", errors="replace")

def jwt_decode(token):
    """Decode a JWT token without verification."""
    parts = token.split(".")
    if len(parts) < 2:
        raise ValueError("Invalid JWT format")

    result = {}
    labels = ["header", "payload", "signature"]
    for i, part in enumerate(parts[:2]):
        # Add padding
        padding = 4 - len(part) % 4
        if padding != 4:
            part += "=" * padding
        decoded = base64.urlsafe_b64decode(part).decode("utf-8", errors="replace")
        try:
            result[labels[i]] = json.loads(decoded)
        except json.JSONDecodeError:
            result[labels[i]] = decoded

    if len(parts) >= 3:
        result["signature"] = parts[2]

    return json.dumps(result, indent=2)

# ── Codec Registry ─────────────────────────────────────────────────────────

CODECS = {
    "base64":     {"encode": base64_encode,    "decode": base64_decode,    "desc": "Base64 encoding"},
    "base64url":  {"encode": base64url_encode, "decode": base64url_decode, "desc": "URL-safe Base64"},
    "hex":        {"encode": hex_encode,       "decode": hex_decode,       "desc": "Hexadecimal"},
    "url":        {"encode": url_encode,       "decode": url_decode,       "desc": "URL percent-encoding"},
    "html":       {"encode": html_encode,      "decode": html_decode,      "desc": "HTML entities"},
    "rot13":      {"encode": rot13,            "decode": rot13,            "desc": "ROT13 cipher"},
    "rot47":      {"encode": rot47,            "decode": rot47,            "desc": "ROT47 cipher"},
    "binary":     {"encode": to_binary,        "decode": from_binary,      "desc": "Binary (8-bit)"},
    "octal":      {"encode": to_octal,         "decode": None,             "desc": "Octal representation"},
    "decimal":    {"encode": to_decimal,       "decode": None,             "desc": "Decimal byte values"},
    "reverse":    {"encode": reverse_string,   "decode": reverse_string,   "desc": "Reverse string"},
    "shellcode":  {"encode": to_shellcode,     "decode": from_shellcode,   "desc": "\\x hex shellcode format"},
    "jwt":        {"encode": None,             "decode": jwt_decode,       "desc": "JWT token decoder"},
}

# ── Output ──────────────────────────────────────────────────────────────────

def print_result(codec_name, direction, input_data, output_data):
    print(f"\n{C.CYAN}{'─' * 60}{C.NC}")
    print(f"  {C.BOLD}{codec_name.upper()}{C.NC} ({direction})")
    print(f"{C.CYAN}{'─' * 60}{C.NC}")
    print(f"  {C.DIM}Input  ({len(input_data)} chars):{C.NC}")
    print(f"    {input_data[:200]}")
    print(f"  {C.GREEN}Output ({len(output_data)} chars):{C.NC}")
    print(f"    {output_data[:500]}")
    print()

def auto_detect(data):
    """Try to auto-detect the encoding and decode it."""
    results = []

    # Base64?
    try:
        decoded = base64_decode(data)
        if decoded and all(32 <= ord(c) < 127 or c in "\n\r\t" for c in decoded):
            results.append(("base64", decoded))
    except Exception:
        pass

    # Hex?
    clean = data.replace(" ", "").replace("0x", "").replace("\\x", "")
    if all(c in "0123456789abcdefABCDEF" for c in clean) and len(clean) % 2 == 0 and len(clean) >= 4:
        try:
            decoded = hex_decode(data)
            if decoded and all(32 <= ord(c) < 127 or c in "\n\r\t" for c in decoded):
                results.append(("hex", decoded))
        except Exception:
            pass

    # URL?
    if "%" in data:
        try:
            decoded = url_decode(data)
            if decoded != data:
                results.append(("url", decoded))
        except Exception:
            pass

    # HTML?
    if "&" in data and ";" in data:
        try:
            decoded = html_decode(data)
            if decoded != data:
                results.append(("html", decoded))
        except Exception:
            pass

    # JWT?
    if data.startswith("eyJ") and data.count(".") == 2:
        try:
            decoded = jwt_decode(data)
            results.append(("jwt", decoded))
        except Exception:
            pass

    # Shellcode?
    if "\\x" in data:
        try:
            decoded = from_shellcode(data)
            if decoded:
                results.append(("shellcode", decoded))
        except Exception:
            pass

    return results

# ── Main ────────────────────────────────────────────────────────────────────

def main():
    parser = argparse.ArgumentParser(
        prog="cybersec-encoder",
        description="CyberSec Encoder — Multi-Format Encoding/Decoding Utility",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=f"""
Available codecs: {', '.join(CODECS.keys())}

Examples:
  cybersec-encoder -e base64 "Hello World"
  cybersec-encoder -d base64 "SGVsbG8gV29ybGQ="
  cybersec-encoder -e hex "secret"
  cybersec-encoder -d jwt "eyJhbGciOi..."
  cybersec-encoder -e xor "secret" --key mykey
  cybersec-encoder --auto "SGVsbG8gV29ybGQ="
  echo "data" | cybersec-encoder -e base64 --stdin
  cybersec-encoder --list
        """,
    )
    parser.add_argument("-e", "--encode", metavar="CODEC", help="Encode using specified codec")
    parser.add_argument("-d", "--decode", metavar="CODEC", help="Decode using specified codec")
    parser.add_argument("data", nargs="?", help="Input data string")
    parser.add_argument("--key", help="Key for XOR encoding/decoding")
    parser.add_argument("--auto", action="store_true", help="Auto-detect encoding and decode")
    parser.add_argument("--stdin", action="store_true", help="Read input from stdin")
    parser.add_argument("--list", action="store_true", help="List available codecs")
    parser.add_argument("--json", action="store_true", help="Output as JSON")
    parser.add_argument("-o", "--output", help="Write output to file")

    args = parser.parse_args()

    # List codecs
    if args.list:
        print(f"\n{C.BOLD}Available Codecs:{C.NC}\n")
        for name, info in CODECS.items():
            enc = f"{C.GREEN}✓{C.NC}" if info.get("encode") else f"{C.RED}✗{C.NC}"
            dec = f"{C.GREEN}✓{C.NC}" if info.get("decode") else f"{C.RED}✗{C.NC}"
            print(f"  {C.BOLD}{name:<12}{C.NC} {info['desc']:<35} encode:{enc}  decode:{dec}")
        print()
        return

    # Get input data
    input_data = None
    if args.data:
        input_data = args.data
    elif args.stdin or not sys.stdin.isatty():
        input_data = sys.stdin.read().strip()

    if not input_data and not args.list:
        parser.print_help()
        sys.exit(0)

    # Auto-detect mode
    if args.auto:
        results = auto_detect(input_data)
        if args.json:
            print(json.dumps([{"codec": r[0], "decoded": r[1]} for r in results], indent=2))
        elif results:
            print(f"\n{C.BOLD}Auto-detected encodings:{C.NC}")
            for codec_name, decoded in results:
                print_result(codec_name, "auto-decode", input_data, decoded)
        else:
            print(f"\n{C.YELLOW}[!] Could not auto-detect encoding{C.NC}")
        return

    # Encode or decode
    if args.encode:
        codec_name = args.encode.lower()
        if codec_name == "xor":
            result = xor_encode(input_data, args.key)
        elif codec_name in CODECS:
            func = CODECS[codec_name].get("encode")
            if not func:
                print(f"{C.RED}[-] Codec '{codec_name}' does not support encoding{C.NC}")
                sys.exit(1)
            result = func(input_data)
        else:
            print(f"{C.RED}[-] Unknown codec: {codec_name}{C.NC}")
            sys.exit(1)

        if args.json:
            print(json.dumps({"codec": codec_name, "direction": "encode", "input": input_data, "output": result}))
        else:
            print_result(codec_name, "encode", input_data, result)

        if args.output:
            with open(args.output, "w") as f:
                f.write(result)

    elif args.decode:
        codec_name = args.decode.lower()
        if codec_name == "xor":
            result = xor_decode(input_data, args.key)
        elif codec_name in CODECS:
            func = CODECS[codec_name].get("decode")
            if not func:
                print(f"{C.RED}[-] Codec '{codec_name}' does not support decoding{C.NC}")
                sys.exit(1)
            result = func(input_data)
        else:
            print(f"{C.RED}[-] Unknown codec: {codec_name}{C.NC}")
            sys.exit(1)

        if args.json:
            print(json.dumps({"codec": codec_name, "direction": "decode", "input": input_data, "output": result}))
        else:
            print_result(codec_name, "decode", input_data, result)

        if args.output:
            with open(args.output, "w") as f:
                f.write(result)

    else:
        parser.print_help()

if __name__ == "__main__":
    main()
