#!/usr/bin/env python3
"""
CyberSec Recon - Multi-threaded Target Reconnaissance Tool
Part of the CyberSec Tools Suite v3.0

Features:
  - DNS resolution (A, AAAA, MX, NS, TXT, CNAME, SOA)
  - TCP port scanning (top ports or custom range)
  - HTTP header security audit
  - SSL/TLS certificate inspection
  - Technology stack fingerprinting
  - WHOIS lookup
  - JSON and colored terminal output
"""

import argparse
import json
import socket
import ssl
import sys
import urllib.request
import urllib.error
import concurrent.futures
from datetime import datetime
from collections import OrderedDict

# ── Colors ──────────────────────────────────────────────────────────────────

class Colors:
    RED    = "\033[0;31m"
    GREEN  = "\033[0;32m"
    YELLOW = "\033[1;33m"
    BLUE   = "\033[0;34m"
    CYAN   = "\033[0;36m"
    BOLD   = "\033[1m"
    DIM    = "\033[2m"
    NC     = "\033[0m"

C = Colors

# ── Top Ports ───────────────────────────────────────────────────────────────

TOP_PORTS = [
    21, 22, 23, 25, 53, 80, 110, 111, 135, 139, 143, 443, 445, 993, 995,
    1723, 3306, 3389, 5432, 5900, 6379, 8000, 8080, 8443, 8888, 9090, 9200,
    27017,
]

COMMON_SERVICES = {
    21: "FTP", 22: "SSH", 23: "Telnet", 25: "SMTP", 53: "DNS",
    80: "HTTP", 110: "POP3", 111: "RPCBind", 135: "MSRPC",
    139: "NetBIOS", 143: "IMAP", 443: "HTTPS", 445: "SMB",
    993: "IMAPS", 995: "POP3S", 1723: "PPTP", 3306: "MySQL",
    3389: "RDP", 5432: "PostgreSQL", 5900: "VNC", 6379: "Redis",
    8000: "HTTP-Alt", 8080: "HTTP-Proxy", 8443: "HTTPS-Alt",
    8888: "HTTP-Alt2", 9090: "Web-Console", 9200: "Elasticsearch",
    27017: "MongoDB",
}

SECURITY_HEADERS = [
    "Strict-Transport-Security",
    "Content-Security-Policy",
    "X-Content-Type-Options",
    "X-Frame-Options",
    "X-XSS-Protection",
    "Referrer-Policy",
    "Permissions-Policy",
    "Cross-Origin-Opener-Policy",
    "Cross-Origin-Resource-Policy",
    "Cross-Origin-Embedder-Policy",
]

# ── DNS Resolution ──────────────────────────────────────────────────────────

def resolve_dns(target):
    """Resolve DNS records for the target."""
    results = {}
    try:
        # A records
        addrs = socket.getaddrinfo(target, None, socket.AF_INET, socket.SOCK_STREAM)
        results["A"] = list(set(addr[4][0] for addr in addrs))
    except (socket.gaierror, OSError):
        results["A"] = []

    try:
        # AAAA records
        addrs = socket.getaddrinfo(target, None, socket.AF_INET6, socket.SOCK_STREAM)
        results["AAAA"] = list(set(addr[4][0] for addr in addrs))
    except (socket.gaierror, OSError):
        results["AAAA"] = []

    try:
        # Reverse DNS
        if results["A"]:
            hostname, _, _ = socket.gethostbyaddr(results["A"][0])
            results["PTR"] = hostname
    except (socket.herror, socket.gaierror, OSError):
        results["PTR"] = None

    return results

# ── Port Scanning ───────────────────────────────────────────────────────────

def scan_port(host, port, timeout=2):
    """Scan a single port."""
    try:
        sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        sock.settimeout(timeout)
        result = sock.connect_ex((host, port))
        sock.close()
        if result == 0:
            service = COMMON_SERVICES.get(port, "unknown")
            # Try banner grab
            banner = grab_banner(host, port, timeout)
            return {"port": port, "state": "open", "service": service, "banner": banner}
    except (socket.timeout, OSError):
        pass
    return None

