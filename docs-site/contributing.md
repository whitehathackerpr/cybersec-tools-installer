# Contributing to CyberSec OS

Thanks for contributing. By participating, you agree to the [Code of Conduct](https://github.com/whitehathackerpr/cybersec-tools-installer/blob/main/CODE_OF_CONDUCT.md) and our [Responsible Use](/responsible-use) policy.

## Community standards

| Doc | Purpose |
|---|---|
| [Code of Conduct](https://github.com/whitehathackerpr/cybersec-tools-installer/blob/main/CODE_OF_CONDUCT.md) | Expected behavior |
| [Support](/support) | How to get help |
| [Governance](https://github.com/whitehathackerpr/cybersec-tools-installer/blob/main/GOVERNANCE.md) | Maintainers & decisions |
| [Security](/security) | Vulnerability reporting |
| [Responsible Use](/responsible-use) | Authorized dual-use tooling |

## Development setup

1. Install Rust (stable), Python 3.9+, Git.
2. `python platform/scripts/migrate_catalog.py`
3. `cargo build -p cybersec`
4. `cargo test -p cybersec-core`
5. `pip install -e "platform/plugins/first-party/_lib[dev]"` then `pytest platform/plugins/first-party/_lib/tests -q`
6. `cargo run -p cybersec -- doctor`

## Project layout

See [Architecture](/architecture).

## Pull requests

- Open a PR against `main` (direct pushes are blocked by repository rulesets).
- Required CI must pass.
- Add/adjust plugins via `plugin.json` (or regenerate from `tools_config.json`).
- Include tests for core logic when changing install/workflow/AI/ethics behavior.
- Do not commit secrets or `__pycache__`.
- Do **not** remove `--i-am-authorized` gates or ship first-party malware/shell droppers.
- Use the PR template checklist.

## Issues

Use the GitHub issue templates (bug / feature). Security issues: private advisory per [Security](/security).

## Offensive / dual-use changes

Catalog wrappers and workflows that launch Metasploit, Hydra, sqlmap, etc. must:

1. Keep consent banners and hard authorization checks.
2. Document authorized-only use in the PR description.
3. Prefer `cybersec-scope` at the start of offensive workflows.

## Related

- [Plugin Guide](/plugin-guide)
- [Getting Started](/getting-started)
