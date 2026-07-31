from __future__ import annotations

import argparse
import json
import sys
from typing import Type

from .base import PluginBase, PluginContext, PluginError


def run_plugin_cli(plugin_cls: Type[PluginBase]) -> None:
    """Standard CLI entrypoint for SDK plugins."""
    parser = argparse.ArgumentParser(prog=plugin_cls.plugin_id)
    sub = parser.add_subparsers(dest="cmd", required=True)

    sub.add_parser("install")
    sub.add_parser("uninstall")
    sub.add_parser("update")
    sub.add_parser("validate")
    sub.add_parser("health")
    sub.add_parser("self-test")
    sub.add_parser("manifest")
    sub.add_parser("ai-context")

    p_launch = sub.add_parser("launch")
    p_launch.add_argument("args", nargs=argparse.REMAINDER)

    p_report = sub.add_parser("report")
    p_report.add_argument("--data", default="{}")

    p_cfg = sub.add_parser("configure")
    p_cfg.add_argument("--json", default="{}")

    args = parser.parse_args()
    plugin = plugin_cls()
    ctx = PluginContext.from_env()

    try:
        if args.cmd == "install":
            print(json.dumps(plugin.install(ctx), indent=2))
        elif args.cmd == "uninstall":
            print(json.dumps(plugin.uninstall(ctx), indent=2))
        elif args.cmd == "update":
            print(json.dumps(plugin.update(ctx), indent=2))
        elif args.cmd == "validate":
            ok = plugin.validate(ctx)
            print(json.dumps({"ok": ok}))
            sys.exit(0 if ok else 1)
        elif args.cmd == "health":
            print(json.dumps(plugin.health_check(ctx), indent=2))
        elif args.cmd == "self-test":
            result = plugin.self_test(ctx)
            print(json.dumps(result, indent=2))
            sys.exit(0 if result.get("passed") else 1)
        elif args.cmd == "manifest":
            print(json.dumps(plugin.to_manifest(), indent=2))
        elif args.cmd == "ai-context":
            print(json.dumps(plugin.ai_context(ctx), indent=2))
        elif args.cmd == "configure":
            options = json.loads(args.json)
            print(json.dumps(plugin.configure(options, ctx), indent=2))
        elif args.cmd == "report":
            data = json.loads(args.data)
            print(plugin.generate_report(data, ctx))
        elif args.cmd == "launch":
            launch_args = args.args
            if launch_args and launch_args[0] == "--":
                launch_args = launch_args[1:]
            code = plugin.launch(launch_args, ctx)
            sys.exit(code)
        else:
            parser.error(f"unknown command {args.cmd}")
    except PluginError as exc:
        print(json.dumps({"error": str(exc)}), file=sys.stderr)
        sys.exit(2)
