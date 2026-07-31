#!/usr/bin/env python3
"""
CyberSec Subnet — CIDR/Subnet Calculator & Live Host Discovery
Part of the CyberSec Tools Suite v3.0

Features:
  - CIDR notation subnet calculation (network, broadcast, usable range, mask)
  - IP range expansion from CIDR
  - Multi-threaded ICMP ping sweep
  - TCP port-based host discovery
  - Subnet comparison and overlap detection
  - JSON and colored terminal output
"""

import argparse
import ipaddress
import json
import socket
import struct
import sys
import os
import concurrent.futures
from datetime import datetime

# ── Colors ──────────────────────────────────────────────────────────────────

class C:
    RED    = "\033[0;31m"
    GREEN  = "\033[0;32m"
    YELLOW = "\033[1;33m"
    BLUE   = "\033[0;34m"
    CYAN   = "\033[0;36m"
    BOLD   = "\033[1m"
    DIM    = "\033[2m"
    NC     = "\033[0m"

# ── Subnet Calculator ──────────────────────────────────────────────────────

def calculate_subnet(cidr):
    """Calculate subnet details from CIDR notation."""
    try:
        network = ipaddress.ip_network(cidr, strict=False)
    except ValueError as e:
        return {"error": str(e)}

    result = {
        "input": cidr,
        "network_address": str(network.network_address),
        "broadcast_address": str(network.broadcast_address),
        "subnet_mask": str(network.netmask),
        "wildcard_mask": str(network.hostmask),
        "prefix_length": network.prefixlen,
        "total_addresses": network.num_addresses,
        "usable_hosts": max(network.num_addresses - 2, 0) if network.prefixlen < 31 else network.num_addresses,
        "is_private": network.is_private,
        "is_global": network.is_global,
        "is_multicast": network.is_multicast,
        "is_loopback": network.is_loopback,
        "version": network.version,
    }

    # Usable range
    if network.prefixlen < 31:
        hosts = list(network.hosts())
        if hosts:
            result["first_usable"] = str(hosts[0])
            result["last_usable"] = str(hosts[-1])
        else:
            result["first_usable"] = str(network.network_address)
            result["last_usable"] = str(network.broadcast_address)
    else:
        all_addrs = list(network)
        result["first_usable"] = str(all_addrs[0])
        result["last_usable"] = str(all_addrs[-1])

    # Binary representation
    if network.version == 4:
        ip_int = int(network.network_address)
        mask_int = int(network.netmask)
        result["network_binary"] = ".".join(
            format(b, "08b") for b in ip_int.to_bytes(4, "big")
        )
        result["mask_binary"] = ".".join(
            format(b, "08b") for b in mask_int.to_bytes(4, "big")
        )

    # CIDR class (IPv4)
    if network.version == 4:
        first_octet = int(str(network.network_address).split(".")[0])
        if first_octet < 128:
            result["class"] = "A"
        elif first_octet < 192:
            result["class"] = "B"
        elif first_octet < 224:
            result["class"] = "C"
        elif first_octet < 240:
            result["class"] = "D (Multicast)"
        else:
            result["class"] = "E (Reserved)"

    return result

def expand_range(cidr):
    """Expand a CIDR range to list all IP addresses."""
    try:
        network = ipaddress.ip_network(cidr, strict=False)
        return [str(ip) for ip in network]
    except ValueError as e:
        return [f"Error: {e}"]

# ── Host Discovery ─────────────────────────────────────────────────────────

def ping_host(ip, timeout=1):
    """Check if a host is alive using TCP connect to common ports."""
    probe_ports = [80, 443, 22, 445, 3389]
    for port in probe_ports:
        try:
            sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            sock.settimeout(timeout)
            result = sock.connect_ex((str(ip), port))
            sock.close()
            if result == 0:
                return {"ip": str(ip), "alive": True, "method": f"tcp/{port}"}
        except (socket.timeout, OSError):
            continue

    # Try ICMP if running as root
    if os.geteuid() == 0 if hasattr(os, "geteuid") else False:
        try:
            sock = socket.socket(socket.AF_INET, socket.SOCK_RAW, socket.IPPROTO_ICMP)
            sock.settimeout(timeout)

            # ICMP Echo request
            icmp_id = os.getpid() & 0xFFFF
            header = struct.pack("!BBHHH", 8, 0, 0, icmp_id, 1)
            checksum = 0
            for i in range(0, len(header), 2):
                checksum += (header[i] << 8) + header[i + 1]
            checksum = (checksum >> 16) + (checksum & 0xFFFF)
            checksum = ~checksum & 0xFFFF
            header = struct.pack("!BBHHH", 8, 0, checksum, icmp_id, 1)

            sock.sendto(header, (str(ip), 0))
            data, addr = sock.recvfrom(1024)
            sock.close()

            if data:
                return {"ip": str(ip), "alive": True, "method": "icmp"}
        except Exception:
            pass

    return {"ip": str(ip), "alive": False, "method": "none"}

