# Responsible use

CyberSec OS is a **dual-use** authorized-operator toolkit. The same plugins that help defenders find and fix weaknesses can be abused. We do **not** limit legitimate pentest capability — we **require acknowledgment** and document the law.

## Rules

1. **Authorization required.** Use offensive tools only on systems you **own** or have **explicit written permission** to test.
2. **Unauthorized access is illegal** in most jurisdictions and can lead to civil and criminal penalties.
3. **You are responsible** for how you use installed third-party tools (Metasploit, Hydra, sqlmap, Nuclei, etc.).
4. Acknowledge with `--i-am-authorized` or `CYBERSEC_I_AM_AUTHORIZED=1` before launching offensive-tagged plugins or `offensive-*` workflows.

## What CyberSec OS provides

| Capability | How |
|---|---|
| Assessment | First-party scanners (`cybersec-webscan`, headers, TLS, …) |
| Catalog offense | Install/launch industry tools via profiles (`offensive`) |
| Consent gates | CLI/workflow refusal without authorization flag |
| Scope | `cybersec-scope` allow/deny before engagement |

## What we do **not** ship

- Custom shellcode / malware loaders authored in this repo
- Bundled leaked password dumps
- One-click “hack this host” without operator args and consent

Third-party frameworks (e.g. Metasploit) may contain payloads **after you install them**. CyberSec OS only gates and launches them.

## Commands

```bash
# Install offensive catalog (prints warning)
cybersec install --profile offensive

# Launch gated tools
cybersec launch hydra --i-am-authorized -- -h
cybersec launch cybersec-sqli --i-am-authorized -- -u 'https://…/?id=1' --batch --level=1 --risk=1
cybersec launch cybersec-msf --i-am-authorized

# Workflows (live runs require --i-am-authorized; dry-run does not)
cybersec workflow run offensive-web --dry-run --var target=https://example.com
cybersec workflow run offensive-web --i-am-authorized --var target=https://authorized.example
```

## See also

- [SECURITY.md](../../SECURITY.md)
- [workflows.md](workflows.md)
- [custom-tools.md](custom-tools.md)
