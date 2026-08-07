# How I’m building a name in security OSS

I ship [CyberSec OS](https://github.com/whitehathackerpr/cybersec-tools-installer) — an authorized operator toolkit for installing and orchestrating security tools on the OS you already use. To get better (and more visible), I’m contributing to the popular projects that stack overlaps with: Rust CLIs, Windows package manifests, docs frameworks, and authorized scanning templates.

## Strategy

1. **Use the tool first** — contribute friction you actually hit.
2. **Start small, merge often** — docs fixes and package updates beat giant unread PRs.
3. **Stay in authorized lanes** — defensive tooling, false-positive reduction, packaging. No malware theater.
4. **One concern per PR** — green CI, tight description, respond to review.

## Batch 1

| Upstream | Why it fits CyberSec OS | PR |
|---|---|---|
| winget-pkgs | Amass is in our recon path; winget adapter story | [microsoft/winget-pkgs#413925](https://github.com/microsoft/winget-pkgs/pull/413925) |
| clap | Our CLI is Rust / clap-shaped | [clap-rs/clap#6470](https://github.com/clap-rs/clap/pull/6470) |
| VitePress | We run the project docs site on it | [vuejs/vitepress#5355](https://github.com/vuejs/vitepress/pull/5355) |
| nuclei-templates | Authorized scanning quality (fewer WAF FPs) | [projectdiscovery/nuclei-templates#16789](https://github.com/projectdiscovery/nuclei-templates/pull/16789) |

## Batch 2 (11 more → 15 distinct repos)

| Upstream | Why it fits CyberSec OS | PR |
|---|---|---|
| GitHub CLI | Daily Windows operator workflow (`gh` + PowerShell) | [cli/cli#14105](https://github.com/cli/cli/pull/14105) |
| Tauri docs | Desktop shell / updater signing | [tauri-apps/tauri-docs#4046](https://github.com/tauri-apps/tauri-docs/pull/4046) |
| rustup | Installer DNA (Windows MSVC + toolchain files) | [rust-lang/rustup#4999](https://github.com/rust-lang/rustup/pull/4999) |
| thiserror | Core Rust error ergonomics | [dtolnay/thiserror#453](https://github.com/dtolnay/thiserror/pull/453) |
| rusqlite | SQLite ownership in core | [rusqlite/rusqlite#1884](https://github.com/rusqlite/rusqlite/pull/1884) |
| Amass | Recon catalog tool (after winget bump) | [owasp-amass/amass#1136](https://github.com/owasp-amass/amass/pull/1136) |
| cosign | Plugin / artifact signing story | [sigstore/cosign#5049](https://github.com/sigstore/cosign/pull/5049) |
| httpx | Recon profile adjacency | [projectdiscovery/httpx#2551](https://github.com/projectdiscovery/httpx/pull/2551) |
| ffuf | Catalog fuzzing tool (Windows PATH) | [ffuf/ffuf#929](https://github.com/ffuf/ffuf/pull/929) |
| gobuster | Catalog enum tool (Windows / Homebrew) | [OJ/gobuster#659](https://github.com/OJ/gobuster/pull/659) |
| fd | Fast find utility used in operator workflows | [sharkdp/fd#2092](https://github.com/sharkdp/fd/pull/2092) |

## What’s next

- Land review feedback on open PRs; prefer mergeable docs/packaging wedges.
- Keep CyberSec OS docs + releases visible so the profile shows *builder + contributor*.

Track file: [OSS_CONTRIBUTION_TRACK.md](./OSS_CONTRIBUTION_TRACK.md).