def discover_hosts(cidr, threads=100, timeout=1):
    """Discover live hosts in a CIDR range."""
    try:
        network = ipaddress.ip_network(cidr, strict=False)
    except ValueError as e:
        return {"error": str(e)}

    hosts = list(network.hosts()) if network.prefixlen < 31 else list(network)

    if len(hosts) > 65536:
        return {"error": f"Network too large ({len(hosts)} hosts). Use /16 or smaller."}

    alive_hosts = []
    total = len(hosts)

    with concurrent.futures.ThreadPoolExecutor(max_workers=threads) as executor:
        futures = {executor.submit(ping_host, ip, timeout): ip for ip in hosts}
        done = 0
        for future in concurrent.futures.as_completed(futures):
            done += 1
            result = future.result()
            if result["alive"]:
                alive_hosts.append(result)
            # Progress
            if done % 50 == 0 or done == total:
                pct = done * 100 // total
                sys.stderr.write(f"\r  {C.DIM}Scanning... {done}/{total} ({pct}%){C.NC}   ")
                sys.stderr.flush()

    sys.stderr.write("\r" + " " * 60 + "\r")
    return sorted(alive_hosts, key=lambda x: ipaddress.ip_address(x["ip"]))

# ── Subnet Comparison ──────────────────────────────────────────────────────

def compare_subnets(cidr1, cidr2):
    """Compare two subnets for overlap."""
    try:
        net1 = ipaddress.ip_network(cidr1, strict=False)
        net2 = ipaddress.ip_network(cidr2, strict=False)
    except ValueError as e:
        return {"error": str(e)}

    result = {
        "network_1": str(net1),
        "network_2": str(net2),
        "overlaps": net1.overlaps(net2),
        "net1_subnet_of_net2": net1.subnet_of(net2) if hasattr(net1, "subnet_of") else False,
        "net2_subnet_of_net1": net2.subnet_of(net1) if hasattr(net2, "subnet_of") else False,
    }

    if result["overlaps"]:
        # Find common addresses
        set1 = set(net1)
        set2 = set(net2)
        common = set1 & set2
        result["common_addresses"] = len(common)

    return result

# ── Output ──────────────────────────────────────────────────────────────────

def print_subnet_info(info):
    """Print formatted subnet information."""
    if "error" in info:
        print(f"  {C.RED}Error: {info['error']}{C.NC}")
        return

    print(f"\n{C.CYAN}{'═' * 60}{C.NC}")
    print(f"  {C.BOLD}📊 Subnet Calculator{C.NC}")
    print(f"  {C.DIM}Input: {info['input']}{C.NC}")
    print(f"{C.CYAN}{'═' * 60}{C.NC}")

    items = [
        ("Network Address",   info["network_address"]),
        ("Broadcast Address",  info["broadcast_address"]),
        ("Subnet Mask",        info["subnet_mask"]),
        ("Wildcard Mask",      info["wildcard_mask"]),
        ("Prefix Length",      f"/{info['prefix_length']}"),
        ("Total Addresses",    f"{info['total_addresses']:,}"),
        ("Usable Hosts",       f"{info['usable_hosts']:,}"),
        ("First Usable",       info.get("first_usable", "N/A")),
        ("Last Usable",        info.get("last_usable", "N/A")),
        ("IP Version",         f"IPv{info['version']}"),
    ]

    if "class" in info:
        items.append(("IP Class", info["class"]))

    items.extend([
        ("Private",  f"{C.GREEN}Yes{C.NC}" if info["is_private"] else f"{C.YELLOW}No{C.NC}"),
        ("Global",   f"{C.GREEN}Yes{C.NC}" if info["is_global"] else f"{C.DIM}No{C.NC}"),
    ])

    for label, value in items:
        print(f"  {C.DIM}{label + ':':<22}{C.NC} {value}")

    # Binary
    if "network_binary" in info:
        print(f"\n  {C.BOLD}Binary Representation:{C.NC}")
        print(f"  {C.DIM}{'Network:':<22}{C.NC} {info['network_binary']}")
        print(f"  {C.DIM}{'Mask:':<22}{C.NC} {info['mask_binary']}")

    print(f"\n{C.CYAN}{'═' * 60}{C.NC}\n")

def print_discovery_results(hosts, cidr):
    """Print host discovery results."""
    print(f"\n{C.CYAN}{'═' * 60}{C.NC}")
    print(f"  {C.BOLD}🔍 Host Discovery Results{C.NC}")
    print(f"  {C.DIM}Network: {cidr}{C.NC}")
    print(f"{C.CYAN}{'═' * 60}{C.NC}")

    if isinstance(hosts, dict) and "error" in hosts:
        print(f"  {C.RED}Error: {hosts['error']}{C.NC}")
        return

    if hosts:
        print(f"\n  {C.BOLD}{'IP ADDRESS':<20} {'METHOD':<12} {'STATUS'}{C.NC}")
        print(f"  {'─' * 20} {'─' * 12} {'─' * 10}")
        for h in hosts:
            print(f"  {h['ip']:<20} {C.DIM}{h['method']:<12}{C.NC} {C.GREEN}ALIVE{C.NC}")
        print(f"\n  {C.GREEN}Found {len(hosts)} live host(s){C.NC}")
    else:
        print(f"\n  {C.YELLOW}No live hosts found{C.NC}")

    print(f"\n{C.CYAN}{'═' * 60}{C.NC}\n")

