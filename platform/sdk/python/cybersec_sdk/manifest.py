from __future__ import annotations

import json
from pathlib import Path
from typing import Any, Dict, List

REQUIRED = [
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


def load_manifest(path: str | Path) -> Dict[str, Any]:
    data = json.loads(Path(path).read_text(encoding="utf-8"))
    validate_manifest(data)
    return data


def validate_manifest(data: Dict[str, Any]) -> None:
    missing = [k for k in REQUIRED if k not in data]
    if missing:
        raise ValueError(f"plugin.json missing fields: {missing}")
    if not isinstance(data["os"], list) or not data["os"]:
        raise ValueError("os must be a non-empty list")
    if not isinstance(data["permissions"], list):
        raise ValueError("permissions must be a list")
    if not isinstance(data["entrypoints"], dict):
        raise ValueError("entrypoints must be an object")


def write_manifest(path: str | Path, data: Dict[str, Any]) -> None:
    validate_manifest(data)
    Path(path).write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