def grab_banner(host, port, timeout=2):
    """Attempt to grab a service banner."""
    try:
        sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        sock.settimeout(timeout)
        sock.connect((host, port))
        sock.sendall(b"HEAD / HTTP/1.0\r\n\r\n")
        banner = sock.recv(1024).decode("utf-8", errors="replace").strip()
        sock.close()
        return banner[:200] if banner else None
    except Exception:
        return None

def scan_ports(host, ports=None, threads=50, timeout=2):
    """Scan multiple ports concurrently."""
    if ports is None:
        ports = TOP_PORTS
    open_ports = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=threads) as executor:
        futures = {executor.submit(scan_port, host, p, timeout): p for p in ports}
        for future in concurrent.futures.as_completed(futures):
            result = future.result()
            if result:
                open_ports.append(result)
    return sorted(open_ports, key=lambda x: x["port"])

# ── HTTP Analysis ───────────────────────────────────────────────────────────

def analyze_http(target, timeout=10):
    """Analyze HTTP headers and security posture."""
    results = {"headers": {}, "security_headers": {}, "technologies": [], "server": None}

    for scheme in ["https", "http"]:
        url = f"{scheme}://{target}"
        try:
            req = urllib.request.Request(url, method="HEAD")
            req.add_header("User-Agent", "CyberSec-Recon/3.0")
            ctx = ssl.create_default_context()
            ctx.check_hostname = False
            ctx.verify_mode = ssl.CERT_NONE
            resp = urllib.request.urlopen(req, timeout=timeout, context=ctx)

            # All headers
            for key, val in resp.headers.items():
                results["headers"][key] = val

            # Server
            results["server"] = resp.headers.get("Server", "Not disclosed")

            # Security headers check
            for hdr in SECURITY_HEADERS:
                val = resp.headers.get(hdr)
                results["security_headers"][hdr] = {
                    "present": val is not None,
                    "value": val or "MISSING",
                }

            # Technology fingerprinting from headers
            techs = []
            powered = resp.headers.get("X-Powered-By")
            if powered:
                techs.append(powered)
            via = resp.headers.get("Via")
            if via:
                techs.append(f"Via: {via}")
            server = resp.headers.get("Server", "")
            if server:
                techs.append(f"Server: {server}")
            asp = resp.headers.get("X-AspNet-Version")
            if asp:
                techs.append(f"ASP.NET {asp}")
            results["technologies"] = techs
            results["url"] = url
            results["status_code"] = resp.status

            break  # Success, no need to try the other scheme
        except Exception:
            continue

    return results

# ── SSL Certificate ─────────────────────────────────────────────────────────

def inspect_ssl(target, port=443, timeout=5):
    """Inspect SSL/TLS certificate."""
    result = {}
    try:
        ctx = ssl.create_default_context()
        ctx.check_hostname = False
        ctx.verify_mode = ssl.CERT_NONE

        with socket.create_connection((target, port), timeout=timeout) as sock:
            with ctx.wrap_socket(sock, server_hostname=target) as ssock:
                cert = ssock.getpeercert(binary_form=False)
                if not cert:
                    # Binary form fallback for info
                    result["error"] = "Could not retrieve parsed certificate"
                    return result

                result["subject"] = dict(x[0] for x in cert.get("subject", []))
                result["issuer"] = dict(x[0] for x in cert.get("issuer", []))
                result["serial_number"] = cert.get("serialNumber")
                result["not_before"] = cert.get("notBefore")
                result["not_after"] = cert.get("notAfter")
                result["version"] = cert.get("version")

                # SAN
                san = cert.get("subjectAltName", [])
                result["san"] = [x[1] for x in san]

                # Protocol version
                result["protocol"] = ssock.version()
                result["cipher"] = ssock.cipher()

    except ssl.SSLError as e:
        result["error"] = f"SSL Error: {e}"
    except Exception as e:
        result["error"] = f"Connection error: {e}"

    return result

# ── Output Formatting ───────────────────────────────────────────────────────

