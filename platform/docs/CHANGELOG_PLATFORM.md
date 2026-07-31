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

- Desktop UI, marketplace remote registry, and full agent suite continue in later phases.
- Breaking path changes documented in `platform/docs/migration.md`.
