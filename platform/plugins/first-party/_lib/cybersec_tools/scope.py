"""Engagement scope allowlist/denylist guardrail."""

from __future__ import annotations

import argparse
import ipaddress
import json
from pathlib import Path
from typing import Any, Dict, List, Optional, Set
from urllib.parse import urlparse

from .common import Colors, Finding, add_common_args, emit, envelope, safe_print

TOOL = "cybersec-scope"
VERSION = "1.1.0"


def _host_from_target(target: str) -> str:
    t = target.strip()
    if "://" in t:
        return (urlparse(t).hostname or t).lower()
    if "/" in t and not t.replace(".", "").isdigit():
        # might be CIDR
        return t.lower()
    return t.split(":")[0].lower()


def _load_scope(path: Path) -> Dict[str, Any]:
    data = json.loads(path.read_text(encoding="utf-8"))
    return {
        "allow": [x.lower() for x in data.get("allow", data.get("allowlist", []))],
        "deny": [x.lower() for x in data.get("deny", data.get("denylist", []))],
        "meta": {k: v for k, v in data.items() if k not in ("allow", "allowlist", "deny", "denylist")},
    }


def _match_host(host: str, pattern: str) -> bool:
    pattern = pattern.lower().strip()
    host = host.lower().strip()
    if not pattern:
        return False
    # CIDR
    try:
        net = ipaddress.ip_network(pattern, strict=False)
        try:
            return ipaddress.ip_address(host) in net
        except ValueError:
            return False
    except ValueError:
        pass
    if pattern.startswith("*."):
        suffix = pattern[1:]  # .example.com
        return host.endswith(suffix) or host == pattern[2:]
    return host == pattern or host.endswith("." + pattern)


def check_targets(targets: List[str], scope: Dict[str, Any]) -> Dict[str, Any]:
    allow = scope.get("allow") or []
    deny = scope.get("deny") or []
    results = []
    findings: List[Finding] = []
    blocked = 0
    for raw in targets:
        host = _host_from_target(raw)
        denied = any(_match_host(host, p) for p in deny)
        allowed = (not allow) or any(_match_host(host, p) for p in allow)
        in_scope = allowed and not denied
        status = "in_scope" if in_scope else "out_of_scope"
        if denied:
            status = "denied"
        if not in_scope:
            blocked += 1
            findings.append(
                Finding(
                    title=f"Out of scope: {raw}",
                    severity="high",
                    description=f"Target '{raw}' (host={host}) is not permitted by engagement scope",
                    remediation="Remove from scan or update signed scope document",
                )
            )
        results.append({"target": raw, "host": host, "status": status, "allowed": in_scope})

    data = {
        "checked": len(results),
        "in_scope": len(results) - blocked,
        "out_of_scope": blocked,
        "results": results,
        "scope_meta": scope.get("meta") or {},
    }
    ok = blocked == 0
    return envelope(TOOL, data, ok=ok, findings=findings, version=VERSION)


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="Engagement allow/deny scope guardrail")
    parser.add_argument("--scope", required=True, help="JSON scope file with allow/deny lists")
    parser.add_argument("targets", nargs="+", help="Hosts, URLs, or IPs to check")
    parser.add_argument("--strict", action="store_true", help="Exit 1 if any out of scope (default)")
    add_common_args(parser)
    args = parser.parse_args(argv)
    colors = Colors(enabled=not args.no_color)

    scope = _load_scope(Path(args.scope))
    result = check_targets(args.targets, scope)
    if args.json or args.output:
        code = emit(result, as_json=True, output=args.output)
        return code if args.strict or True else 0

    safe_print(f"{colors.BOLD}Scope check{colors.NC}: {result['data']['in_scope']} in / {result['data']['out_of_scope']} out")
    for r in result["data"]["results"]:
        mark = colors.OK if r["allowed"] else colors.MISS
        safe_print(f"  [{mark}] {r['target']} -> {r['status']}")
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
