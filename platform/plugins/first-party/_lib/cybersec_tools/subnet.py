"""Subnet calculator, expand/split/summarize, and host discovery."""

from __future__ import annotations

import argparse
import ipaddress
import socket
from concurrent.futures import ThreadPoolExecutor, as_completed
from typing import Any, Dict, List, Optional, Set

from .common import Colors, add_common_args, emit, envelope, safe_print

TOOL = "cybersec-subnet"
VERSION = "1.1.0"
EXPAND_LIMIT = 65536


def _tags(net: ipaddress._BaseNetwork) -> List[str]:
    tags = []
    if net.is_private:
        tags.append("RFC1918/private")
    if net.is_loopback:
        tags.append("loopback")
    if net.is_link_local:
        tags.append("link-local")
    if net.is_multicast:
        tags.append("multicast")
    if net.version == 4:
        cgnat = ipaddress.ip_network("100.64.0.0/10")
        if net.overlaps(cgnat):
            tags.append("CGNAT")
        first = int(str(net.network_address).split(".")[0])
        if first < 128:
            tags.append("class-A")
        elif first < 192:
            tags.append("class-B")
        elif first < 224:
            tags.append("class-C")
    if net.version == 6:
        tags.append("ipv6")
        if net.is_private:
            tags.append("ula-or-private")
    return tags


def calculate(cidr: str) -> Dict[str, Any]:
    net = ipaddress.ip_network(cidr, strict=False)
    result: Dict[str, Any] = {
        "input": cidr,
        "network_address": str(net.network_address),
        "broadcast_address": str(net.broadcast_address) if net.version == 4 else None,
        "subnet_mask": str(net.netmask),
        "wildcard_mask": str(net.hostmask),
        "prefix_length": net.prefixlen,
        "total_addresses": net.num_addresses,
        "usable_hosts": max(net.num_addresses - 2, 0) if net.version == 4 and net.prefixlen < 31 else net.num_addresses,
        "version": net.version,
        "tags": _tags(net),
        "is_private": net.is_private,
        "is_global": net.is_global,
    }
    if net.num_addresses <= EXPAND_LIMIT:
        hosts = list(net.hosts()) if net.version == 4 and net.prefixlen < 31 else list(net)
        if hosts:
            result["first_usable"] = str(hosts[0])
            result["last_usable"] = str(hosts[-1])
    else:
        result["first_usable"] = str(net.network_address + (1 if net.version == 4 and net.prefixlen < 31 else 0))
        result["last_usable"] = str(net.broadcast_address - (1 if net.version == 4 and net.prefixlen < 31 else 0)) if net.version == 4 else str(net.network_address)
        result["note"] = "Large network; host list omitted"
    return result


def expand(cidr: str, *, force: bool = False, output: Optional[str] = None) -> Dict[str, Any]:
    net = ipaddress.ip_network(cidr, strict=False)
    if net.num_addresses > EXPAND_LIMIT and not force:
        return {"error": f"{net.num_addresses} addresses exceeds limit {EXPAND_LIMIT}; use --force", "count": net.num_addresses}
    if output:
        count = 0
        with open(output, "w", encoding="utf-8") as fh:
            for ip in net:
                fh.write(str(ip) + "\n")
                count += 1
        return {"streamed_to": output, "count": count}
    return {"addresses": [str(ip) for ip in net], "count": net.num_addresses}


def split_network(cidr: str, new_prefix: int) -> Dict[str, Any]:
    net = ipaddress.ip_network(cidr, strict=False)
    if new_prefix < net.prefixlen:
        raise ValueError("new prefix must be longer (more specific)")
    subs = list(net.subnets(new_prefix=new_prefix))
    if len(subs) > 4096:
        return {"count": len(subs), "note": "too many to list", "first": str(subs[0]), "last": str(subs[-1])}
    return {"count": len(subs), "subnets": [str(s) for s in subs]}


def summarize(cidrs: List[str]) -> Dict[str, Any]:
    nets = [ipaddress.ip_network(c, strict=False) for c in cidrs]
    collapsed = list(ipaddress.collapse_addresses(nets))
    return {"input": cidrs, "summarized": [str(n) for n in collapsed]}


def probe_host(ip: str, ports: List[int], timeout: float = 1.0) -> Optional[Dict[str, Any]]:
    for port in ports:
        try:
            with socket.create_connection((ip, port), timeout=timeout):
                return {"ip": ip, "alive": True, "method": f"tcp/{port}"}
        except OSError:
            continue
    return None


