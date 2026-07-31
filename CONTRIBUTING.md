# Contributing to CyberSec OS

Thanks for contributing. By participating, you agree to the [Code of Conduct](CODE_OF_CONDUCT.md) and our [responsible-use](platform/docs/responsible-use.md) policy.

## Community standards

| Doc | Purpose |
|---|---|
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Expected behavior |
| [SUPPORT.md](SUPPORT.md) | How to get help |
| [GOVERNANCE.md](GOVERNANCE.md) | Maintainers & decisions |
| [SECURITY.md](SECURITY.md) | Vulnerability reporting |
| [responsible-use.md](platform/docs/responsible-use.md) | Authorized dual-use tooling |

## Development setup

1. Install Rust (stable), Python 3.9+, Git.
2. `python platform/scripts/migrate_catalog.py`
3. `cargo build -p cybersec`
4. `cargo test -p cybersec-core`
5. `pip install -e "platform/plugins/first-party/_lib[dev]"` then `pytest platform/plugins/first-party/_lib/tests -q`
6. `cargo run -p cybersec -- doctor`

## Project layout

See [`platform/docs/architecture.md`](platform/docs/architecture.md).

## Pull requests

- Open a PR against `main` (direct pushes are blocked by repository rulesets).
- Required CI must pass.
- Add/adjust plugins via `plugin.json` (or regenerate from `tools_config.json`).
- Include tests for core logic when changing install/workflow/AI/ethics behavior.
- Do not commit secrets or `__pycache__`.
- Do **not** remove `--i-am-authorized` gates or ship first-party malware/shell droppers.
- Use the PR template checklist.

## Issues

Use the GitHub issue templates (bug / feature). Security issues: private advisory per [SECURITY.md](SECURITY.md).

## Offensive / dual-use changes

Catalog wrappers and workflows that launch Metasploit, Hydra, sqlmap, etc. must:

1. Keep consent banners and hard authorization checks.
2. Document authorized-only use in the PR description.
3. Prefer `cybersec-scope` at the start of offensive workflows.
