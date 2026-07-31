#!/usr/bin/env python3
"""Compatibility shim — prefer platform/plugins/first-party/cybersec-hashident."""
from __future__ import annotations

import runpy
import sys
from pathlib import Path

_ENTRY = Path(__file__).resolve().parents[1] / "platform" / "plugins" / "first-party" / "cybersec-hashident" / "cybersec_hashident.py"
if not _ENTRY.exists():
    sys.stderr.write(f"missing first-party entry: {_ENTRY}\n")
    raise SystemExit(2)
sys.argv[0] = str(_ENTRY)
runpy.run_path(str(_ENTRY), run_name="__main__")
