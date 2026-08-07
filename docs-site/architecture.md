# CyberSec OS Architecture

Cross-platform, plugin-first **daily-driver platform**. Phase 0 core is Rust with a hexagonal / microkernel design.

## Positioning

Clients share one core: install adapters, plugin registry, signing, workflows, backup, and reporting. Goal: trustworthy tool lifecycle on the user’s OS — not a security distro and not host-breaking repo scripts. See [Comparison](/comparison).

## Crates

| Crate | Path | Role |
|---|---|---|
| `cybersec-core` | `platform/core` | Domain services, install engine, plugins, SQLite, AI, workflows, reporting |
| `cybersec` | `platform/cli` | CLI front-end (`clap`) |

## Layers

```mermaid
flowchart TB
  subgraph clients [Clients]
    CLI[CLI]
    Desktop[Desktop Tauri]
    API[Local API later]
  end
  subgraph app [Application]
    Platform[Platform orchestrator]
  end
  subgraph domain [Domain]
    Manifests[plugin.json]
    Installs[Installations]
    WF[Workflows]
    Reports[Reports]
    Profiles[Profiles]
  end
  subgraph adapters [Adapters]
    apt
    brew
    winget
    pip
    go
    git
    binary
    docker
  end
  clients --> Platform
  Platform --> domain
  Platform --> adapters
```

1. **Clients** — CLI, Desktop/Tauri, Local API (later)
2. **Application services** — registry + install engine + DB + signer
3. **Domain** — manifests, installations, workflows, reports, profiles
4. **Adapters** — apt / brew / winget / pip / go / git / binary / python / docker

## Data paths

| OS | SQLite / data dir |
|---|---|
| Linux | `~/.local/share/cybersec-os/cybersec.db` |
| macOS | `~/Library/Application Support/cybersec-os/cybersec.db` |
| Windows | `%APPDATA%\cybersec-os\cybersec.db` |

## Plugins & profiles

Every tool is a plugin with `plugin.json`.

- Catalog: `platform/plugins/catalog/`
- First-party: `platform/plugins/first-party/`
- Profiles: `platform/plugins/profiles/` (`recon`, `web`, `password`, `forensics`, `daily`, `offensive`)

## Trust model

- No `eval` of remote shell from manifests
- Optional SHA-256 for binary downloads
- Local HMAC signing; optional `CYBERSEC_REQUIRE_SIGNATURE`
- Install ownership in SQLite for safe removal
- Encrypted backup / restore
- Docker/Podman as isolation fallback (not Kali repos on the host)

`cybersec doctor` surfaces these checks — [Doctor](/doctor).
