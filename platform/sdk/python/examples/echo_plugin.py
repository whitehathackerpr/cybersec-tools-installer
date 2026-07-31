#!/usr/bin/env python3
"""Example CyberSec OS Python SDK plugin."""

from __future__ import annotations

from typing import Any, Dict, List

from cybersec_sdk import PluginBase, PluginContext, run_plugin_cli


class EchoPlugin(PluginBase):
    plugin_id = "sdk-echo"
    name = "SDK Echo"
    version = "0.1.0"
    description = "Example plugin that echoes arguments"
    category = "custom"
    permissions = ["process:spawn", "fs:read"]

    def install(self, ctx: PluginContext) -> Dict[str, Any]:
        ctx.plugin_dir.mkdir(parents=True, exist_ok=True)
        marker = ctx.plugin_dir / ".installed"
        marker.write_text(self.version, encoding="utf-8")
        return {"status": "installed", "marker": str(marker)}

    def launch(self, args: List[str], ctx: PluginContext) -> int:
        print(f"echo-plugin:{' '.join(args)}")
        return 0

    def self_test(self, ctx: PluginContext | None = None) -> Dict[str, Any]:
        base = super().self_test(ctx)
        base["checks"].append("echo")
        return base


if __name__ == "__main__":
    run_plugin_cli(EchoPlugin)
