# OSS Contribution Track (CyberSec OS–aligned)

## Batch 1 (2026-08-08) — 4 repos

| Priority | Repo | Work | PR |
|---|---|---|---|
| 1 | [clap-rs/clap](https://github.com/clap-rs/clap) | [#4904](https://github.com/clap-rs/clap/issues/4904) docs: `default_value_if` + SetTrue | [#6470](https://github.com/clap-rs/clap/pull/6470) |
| 2 | [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) | OWASP.Amass 4.2.0 → 5.1.1 | [#413925](https://github.com/microsoft/winget-pkgs/pull/413925) |
| 3 | [vuejs/vitepress](https://github.com/vuejs/vitepress) | [#1515](https://github.com/vuejs/vitepress/issues/1515) clarify `useData()` | [#5355](https://github.com/vuejs/vitepress/pull/5355) |
| 4 | [projectdiscovery/nuclei-templates](https://github.com/projectdiscovery/nuclei-templates) | [#16782](https://github.com/projectdiscovery/nuclei-templates/issues/16782) CVE-2025-29927 WAF FP | [#16789](https://github.com/projectdiscovery/nuclei-templates/pull/16789) |

## Batch 2 (2026-08-08) — 11 repos (total 15 distinct)

| # | Repo | Work | PR |
|---|---|---|---|
| 5 | [cli/cli](https://github.com/cli/cli) | [#13764](https://github.com/cli/cli/issues/13764) PowerShell multiline `--body-file` | [#14105](https://github.com/cli/cli/pull/14105) |
| 6 | [tauri-apps/tauri-docs](https://github.com/tauri-apps/tauri-docs) | [tauri#15028](https://github.com/tauri-apps/tauri/issues/15028) updater signing env vars | [#4046](https://github.com/tauri-apps/tauri-docs/pull/4046) |
| 7 | [rust-lang/rustup](https://github.com/rust-lang/rustup) | [#3059](https://github.com/rust-lang/rustup/issues/3059) / [#2880](https://github.com/rust-lang/rustup/issues/2880) Windows VS + toolchain.toml | [#4999](https://github.com/rust-lang/rustup/pull/4999) |
| 8 | [dtolnay/thiserror](https://github.com/dtolnay/thiserror) | [#439](https://github.com/dtolnay/thiserror/issues/439) compiling opaque-error docs example | [#453](https://github.com/dtolnay/thiserror/pull/453) |
| 9 | [rusqlite/rusqlite](https://github.com/rusqlite/rusqlite) | [#1559](https://github.com/rusqlite/rusqlite/issues/1559) optional features on docs.rs | [#1884](https://github.com/rusqlite/rusqlite/pull/1884) |
| 10 | [owasp-amass/amass](https://github.com/owasp-amass/amass) | [#968](https://github.com/owasp-amass/amass/issues/968) README vs v5 CLI | [#1136](https://github.com/owasp-amass/amass/pull/1136) |
| 11 | [sigstore/cosign](https://github.com/sigstore/cosign) | [#4831](https://github.com/sigstore/cosign/issues/4831) `--signing-config` + new bundle format | [#5049](https://github.com/sigstore/cosign/pull/5049) |
| 12 | [projectdiscovery/httpx](https://github.com/projectdiscovery/httpx) | Windows `go install` PATH note | [#2551](https://github.com/projectdiscovery/httpx/pull/2551) |
| 13 | [ffuf/ffuf](https://github.com/ffuf/ffuf) | Windows winget PATH / new terminal | [#929](https://github.com/ffuf/ffuf/pull/929) |
| 14 | [OJ/gobuster](https://github.com/OJ/gobuster) | Windows PATH + Homebrew install | [#659](https://github.com/OJ/gobuster/pull/659) |
| 15 | [sharkdp/fd](https://github.com/sharkdp/fd) | Windows package-manager PATH note | [#2092](https://github.com/sharkdp/fd/pull/2092) |

Notes:
- Trivy [#1091](https://github.com/aquasecurity/trivy/issues/1091) (`--color`) already had open PR #10770 — skipped.
- Trivy [#10976](https://github.com/aquasecurity/trivy/issues/10976) already had open PRs — skipped.
- Nuclei MCP tools/list template already had PR #16736 — skipped; shipped a false-positive fix instead.
- Homebrew/homebrew-core formula bumps skipped this batch (target tools already at latest tags); used gobuster/fd docs wedges instead.

Write-up: [OSS_UPSTREAM_WRITEUP.md](./OSS_UPSTREAM_WRITEUP.md).