def discover(cidr: str, ports: List[int], threads: int = 64, timeout: float = 1.0) -> Dict[str, Any]:
    net = ipaddress.ip_network(cidr, strict=False)
    if net.num_addresses > EXPAND_LIMIT:
        return {"error": "network too large for discovery without --force narrowing"}
    hosts = [str(ip) for ip in (net.hosts() if net.version == 4 and net.prefixlen < 31 else net)]
    alive: List[Dict[str, Any]] = []
    with ThreadPoolExecutor(max_workers=threads) as pool:
        futs = {pool.submit(probe_host, ip, ports, timeout): ip for ip in hosts}
        for fut in as_completed(futs):
            r = fut.result()
            if r:
                alive.append(r)
    alive.sort(key=lambda x: x["ip"])
    return {"cidr": cidr, "probed": len(hosts), "alive": alive, "alive_count": len(alive)}


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(prog=TOOL, description="CIDR calculator, expand/split/summarize, discovery")
    add_common_args(parser)
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_calc = sub.add_parser("calc", help="Calculate subnet details")
    p_calc.add_argument("cidr")

    p_exp = sub.add_parser("expand", help="Expand CIDR to addresses")
    p_exp.add_argument("cidr")
    p_exp.add_argument("--force", action="store_true")
    p_exp.add_argument("--stream", help="Write addresses to file (streaming)")

    p_split = sub.add_parser("split", help="Split into longer prefix")
    p_split.add_argument("cidr")
    p_split.add_argument("--prefix", type=int, required=True)

    p_sum = sub.add_parser("summarize", help="Collapse contiguous CIDRs")
    p_sum.add_argument("cidrs", nargs="+")

    p_disc = sub.add_parser("discover", help="TCP host discovery")
    p_disc.add_argument("cidr")
    p_disc.add_argument("--ports", default="80,443,22,445,3389")
    p_disc.add_argument("--threads", type=int, default=64)

    for p in (p_calc, p_exp, p_split, p_sum, p_disc):
        add_common_args(p)

    args = parser.parse_args(argv)
    colors = Colors(enabled=not args.no_color)

    try:
        if args.cmd == "calc":
            data = calculate(args.cidr)
        elif args.cmd == "expand":
            data = expand(args.cidr, force=args.force, output=args.stream)
            if data.get("error"):
                result = envelope(TOOL, data, ok=False, errors=[data["error"]], version=VERSION)
                return emit(result, as_json=True, output=args.output) if args.json or args.output else (safe_print(data["error"]) or 1)
        elif args.cmd == "split":
            data = split_network(args.cidr, args.prefix)
        elif args.cmd == "summarize":
            data = summarize(args.cidrs)
        elif args.cmd == "discover":
            ports = [int(p) for p in args.ports.split(",") if p.strip()]
            data = discover(args.cidr, ports, threads=args.threads, timeout=args.timeout or 1.0)
        else:
            parser.error("unknown command")
        result = envelope(TOOL, data, ok=not data.get("error"), errors=[data["error"]] if data.get("error") else [], version=VERSION)
    except Exception as exc:
        result = envelope(TOOL, {}, ok=False, errors=[str(exc)], version=VERSION)
        if args.json:
            return emit(result, as_json=True, output=args.output)
        safe_print(f"{colors.RED}{exc}{colors.NC}")
        return 2

    if args.json or args.output:
        return emit(result, as_json=True, output=args.output)

    if args.cmd == "calc":
        for k, v in result["data"].items():
            safe_print(f"  {k}: {v}")
    elif args.cmd == "expand":
        addrs = result["data"].get("addresses") or []
        for a in addrs[:50]:
            safe_print(a)
        if len(addrs) > 50:
            safe_print(f"... ({len(addrs)} total)")
        if result["data"].get("streamed_to"):
            safe_print(f"Wrote {result['data']['count']} to {result['data']['streamed_to']}")
    elif args.cmd == "discover":
        safe_print(f"Alive: {result['data'].get('alive_count', 0)}")
        for h in result["data"].get("alive", []):
            safe_print(f"  {h['ip']} via {h['method']}")
    else:
        safe_print(result["data"])
    return 0 if result.get("ok") else 1


if __name__ == "__main__":
    raise SystemExit(main())
