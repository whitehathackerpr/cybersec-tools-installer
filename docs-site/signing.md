# Plugin Signing

```bash
# Show local keystore (auto-created on first run)
cybersec plugin keygen

# Rotate key
cybersec plugin keygen --rotate

# Sign plugin.json in place (local keystore)
cybersec plugin sign cybersec-hashident
cybersec plugin verify cybersec-hashident

# Sign with the official first-party / CI key (cybersec-dev)
cybersec plugin sign cybersec-recon --official
cybersec plugin verify cybersec-recon

# Enforce signatures on install
set CYBERSEC_REQUIRE_SIGNATURE=1   # Windows PowerShell: $env:CYBERSEC_REQUIRE_SIGNATURE=1
# Binary downloads also require install.checksum_sha256 when enforce is on
# (or set CYBERSEC_REQUIRE_CHECKSUM=1 independently)
```

From a developer checkout: `cargo run -p cybersec -- plugin …`.

Signatures are HMAC-SHA256 over canonical JSON (`signature` / `checksum_sha256` excluded). Keystore lives in the platform config dir as `signing_key.json` (mode 0600 on Unix).

Verification accepts the local keystore **or** the official `cybersec-dev` first-party secret so shipped first-party plugins verify out of the box.

`cybersec doctor` reports signature enforce mode, keystore presence, and checksum policy.

## Related

- [Security](/security)
- [Plugin Guide](/plugin-guide)
- [Architecture](/architecture)
