# Desktop

The CyberSec OS desktop shell is a **Tauri + React** app under [`platform/desktop`](https://github.com/whitehathackerpr/cybersec-tools-installer/tree/main/platform/desktop). It shares the same Rust core as the CLI for install, launch, and workflow orchestration.

## Develop locally

```bash
cd platform/desktop
pnpm install
pnpm tauri dev
```

Prerequisites: Rust stable, Node/pnpm, and platform-specific Tauri dependencies.

## Relationship to the CLI

Operator console vibes: phosphor CLI (`cybersec doctor` / `list`) plus the desktop shell. Prefer the CLI for scripting and CI; use the desktop UI for interactive browsing of plugins, profiles, and workflows.

## Related

- [Getting Started](/getting-started)
- [Architecture](/architecture)
- [CLI Reference](/cli)
