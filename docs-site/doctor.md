# Doctor

`cybersec doctor` reports runtimes, package managers, signature policy, keystore presence, container engine, and backup password env — the trust + environment smoke check.

```bash
cybersec doctor
```

## What it checks

| Area | Why it matters |
|---|---|
| Runtimes | Build / plugin language availability |
| Package managers | apt / brew / winget / pip / go adapters |
| Signature enforce | `CYBERSEC_REQUIRE_SIGNATURE` refuse unsigned installs |
| Keystore | Local HMAC signing key present |
| Checksum policy | Binary download SHA-256 expectations |
| Container engine | Docker / Podman for isolation fallback |
| Backup password env | `CYBERSEC_BACKUP_PASSWORD` detected |

## Healthy operator loop

```bash
cybersec doctor
cybersec plugin keygen
cybersec plugin verify cybersec-recon
export CYBERSEC_REQUIRE_SIGNATURE=1   # optional harden
cybersec list
```

## Interpreting failures

<details>
<summary>cybersec not found</summary>

The binary is usually at `~/.local/bin/cybersec`, but the current shell may not have reloaded PATH yet. In the same terminal after install:

```bash
source ~/.bashrc    # bash
# source ~/.zshrc   # zsh
cybersec doctor
```

Or open a new shell. Full path: `~/.local/bin/cybersec doctor`. See [Getting Started](/getting-started#path-notes).

</details>

<details>
<summary>Unsigned plugin refused</summary>

Either sign with `cybersec plugin sign <id>`, verify first-party with official key, or unset enforce mode for local experiments. See [Signing](/signing).

</details>

<details>
<summary>Container engine missing</summary>

Install Docker or Podman only if you need isolation. Host package installs still work. See [Docker](/docker).

</details>

## Related

[Security](/security) · [Signing](/signing) · [Architecture](/architecture) · [FAQ](/faq)
