"""Path bootstrap for first-party tool entry scripts."""

from __future__ import annotations

import sys
from pathlib import Path


def ensure_lib_path() -> Path:
    lib = Path(__file__).resolve().parent
    parent = str(lib)
    if parent not in sys.path:
        sys.path.insert(0, parent)
    return lib
