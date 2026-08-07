# CLI Reference

Primary binary: `cybersec`. Legacy Bash suite: `cybersec-legacy` / `cybersec legacy -- …`.

## Lifecycle

| Command | Purpose |
|---|---|
| `cybersec doctor` | Runtime + trust checks |
| `cybersec list` | List plugins |
| `cybersec profiles` | Show install profiles |
| `cybersec search <query>` | Search catalog |
| `cybersec install --tool <id>` | Install plugin |
| `cybersec install --profile <name>` | Install pack |
| `cybersec install --category <name>` | Install category |
| `cybersec update --tool <id>` | Update |
| `cybersec remove --tool <id>` | Remove managed install |
| `cybersec verify` | Verify status |
| `cybersec launch <id> -- …` | Launch plugin |

## Workflows & reports

| Command | Purpose |
|---|---|
| `cybersec workflow list` | Bundled + saved |
| `cybersec workflow run <name>` | Run by name/path |
| `cybersec workflow run <name> --dry-run` | Plan only |
| `cybersec workflow run <name> --report` | Markdown report on success |
| `cybersec workflow save <path>` | Persist workflow |
| `cybersec report generate --title T --summary S` | Manual report |

## Trust & backup

| Command | Purpose |
|---|---|
| `cybersec plugin keygen` | Local signing keystore |
| `cybersec plugin keygen --rotate` | Rotate key |
| `cybersec plugin sign <id>` | Sign manifest |
| `cybersec plugin sign <id> --official` | Official first-party key |
| `cybersec plugin verify <id>` | Verify signature |
| `cybersec plugin validate <id>` | Schema validate |
| `cybersec backup create --password '…'` | Encrypted backup |
| `cybersec backup list` | List backups |
| `cybersec backup restore <file> --password '…' --force` | Restore |

## Docker

| Command | Purpose |
|---|---|
| `cybersec docker install <id>` | Pull + shim |
| `cybersec docker run <id> -- …` | Run in container |
| `cybersec docker compose --profile tools` | Compose tools profile |

## AI / marketplace / legacy

| Command | Purpose |
|---|---|
| `cybersec ai chat "..."` | AI assistant |
| `cybersec marketplace search <q>` | Local marketplace |
| `cybersec legacy -- help` | Bash compatibility shim |

## Authorization

```bash
cybersec launch hydra --i-am-authorized -- -h
# or
export CYBERSEC_I_AM_AUTHORIZED=1
```

Offensive-tagged plugins and `offensive-*` workflows require acknowledgment. See [Responsible Use](/responsible-use).

## Examples

```bash
cybersec install --profile web
cybersec workflow run web-audit --var target=https://example.com --dry-run
cybersec launch cybersec-webscan -- https://example.com --i-am-authorized --only cors,tech --json
cybersec docker run nmap -- -F scanme.nmap.org
```
