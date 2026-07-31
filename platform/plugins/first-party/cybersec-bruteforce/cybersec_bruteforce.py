#!/usr/bin/env python3
"""Thin CLI entry for cybersec-bruteforce — gated Hydra pass-through."""
from __future__ import annotations

import sys
from pathlib import Path

_LIB = Path(__file__).resolve().parents[1] / "_lib"
if str(_LIB) not in sys.path:
    sys.path.insert(0, str(_LIB))

from cybersec_tools.offensive_launch import main_bruteforce  # noqa: E402

if __name__ == "__main__":
    raise SystemExit(main_bruteforce())
