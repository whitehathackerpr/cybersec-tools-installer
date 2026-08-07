# Docker / Podman

CyberSec OS treats containers as an **isolation fallback**, not a requirement. Prefer managed host installs when available; use Docker/Podman when the host package would be invasive or unavailable.

## Plugin manifest

```json
"docker": {
  "image": "instrumentisto/nmap",
  "tag": "latest"
}
```

## Commands

```bash
cybersec doctor                          # shows container_engine trust check
cybersec docker install nmap             # pull + shim
cybersec docker run nmap -- -F scanme.nmap.org
cybersec docker compose --profile tools  # platform/docker/docker-compose.tools.yml
```

## Workflows

Set `"docker": true` on a step to run the plugin image instead of the host binary:

```bash
cybersec workflow run docker-nmap --var target=scanme.nmap.org
```

## Golden path

1. `cybersec doctor` — confirm docker or podman is OK  
2. `cybersec docker run nmap -- -F scanme.nmap.org`  
3. Or `cybersec workflow run docker-nmap --dry-run` then live  

Never add Kali (or other foreign) apt repos to a daily-driver host — use profiles + Docker instead.

## Related

- [Workflows](/workflows)
- [Comparison](/comparison)
- [Getting Started](/getting-started)
