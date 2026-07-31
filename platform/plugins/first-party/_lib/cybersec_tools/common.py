"""Shared CLI helpers: colors, UTF-8 I/O, JSON envelope, findings."""

from __future__ import annotations

import json
import os
import sys
from dataclasses import asdict, dataclass, field
from datetime import datetime, timezone
from typing import Any, Dict, List, Optional


def configure_stdio() -> None:
    os.environ.setdefault("PYTHONUTF8", "1")
    os.environ.setdefault("PYTHONIOENCODING", "utf-8")
    for stream in (sys.stdout, sys.stderr):
        try:
            stream.reconfigure(encoding="utf-8", errors="replace")  # type: ignore[attr-defined]
        except Exception:
            pass


configure_stdio()


def use_color() -> bool:
    if os.environ.get("NO_COLOR"):
        return False
    if os.environ.get("CYBERSEC_NO_COLOR"):
        return False
    return sys.stdout.isatty()


class Colors:
    def __init__(self, enabled: Optional[bool] = None):
        on = use_color() if enabled is None else enabled
        self.RED = "\033[0;31m" if on else ""
        self.GREEN = "\033[0;32m" if on else ""
        self.YELLOW = "\033[1;33m" if on else ""
        self.BLUE = "\033[0;34m" if on else ""
        self.CYAN = "\033[0;36m" if on else ""
        self.BOLD = "\033[1m" if on else ""
        self.DIM = "\033[2m" if on else ""
        self.NC = "\033[0m" if on else ""
        self.OK = "OK" if not on else "✓"
        self.MISS = "--" if not on else "✗"


C = Colors()


def safe_print(*args: Any, **kwargs: Any) -> None:
    try:
        print(*args, **kwargs)
    except UnicodeEncodeError:
        text = " ".join(str(a) for a in args)
        encoding = getattr(sys.stdout, "encoding", None) or "utf-8"
        sys.stdout.buffer.write((text + "\n").encode(encoding, errors="replace"))


@dataclass
class Finding:
    title: str
    severity: str  # critical|high|medium|low|info
    description: str
    remediation: str = ""
    cwe: Optional[str] = None
    mitre: Optional[str] = None


def envelope(
    tool: str,
    data: Any,
    *,
    ok: bool = True,
    errors: Optional[List[str]] = None,
    findings: Optional[List[Finding]] = None,
    meta: Optional[Dict[str, Any]] = None,
    version: str = "1.1.0",
) -> Dict[str, Any]:
    return {
        "tool": tool,
        "version": version,
        "ok": ok,
        "data": data,
        "errors": errors or [],
        "findings": [asdict(f) for f in (findings or [])],
        "meta": {
            "timestamp": datetime.now(timezone.utc).isoformat(),
            **(meta or {}),
        },
    }


def emit(
    result: Dict[str, Any],
    *,
    as_json: bool = False,
    output: Optional[str] = None,
) -> int:
    text = json.dumps(result, indent=2, default=str) if as_json else None
    if as_json:
        if output:
            with open(output, "w", encoding="utf-8") as fh:
                fh.write(text + "\n")
        else:
            safe_print(text)
    elif output and text is None:
        # human mode with -o still writes JSON for automation
        with open(output, "w", encoding="utf-8") as fh:
            fh.write(json.dumps(result, indent=2, default=str) + "\n")
    if not result.get("ok", True):
        return 1
    return 0


def read_stdin() -> str:
    if sys.stdin.isatty():
        return ""
    return sys.stdin.read()


def add_common_args(parser) -> None:
    parser.add_argument("--json", action="store_true", help="JSON envelope output")
    parser.add_argument("-o", "--output", help="Write JSON result to file")
    parser.add_argument("--no-color", action="store_true", help="Disable ANSI colors")
    parser.add_argument("--timeout", type=float, default=None, help="Operation timeout seconds")
