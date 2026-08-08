# How I’m building a name in security OSS

I ship [CyberSec OS](https://github.com/whitehathackerpr/cybersec-tools-installer) — an authorized operator toolkit for installing and orchestrating security tools on the OS you already use. To get better (and more visible), I’m contributing to the popular projects that stack overlaps with: Rust CLIs, Windows package manifests, docs frameworks, and authorized scanning templates.

## Strategy

1. **Use the tool first** — contribute friction you actually hit.
2. **Start small, merge often** — docs fixes and package updates beat giant unread PRs.
3. **Stay in authorized lanes** — defensive tooling, false-positive reduction, packaging. No malware theater.
4. **One concern per PR** — green CI, tight description, respond to review.
5. **Human attribution** — commits as `whitehathackerpr`; no AI co-author trailers on upstream work.

## Progress

| Batch | Distinct repos (cumulative) | Focus |
|---|---|---|
| 1 | 4 | clap, winget Amass, VitePress, nuclei-templates FP |
| 2 | 15 | gh/Tauri/rustup/Rust crates, Amass/cosign, recon CLIs |
| 3 | **60** | Issue-linked docs + Windows install/PATH across PD, Anchore, Trivy, Charm, Rust crates |

Full URL table: [OSS_CONTRIBUTION_TRACK.md](./OSS_CONTRIBUTION_TRACK.md).

## What’s next

- Land review feedback; prefer merges over opening more PATH-only notes in the same night.
- Later nights toward **190+** distinct repos: prioritize open issues (docs/bugs/packaging) over install-note templates.
- Keep CyberSec OS docs + releases visible so the profile shows *builder + contributor*.
