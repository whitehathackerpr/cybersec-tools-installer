from __future__ import annotations

import json
from pathlib import Path
from typing import Any, Dict


def load_manifest(path: str | Path) -> Dict[str, Any]:
    data = json.loads(Path(path).read_text(encoding="utf-8"))
    required = [
        "id",
        "name",
        "version",
        "author",
        "description",
        "license",
        "min_platform_version",
        "os",
        "permissions",
        "category",
        "entrypoints",
    ]
    missing = [k for k in required if k not in data]
    if missing:
        raise ValueError(f"plugin.json missing fields: {missing}")
    return data
