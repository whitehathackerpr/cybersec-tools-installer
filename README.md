# CyberSec OS

Cross-platform, plugin-first cybersecurity platform (evolved from CyberSec Tools Suite v3).

![version](https://img.shields.io/badge/version-0.1.0-blue)
![platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-green)
![license](https://img.shields.io/badge/license-MIT-orange)

## What it is

CyberSec OS installs, updates, launches, and orchestrates security tools through a Rust core, SQLite install manifest, and `plugin.json` contracts. The legacy Bash installer remains as `cybersec-legacy` during migration.

## Quick start

```bash
# Prerequisites: Rust stable, Python 3.9+, Git
python platform/scripts/migrate_catalog.py
cargo build -p cybersec
cargo run -p cybersec -- doctor
cargo run -p cybersec -- list
cargo run -p cybersec -- search scanner
cargo run -p cybersec -- install --tool cybersec-recon
cargo run -p cybersec -- launch cybersec-recon -- --help
```

### Common commands

| Command | Purpose |
|---|---|
| `cybersec install --tool <id>` | Install a plugin |
| `cybersec install --category web` | Install a category |
| `cybersec update --tool <id>` | Update |
| `cybersec remove --tool <id>` | Remove (managed installs only) |
| `cybersec verify` | Verify status |
| `cybersec search <query>` | Search catalog |
| `cybersec ai chat "..."` | AI assistant |
| `cybersec workflow example` | Sample workflow DAG |
| `cybersec report generate --title T --summary S` | Create a report |
| `cybersec marketplace search <q>` | Local marketplace |
| `cybersec legacy -- help` | Bash compatibility shim |

## Layout

```
platform/
  core/          # Rust core library
  cli/           # cybersec binary
  plugins/       # catalog + first-party plugins
  sdk/python/    # Plugin SDK
  desktop/       # Tauri + React shell
  database/      # SQLite migrations
  docker/        # Container profiles
  docs/          # Architecture & guides
  marketplace/   # Local marketplace index
  workflows/     # Workflow templates
  ai/            # Agent documentation
```

## Documentation

- [Architecture](platform/docs/architecture.md)
- [Migration](platform/docs/migration.md)
- [Plugin guide](platform/docs/plugin-guide.md)
- [Contributing](CONTRIBUTING.md)
- [Security](SECURITY.md)

## Legacy installer

The previous Bash suite (`install.sh`, `update_tools.sh`, …) still works via `./cybersec-legacy`. Prefer the Rust CLI for new work.

## Disclaimer

For educational and authorized security testing only. Use only on systems you own or have explicit permission to test.

## License

MIT — see [LICENSE](LICENSE).
