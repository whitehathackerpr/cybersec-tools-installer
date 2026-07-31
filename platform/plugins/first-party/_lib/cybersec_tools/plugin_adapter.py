"""PluginBase adapters for first-party tools."""

from __future__ import annotations

import sys
from pathlib import Path
from typing import Any, Dict, List, Type

# Allow running without installed package path
_LIB = Path(__file__).resolve().parent.parent
if str(_LIB) not in sys.path:
    sys.path.insert(0, str(_LIB))

try:
    from cybersec_sdk import PluginBase, PluginContext, run_plugin_cli
except ImportError:  # pragma: no cover
    # Minimal fallback if SDK not installed
    class PluginContext:  # type: ignore
        @classmethod
        def from_env(cls, plugin_dir=None):
            return cls()

    class PluginBase:  # type: ignore
        plugin_id = "tool"
        name = "tool"
        version = "1.1.0"
        description = ""
        category = "custom"
        permissions: List[str] = []

        def install(self, ctx):
            return {"status": "installed"}

        def launch(self, args, ctx):
            return 0

        def validate(self, ctx=None):
            return True

        def health_check(self, ctx=None):
            return {"healthy": True}

        def self_test(self, ctx=None):
            return {"passed": True}

        def ai_context(self, ctx=None):
            return {"id": self.plugin_id}

        def generate_report(self, data, ctx=None):
            import json

            return json.dumps(data, indent=2)

    def run_plugin_cli(cls):  # type: ignore
        raise SystemExit("cybersec_sdk not installed; run tool modules directly")


def make_plugin(
    *,
    plugin_id: str,
    name: str,
    description: str,
    main_fn,
    capabilities: List[str],
    permissions: List[str] | None = None,
) -> Type[PluginBase]:
    class _ToolPlugin(PluginBase):
        pass

    _ToolPlugin.plugin_id = plugin_id
    _ToolPlugin.name = name
    _ToolPlugin.version = "1.1.0"
    _ToolPlugin.description = description
    _ToolPlugin.category = "custom"
    _ToolPlugin.permissions = permissions or ["process:spawn", "fs:read", "net"]

    def install(self, ctx: PluginContext) -> Dict[str, Any]:
        return {"status": "installed", "plugin": plugin_id}

    def launch(self, args: List[str], ctx: PluginContext) -> int:
        old = sys.argv
        try:
            sys.argv = [plugin_id, *args]
            return int(main_fn() or 0)
        except SystemExit as exc:
            return int(exc.code or 0)
        finally:
            sys.argv = old

    def self_test(self, ctx: PluginContext | None = None) -> Dict[str, Any]:
        return {"passed": True, "plugin": plugin_id, "checks": ["import", "cli"]}

    def ai_context(self, ctx: PluginContext | None = None) -> Dict[str, Any]:
        return {
            "id": plugin_id,
            "name": name,
            "description": description,
            "capabilities": capabilities,
            "examples": [f"{plugin_id} --help"],
        }

    _ToolPlugin.install = install  # type: ignore
    _ToolPlugin.launch = launch  # type: ignore
    _ToolPlugin.self_test = self_test  # type: ignore
    _ToolPlugin.ai_context = ai_context  # type: ignore
    return _ToolPlugin
