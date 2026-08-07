# Backup & Restore

Encrypted backups use AES-256-GCM with Argon2id key derivation (`.csosbak`).

```bash
cybersec backup create --password 'your-long-password'
cybersec backup list
cybersec backup restore path/to/file.csosbak --password 'your-long-password' --force
```

From a developer checkout: `cargo run -p cybersec -- backup …`.

Includes by default: `cybersec.db`, `plugins/`, `bin/`, `config/`, `tools/`.  
Add `--include-cache` to also archive the download cache.

Password can be supplied via `CYBERSEC_BACKUP_PASSWORD`.

## Related

- [Security](/security)
- [Getting Started](/getting-started)
- [Architecture](/architecture)
