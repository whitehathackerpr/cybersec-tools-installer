# How I’m building a name in security OSS

I ship [CyberSec OS](https://github.com/whitehathackerpr/cybersec-tools-installer) — an authorized operator toolkit for installing and orchestrating security tools on the OS you already use. To get better (and more visible), I’m contributing to the popular projects that stack overlaps with: Rust CLIs, Windows package manifests, docs frameworks, and authorized scanning templates.

## Strategy

1. **Use the tool first** — contribute friction you actually hit.
2. **Start small, merge often** — docs fixes and package updates beat giant unread PRs.
3. **Stay in authorized lanes** — defensive tooling, false-positive reduction, packaging. No malware theater.
4. **One concern per PR** — green CI, tight description, respond to review.

## First batch (opened)

| Upstream | Why it fits CyberSec OS | PR |
|---|---|---|
| winget-pkgs | Amass is in our recon path; winget adapter story | [microsoft/winget-pkgs#413925](https://github.com/microsoft/winget-pkgs/pull/413925) |
| clap | Our CLI is Rust / clap-shaped | [clap-rs/clap#6470](https://github.com/clap-rs/clap/pull/6470) |
| VitePress | We run the project docs site on it | [vuejs/vitepress#5355](https://github.com/vuejs/vitepress/pull/5355) |
| nuclei-templates | Authorized scanning quality (fewer WAF FPs) | [projectdiscovery/nuclei-templates#16789](https://github.com/projectdiscovery/nuclei-templates/pull/16789) |

## What’s next

- Land review feedback on the open PRs above.
- One Tauri docs or Windows repro contribution (desktop shell).
- Keep CyberSec OS docs + releases visible so the profile shows *builder + contributor*.

Track file: [OSS_CONTRIBUTION_TRACK.md](./OSS_CONTRIBUTION_TRACK.md).
