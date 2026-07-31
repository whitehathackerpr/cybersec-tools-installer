#!/usr/bin/env python3
"""Tag non-core catalog plugins as experimental; enrich core daily-driver manifests."""
from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / "plugins" / "catalog"

CORE = {
    "nmap",
    "masscan",
    "nuclei",
    "httpx",
    "subfinder",
    "ffuf",
    "sqlmap",
    "mitmproxy",
    "hashcat",
    "john",
    "wireshark",
    "amass",
    "naabu",
    "netexec",
    "testssl",
    "nikto",
    "wpscan",
    "hydra",
    "volatility3",
    "binwalk",
    "sleuthkit",
    "foremost",
    "theharvester",
}

# Prefer go where apt-only would fail on Windows; docker fallbacks for scanners.
ENRICH = {
    "nmap": {
        "tags": ["network", "core", "daily-driver"],
        "examples": ["nmap -F scanme.nmap.org", "cybersec docker run nmap -- -F scanme.nmap.org"],
        "docker": {"image": "instrumentisto/nmap", "tag": "latest"},
        "install": {
            "method": "apt",
            "package": "nmap",
            "binary": "nmap",
            "docker_image": "instrumentisto/nmap",
            "version_args": ["--version"],
            "packages": {"linux": "nmap", "macos": "nmap", "windows": "Nmap.Nmap"},
        },
    },
    "masscan": {
        "tags": ["network", "core", "daily-driver"],
        "examples": ["masscan -p80,443 192.168.0.0/24 --rate 1000"],
        "install": {
            "method": "apt",
            "package": "masscan",
            "binary": "masscan",
            "version_args": ["--version"],
            "packages": {"linux": "masscan", "macos": "masscan"},
        },
        "os": ["linux", "macos"],
    },
    "sqlmap": {
        "tags": ["web", "core", "daily-driver"],
        "examples": ["sqlmap -u 'https://example.com/?id=1' --batch --level=1"],
        "install": {
            "method": "pip",
            "package": "sqlmap",
            "binary": "sqlmap",
            "version_args": ["--version"],
        },
        "permissions": ["pkg:pip", "process:spawn", "net", "fs:write"],
    },
    "nuclei": {
        "tags": ["web", "core", "daily-driver", "go"],
        "examples": ["nuclei -u https://example.com -severity medium,high,critical"],
    },
    "httpx": {
        "tags": ["web", "core", "daily-driver", "go"],
        "examples": ["httpx -u https://example.com -status-code"],
    },
    "subfinder": {
        "tags": ["recon", "core", "daily-driver", "go"],
        "examples": ["subfinder -d example.com -silent"],
    },
    "ffuf": {
        "tags": ["web", "core", "daily-driver", "go"],
        "examples": ["ffuf -u https://example.com/FUZZ -w wordlist.txt"],
    },
    "mitmproxy": {
        "tags": ["web", "core", "daily-driver"],
        "examples": ["mitmproxy", "mitmdump -p 8080"],
        "install": {
            "method": "pip",
            "package": "mitmproxy",
            "binary": "mitmproxy",
            "version_args": ["--version"],
        },
        "permissions": ["pkg:pip", "process:spawn", "net"],
    },
    "testssl": {
        "tags": ["web", "core", "daily-driver"],
        "examples": ["testssl --fast example.com:443"],
    },
}


def main() -> None:
    for plugin_dir in sorted(CATALOG.iterdir()):
        manifest_path = plugin_dir / "plugin.json"
        if not manifest_path.is_file():
            continue
        data = json.loads(manifest_path.read_text(encoding="utf-8"))
        pid = data.get("id", plugin_dir.name)
        tags = list(data.get("tags") or [])
        if pid in CORE:
            if "experimental" in tags:
                tags = [t for t in tags if t != "experimental"]
            if "core" not in tags:
                tags.append("core")
            if "daily-driver" not in tags:
                tags.append("daily-driver")
            if pid in ENRICH:
                extra = ENRICH[pid]
                for k, v in extra.items():
                    if k == "install" and isinstance(v, dict):
                        data["install"] = {**(data.get("install") or {}), **v}
                    elif k == "tags":
                        tags = list(dict.fromkeys(tags + v))
                    else:
                        data[k] = v
        else:
            if "experimental" not in tags:
                tags.append("experimental")
            # keep breadth but don't claim daily-driver quality
            tags = [t for t in tags if t not in ("core", "daily-driver")]
        data["tags"] = tags
        manifest_path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
        print(f"updated {pid}")


if __name__ == "__main__":
    main()
