from __future__ import annotations

import json
from abc import ABC, abstractmethod
from pathlib import Path
from typing import Any, Dict, List, Optional


class PluginBase(ABC):
    """Base class for CyberSec OS Python plugins."""

    plugin_id: str = "example"
    name: str = "Example"
    version: str = "0.1.0"

    @abstractmethod
    def install(self, ctx: Dict[str, Any]) -> Dict[str, Any]:
        ...

    def uninstall(self, ctx: Dict[str, Any]) -> Dict[str, Any]:
        return {"status": "uninstalled"}

    def update(self, ctx: Dict[str, Any]) -> Dict[str, Any]:
        return self.install(ctx)

    @abstractmethod
    def launch(self, args: List[str], ctx: Dict[str, Any]) -> int:
        ...

    def configure(self, options: Dict[str, Any]) -> Dict[str, Any]:
        return {"status": "configured", "options": options}

    def validate(self) -> bool:
        return True

    def health_check(self) -> Dict[str, Any]:
        return {"healthy": True, "plugin": self.plugin_id}

    def self_test(self) -> Dict[str, Any]:
        return {"passed": self.validate()}

    def generate_report(self, data: Dict[str, Any]) -> str:
        return json.dumps(data, indent=2)

    def ai_context(self) -> Dict[str, Any]:
        return {
            "id": self.plugin_id,
            "name": self.name,
            "version": self.version,
            "capabilities": [],
        }
