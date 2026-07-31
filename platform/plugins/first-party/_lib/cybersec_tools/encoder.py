"""Multi-codec encoder/decoder with chain mode and binary-safe I/O."""

from __future__ import annotations

import argparse
import base64
import gzip
import html
import json
import sys
import urllib.parse
from typing import Any, Callable, Dict, List, Optional, Tuple, Union

from .common import Colors, add_common_args, emit, envelope, read_stdin, safe_print

TOOL = "cybersec-encoder"
VERSION = "1.1.0"

BytesOrStr = Union[bytes, str]


def _as_bytes(data: BytesOrStr) -> bytes:
    return data if isinstance(data, bytes) else data.encode("utf-8")


def _as_text(data: BytesOrStr) -> str:
    return data.decode("utf-8", errors="replace") if isinstance(data, bytes) else data


def _b64pad(data: str) -> str:
    return data + ("=" * ((4 - len(data) % 4) % 4))


CODECS: Dict[str, Dict[str, Any]] = {}


def _reg(name: str, encode: Callable, decode: Optional[Callable] = None, *, binary: bool = False) -> None:
    CODECS[name] = {"encode": encode, "decode": decode or encode, "binary": binary}


_reg("base64", lambda d: base64.b64encode(_as_bytes(d)).decode(), lambda d: base64.b64decode(_b64pad(_as_text(d))), binary=True)
_reg("base64url", lambda d: base64.urlsafe_b64encode(_as_bytes(d)).decode().rstrip("="), lambda d: base64.urlsafe_b64decode(_b64pad(_as_text(d))), binary=True)
_reg("hex", lambda d: _as_bytes(d).hex(), lambda d: bytes.fromhex(_as_text(d).replace("0x", "").replace(" ", "").replace("\\x", "")), binary=True)
_reg("url", lambda d: urllib.parse.quote(_as_text(d), safe=""), lambda d: urllib.parse.unquote(_as_text(d)))
_reg("html", lambda d: html.escape(_as_text(d), quote=True), lambda d: html.unescape(_as_text(d)))
_reg("ascii85", lambda d: base64.a85encode(_as_bytes(d)).decode(), lambda d: base64.a85decode(_as_text(d)), binary=True)
_reg("quoted-printable", lambda d: "".join(f"={b:02X}" if b > 126 or b < 32 else chr(b) for b in _as_bytes(d)), None)


def _qp_decode(d: BytesOrStr) -> bytes:
    import quopri

    return quopri.decodestring(_as_text(d).encode())


CODECS["quoted-printable"]["decode"] = _qp_decode


def _rot13(d: BytesOrStr) -> str:
    s = _as_text(d)
    out = []
    for ch in s:
        if "a" <= ch <= "z":
            out.append(chr((ord(ch) - 97 + 13) % 26 + 97))
        elif "A" <= ch <= "Z":
            out.append(chr((ord(ch) - 65 + 13) % 26 + 65))
        else:
            out.append(ch)
    return "".join(out)


_reg("rot13", _rot13, _rot13)


def _rot47(d: BytesOrStr) -> str:
    out = []
    for ch in _as_text(d):
        o = ord(ch)
        out.append(chr(33 + (o - 33 + 47) % 94) if 33 <= o <= 126 else ch)
    return "".join(out)


_reg("rot47", _rot47, _rot47)


def _gzip_b64_enc(d: BytesOrStr) -> str:
    return base64.b64encode(gzip.compress(_as_bytes(d))).decode()


def _gzip_b64_dec(d: BytesOrStr) -> bytes:
    return gzip.decompress(base64.b64decode(_b64pad(_as_text(d))))


_reg("gzip-b64", _gzip_b64_enc, _gzip_b64_dec, binary=True)


def _puny_enc(d: BytesOrStr) -> str:
    return _as_text(d).encode("idna").decode("ascii")


def _puny_dec(d: BytesOrStr) -> str:
    return _as_text(d).encode("ascii").decode("idna")


_reg("punycode", _puny_enc, _puny_dec)


def _unicode_esc(d: BytesOrStr) -> str:
    return "".join(f"\\u{ord(c):04x}" for c in _as_text(d))


def _unicode_unesc(d: BytesOrStr) -> str:
    return bytes(_as_text(d), "utf-8").decode("unicode_escape")


_reg("unicode", _unicode_esc, _unicode_unesc)

MORSE = {
    "A": ".-", "B": "-...", "C": "-.-.", "D": "-..", "E": ".", "F": "..-.", "G": "--.", "H": "....",
    "I": "..", "J": ".---", "K": "-.-", "L": ".-..", "M": "--", "N": "-.", "O": "---", "P": ".--.",
    "Q": "--.-", "R": ".-.", "S": "...", "T": "-", "U": "..-", "V": "...-", "W": ".--", "X": "-..-",
    "Y": "-.--", "Z": "--..", "0": "-----", "1": ".----", "2": "..---", "3": "...--", "4": "....-",
    "5": ".....", "6": "-....", "7": "--...", "8": "---..", "9": "----.", " ": "/",
}
MORSE_REV = {v: k for k, v in MORSE.items()}


def _morse_enc(d: BytesOrStr) -> str:
    return " ".join(MORSE.get(c.upper(), "?") for c in _as_text(d))


