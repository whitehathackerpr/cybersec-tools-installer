# Changelog

All notable changes to the Cybersecurity Tools Installer project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Platform
- CyberSec OS Rust core + CLI (`0.1.0`) — see `platform/docs/CHANGELOG_PLATFORM.md`
- Legacy Bash orchestrator available as `cybersec-legacy`
- **Custom Tools Excellence:** shared `cybersec_tools` library, hardened recon/hashident/encoder/subnet, seven new first-party tools (jwt, secrets, headers, urlx, tls, passcheck, scope), JSON findings envelope, workflows, and CI pytest goldens

### Planned Features
- Remote marketplace registry & ratings
- Expanded AI agent tool-calling
- Team server / PostgreSQL mode

### Daily-driver platform (in progress)
- Positioning, trust/doctor, install profiles, curated catalog tags, workflow pack, Tauri Library/Workflows/Settings — see `platform/docs/CHANGELOG_PLATFORM.md`

## [3.0.0] - 2026-07-31

### 🚀 Major Release — Complete Architecture Overhaul

This release transforms the project from a simple installer into a full **CyberSec Tools Suite** — a fast, modular, world-class cybersecurity toolkit manager.

### Added

- **Dynamic JSON Engine**
  - All scripts now parse `tools_config.json` dynamically instead of using hardcoded tool arrays
  - Support for 6 install methods: `apt`, `pip`, `go`, `git`, `snap`, `script`
  - Category-based organization with icons and labels
  - Tool metadata includes binary names, version commands, and homepages

- **Master CLI (`cybersec`)**
  - Interactive terminal menu with colored UI
  - CLI flag mode for headless/automated usage
  - Commands: `install`, `update`, `verify`, `remove`, `list`, `search`, `launch`, `backup`
  - Tool search by keyword across all categories
  - Direct tool launcher with auto-install prompt

- **Custom CyberSec Utilities (`custom_tools/`)**
  - `cybersec-recon`: Multi-threaded target reconnaissance (DNS, ports, HTTP headers, SSL, tech stack)
  - `cybersec-hashident`: Fast multi-hash identifier (30+ types, hashcat/john hints, confidence scoring)
  - `cybersec-encoder`: Multi-format encoder/decoder (Base64, Hex, URL, HTML, ROT13, XOR, JWT, Shellcode)
  - `cybersec-subnet`: CIDR calculator, IP range expander, host discovery, subnet comparison

- **Selective Installation**
  - `--all` flag for full installation
  - `--category <name>` for category-based installation
  - `--tool <name>` for single tool installation
  - `--list-categories` and `--list-tools` for browsing

- **PEP 668 Compliance**
  - Python virtual environment at `/opt/cybersec-venv`
  - Pip tools installed in isolation, symlinked to `/usr/local/bin`
  - Compatible with Ubuntu 23.04+, Debian 12+, and modern managed-Python distros

- **New Tools Added**
  - `naabu` — Fast SYN/CONNECT port scanner (Go)
  - `httpx` — Multi-purpose HTTP toolkit (Go)
  - `subfinder` — Passive subdomain enumeration (Go)
  - `gowitness` — Web screenshot utility (Go)
  - `nuclei` — Template-based vulnerability scanner (Go, updated install method)
  - `netexec` — CrackMapExec successor (pip)
  - `volatility3` — Memory forensics framework v3 (pip)
  - `macchanger` — MAC address changer (apt)

- **Smart Verification**
  - System info panel (OS, kernel, architecture, Python, Go versions)
  - Per-tool status indicators (● installed / ○ missing) with version info
  - Percentage-based summary statistics

### Changed

- **`install.sh`** — Complete rewrite with dynamic JSON parsing, progress bars, multi-method install dispatcher, and summary reports
- **`update_tools.sh`** — Complete rewrite; dynamically updates apt, pip, go, git, snap, and metasploit tools from config
- **`verify_tools.sh`** — Complete rewrite; dynamic verification with visual status report
- **`remove_tools.sh`** — Complete rewrite; dynamic removal by category/tool/all with cleanup
- **`tools_config.json`** — Restructured with categories, install methods, binary names, version commands
- **`README.md`** — Modernized with badges, complete tool matrix, CLI documentation, custom tools guide
- **`config_backup.sh`** — Fixed cron schedule expressions (was missing minute field)

### Fixed

- **`install.sh`**: Fixed `curl curl` (duplicate keyword) in Metasploit install command
- **`install.sh`**: Fixed hardcoded tool array that couldn't be extended without editing shell
- **`update_tools.sh`**: Replaced deprecated `go get -u all` with modern `go install`
- **`config_backup.sh`**: Added `-pbkdf2` flag to `openssl enc` to fix deprecation warnings
- **`config_backup.sh`**: Fixed cron time expressions (missing minute field: `$time * * *` → `0 $time * * *`)
- **`verify_tools.sh`**: Fixed broken burpsuite version check path
- **`verify_tools.sh`**: Fixed volatility binary name (`vol.py` → `vol`)

### Removed

