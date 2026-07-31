# Workflows

## Run

```bash
# List bundled + saved
cargo run -p cybersec -- workflow list

# Dry-run by bundled name (no full path required)
cargo run -p cybersec -- workflow run recon-basic --dry-run --var target=example.com

# Live (install first-party tools first)
cargo run -p cybersec -- install --profile daily
cargo run -p cybersec -- workflow run recon-basic --var target=example.com

# Generate a markdown report after success
cargo run -p cybersec -- workflow run hash-crack-assist --var hash=5f4dcc3b5aa765d61d8327deb882cf99 --report

# Save / list / delete
cargo run -p cybersec -- workflow save platform/workflows/recon-basic.json
cargo run -p cybersec -- workflow list
cargo run -p cybersec -- workflow run --id recon-basic
```

## Bundled templates

| Name | Purpose |
|---|---|
| `recon-basic` | First-party recon + utils |
| `recon-to-report` | Scope-aware recon + headers |
| `url-triage` | URLx + headers |
| `secrets-scan-repo` | Secrets scanner |
| `jwt-audit` | JWT inspect |
| `web-audit` | First-party web assessment (scope → recon → headers/tls/urlx → webscan → authprobe) |
| `web-deep-enum` | Catalog chain: scope → httpx → ffuf → nuclei → nikto (`install --profile web`) |
| `web-full` | First-party audit then catalog deep enum (`continue_on_error` if catalog missing) |
| `offensive-web` | **AUTHORIZED ONLY** — scope → webscan → httpx → nuclei → sqlmap (`--i-am-authorized` required) |
| `offensive-creds` | **AUTHORIZED ONLY** — scope → Hydra (operator supplies wordlists) |
| `offensive-msf-help` | **AUTHORIZED ONLY** — msfconsole version smoke (no auto-exploit) |
| `web-enum` | Scope + httpx → nuclei (`install --profile web`) |
| `ssl-audit` | testssl against host:port |
| `hash-crack-assist` | cybersec-hashident |
| `docker-nmap` | nmap via Docker/Podman |

## Web assessment examples

```bash
# First-party only (authorized)
cybersec install --profile daily
cybersec workflow run web-audit --var target=https://example.com --dry-run

# Catalog deep enum (install scanners first)
cybersec install --profile web
cybersec workflow run web-deep-enum --var target=https://example.com --dry-run

# Combined
cybersec workflow run web-full --var target=https://example.com --dry-run
```

**sqlmap** and other offensive catalog tools: install `--profile offensive`, then launch with acknowledgment:

```bash
cybersec install --profile offensive
cybersec launch cybersec-sqli --i-am-authorized -- -u 'https://authorized.example/?id=1' --batch --level=1 --risk=1
cybersec workflow run offensive-web --i-am-authorized --var target=https://authorized.example
```

Unauthorized use is illegal. See [responsible-use.md](responsible-use.md).

## Features

- DAG validation + cycle detection
- Parallel groups (`parallel_group`)
- Conditions: `always`, `on_success`, `on_failure`, `var:NAME=VALUE`
- Variable interpolation `{{name}}`
- Output capture (`capture_as`)
- Timeouts + `continue_on_error`
- Optional Docker steps (`"docker": true`)
- `--report` writes captured vars via the reporting engine

## Docker golden path

```bash
# Ensure Docker or Podman is available
cargo run -p cybersec -- doctor

# Run nmap in a container without a host package
cargo run -p cybersec -- workflow run docker-nmap --var target=scanme.nmap.org --dry-run
cargo run -p cybersec -- docker run nmap -- -F scanme.nmap.org
```

See [docker.md](docker.md).