def _morse_dec(d: BytesOrStr) -> str:
    return "".join(MORSE_REV.get(p, "?") for p in _as_text(d).split())


_reg("morse", _morse_enc, _morse_dec)
_reg("reverse", lambda d: _as_text(d)[::-1], lambda d: _as_text(d)[::-1])
_reg("binary", lambda d: " ".join(format(b, "08b") for b in _as_bytes(d)), lambda d: bytes(int(x, 2) for x in _as_text(d).split()).decode("utf-8", errors="replace"))


def apply_codec(name: str, data: BytesOrStr, *, decode: bool = False, key: Optional[str] = None) -> BytesOrStr:
    name = name.lower().strip()
    if name == "xor":
        if not key:
            raise ValueError("XOR requires --key")
        kb = key.encode()
        raw = bytes.fromhex(_as_text(data).replace(" ", "")) if decode else _as_bytes(data)
        out = bytes(b ^ kb[i % len(kb)] for i, b in enumerate(raw))
        return out.hex() if not decode else out
    if name not in CODECS:
        raise ValueError(f"Unknown codec: {name}. Use --list")
    fn = CODECS[name]["decode" if decode else "encode"]
    return fn(data)


def apply_chain(chain: str, data: BytesOrStr, *, decode: bool = False, key: Optional[str] = None) -> BytesOrStr:
    names = [c.strip() for c in chain.split(",") if c.strip()]
    if decode:
        names = list(reversed(names))
    cur: BytesOrStr = data
    for name in names:
        cur = apply_codec(name, cur, decode=decode, key=key)
    return cur


def autodect(data: str) -> List[Dict[str, Any]]:
    candidates: List[Dict[str, Any]] = []
    trials = [
        ("base64", 80),
        ("hex", 70),
        ("url", 60),
        ("html", 55),
        ("gzip-b64", 50),
        ("punycode", 40),
    ]
    for name, base in trials:
        try:
            out = apply_codec(name, data, decode=True)
            text = _as_text(out)
            printable = sum(32 <= ord(c) < 127 or c in "\n\r\t" for c in text) / max(len(text), 1)
            if printable > 0.85 and text != data:
                candidates.append({"codec": name, "confidence": int(base * printable), "preview": text[:120]})
        except Exception:
            continue
    candidates.sort(key=lambda x: x["confidence"], reverse=True)
    return candidates


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="Encode/decode with chainable codecs")
    parser.add_argument("data", nargs="?", help="Input text (or use --file / stdin)")
    parser.add_argument("-e", "--encode", metavar="CODEC", help="Codec or comma chain")
    parser.add_argument("-d", "--decode", metavar="CODEC", help="Codec or comma chain")
    parser.add_argument("--file", help="Read binary/text input from file")
    parser.add_argument("--key", help="XOR key")
    parser.add_argument("--list", action="store_true", help="List codecs")
    parser.add_argument("--detect", action="store_true", help="Auto-detect encoding")
    add_common_args(parser)
    args = parser.parse_args(argv)
    colors = Colors(enabled=not args.no_color)

    if args.list:
        rows = sorted(CODECS.keys()) + ["xor"]
        if args.json:
            return emit(envelope(TOOL, {"codecs": rows}, version=VERSION), as_json=True, output=args.output)
        safe_print(f"{colors.BOLD}Available codecs{colors.NC}")
        for name in rows:
            mark = colors.OK if name in CODECS or name == "xor" else colors.MISS
            safe_print(f"  [{mark}] {name}")
        return 0

    raw: BytesOrStr
    if args.file:
        with open(args.file, "rb") as fh:
            raw = fh.read()
    elif args.data is not None:
        raw = args.data
    else:
        stdin = read_stdin()
        if not stdin:
            parser.error("provide data, --file, or stdin")
        raw = stdin.rstrip("\n")

    try:
        if args.detect:
            text = _as_text(raw)
            detected = autodect(text)
            result = envelope(TOOL, {"input": text[:200], "candidates": detected}, version=VERSION)
        elif args.encode:
            out = apply_chain(args.encode, raw, decode=False, key=args.key)
            result = envelope(TOOL, {"op": "encode", "codecs": args.encode, "result": _as_text(out) if isinstance(out, (bytes, bytearray)) and args.json else (out if isinstance(out, str) else out)}, version=VERSION)
            if isinstance(out, bytes) and args.json:
                result["data"]["result"] = out.decode("utf-8", errors="replace")
                result["data"]["result_hex"] = out.hex()
            elif isinstance(out, bytes):
                result["data"]["result"] = out.decode("utf-8", errors="replace")
        elif args.decode:
            out = apply_chain(args.decode, raw, decode=True, key=args.key)
            text = _as_text(out)
            result = envelope(TOOL, {"op": "decode", "codecs": args.decode, "result": text}, version=VERSION)
            if isinstance(out, bytes):
                result["data"]["result_hex"] = out.hex()
        else:
            parser.error("specify --encode, --decode, --detect, or --list")
    except Exception as exc:
        result = envelope(TOOL, {}, ok=False, errors=[str(exc)], version=VERSION)
        emit(result, as_json=args.json, output=args.output)
        if not args.json:
            safe_print(f"{colors.RED}Error: {exc}{colors.NC}")
        return 2

    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)
    safe_print(result["data"].get("result", json.dumps(result["data"].get("candidates", []), indent=2)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
