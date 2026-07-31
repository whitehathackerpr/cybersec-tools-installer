# CyberSec OS Architecture

## Overview

CyberSec OS is a cross-platform, plugin-first cybersecurity platform. The Phase 0 core is implemented in Rust with a hexagonal / microkernel design.

## Crates

| Crate | Path | Role |
|---|---|---|
| `cybersec-core` | `platform/core` | Domain services, install engine, plugins, SQLite, AI, workflows, reporting |
| `cybersec` | `platform/cli` | CLI front-end (`clap`) |

## Layers

1. **Clients** — CLI (now), Desktop/Tauri (Phase 2), Local API (later)
2. **Application services** — `Platform` orchestrates registry + install engine + DB
3. **Domain** — plugin manifests, installations, workflows, reports
4. **Adapters** — apt / brew / winget / pip / go / git / binary / python / docker

## Data

SQLite database at the OS data directory:

- Linux: `~/.local/share/cybersec-os/cybersec.db`
- macOS: `~/Library/Application Support/cybersec-os/cybersec.db`
- Windows: `%APPDATA%\cybersec-os\cybersec.db` (via `dirs::data_dir`)

## Plugins

Every tool is a plugin with `plugin.json`. Catalog tools live under `platform/plugins/catalog/`. First-party Python utilities live under `platform/plugins/first-party/`.

## Security

- No `eval` of remote shell from manifests
- Optional SHA-256 verification for binary downloads
- Dev signing via `CYBERSEC_SIGNING_SECRET`
- Install ownership tracked in SQLite for safe removal
