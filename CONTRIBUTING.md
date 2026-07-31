# Contributing to CyberSec OS

## Development setup

1. Install Rust (stable), Python 3.9+, Git.
2. `python platform/scripts/migrate_catalog.py`
3. `cargo build -p cybersec`
4. `cargo test -p cybersec-core`
5. `cargo run -p cybersec -- doctor`

## Project layout

See `platform/docs/architecture.md`.

## Pull requests

- Add/adjust plugins via `plugin.json` (or regenerate from `tools_config.json`).
- Include tests for core logic when changing install/workflow/AI behavior.
- Do not commit secrets or `__pycache__`.