# ── Main ────────────────────────────────────────────────────────────────────

def main():
    parser = argparse.ArgumentParser(
        prog="cybersec-subnet",
        description="CyberSec Subnet — CIDR/Subnet Calculator & Live Host Discovery",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  cybersec-subnet calc 192.168.1.0/24
  cybersec-subnet calc 10.0.0.0/16 --json
  cybersec-subnet expand 192.168.1.0/28
  cybersec-subnet discover 192.168.1.0/24
  cybersec-subnet discover 10.0.0.0/24 --threads 200
  cybersec-subnet compare 192.168.1.0/24 192.168.1.128/25
        """,
    )

    subparsers = parser.add_subparsers(dest="command", help="Command to execute")

    # calc
    calc_parser = subparsers.add_parser("calc", help="Calculate subnet details")
    calc_parser.add_argument("cidr", help="CIDR notation (e.g., 192.168.1.0/24)")
    calc_parser.add_argument("--json", action="store_true", help="Output as JSON")

    # expand
    expand_parser = subparsers.add_parser("expand", help="Expand CIDR to IP list")
    expand_parser.add_argument("cidr", help="CIDR notation")
    expand_parser.add_argument("-o", "--output", help="Write IPs to file")

    # discover
    discover_parser = subparsers.add_parser("discover", help="Discover live hosts")
    discover_parser.add_argument("cidr", help="CIDR notation")
    discover_parser.add_argument("--threads", type=int, default=100, help="Scan threads (default: 100)")
    discover_parser.add_argument("--timeout", type=int, default=1, help="Timeout per host in seconds")
    discover_parser.add_argument("--json", action="store_true", help="Output as JSON")
    discover_parser.add_argument("-o", "--output", help="Write results to file")

    # compare
    compare_parser = subparsers.add_parser("compare", help="Compare two subnets")
    compare_parser.add_argument("cidr1", help="First CIDR")
    compare_parser.add_argument("cidr2", help="Second CIDR")
    compare_parser.add_argument("--json", action="store_true", help="Output as JSON")

    args = parser.parse_args()

    if not args.command:
        parser.print_help()
        sys.exit(0)

    if args.command == "calc":
        info = calculate_subnet(args.cidr)
        if args.json:
            print(json.dumps(info, indent=2, default=str))
        else:
            print_subnet_info(info)

    elif args.command == "expand":
        ips = expand_range(args.cidr)
        if args.output:
            with open(args.output, "w") as f:
                for ip in ips:
                    f.write(ip + "\n")
            print(f"{C.GREEN}[+]{C.NC} Wrote {len(ips)} IPs to {args.output}")
        else:
            for ip in ips:
                print(ip)
            print(f"\n{C.DIM}Total: {len(ips)} addresses{C.NC}")

    elif args.command == "discover":
        print(f"\n{C.BLUE}[*]{C.NC} Discovering hosts in {C.BOLD}{args.cidr}{C.NC} "
              f"(threads={args.threads}, timeout={args.timeout}s)...")
        hosts = discover_hosts(args.cidr, threads=args.threads, timeout=args.timeout)

        if args.json:
            print(json.dumps(hosts, indent=2, default=str))
        else:
            print_discovery_results(hosts, args.cidr)

        if args.output and isinstance(hosts, list):
            with open(args.output, "w") as f:
                json.dump(hosts, f, indent=2, default=str)
            print(f"{C.GREEN}[+]{C.NC} Results saved to {args.output}")

    elif args.command == "compare":
        result = compare_subnets(args.cidr1, args.cidr2)
        if args.json:
            print(json.dumps(result, indent=2, default=str))
        else:
            print(f"\n{C.CYAN}{'═' * 60}{C.NC}")
            print(f"  {C.BOLD}🔀 Subnet Comparison{C.NC}")
            print(f"{C.CYAN}{'═' * 60}{C.NC}")

            if "error" in result:
                print(f"  {C.RED}Error: {result['error']}{C.NC}")
            else:
                print(f"  {C.DIM}Network 1:{C.NC}  {result['network_1']}")
                print(f"  {C.DIM}Network 2:{C.NC}  {result['network_2']}")
                print()
                overlap = result["overlaps"]
                color = C.RED if overlap else C.GREEN
                print(f"  {C.BOLD}Overlap:{C.NC}    {color}{'Yes — networks share addresses' if overlap else 'No — networks are disjoint'}{C.NC}")
                if overlap and "common_addresses" in result:
                    print(f"  {C.BOLD}Common IPs:{C.NC} {result['common_addresses']:,}")
                if result.get("net1_subnet_of_net2"):
                    print(f"  {C.DIM}{result['network_1']} is a subnet of {result['network_2']}{C.NC}")
                if result.get("net2_subnet_of_net1"):
                    print(f"  {C.DIM}{result['network_2']} is a subnet of {result['network_1']}{C.NC}")

            print(f"\n{C.CYAN}{'═' * 60}{C.NC}\n")

if __name__ == "__main__":
    main()
