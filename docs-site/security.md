# Security Policy

## Supported versions

CyberSec OS `0.1.x` (Rust platform) is the supported line. The legacy Bash installer is compatibility-only.

## Reporting vulnerabilities

Email the maintainers or open a private security advisory on GitHub (private vulnerability reporting is enabled). Do not file public issues for exploitable flaws.

## Repository protection

Changes to `main` must go through a pull request. Force pushes and branch deletion on `main` are blocked; release tags matching `v*` cannot be deleted or force-updated. CI checks from [`.github/workflows/ci.yml`](https://github.com/whitehathackerpr/cybersec-tools-installer/blob/main/.github/workflows/ci.yml) are required before merge. Repository admins may bypass rulesets in emergencies.

See Settings → Rules, or the reproducible payloads in [`.github/rulesets/`](https://github.com/whitehathackerpr/cybersec-tools-installer/tree/main/.github/rulesets/).

## Trust model

CyberSec OS is designed as a **daily-driver** toolkit manager. Hardening goals:

| Control | Behavior |
|---|---|
| Manifest execution | Never `eval` untrusted shell fields from `plugin.json` |
| Checksums | Verify SHA-256 for binary download adapters when provided |
| Signatures | HMAC-SHA256 over canonical manifest JSON; keystore in config dir |
| Enforce mode | `CYBERSEC_REQUIRE_SIGNATURE=1` refuses unsigned installs |
| Ownership | SQLite records managed installs for safe removal |
| Backup | AES-256-GCM + Argon2id (`.csosbak`); password via CLI or `CYBERSEC_BACKUP_PASSWORD` |
| Isolation | Prefer Docker/Podman profiles when host packages would be invasive |

Treat marketplace / third-party plugins as **untrusted** until signature verification passes.

```bash
cybersec doctor                    # trust + runtime checks
cybersec plugin verify <id>
cybersec plugin keygen             # local keystore
export CYBERSEC_REQUIRE_SIGNATURE=1
```

See [Signing](/signing) and [Comparison](/comparison).

## Authorized use only

CyberSec OS includes **dual-use** offensive plugins (Metasploit, Hydra, sqlmap, etc.) for **authorized** security testing.

- Unauthorized access to systems you do not own or lack permission to test is **illegal**.
- Misuse can cause harm and legal liability.
- Offensive-tagged launches and `offensive-*` workflows require `--i-am-authorized` or `CYBERSEC_I_AM_AUTHORIZED=1`.
- Prefer `cybersec-scope` allowlists before engagement.

See [Responsible Use](/responsible-use).

## Hardening notes

- Never execute untrusted `plugin.json` shell fields.
- Verify checksums for binary downloads.
- Treat marketplace plugins as untrusted until signature verification passes.
- Do not add third-party distro repos (e.g. Kali on Ubuntu) via this platform.
- Use only on systems you own or are authorized to test.