- Removed fake/non-existent GitHub repositories (phishbot, phishcatch, phishdetect, phishmonger, phishstats, phishviz, phishwatch, phishx, phishy, phishz)
- Removed deprecated `crackmapexec` (replaced by `netexec`)
- Removed deprecated `volatility` v2 references (replaced by `volatility3`)

## [1.2.0] - 2024-04-28

### Added
- **Selective Backup System**
  - Category-based backup selection
  - Individual tool backup support
  - Custom backup patterns
  - Backup exclusion lists

- **Backup Management**
  - Configurable retention policies (daily/weekly/monthly)
  - Automatic cleanup of old backups
  - Backup size monitoring
  - Storage quota management

- **Security Enhancements**
  - SHA-256 integrity verification for all backups
  - Automatic checksum generation and validation
  - Secure key rotation mechanism
  - Enhanced permission management

- **System Verification**
  - Pre-operation system checks
  - Disk space verification
  - Permission validation
  - Dependency verification

- **New Tool Support**
  - Network Tools:
    - masscan: High-speed port scanner
    - tcpdump: Advanced packet analysis
  - Web Security:
    - nikto: Web server scanner
    - wpscan: WordPress vulnerability scanner
  - Wireless:
    - reaver: WPS PIN recovery
    - wifite: Automated wireless attacks
  - Password:
    - hydra: Network authentication cracker
  - Forensics:
    - sleuthkit: Digital forensics toolkit
  - OSINT:
    - amass: Attack surface mapping

- **Documentation**
  - Detailed troubleshooting guides
  - API documentation
  - Security best practices
  - Performance optimization tips

### Changed
- **Encryption System**
  - Upgraded to OpenSSL 3.0
  - Improved key storage mechanism
  - Enhanced key rotation process
  - Added key backup functionality

- **Documentation**
  - Restructured README.md
  - Added tool-specific guides
  - Enhanced installation instructions
  - Improved troubleshooting section

- **Configuration**
  - Updated tool versions in tools_config.json
  - Added dependency resolution
  - Enhanced configuration validation
  - Improved error reporting

- **Installation Process**
  - Streamlined package installation
  - Added parallel installation support
  - Enhanced progress reporting
  - Improved error recovery

- **Cross-Platform Support**
  - Enhanced Windows compatibility
  - Improved macOS support
  - Added ARM architecture support
  - Better system detection

### Fixed
- **Backup System**
  - Fixed permission issues during restoration
  - Resolved backup corruption on network errors
  - Fixed incremental backup synchronization
  - Addressed backup verification failures

- **Scheduling**
  - Resolved Windows task scheduler conflicts
  - Fixed timezone handling issues
  - Addressed daylight saving time problems
  - Fixed schedule persistence issues

- **Security**
  - Fixed encryption key generation on macOS
  - Addressed permission escalation vulnerabilities
  - Resolved temporary file cleanup issues
  - Fixed log file permission problems

- **General**
  - Fixed memory leaks in backup process
  - Addressed race conditions in parallel operations
  - Resolved file handle leaks
  - Fixed various minor bugs and improvements

## [1.1.0] - 2024-04-15

### Added
- **Backup Automation**
  - Cron-based scheduling system
  - Email notifications
  - Backup status reporting
  - Automated cleanup

- **Cross-Platform Support**
  - Windows task scheduler integration
  - macOS launchd support
  - Linux systemd integration
  - Platform-specific optimizations

- **Logging System**
  - Structured JSON logging
  - Log rotation
  - Error tracking
  - Performance metrics

- **Backup Features**
  - LZMA compression
  - Delta backup support
  - Backup verification
  - Progress tracking

- **Configuration**
  - JSON schema validation
  - Configuration migration
  - Environment variable support
  - Default value management

### Changed
- **Installation**
  - Parallel package installation
  - Dependency resolution
  - Progress tracking
  - Error handling

- **Security**
  - Enhanced encryption
  - Key management
  - Access control
  - Audit logging

- **Documentation**
  - API documentation
  - User guides
  - Troubleshooting
  - Examples

- **Performance**
  - Backup optimization
  - Resource management
  - Cache implementation
  - Parallel processing

### Fixed
- **Installation**
  - macOS package manager issues
  - Windows path handling
  - Linux permission problems
  - Dependency conflicts

- **Backup**
  - Windows scheduling
  - File locking issues
  - Network timeouts
  - Storage errors

- **General**
  - Memory leaks
  - Race conditions
  - Error handling
  - Logging issues

## [1.0.0] - 2024-04-01

### Added
- **Core Features**
  - Basic installation system
  - Tool verification
  - Configuration management
  - Error handling

- **Security Tools**
  - Network analysis tools
  - Web security tools
  - Wireless tools
  - Password tools

- **Backup System**
  - Basic backup/restore
  - Configuration storage
  - Simple encryption
  - Basic logging

- **Platform Support**
  - Linux compatibility
  - Basic Windows support
  - Initial macOS support
  - Cross-platform features

[1.2.0]: https://github.com/whitehathackerpr/cybersec-tools-installer/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/whitehathackerpr/cybersec-tools-installer/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/whitehathackerpr/cybersec-tools-installer/releases/tag/v1.0.0 