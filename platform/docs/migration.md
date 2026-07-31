# Migration Guide — Bash Installer → CyberSec OS

## Breaking changes

1. **Primary CLI is now the Rust binary** `cybersec` (crate `cybersec`).
2. The historical Bash orchestrator is renamed to **`cybersec-legacy`**.
3. Tools install into the **user data directory**, not only `/opt/cybersec-tools`.
4. Python venv lives under the platform data dir (`…/cybersec-os/venv`), not `/opt/cybersec-venv`.
5. Platform `bin/` shims are used instead of always writing to `/usr/local/bin`.
6. `install_script` / `pre_install` shell `eval` paths are **removed**. Script-based tools must become proper plugins (binary/docker/git).

## Compatibility

```bash
# New platform
cargo run -p cybersec -- doctor
cargo run -p cybersec -- install --tool nmap
cargo run -p cybersec -- list

# Legacy Bash suite (repo root)
./cybersec-legacy help
./cybersec-legacy install --tool nmap
```

On Windows, legacy requires Git Bash or WSL: `cybersec legacy -- help`.

## Catalog migration

```bash
python platform/scripts/migrate_catalog.py
```

This regenerates `platform/plugins/catalog/*/plugin.json` and copies custom tools into `platform/plugins/first-party/`.

## Timeline

Legacy Bash scripts remain for one minor release, then will be removed.
