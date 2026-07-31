"""Pass-through launcher for installed offensive catalog binaries (consent-gated)."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from typing import List, Optional, Sequence

from .common import emit, envelope, safe_print
from .ethics import print_warning, require_authorized, split_auth_args

VERSION = "1.2.0"


def find_binary(candidates: Sequence[str]) -> Optional[str]:
    for name in candidates:
        path = shutil.which(name)
        if path:
            return path
        local = os.environ.get("LOCALAPPDATA")
        if local:
            for ext in ("", ".cmd", ".exe"):
                p = os.path.join(local, "cybersec-os", "bin", name + ext)
                if os.path.isfile(p):
                    return p
        home_bin = os.path.join(os.path.expanduser("~"), ".cybersec-os", "bin", name)
        if os.path.isfile(home_bin):
            return home_bin
    return None


def run_passthrough(
    *,
    tool_id: str,
    candidates: Sequence[str],
    install_hint: str,
    argv: Optional[List[str]] = None,
    default_args: Optional[List[str]] = None,
    extra_warning: str = "",
) -> int:
    raw = list(sys.argv[1:] if argv is None else argv)
    as_json = False
    if "--json" in raw:
        as_json = True
        raw = [a for a in raw if a != "--json"]
    authorized, forward = split_auth_args(raw)
    if forward and forward[0] == "--":
        forward = forward[1:]

    err = require_authorized(authorized, tool_id)
    if err:
        print_warning()
        if as_json:
            emit(envelope(tool_id, {}, ok=False, errors=[err], version=VERSION), as_json=True)
            return 2
        safe_print(f"error: {err}")
        return 2

    print_warning()
    if extra_warning:
        safe_print(extra_warning)

    binary = find_binary(candidates)
    if not binary:
        msg = f"{candidates[0]} not found on PATH. Install with: {install_hint}"
        if as_json:
            emit(
                envelope(tool_id, {"binary": None}, ok=False, errors=[msg], version=VERSION),
                as_json=True,
            )
            return 1
        safe_print(f"error: {msg}")
        return 1

    cmd = [binary] + (forward if forward else list(default_args or []))
    if as_json:
        emit(
            envelope(
                tool_id,
                {"binary": binary, "argv": cmd[1:], "note": "spawning underlying tool"},
                ok=True,
                version=VERSION,
            ),
            as_json=True,
        )
    try:
        completed = subprocess.run(cmd)
        return int(completed.returncode or 0)
    except OSError as exc:
        msg = str(exc)
        if as_json:
            emit(
                envelope(tool_id, {"binary": binary}, ok=False, errors=[msg], version=VERSION),
                as_json=True,
            )
            return 1
        safe_print(f"error: {msg}")
        return 1


def main_msf(argv: Optional[List[str]] = None) -> int:
    return run_passthrough(
        tool_id="cybersec-msf",
        candidates=("msfconsole", "msfvenom"),
        install_hint="cybersec install --tool metasploit-framework",
        argv=argv,
        default_args=[],
        extra_warning="Forwarding to Metasploit — authorized use only.",
    )


def main_bruteforce(argv: Optional[List[str]] = None) -> int:
    return run_passthrough(
        tool_id="cybersec-bruteforce",
        candidates=("hydra",),
        install_hint="cybersec install --tool hydra",
        argv=argv,
        default_args=["-h"],
        extra_warning="Credential attacks can lock accounts — permission required; bring your own lists.",
    )


def main_sqli(argv: Optional[List[str]] = None) -> int:
    return run_passthrough(
        tool_id="cybersec-sqli",
        candidates=("sqlmap",),
        install_hint="cybersec install --tool sqlmap",
        argv=argv,
        default_args=["--help"],
        extra_warning="Suggested probe defaults: --batch --level=1 --risk=1 (authorized targets only).",
    )
