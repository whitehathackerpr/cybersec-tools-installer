# Backup & Restore

Encrypted backups use AES-256-GCM with Argon2id key derivation (`.csosbak`).

```bash
cargo run -p cybersec -- backup create --password 'your-long-password'
cargo run -p cybersec -- backup list
cargo run -p cybersec -- backup restore path/to/file.csosbak --password 'your-long-password' --force
```

Includes by default: `cybersec.db`, `plugins/`, `bin/`, `config/`, `tools/`.  
Add `--include-cache` to also archive the download cache.

Password can be supplied via `CYBERSEC_BACKUP_PASSWORD`.
