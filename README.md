# CyberSec OS

```
 ============================================================
   ______      __              _____            ____  _____
  / ____/_  __/ /_  ___  _____/ ___/___  _____/ __ \/ ___/
 / /   / / / / __ \/ _ \/ ___/\__ \/ _ \/ ___/ / / /\__ \
/ /___/ /_/ / /_/ /  __/ /   ___/ /  __/ /__/ /_/ /___/ /
\____/\__, /_.___/\___/_/   /____/\___/\___/\____//____/
     /____/   OS  --  authorized operator toolkit
 ============================================================
```

**Your daily-driver security toolkit platform** — install, update, launch, and orchestrate tools on the OS you already use. Not another Kali installer.

Operator console vibes: phosphor CLI (`cybersec doctor` / `list`) + desktop shell under `platform/desktop`.

![version](https://img.shields.io/badge/version-0.1.0-blue)
![platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-green)
![license](https://img.shields.io/badge/license-MIT-orange)

## What it is

CyberSec OS is a cross-platform, plugin-first platform: a Rust core, SQLite install ownership, signed `plugin.json` contracts, Docker when you need isolation, and workflows for repeatable engagement steps. The legacy Bash suite remains as `cybersec-legacy` during migration.

**One sentence:** a trustworthy toolkit OS for authorized testing — reversible installs, adapters for apt/brew/winget/pip/go/git/Docker, and shared CLI + desktop.

## Why not X?

| Approach | Best for | CyberSec OS difference |
|---|---|---|
| **Kali / BlackArch** | Full pentest distro / huge repos | Keep your host OS; curated plugins + ownership, not metapackages |
| **PTF** | Linux modular git installs | Cross-platform adapters, signing, SQLite ownership, workflows, desktop |
| **Katoolin** | Adding Kali repos to Ubuntu | We never break your host with foreign repos; Docker or managed installs instead |
| **Fat Kali Docker** | Disposable containers | Lifecycle on the host *plus* optional Docker/Podman per plugin |

Full matrix: [platform/docs/comparison.md](platform/docs/comparison.md).

## Daily-driver profiles

Install a curated pack instead of “everything”:

```bash
cybersec install --profile recon      # recon / enumeration core
cybersec install --profile web        # web app testing core
cybersec install --profile password   # cracking / hash helpers
cybersec install --profile forensics  # DFIR essentials
cybersec install --profile daily      # first-party utils + recon starter
cybersec install --profile offensive  # AUTHORIZED ONLY — Metasploit/sqlmap/hydra/…
```

## One-command install

Installs Rust (if needed), builds the CLI, puts `cybersec` on your PATH, and syncs the plugin catalog. No sudo/admin required for the platform bootstrap.

**Linux / macOS:**

```bash
curl -fsSL https://raw.githubusercontent.com/whitehathackerpr/cybersec-tools-installer/main/scripts/install-cybersec.sh | bash
```

**Windows (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/whitehathackerpr/cybersec-tools-installer/main/scripts/install-cybersec.ps1 | iex
```

From a local clone:

```bash
./scripts/install-cybersec.sh          # Linux / macOS
.\scripts\install-cybersec.ps1         # Windows
```

Then (Linux / macOS — reload PATH in this shell if needed):

```bash
source ~/.bashrc    # bash — zsh: source ~/.zshrc
cybersec doctor
cybersec list
cybersec install --profile daily
cybersec launch cybersec-recon -- --help
cybersec workflow run recon-basic --var target=example.com --dry-run
```

Windows: open a **new** terminal so user PATH picks up the CLI, then run the same `cybersec doctor` / `list` / `install` commands.

PATH details: [Getting Started](https://whitehathackerpr.github.io/cybersec-tools-installer/getting-started#path-notes).

### Trust defaults

```bash
cybersec plugin keygen                 # local signing keystore
cybersec plugin verify cybersec-recon  # verify first-party signature
# Enforce signatures on install:
#   export CYBERSEC_REQUIRE_SIGNATURE=1
cybersec backup create --password '…'  # encrypted platform backup
```

## Quick start (developers)

```bash
# Prerequisites: Rust stable, Python 3.9+, Git
python platform/scripts/migrate_catalog.py
cargo build -p cybersec
cargo run -p cybersec -- doctor
cargo run -p cybersec -- list
cargo run -p cybersec -- search scanner
cargo run -p cybersec -- install --tool cybersec-recon
cargo run -p cybersec -- launch cybersec-recon -- --help
```

### Desktop (Tauri)

```bash
cd platform/desktop
pnpm install
pnpm tauri dev
```

### Common commands

| Command | Purpose |
|---|---|
| `cybersec install --tool <id>` | Install a plugin |
| `cybersec install --profile <name>` | Install a daily-driver pack |
| `cybersec install --category web` | Install a category |
| `cybersec update --tool <id>` | Update |
| `cybersec remove --tool <id>` | Remove (managed installs only) |
| `cybersec verify` | Verify status |
| `cybersec search <query>` | Search catalog |
| `cybersec workflow list` | Bundled + saved workflows |
| `cybersec workflow run <name>` | Run by name or path |
| `cybersec workflow run web-audit --var target=https://…` | First-party web assessment |
| `cybersec launch cybersec-webscan -- https://… --i-am-authorized` | Modular web vuln/misconfig scan |
| `cybersec launch hydra --i-am-authorized -- …` | Offensive catalog tool (gated) |
| `cybersec workflow run offensive-web --i-am-authorized --var target=…` | Authorized offensive web workflow |
| `cybersec ai chat "..."` | AI assistant |
| `cybersec report generate --title T --summary S` | Create a report |
| `cybersec marketplace search <q>` | Local marketplace |
| `cybersec legacy -- help` | Bash compatibility shim |

## Layout

```
platform/
  core/          # Rust core library
  cli/           # cybersec binary
  plugins/       # catalog + first-party + profiles
  sdk/python/    # Plugin SDK
  desktop/       # Tauri + React shell
  database/      # SQLite migrations
  docker/        # Container profiles
  docs/          # Architecture & guides
  marketplace/   # Local marketplace index
  workflows/     # Workflow templates
  ai/            # Agent documentation
```

## Contributing

Open a pull request against `main` — direct pushes, force pushes, and deleting `main` are blocked by repository rulesets. Required CI must pass before merge.

Community standards: [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SUPPORT.md](SUPPORT.md) · [GOVERNANCE.md](GOVERNANCE.md) · [SECURITY.md](SECURITY.md)

## Documentation

- **Docs site (polished UI):** [whitehathackerpr.github.io/cybersec-tools-installer](https://whitehathackerpr.github.io/cybersec-tools-installer/)
- **GitHub Wiki (native copy):** [Wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki)
- **In-repo specs:** [`platform/docs/`](platform/docs/)

| Topic | Docs site | Wiki | Specs |
|---|---|---|---|
| Getting started | [site](https://whitehathackerpr.github.io/cybersec-tools-installer/getting-started) | [wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/Getting-Started) | [README](README.md) |
| Architecture | [site](https://whitehathackerpr.github.io/cybersec-tools-installer/architecture) | [wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/Architecture) | [architecture.md](platform/docs/architecture.md) |
| Custom tools | [site](https://whitehathackerpr.github.io/cybersec-tools-installer/custom-tools) | [wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/Custom-Tools) | [custom-tools.md](platform/docs/custom-tools.md) |
| Responsible use | [site](https://whitehathackerpr.github.io/cybersec-tools-installer/responsible-use) | [wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/Responsible-Use) | [responsible-use.md](platform/docs/responsible-use.md) |
| Workflows | [site](https://whitehathackerpr.github.io/cybersec-tools-installer/workflows) | [wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/Workflows) | [workflows.md](platform/docs/workflows.md) |
| Tool catalog | [site](https://whitehathackerpr.github.io/cybersec-tools-installer/tool-catalog) | [wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/Tool-Catalog) | catalog plugins |
| Signing | [site](https://whitehathackerpr.github.io/cybersec-tools-installer/signing) | [wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/Signing) | [signing.md](platform/docs/signing.md) |
| Docker | [site](https://whitehathackerpr.github.io/cybersec-tools-installer/docker) | [wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/Docker) | [docker.md](platform/docs/docker.md) |
| Security | [site](https://whitehathackerpr.github.io/cybersec-tools-installer/security) | [wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/Security) | [SECURITY.md](SECURITY.md) |

## Legacy installer

The previous Bash suite (`install.sh`, `update_tools.sh`, …) still works via `./cybersec-legacy`. Prefer `scripts/install-cybersec.sh` / the Rust CLI for new work. Root `install.sh` is the old apt-based tool bulk installer, not the platform bootstrap.

## Disclaimer

For educational and **authorized** security testing only. Use only on systems you own or have explicit permission to test.

**Unauthorized hacking is illegal.** CyberSec OS is dual-use: it can install and launch powerful offensive tools (Metasploit, Hydra, sqlmap, …). Those launches require `--i-am-authorized` (or `CYBERSEC_I_AM_AUTHORIZED=1`). You are responsible for lawful use. See [platform/docs/responsible-use.md](platform/docs/responsible-use.md) and [SECURITY.md](SECURITY.md).

## License

MIT — see [LICENSE](LICENSE).
