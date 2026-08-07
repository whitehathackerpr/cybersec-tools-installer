---
layout: home
---

<div class="hero-brand">CyberSec OS</div>

<p class="hero-lead">
  Authorized operator toolkit — install, update, launch, and orchestrate security tools on Linux, macOS, and Windows. Not another Kali installer.
</p>

<div class="hero-actions">
  <a class="primary" href="./getting-started">Get started</a>
  <a href="./responsible-use">Responsible use</a>
  <a href="https://github.com/whitehathackerpr/cybersec-tools-installer/wiki">GitHub Wiki</a>
</div>

<div class="reveal" style="margin-top: 3rem">

## Install

**Linux / macOS**

```bash
curl -fsSL https://raw.githubusercontent.com/whitehathackerpr/cybersec-tools-installer/main/scripts/install-cybersec.sh | bash
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/whitehathackerpr/cybersec-tools-installer/main/scripts/install-cybersec.ps1 | iex
```

```bash
cybersec doctor
cybersec install --profile daily
```

</div>

<div class="reveal">

## Platform map

```mermaid
flowchart LR
  CLI[cybersec CLI] --> Core[cybersec-core]
  Desktop[Tauri Desktop] --> Core
  Core --> Registry[Plugin registry]
  Core --> Engine[Install engine]
  Core --> DB[(SQLite ownership)]
  Engine --> Adapters[apt brew winget pip go git docker]
  Registry --> Plugins[Catalog + first-party]
```

</div>

<div class="reveal">

## Where to go next

| Path | Guide |
|---|---|
| First hour | [Getting Started](./getting-started) · [Doctor](./doctor) |
| Day-to-day | [CLI](./cli) · [Profiles](./profiles) · [Workflows](./workflows) |
| Catalog | [Tool Catalog](./tool-catalog) |
| Build plugins | [Architecture](./architecture) · [Plugin Guide](./plugin-guide) |
| Policy | [Responsible Use](./responsible-use) |

Docs site = polished UI · [Wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki) = GitHub-native · `platform/docs` = specs.

</div>
