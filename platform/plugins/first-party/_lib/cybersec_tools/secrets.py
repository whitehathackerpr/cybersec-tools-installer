"""Scan files/dirs for API keys and high-entropy secrets."""

from __future__ import annotations

import argparse
import math
import re
from pathlib import Path
from typing import Any, Dict, Iterable, List, Optional, Pattern, Tuple

from .common import Colors, Finding, add_common_args, emit, envelope, safe_print

TOOL = "cybersec-secrets"
VERSION = "1.1.0"

PATTERNS: List[Tuple[str, Pattern[str], str]] = [
    ("aws_access_key", re.compile(r"AKIA[0-9A-Z]{16}"), "high"),
    ("aws_secret_key", re.compile(r"(?i)aws(.{0,20})?(secret|access)?.{0,20}?['\"][0-9a-zA-Z/+]{40}['\"]"), "high"),
    ("github_pat", re.compile(r"gh[pousr]_[A-Za-z0-9_]{36,}"), "high"),
    ("github_token", re.compile(r"github_pat_[A-Za-z0-9_]{20,}"), "high"),
    ("slack_token", re.compile(r"xox[baprs]-[0-9A-Za-z-]{10,}"), "high"),
    ("google_api", re.compile(r"AIza[0-9A-Za-z_-]{35}"), "high"),
    ("private_key", re.compile(r"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----"), "critical"),
    ("jwt", re.compile(r"eyJ[A-Za-z0-9_-]+\.eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+"), "medium"),
    ("generic_api_key", re.compile(r"(?i)(api[_-]?key|apikey|secret[_-]?key)\s*[:=]\s*['\"]?[A-Za-z0-9_\-]{16,}"), "medium"),
    ("bearer", re.compile(r"(?i)bearer\s+[A-Za-z0-9\-._~+/]+=*"), "medium"),
]

SKIP_DIRS = {".git", "node_modules", "target", "dist", ".venv", "venv", "__pycache__", ".cursor"}
SKIP_SUFFIX = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".ico", ".pdf", ".zip", ".exe", ".dll", ".so", ".pyc"}


def shannon_entropy(s: str) -> float:
    if not s:
        return 0.0
    freq: Dict[str, int] = {}
    for c in s:
        freq[c] = freq.get(c, 0) + 1
    ent = 0.0
    n = len(s)
    for count in freq.values():
        p = count / n
        ent -= p * math.log2(p)
    return ent


def _iter_files(root: Path, max_bytes: int) -> Iterable[Path]:
    if root.is_file():
        yield root
        return
    for path in root.rglob("*"):
        if not path.is_file():
            continue
        if any(part in SKIP_DIRS for part in path.parts):
            continue
        if path.suffix.lower() in SKIP_SUFFIX:
            continue
        try:
            if path.stat().st_size > max_bytes:
                continue
        except OSError:
            continue
        yield path


def scan_path(root: Path, *, entropy_threshold: float = 4.5, max_bytes: int = 1_000_000) -> Dict[str, Any]:
    matches: List[Dict[str, Any]] = []
    findings: List[Finding] = []
    for path in _iter_files(root, max_bytes):
        try:
            text = path.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        for lineno, line in enumerate(text.splitlines(), 1):
            for name, rx, sev in PATTERNS:
                for m in rx.finditer(line):
                    snippet = m.group(0)
                    redacted = snippet[:6] + "…" + snippet[-4:] if len(snippet) > 12 else "***"
                    item = {
                        "type": name,
                        "path": str(path),
                        "line": lineno,
                        "severity": sev,
                        "match": redacted,
                        "entropy": round(shannon_entropy(snippet), 2),
                    }
                    matches.append(item)
                    findings.append(
                        Finding(
                            title=f"Possible {name}",
                            severity=sev,
                            description=f"{path}:{lineno} matched {name}",
                            remediation="Rotate credential; remove from repo; use secret manager",
                            cwe="CWE-798",
                        )
                    )
            # high-entropy quoted strings
            for m in re.finditer(r"['\"]([A-Za-z0-9+/=_\-]{24,})['\"]", line):
                token = m.group(1)
                ent = shannon_entropy(token)
                if ent >= entropy_threshold and not any(token[:8] in (x.get("match") or "") for x in matches[-5:]):
                    matches.append(
                        {
                            "type": "high_entropy",
                            "path": str(path),
                            "line": lineno,
                            "severity": "low",
                            "match": token[:6] + "…" + token[-4:],
                            "entropy": round(ent, 2),
                        }
                    )
    return envelope(
        TOOL,
        {"root": str(root), "match_count": len(matches), "matches": matches},
        ok=True,
        findings=findings,
        version=VERSION,
    )


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="Scan for secrets (regex + entropy)")
    parser.add_argument("path", nargs="?", default=".", help="File or directory")
    parser.add_argument("--entropy", type=float, default=4.5)
    parser.add_argument("--max-bytes", type=int, default=1_000_000)
    add_common_args(parser)
    args = parser.parse_args(argv)
    colors = Colors(enabled=not args.no_color)

    result = scan_path(Path(args.path), entropy_threshold=args.entropy, max_bytes=args.max_bytes)
    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)

    safe_print(f"{colors.BOLD}Secrets scan: {result['data']['match_count']} hits{colors.NC}")
    for m in result["data"]["matches"][:50]:
        safe_print(f"  [{m['severity']}] {m['type']} {m['path']}:{m['line']} {m['match']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
