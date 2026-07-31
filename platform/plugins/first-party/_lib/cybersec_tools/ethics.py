"""Responsible-use warnings and authorization gates for offensive tooling."""

from __future__ import annotations

import os
import sys
from typing import List, Optional, Sequence

WARNING_BANNER = """\
============================================================
  AUTHORIZED USE ONLY — CyberSec OS offensive capabilities
------------------------------------------------------------
  Unauthorized access to computer systems is illegal.
  Use these tools ONLY on systems you own or have explicit
  written permission to test. Misuse can cause harm and
  may result in civil and criminal liability.
  Pass --i-am-authorized (or set CYBERSEC_I_AM_AUTHORIZED=1)
  to acknowledge you are an authorized operator.
============================================================"""

OFFENSIVE_TAGS = frozenset({"offensive", "authorized-only", "high-risk"})


def env_authorized() -> bool:
    val = (os.environ.get("CYBERSEC_I_AM_AUTHORIZED") or "").strip().lower()
    return val in ("1", "true", "yes")


def is_authorized(flag: bool) -> bool:
    return bool(flag) or env_authorized()


def print_warning(stream=None) -> None:
    out = stream or sys.stderr
    print(WARNING_BANNER, file=out)


def require_authorized(authorized: bool, tool: str) -> Optional[str]:
    """Return error message if authorization gate fails; None if OK."""
    if is_authorized(authorized):
        return None
    return (
        f"{tool} requires --i-am-authorized (or CYBERSEC_I_AM_AUTHORIZED=1). "
        "Unauthorized hacking is illegal. See platform/docs/responsible-use.md"
    )


def deny_exit(tool: str, *, as_json: bool = False) -> int:
    """Print warning + error and return exit code 2."""
    from .common import emit, envelope

    print_warning()
    msg = require_authorized(False, tool) or "authorization required"
    if as_json:
        emit(envelope(tool, {}, ok=False, errors=[msg], version="1.2.0"), as_json=True)
    else:
        print(f"error: {msg}", file=sys.stderr)
    return 2


def split_auth_args(argv: Optional[Sequence[str]]) -> tuple[bool, List[str]]:
    """Pull --i-am-authorized from argv; return (authorized, remaining)."""
    if argv is None:
        return False, []
    authorized = False
    rest: List[str] = []
    for a in argv:
        if a == "--i-am-authorized":
            authorized = True
        else:
            rest.append(a)
    return authorized, rest
