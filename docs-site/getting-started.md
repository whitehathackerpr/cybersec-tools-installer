# Getting Started

CyberSec OS installs a Rust CLI (`cybersec`), syncs the plugin catalog, and tracks managed installs in SQLite on Linux, macOS, and Windows.

## One-command install

Installs Rust if needed, builds the CLI, puts `cybersec` on your PATH, and syncs the plugin catalog. No sudo/admin required for platform bootstrap.

**Linux / macOS:**

```bash
curl -fsSL https://raw.githubusercontent.com/whitehathackerpr/cybersec-tools-installer/main/scripts/install-cybersec.sh | bash
```

**Windows (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/whitehathackerpr/cybersec-tools-installer/main/scripts/install-cybersec.ps1 | iex
```

**From a local clone:**

```bash
./scripts/install-cybersec.sh          # Linux / macOS
.\scripts\install-cybersec.ps1         # Windows
```

### PATH notes

- The CLI lands in `~/.local/bin/cybersec` (Linux/macOS). The installer appends that directory to your shell rc (`~/.bashrc`, `~/.zshrc`, or `~/.profile`).
- **If you see `cybersec: command not found` in the same session** after a successful install, reload PATH:

```bash
source ~/.bashrc
# zsh: source ~/.zshrc
# or open a new shell
cybersec doctor
```

- Full path always works: `~/.local/bin/cybersec doctor`
- Platform tool shims live under the OS data dir `bin/` (not always `/usr/local/bin`).
- Windows: prefer PowerShell or Terminal; legacy Bash needs Git Bash/WSL via `cybersec legacy -- help`.

## First session checklist

Reload PATH if this shell still cannot find `cybersec` (`source ~/.bashrc`, or open a new shell / new terminal on Windows). Then:

```bash
source ~/.bashrc                       # bash — zsh: source ~/.zshrc (skip if already on PATH)
cybersec doctor                        # runtimes, package managers, trust
cybersec list                          # catalog visibility
cybersec profiles                      # curated packs
cybersec install --profile daily
cybersec launch cybersec-recon -- --help
cybersec workflow run recon-basic --var target=example.com --dry-run
```

<details>
<summary>Doctor checklist (what “good” looks like)</summary>

- Rust / Python available when building from source
- At least one package adapter (apt, brew, winget, pip, …)
- Signature enforce mode reported (`CYBERSEC_REQUIRE_SIGNATURE`)
- Keystore present after `cybersec plugin keygen`
- Container engine OK if you plan Docker workflows

Full detail: [Doctor](/doctor).

</details>

## Trust defaults

```bash
cybersec plugin keygen
cybersec plugin verify cybersec-recon
# export CYBERSEC_REQUIRE_SIGNATURE=1
cybersec backup create --password 'your-long-password'
```

See [Signing](/signing) and [Backup](/backup).

## Pick a profile

| Profile | Intent |
|---|---|
| `daily` | First-party utils + light recon |
| `recon` | Enumeration / discovery |
| `web` | Web app testing core |
| `password` | Hash / cracking helpers |
| `forensics` | DFIR starters |
| `offensive` | **AUTHORIZED ONLY** |

Exact tool lists: [Profiles](/profiles).

## Developer checkout

```bash
python platform/scripts/migrate_catalog.py
cargo build -p cybersec
cargo run -p cybersec -- doctor
```

See [Contributing](/contributing) and [Architecture](/architecture).

## Responsible use

Offensive launches require `--i-am-authorized` or `CYBERSEC_I_AM_AUTHORIZED=1`. Unauthorized access is illegal. Read [Responsible Use](/responsible-use).
