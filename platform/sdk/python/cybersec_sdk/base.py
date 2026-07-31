from __future__ import annotations

import json
import os
import sys
from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Dict, List, Optional


class PluginError(Exception):
    """Raised when a plugin lifecycle method fails."""


@dataclass
class PluginContext:
    """Runtime context passed into plugin lifecycle methods."""

    data_dir: Path
    config_dir: Path
    bin_dir: Path
    plugin_dir: Path
    os_name: str = field(default_factory=lambda: sys.platform)
    env: Dict[str, str] = field(default_factory=lambda: dict(os.environ))
    options: Dict[str, Any] = field(default_factory=dict)

    @classmethod
    def from_env(cls, plugin_dir: Path | None = None) -> "PluginContext":
        home = Path.home()
        if sys.platform == "win32":
            data = Path(os.environ.get("LOCALAPPDATA", home / "AppData" / "Local")) / "cybersec-os"
            config = Path(os.environ.get("APPDATA", home / "AppData" / "Roaming")) / "cybersec-os"
        elif sys.platform == "darwin":
            data = home / "Library" / "Application Support" / "cybersec-os"
            config = data
        else:
            data = Path(os.environ.get("XDG_DATA_HOME", home / ".local" / "share")) / "cybersec-os"
            config = Path(os.environ.get("XDG_CONFIG_HOME", home / ".config")) / "cybersec-os"
        plugin_dir = plugin_dir or Path.cwd()
        return cls(
            data_dir=data,
            config_dir=config,
            bin_dir=data / "bin",
            plugin_dir=Path(plugin_dir),
        )


class PluginBase(ABC):
    """Base class for CyberSec OS Python plugins."""

    plugin_id: str = "example"
    name: str = "Example"
    version: str = "0.1.0"
    description: str = ""
    category: str = "custom"
    permissions: List[str] = ["process:spawn", "fs:read"]

    @abstractmethod
    def install(self, ctx: PluginContext) -> Dict[str, Any]:
        ...

    def uninstall(self, ctx: PluginContext) -> Dict[str, Any]:
        return {"status": "uninstalled", "plugin": self.plugin_id}

    def update(self, ctx: PluginContext) -> Dict[str, Any]:
        return self.install(ctx)

    @abstractmethod
    def launch(self, args: List[str], ctx: PluginContext) -> int:
        ...

    def configure(self, options: Dict[str, Any], ctx: PluginContext) -> Dict[str, Any]:
        ctx.options.update(options)
        return {"status": "configured", "options": ctx.options}

    def validate(self, ctx: PluginContext | None = None) -> bool:
        return bool(self.plugin_id and self.name and self.version)

    def health_check(self, ctx: PluginContext | None = None) -> Dict[str, Any]:
        ok = self.validate(ctx)
        return {"healthy": ok, "plugin": self.plugin_id, "version": self.version}

    def self_test(self, ctx: PluginContext | None = None) -> Dict[str, Any]:
        try:
            ok = self.validate(ctx)
            return {"passed": ok, "checks": ["validate"]}
        except Exception as exc:  # noqa: BLE001
            return {"passed": False, "error": str(exc)}

    def generate_report(self, data: Dict[str, Any], ctx: PluginContext | None = None) -> str:
        return json.dumps(
            {"plugin": self.plugin_id, "version": self.version, "data": data},
            indent=2,
        )

    def ai_context(self, ctx: PluginContext | None = None) -> Dict[str, Any]:
        return {
            "id": self.plugin_id,
            "name": self.name,
            "version": self.version,
            "description": self.description,
            "category": self.category,
            "permissions": list(self.permissions),
            "capabilities": [],
        }

    def to_manifest(self) -> Dict[str, Any]:
        return {
            "id": self.plugin_id,
            "name": self.name,
            "version": self.version,
            "author": "CyberSec OS Plugin",
            "description": self.description or self.name,
            "license": "MIT",
            "min_platform_version": "0.1.0",
            "os": ["linux", "macos", "windows"],
            "permissions": list(self.permissions),
            "category": self.category,
            "install": {
                "method": "python",
                "script_path": f"{self.plugin_id.replace('-', '_')}.py",
                "binary": self.plugin_id,
            },
            "entrypoints": {
                "launch": self.plugin_id,
                "healthCheck": self.plugin_id,
                "aiContext": "python-sdk",
            },
        }
