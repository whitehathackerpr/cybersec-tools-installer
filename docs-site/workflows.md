# Workflows

Repeatable engagement steps as DAG templates under [`platform/workflows/`](https://github.com/whitehathackerpr/cybersec-tools-installer/tree/main/platform/workflows).

## Run

```bash
cybersec workflow list
cybersec workflow run recon-basic --dry-run --var target=example.com
cybersec install --profile daily
cybersec workflow run recon-basic --var target=example.com
cybersec workflow run hash-crack-assist --var hash=5f4dcc3b5aa765d61d8327deb882cf99 --report
cybersec workflow save platform/workflows/recon-basic.json
cybersec workflow run --id recon-basic
```

## Concept

```mermaid
flowchart TD
  Start[Start] --> Scope[cybersec-scope]
  Scope --> Recon[recon / probes]
  Recon --> Parallel[parallel_group scanners]
  Parallel --> Capture[capture_as vars]
  Capture --> Report[optional --report]
```

## Bundled templates

| Name | Purpose |
|---|---|
| `recon-basic` | First-party recon + utils |
| `recon-to-report` | Scope-aware recon + headers |
| `url-triage` | URLx + headers |
| `secrets-scan-repo` | Secrets scanner |
| `jwt-audit` | JWT inspect |
| `web-audit` | First-party web assessment chain |
| `web-deep-enum` | Catalog: scope → httpx → ffuf → nuclei → nikto |
| `web-full` | First-party then catalog deep enum |
| `offensive-web` | **AUTHORIZED ONLY** — needs `--i-am-authorized` |
| `offensive-creds` | **AUTHORIZED ONLY** — Hydra |
| `offensive-msf-help` | **AUTHORIZED ONLY** — msfconsole smoke |
| `web-enum` | Scope + httpx → nuclei |
| `ssl-audit` | testssl |
| `hash-crack-assist` | cybersec-hashident |
| `docker-nmap` | nmap via Docker/Podman |

## Web examples

```bash
cybersec install --profile daily
cybersec workflow run web-audit --var target=https://example.com --dry-run
cybersec install --profile web
cybersec workflow run web-deep-enum --var target=https://example.com --dry-run
cybersec workflow run offensive-web --i-am-authorized --var target=https://authorized.example
```

## Engine features

- DAG validation + cycle detection
- `parallel_group`
- Conditions: `always`, `on_success`, `on_failure`, `var:NAME=VALUE`
- Interpolation `{{name}}`
- `capture_as`, timeouts, `continue_on_error`
- Optional `"docker": true` steps
- `--report` via reporting engine

See [Docker](/docker) and [Responsible Use](/responsible-use).
