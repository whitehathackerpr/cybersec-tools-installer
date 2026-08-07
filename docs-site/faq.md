# FAQ

## Is this another Kali installer?

No. CyberSec OS keeps your host OS and manages curated plugins with ownership tracking, optional signatures, workflows, and desktop. Comparison: [Comparison](/comparison).

## Do I need root / admin?

Platform bootstrap does not require sudo/admin. Individual catalog tools may need elevated package managers depending on the adapter.

## Install succeeded but `cybersec: command not found`?

PATH was updated in your rc file, but the current shell has not loaded it yet:

```bash
source ~/.bashrc
cybersec doctor
```

On zsh use `source ~/.zshrc`, or open a new shell. Details: [Getting Started — PATH notes](/getting-started#path-notes).

## Where is data stored?

SQLite and managed state under the OS data directory:

- Linux: `~/.local/share/cybersec-os/`
- macOS: `~/Library/Application Support/cybersec-os/`
- Windows: `%APPDATA%\cybersec-os\`

See [Architecture](/architecture).

## What is `--i-am-authorized`?

A consent gate for offensive-tagged plugins and `offensive-*` workflows. Dry-runs do not require it; live offensive runs do. Policy: [Responsible Use](/responsible-use).

## How do I remove a tool cleanly?

```bash
cybersec remove --tool <id>
```

Only managed installs recorded in SQLite are safely removable.

## Wiki vs docs site vs platform/docs?

| Surface | Role |
|---|---|
| [Docs site](https://whitehathackerpr.github.io/cybersec-tools-installer/) | Polished UI + motion |
| [This Wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki) | GitHub-native copy |
| [`platform/docs/`](https://github.com/whitehathackerpr/cybersec-tools-installer/tree/main/platform/docs) | Technical specs in-repo |

## How do I update the wiki after local edits?

```powershell
.\scripts\publish-wiki.ps1
```

## Related

[Getting Started](/getting-started) · [Doctor](/doctor) · [Support](/support)
