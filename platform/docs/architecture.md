# CyberSec OS Architecture

## Overview

CyberSec OS is a cross-platform, plugin-first cybersecurity **daily-driver platform**. The Phase 0 core is implemented in Rust with a hexagonal / microkernel design.

## Positioning

Clients share one core: install adapters, plugin registry, signing, workflows, backup, and reporting. The product goal is trustworthy tool lifecycle on the user’s OS — not a security distro and not host-breaking repo scripts. See [comparison.md](comparison.md).

## Crates

| Crate | Path | Role |
|---|---|---|
| `cybersec-core` | `platform/core` | Domain services, install engine, plugins, SQLite, AI, workflows, reporting |
| `cybersec` | `platform/cli` | CLI front-end (`clap`) |

## Layers

1. **Clients** — CLI (now), Desktop/Tauri (Phase 2), Local API (later)
2. **Application services** — `Platform` orchestrates registry + install engine + DB + signer
3. **Domain** — plugin manifests, installations, workflows, reports, profiles
4. **Adapters** — apt / brew / winget / pip / go / git / binary / python / docker

## Data

SQLite database at the OS data directory:

- Linux: `~/.local/share/cybersec-os/cybersec.db`
- macOS: `~/Library/Application Support/cybersec-os/cybersec.db`
- Windows: `%APPDATA%\cybersec-os\cybersec.db` (via `dirs::data_dir`)

## Plugins & profiles

Every tool is a plugin with `plugin.json`. Catalog tools live under `platform/plugins/catalog/`. First-party Python utilities live under `platform/plugins/first-party/`. Curated daily-driver packs live under `platform/plugins/profiles/` (`recon`, `web`, `password`, `forensics`, `daily`).

## Trust model

- No `eval` of remote shell from manifests
- Optional SHA-256 verification for binary downloads
- Local HMAC signing keystore; optional `CYBERSEC_REQUIRE_SIGNATURE`
- Install ownership tracked in SQLite for safe removal
- Encrypted backup / restore of managed state
- Docker/Podman as isolation fallback (not Kali repos on the host)

`cybersec doctor` reports runtimes, package managers, signature enforce mode, keystore presence, container engine, and backup password env.
