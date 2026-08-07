# Migration Guide — Bash Installer → CyberSec OS

```mermaid
flowchart LR
  Legacy[cybersec-legacy Bash] --> Platform[cybersec Rust CLI]
  Config[tools_config.json] --> Migrate[migrate_catalog.py]
  Migrate --> Catalog[plugin.json catalog]
  Migrate --> FirstParty[first-party plugins]
```

## Breaking changes

1. Primary CLI is Rust binary `cybersec`.
2. Historical Bash orchestrator renamed to **`cybersec-legacy`**.
3. Tools install into the **user data directory**, not only `/opt/cybersec-tools`.
4. Python venv under platform data dir (`…/cybersec-os/venv`).
5. Platform `bin/` shims instead of always `/usr/local/bin`.
6. `install_script` / `pre_install` shell `eval` paths **removed** — use proper plugins.

## Compatibility

```bash
cybersec doctor
cybersec install --tool nmap
./cybersec-legacy help
./cybersec-legacy install --tool nmap
```

Windows legacy: Git Bash or WSL — `cybersec legacy -- help`.

## Catalog migration

```bash
python platform/scripts/migrate_catalog.py
```

Regenerates `platform/plugins/catalog/*/plugin.json` and copies custom tools into first-party.

## Timeline

Legacy Bash remains for one minor release, then removal. Prefer `scripts/install-cybersec.sh` / Rust CLI for new work.
