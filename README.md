# 🛡️ CyberSec Tools Suite

<div align="center">

![Version](https://img.shields.io/badge/version-3.0.0-blue?style=for-the-badge)
![Platform](https://img.shields.io/badge/platform-Linux-green?style=for-the-badge&logo=linux)
![License](https://img.shields.io/badge/license-MIT-orange?style=for-the-badge)
![Tools](https://img.shields.io/badge/tools-70%2B-red?style=for-the-badge)
![Bash](https://img.shields.io/badge/shell-bash-4EAA25?style=for-the-badge&logo=gnubash)
![Python](https://img.shields.io/badge/python-3.8%2B-3776AB?style=for-the-badge&logo=python)

**A fast, modular, world-class cybersecurity tool installer and management suite.**

Install, update, verify, remove, and launch 70+ security tools with a single command.
Includes built-in custom security utilities for everyday pentesting tasks.

[Quick Start](#-quick-start) · [Master CLI](#-master-cli) · [Custom Tools](#-custom-cybersec-utilities) · [Contributing](#-contributing)

</div>

---

## ✨ Features

| Feature | Description |
|---|---|
| 🚀 **Dynamic JSON Engine** | All tools defined in `tools_config.json` — add, remove, or modify tools without touching shell scripts |
| 📦 **Multi-Method Install** | Supports `apt`, `pip`, `go install`, `git clone`, `snap`, binary downloads, and custom scripts |
| 🐍 **PEP 668 Compliant** | Python tools install into an isolated `/opt/cybersec-venv` virtual environment |
| 🎯 **Selective Install** | Install everything, a single category, or a single tool (`--all`, `--category`, `--tool`) |
| 📊 **Visual Progress** | Color-coded progress bars, status indicators, and detailed summary reports |
| 🔄 **One-Command Updates** | Update all installed tools across all package managers at once |
| ✅ **Smart Verification** | Auto-detect installed vs missing tools with version info |
| 🗑️ **Clean Removal** | Remove tools by category, individually, or everything — with config cleanup |
| 💾 **Encrypted Backups** | AES-256 encrypted config backup/restore with scheduling |
| 🔧 **Custom Utilities** | Built-in reconnaissance, hash identification, encoding, and subnet tools |
| 🖥️ **Interactive CLI** | Full terminal menu system with search, launch, and management features |

---

## 🛠️ Tool Categories

### 🌐 Network Analysis & Scanning
Nmap · Masscan · Netdiscover · Wireshark · Tcpdump · Hping3 · Naabu · Bettercap · Ettercap · Snort · Netcat · Yersinia · Responder · Mitmproxy · Macchanger

### 🕸️ Web Application Security
Burp Suite · OWASP ZAP · Nikto · SQLMap · Gobuster · FFuf · Dirb · WPScan · WhatWeb · Nuclei · HTTPx · Commix · Wapiti · Wafw00f · SSLyze · testssl.sh · BeEF-XSS

### 📡 Wireless Security
Aircrack-ng · Wifite · Reaver · Bully · Kismet · Pixiewps · Fern WiFi Cracker

### 🔑 Password Cracking & Recovery
John the Ripper · Hashcat · Hydra · Medusa · Crunch · Hash-Identifier

### 💣 Exploitation Frameworks
Metasploit Framework · Exploit-DB (searchsploit) · Veil Framework · SET · NetExec (CrackMapExec successor)

### 🔍 Digital Forensics
Autopsy · SleuthKit · Foremost · Binwalk · Volatility 3

### 🔎 OSINT & Reconnaissance
TheHarvester · Subfinder · Amass · DNSEnum · Dmitry · Recon-ng · SpiderFoot · EyeWitness · GoWitness

### 🛡️ System Auditing
Lynis

### 📻 Software Defined Radio
RTL-SDR · GQRX

### 🎣 Social Engineering & Phishing
GoPhish · Evilginx2

---

## 🚀 Quick Start

### One-Line Install (All Tools)

```bash
git clone https://github.com/whitehathackerpr/cybersec-tools-installer.git
cd cybersec-tools-installer
chmod +x install.sh cybersec
sudo ./install.sh --all
```

### Selective Installation

```bash
# Install a specific category
sudo ./install.sh --category web
sudo ./install.sh --category network
sudo ./install.sh --category passwords

# Install a single tool
sudo ./install.sh --tool nmap
sudo ./install.sh --tool nuclei

# List available categories
./install.sh --list-categories

# List all tools (with install status)
./install.sh --list-tools
```

---

## 🖥️ Master CLI

The `cybersec` command is your central hub for managing the entire suite.

### Interactive Mode
```bash
./cybersec
```
Launches a full-screen terminal menu with options to install, update, verify, remove, search, and launch tools.

### CLI Mode (Headless / Automation)

```bash
# Install
cybersec install --all
cybersec install --category web
cybersec install --tool sqlmap

# Manage
cybersec update                    # Update all installed tools
cybersec verify                    # Check installation status
cybersec remove --tool nmap        # Remove a single tool
cybersec remove --category wireless

# Browse
cybersec list                      # List all tools with status
cybersec search "scanner"          # Search by keyword
cybersec launch nmap               # Launch a tool directly

# Backup
cybersec backup backup             # Create encrypted backup
cybersec backup list               # List available backups
cybersec backup restore <file>     # Restore from backup

# Info
cybersec version
cybersec help
```

---

## 🔧 Custom CyberSec Utilities

Four built-in security tools are included in the suite, located in `custom_tools/`.

### 🔎 `cybersec-recon` — Target Reconnaissance

Multi-threaded reconnaissance with DNS resolution, port scanning, HTTP header audit, SSL certificate inspection, and technology fingerprinting.

```bash
cybersec-recon example.com
cybersec-recon example.com --ports 1-1024 --threads 100
cybersec-recon example.com --json -o report.json
cybersec-recon example.com --no-ports --no-ssl
```

### 🔑 `cybersec-hashident` — Hash Identifier

Identifies 30+ hash types (MD5, SHA, NTLM, Bcrypt, Argon2, JWT, Unix crypt, etc.) with confidence scoring and hashcat/john format hints.

```bash
cybersec-hashident 5f4dcc3b5aa765d61d8327deb882cf99
cybersec-hashident '$2b$12$LJ3m4ysP...'
cybersec-hashident -f hashes.txt --json
echo "hash" | cybersec-hashident --stdin
```

### 🔄 `cybersec-encoder` — Multi-Format Encoder/Decoder

Encode/decode between Base64, Hex, URL, HTML entities, ROT13, ROT47, XOR, Binary, Shellcode, and JWT.

```bash
cybersec-encoder -e base64 "Hello World"
cybersec-encoder -d hex "48656c6c6f"
cybersec-encoder -d jwt "eyJhbGciOi..."
cybersec-encoder -e xor "secret" --key mykey
cybersec-encoder --auto "SGVsbG8gV29ybGQ="    # Auto-detect
cybersec-encoder --list                         # List all codecs
```

### 📊 `cybersec-subnet` — Subnet Calculator & Host Discovery

CIDR/subnet calculator, IP range expander, multi-threaded host discovery, and subnet overlap detector.

```bash
cybersec-subnet calc 192.168.1.0/24
cybersec-subnet calc 10.0.0.0/16 --json
cybersec-subnet expand 192.168.1.0/28 -o ips.txt
cybersec-subnet discover 192.168.1.0/24 --threads 200
cybersec-subnet compare 192.168.1.0/24 192.168.1.128/25
```

---

## ⚙️ Configuration

### `tools_config.json`

The entire tool suite is driven by `tools_config.json`. Each tool entry defines:

```json
{
    "description": "Tool description",
    "install_method": "apt|pip|go|git|snap|binary|script",
    "apt_package": "package-name",
    "binary": "command-name",
    "version_cmd": "command --version",
    "homepage": "https://..."
}
```

**Add a new tool** by adding an entry to the appropriate category. The install, update, verify, and remove scripts will automatically pick it up.

### Virtual Environment

Python tools are installed in `/opt/cybersec-venv` to comply with PEP 668 (externally managed Python environments). Binaries are symlinked to `/usr/local/bin` for global access.

---

## 📝 Logging

Each script creates a separate log file:

| Script | Log File |
|---|---|
| `install.sh` | `cybersec_install.log` |
| `update_tools.sh` | `tool_update.log` |
| `verify_tools.sh` | `tool_verification.log` |
| `remove_tools.sh` | `tool_removal.log` |
| `config_backup.sh` | `~/cybersec_tools_backup/backup.log` |

---

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-tool`)
3. Add your tool to `tools_config.json` in the appropriate category
4. Test with `./install.sh --tool your-tool` and `./verify_tools.sh`
5. Commit your changes (`git commit -m 'Add amazing-tool'`)
6. Push to the branch (`git push origin feature/amazing-tool`)
7. Open a Pull Request

---

## 📄 License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

## ⚠️ Disclaimer

This tool is for **educational and authorized security testing purposes only**. The developers are not responsible for any misuse or damage caused by this program. Use these tools responsibly and only on systems you own or have explicit permission to test.

---

<div align="center">
  <sub>Built with ❤️ by Akandwanho Ivan (Alvin)</sub>
  <br>
  <sub>CyberSec Tools Suite v3.0 — Dynamic. Fast. World-Class.</sub>
</div>
