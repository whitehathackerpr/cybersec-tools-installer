## [Unreleased] — Daily-driver platform push

### Added
- Positioning docs: daily-driver story, [comparison.md](comparison.md), trust model in SECURITY / architecture
- Install profiles: `daily`, `recon`, `web`, `password`, `forensics` (`cybersec install --profile`, `cybersec profiles`)
- Doctor trust checks (signature enforce, keystore, checksum policy, backup env, container engine)
- Workflow templates: `web-enum`, `ssl-audit`, `hash-crack-assist`; run by bundled name; `--report` hook
- First-party **Custom Tools Excellence**: shared `cybersec_tools` lib, 11 tools with JSON findings envelope, docs in [custom-tools.md](custom-tools.md)
- Workflows: `recon-to-report`, `url-triage`, `secrets-scan-repo`, `jwt-audit`
- CI: `first-party-tools` pytest goldens + offline CLI smoke
- Catalog curation script + `core` / `experimental` / `daily-driver` tags
- Desktop: Library / Workflows / Settings wired to cybersec-core IPC (AI/Reports/Marketplace stubs)
- CI: profile/workflow dry-run, backup smoke, catalog curate, optional desktop frontend build

### Changed
- Signature policy enforced via platform signer; binary checksum required when enforce env set
- Official first-party signing via `plugin sign --official`

## [0.1.0] - 2026-07-31

### Added — CyberSec OS platform foundation

- Rust workspace (`cybersec-core`, `cybersec` CLI)
- Cross-platform install adapters: apt, brew, winget, pip, go, git, binary, python, docker
- SQLite metadata DB with install ownership / audit log
- Plugin system with `plugin.json` schema and catalog migrator
- First-party Python utilities as plugins
- AI core (offline + optional provider), workflow engine, reporting
- Tauri + React desktop shell scaffold
- Python plugin SDK
- GitHub Actions CI matrix (Linux/macOS/Windows)
- Legacy Bash entrypoint renamed to `cybersec-legacy`

### Notes

- Remote marketplace, team/Postgres, and full agent suite remain later phases.
- Breaking path changes documented in `platform/docs/migration.md`.
