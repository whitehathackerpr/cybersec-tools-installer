#!/usr/bin/env python3
"""Migrate tools_config.json into first-party plugin.json manifests."""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONFIG = ROOT / "tools_config.json"
CATALOG = ROOT / "platform" / "plugins" / "catalog"
FIRST = ROOT / "platform" / "plugins" / "first-party"

METHOD_PERMISSIONS = {
    "apt": ["pkg:apt", "pkg:brew", "pkg:winget", "process:spawn"],
    "pip": ["pkg:pip", "process:spawn", "fs:write"],
    "go": ["pkg:go", "process:spawn", "net", "fs:write"],
    "git": ["process:spawn", "net", "fs:write"],
    "snap": ["pkg:snap", "process:spawn"],
    "binary": ["net", "fs:write", "process:spawn"],
    "script": ["process:spawn", "net", "root"],
    "python": ["process:spawn", "fs:write"],
    "docker": ["docker", "net"],
}


def package_map(method: str, tool: dict) -> dict:
    packages = {}
    if method == "apt":
        pkg = tool.get("apt_package") or tool.get("binary")
        if pkg:
            packages = {"linux": pkg, "macos": pkg}
            # winget ids are best-effort guesses; plugins can refine later
            packages["windows"] = tool.get("winget_package") or tool.get("binary") or pkg
    elif method == "pip":
        packages = {"linux": tool.get("pip_package"), "macos": tool.get("pip_package"), "windows": tool.get("pip_package")}
    return {k: v for k, v in packages.items() if v}


def tool_to_manifest(tool_id: str, category: str, tool: dict) -> dict:
    method = tool.get("install_method", "binary")
    # Map script (curl|sh) to docker/binary preference — keep method but flag carefully
    install = {
        "method": method if method != "script" else "binary",
        "package": tool.get("apt_package") or tool.get("pip_package") or tool.get("snap_package"),
        "aliases": tool.get("apt_aliases", []),
        "go_package": tool.get("go_package"),
        "repository": tool.get("repository"),
        "git_host": tool.get("git_host"),
        "download_url": tool.get("download_url"),
        "binary": tool.get("binary"),
        "version_args": ["--version"],
        "snap_flags": tool.get("snap_flags", "").split() if isinstance(tool.get("snap_flags"), str) else tool.get("snap_flags", []),
        "packages": package_map(method, tool) or None,
    }
    # Clean nulls
    install = {k: v for k, v in install.items() if v not in (None, [], "")}

    # Cross-platform method remapping hint
    if method == "apt":
        install["method"] = "apt"  # engine remaps to brew/winget

    os_list = ["linux", "macos", "windows"]
    if method in ("apt", "snap") and not tool.get("brew_package") and not tool.get("winget_package"):
        # Still declare all three; adapter remaps or reports unavailable
        pass

    return {
        "id": tool_id,
        "name": tool_id.replace("-", " ").title(),
        "version": "1.0.0",
        "author": "CyberSec OS",
        "description": tool.get("description", ""),
        "homepage": tool.get("homepage"),
        "license": "Various",
        "min_platform_version": "0.1.0",
        "os": os_list,
        "permissions": METHOD_PERMISSIONS.get(method, ["process:spawn"]),
        "category": category,
        "tags": [category, method],
        "install": install,
        "entrypoints": {
            "launch": tool.get("binary"),
            "healthCheck": tool.get("binary"),
        },
        "ai": {
            "summary": tool.get("description", ""),
            "capabilities": [category],
        },
        "examples": [],
    }


def custom_to_manifest(tool_id: str, tool: dict) -> dict:
    script = tool.get("script", "")
    filename = Path(script).name if script else f"{tool_id.replace('-', '_')}.py"
    existing = FIRST / tool_id / "plugin.json"
    if existing.exists():
        try:
            current = json.loads(existing.read_text(encoding="utf-8"))
            # Keep curated first-party manifests; refresh description from config
            if current.get("version") and current.get("ai", {}).get("capabilities"):
                if tool.get("description"):
                    current["description"] = tool["description"]
                    current.setdefault("ai", {})["summary"] = tool["description"]
                return current
        except json.JSONDecodeError:
            pass
    return {
        "id": tool_id,
        "name": tool_id,
        "version": "1.1.0",
        "author": "CyberSec OS",
        "description": tool.get("description", ""),
        "license": "MIT",
        "min_platform_version": "0.1.0",
        "os": ["linux", "macos", "windows"],
        "permissions": ["process:spawn", "fs:read", "net"],
        "category": "custom",
        "tags": ["custom", "first-party"],
        "install": {
            "method": "python",
            "script_path": filename,
            "binary": tool.get("binary", tool_id),
        },
        "entrypoints": {
            "launch": tool.get("binary", tool_id),
            "healthCheck": tool.get("binary", tool_id),
            "aiContext": "first-party utility",
        },
        "ai": {
            "summary": tool.get("description", ""),
            "capabilities": ["utility", "json-output"],
        },
    }


def main() -> int:
    if not CONFIG.exists():
        print(f"missing {CONFIG}", file=sys.stderr)
        return 1
    data = json.loads(CONFIG.read_text(encoding="utf-8"))
    CATALOG.mkdir(parents=True, exist_ok=True)
    FIRST.mkdir(parents=True, exist_ok=True)

    count = 0
    for category, cat in data.get("categories", {}).items():
        for tool_id, tool in cat.get("tools", {}).items():
            manifest = tool_to_manifest(tool_id, category, tool)
            out_dir = CATALOG / tool_id
            out_dir.mkdir(parents=True, exist_ok=True)
            (out_dir / "plugin.json").write_text(
                json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
            )
            count += 1

    for tool_id, tool in data.get("custom_tools", {}).items():
        manifest = custom_to_manifest(tool_id, tool)
        out_dir = FIRST / tool_id
        out_dir.mkdir(parents=True, exist_ok=True)
        (out_dir / "plugin.json").write_text(
            json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
        )
        # Prefer in-tree first-party entry scripts; only copy legacy custom_tools if missing
        script = tool.get("script")
        if script:
            src = ROOT / script
            dest = out_dir / Path(script).name
            if src.exists() and src.resolve() != dest.resolve() and not dest.exists():
                dest.write_bytes(src.read_bytes())
        count += 1

    print(f"migrated {count} plugins -> {CATALOG} and {FIRST}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
