# CyberSec OS vs alternatives

Honest comparison for people choosing how to manage security tools on a daily driver machine.

## Positioning

**CyberSec OS** is a *plugin-first toolkit platform*: install / update / remove / launch / orchestrate tools on Linux, macOS, and Windows with tracked ownership, optional signatures, Docker fallbacks, and workflows.

It is **not** a pentest distribution, **not** a “add Kali repos to Ubuntu” script, and **not** a findings/collaboration SaaS.

## Matrix

| Capability | CyberSec OS | Kali / BlackArch | PTF | Katoolin | Fat Kali Docker |
|---|---|---|---|---|---|
| Keep your host OS | Yes | No (full distro) | Yes (Linux) | Yes (breaks it) | Yes (isolated) |
| Windows / macOS | First-class adapters | VM/WSL | Weak | No | Via Docker Desktop |
| Install ownership / clean remove | SQLite tracked | Package mgr | Partial | Poor | Container delete |
| Plugin contracts | `plugin.json` | Packages | Modules | Scripts | Images |
| Signature / trust model | HMAC + optional enforce | Distro PKI | Weak | None | Image digests only |
| Workflows / DAGs | Built-in | Manual | Limited | No | Compose / custom |
| Encrypted backup of toolkit state | Yes | Manual | No | No | Volumes |
| Desktop UI | Tauri (shipping) | Desktop env | CLI | CLI | None |
| Risk of host breakage | Low (no foreign repos) | N/A | Medium | **High** | Low |

## When to use what

- **Use Kali/BlackArch** when you want a dedicated lab OS or the largest pre-packaged catalog.
- **Use PTF** if you already live in its module layout and only need Linux git/apt installs.
- **Avoid Katoolin** on production or daily-driver hosts — mixing Kali repos into Ubuntu is a known footgun.
- **Use fat Docker images** for disposable, reproducible throwaway environments.
- **Use CyberSec OS** when you want a *daily driver*: curated packs (`--profile`), safe uninstall, signing, workflows, and the same CLI/desktop core across OSes.

## What we will not race

- Tool count vs BlackArch.
- Full engagement SaaS (Faraday / Dradis / PlexTrac).
- Replacing your OS with a security distro.

## Trust model (summary)

1. Manifests are data — no remote shell `eval` from `plugin.json`.
2. Binary downloads can carry SHA-256 checks.
3. Optional `CYBERSEC_REQUIRE_SIGNATURE=1` refuses unsigned plugins.
4. Installs are recorded for managed removal; backups are AES-256-GCM + Argon2id.

## Related

- [Architecture](/architecture)
- [Signing](/signing)
- [Docker](/docker)
- [Security](/security)