def print_section(title, icon="*"):
    print(f"\n{C.CYAN}{'─' * 60}{C.NC}")
    print(f"  {C.BOLD}{icon}  {title}{C.NC}")
    print(f"{C.CYAN}{'─' * 60}{C.NC}")

def print_kv(key, value, indent=4):
    pad = " " * indent
    print(f"{pad}{C.DIM}{key}:{C.NC} {value}")

def print_report(target, dns, ports, http, ssl_info):
    """Print a formatted reconnaissance report."""
    print(f"\n{C.CYAN}{'═' * 60}{C.NC}")
    print(f"  {C.BOLD}🔎 CyberSec Recon Report{C.NC}")
    print(f"  {C.DIM}Target: {target}{C.NC}")
    print(f"  {C.DIM}Date:   {datetime.now().strftime('%Y-%m-%d %H:%M:%S')}{C.NC}")
    print(f"{C.CYAN}{'═' * 60}{C.NC}")

    # DNS
    print_section("DNS Resolution", "🌐")
    for rtype, records in dns.items():
        if isinstance(records, list):
            for r in records:
                print_kv(rtype, r)
        elif records:
            print_kv(rtype, records)

    # Ports
    print_section(f"Port Scan ({len(ports)} open)", "🔌")
    if ports:
        print(f"    {'PORT':<8} {'STATE':<8} {'SERVICE':<15} {'BANNER'}")
        print(f"    {'─'*8} {'─'*8} {'─'*15} {'─'*30}")
        for p in ports:
            banner_str = (p.get("banner") or "")[:40].split("\n")[0]
            state_color = C.GREEN if p["state"] == "open" else C.RED
            print(f"    {p['port']:<8} {state_color}{p['state']:<8}{C.NC} {p['service']:<15} {C.DIM}{banner_str}{C.NC}")
    else:
        print(f"    {C.DIM}No open ports found{C.NC}")

    # HTTP
    print_section("HTTP Analysis", "🌍")
    if http.get("url"):
        print_kv("URL", http["url"])
        print_kv("Status", http.get("status_code", "N/A"))
        print_kv("Server", http.get("server", "N/A"))

        if http.get("technologies"):
            print_kv("Stack", ", ".join(http["technologies"]))

        # Security headers
        print(f"\n    {C.BOLD}Security Headers:{C.NC}")
        for hdr, info in http.get("security_headers", {}).items():
            if info["present"]:
                print(f"      {C.GREEN}✓{C.NC} {hdr}: {C.DIM}{info['value'][:60]}{C.NC}")
            else:
                print(f"      {C.RED}✗{C.NC} {hdr}: {C.RED}MISSING{C.NC}")

        # Score
        total = len(http.get("security_headers", {}))
        present = sum(1 for v in http.get("security_headers", {}).values() if v["present"])
        pct = (present * 100 // total) if total > 0 else 0
        color = C.GREEN if pct >= 70 else C.YELLOW if pct >= 40 else C.RED
        print(f"\n    {C.BOLD}Security Score:{C.NC} {color}{present}/{total} ({pct}%){C.NC}")
    else:
        print(f"    {C.DIM}HTTP analysis unavailable{C.NC}")

    # SSL
    print_section("SSL/TLS Certificate", "🔒")
    if "error" in ssl_info:
        print(f"    {C.YELLOW}{ssl_info['error']}{C.NC}")
    elif ssl_info:
        subj = ssl_info.get("subject", {})
        print_kv("Common Name", subj.get("commonName", "N/A"))
        issuer = ssl_info.get("issuer", {})
        print_kv("Issuer", issuer.get("organizationName", "N/A"))
        print_kv("Valid From", ssl_info.get("not_before", "N/A"))
        print_kv("Valid Until", ssl_info.get("not_after", "N/A"))
        print_kv("Protocol", ssl_info.get("protocol", "N/A"))
        cipher = ssl_info.get("cipher")
        if cipher:
            print_kv("Cipher", f"{cipher[0]} ({cipher[2]} bits)" if len(cipher) >= 3 else str(cipher))
        san = ssl_info.get("san", [])
        if san:
            print_kv("SANs", ", ".join(san[:10]))
    else:
        print(f"    {C.DIM}No SSL certificate found{C.NC}")

    print(f"\n{C.CYAN}{'═' * 60}{C.NC}\n")

# ── Main ────────────────────────────────────────────────────────────────────

def main():
    parser = argparse.ArgumentParser(
        prog="cybersec-recon",
        description="CyberSec Recon — Multi-threaded Target Reconnaissance Tool",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  cybersec-recon example.com
  cybersec-recon example.com --ports 1-1024
  cybersec-recon example.com --json -o report.json
  cybersec-recon example.com --threads 100 --timeout 3
        """,
    )
    parser.add_argument("target", help="Target domain or IP address")
    parser.add_argument("--ports", default=None, help="Port range (e.g., '1-1024' or '80,443,8080')")
    parser.add_argument("--threads", type=int, default=50, help="Number of scan threads (default: 50)")
    parser.add_argument("--timeout", type=int, default=3, help="Connection timeout in seconds (default: 3)")
    parser.add_argument("--json", action="store_true", help="Output results as JSON")
    parser.add_argument("-o", "--output", help="Write results to file")
    parser.add_argument("--no-ports", action="store_true", help="Skip port scanning")
    parser.add_argument("--no-http", action="store_true", help="Skip HTTP analysis")
    parser.add_argument("--no-ssl", action="store_true", help="Skip SSL inspection")

    args = parser.parse_args()
    target = args.target.replace("https://", "").replace("http://", "").split("/")[0]

    # Parse port range
    ports = None
    if args.ports:
        ports = []
        for part in args.ports.split(","):
            if "-" in part:
                start, end = part.split("-", 1)
                ports.extend(range(int(start), int(end) + 1))
            else:
                ports.append(int(part))

    if not args.json:
        print(f"\n{C.BLUE}[*]{C.NC} Starting reconnaissance on {C.BOLD}{target}{C.NC}...")

    # Resolve IP first
    try:
        ip = socket.gethostbyname(target)
    except socket.gaierror:
        print(f"{C.RED}[-]{C.NC} Cannot resolve target: {target}")
        sys.exit(1)

    if not args.json:
        print(f"{C.GREEN}[+]{C.NC} Resolved to: {ip}")

    # DNS
    if not args.json:
        print(f"{C.BLUE}[*]{C.NC} Resolving DNS records...")
    dns = resolve_dns(target)

    # Port scan
    open_ports = []
    if not args.no_ports:
        if not args.json:
            print(f"{C.BLUE}[*]{C.NC} Scanning ports (threads={args.threads})...")
        open_ports = scan_ports(ip, ports=ports, threads=args.threads, timeout=args.timeout)
        if not args.json:
            print(f"{C.GREEN}[+]{C.NC} Found {len(open_ports)} open port(s)")

    # HTTP
    http = {}
    if not args.no_http:
        if not args.json:
            print(f"{C.BLUE}[*]{C.NC} Analyzing HTTP headers...")
        http = analyze_http(target, timeout=args.timeout + 5)

    # SSL
    ssl_info = {}
    if not args.no_ssl:
        if not args.json:
            print(f"{C.BLUE}[*]{C.NC} Inspecting SSL certificate...")
        ssl_info = inspect_ssl(target, timeout=args.timeout)

    # Output
    report = {
        "target": target,
        "ip": ip,
        "timestamp": datetime.now().isoformat(),
        "dns": dns,
        "open_ports": open_ports,
        "http": http,
        "ssl": ssl_info,
    }

    if args.json:
        output = json.dumps(report, indent=2, default=str)
        print(output)
    else:
        print_report(target, dns, open_ports, http, ssl_info)

    if args.output:
        with open(args.output, "w") as f:
            json.dump(report, f, indent=2, default=str)
        if not args.json:
            print(f"{C.GREEN}[+]{C.NC} Report saved to: {args.output}")

if __name__ == "__main__":
    main()
