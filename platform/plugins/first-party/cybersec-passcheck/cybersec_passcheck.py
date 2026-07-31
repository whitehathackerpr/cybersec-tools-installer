#!/usr/bin/env python3
"""Thin CLI entry for cybersec-passcheck — logic lives in cybersec_tools.passcheck."""
from __future__ import annotations

import sys
from pathlib import Path

_LIB = Path(__file__).resolve().parents[1] / "_lib"
if str(_LIB) not in sys.path:
    sys.path.insert(0, str(_LIB))

from cybersec_tools.passcheck import main  # noqa: E402

if __name__ == "__main__":
    raise SystemExit(main())
