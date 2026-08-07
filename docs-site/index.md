---
layout: home
---

<HomeHero />

<div class="reveal home-section">

## Install

<div class="term-panel">
<div class="term-panel__bar"><span class="term-panel__dot"></span><span class="term-panel__dot"></span><span class="term-panel__dot"></span><span class="term-panel__title">bootstrap</span></div>

**Linux / macOS**

```bash
curl -fsSL https://raw.githubusercontent.com/whitehathackerpr/cybersec-tools-installer/main/scripts/install-cybersec.sh | bash
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/whitehathackerpr/cybersec-tools-installer/main/scripts/install-cybersec.ps1 | iex
```

Then open a **new** terminal on Windows, or on Linux/macOS reload PATH:

```bash
source ~/.bashrc    # bash — zsh: source ~/.zshrc
cybersec doctor
cybersec list
cybersec install --profile daily
```

More: [Getting Started — PATH notes](/getting-started#path-notes).

</div>

</div>

<div class="reveal home-section">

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

<div class="reveal home-section">

## Paths

<ul class="path-list">
  <li><a href="./getting-started"><span class="path-list__cmd">first-hour</span><span class="path-list__dest">Getting Started · Doctor</span></a></li>
  <li><a href="./cli"><span class="path-list__cmd">day-to-day</span><span class="path-list__dest">CLI · Profiles · Workflows</span></a></li>
  <li><a href="./tool-catalog"><span class="path-list__cmd">catalog</span><span class="path-list__dest">Tool Catalog</span></a></li>
  <li><a href="./architecture"><span class="path-list__cmd">build</span><span class="path-list__dest">Architecture · Plugin Guide</span></a></li>
  <li><a href="./responsible-use"><span class="path-list__cmd">policy</span><span class="path-list__dest">Responsible Use</span></a></li>
</ul>

Docs site = polished UI · [Wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki) = GitHub-native · `platform/docs` = specs.

</div>
