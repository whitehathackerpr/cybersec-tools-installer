# Security Policy

## Supported versions

CyberSec OS `0.1.x` (Rust platform) is the supported line. The legacy Bash installer is compatibility-only.

## Reporting vulnerabilities

Email the maintainers or open a private security advisory on GitHub. Do not file public issues for exploitable flaws.

## Hardening notes

- Never execute untrusted `plugin.json` shell fields.
- Verify checksums for binary downloads.
- Treat marketplace plugins as untrusted until signature verification passes.
- Use only on systems you own or are authorized to test.
