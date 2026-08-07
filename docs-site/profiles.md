# Profiles

Install a curated pack instead of everything:

```bash
cybersec install --profile <name>
cybersec profiles
```

Definitions: [`platform/plugins/profiles/`](https://github.com/whitehathackerpr/cybersec-tools-installer/tree/main/platform/plugins/profiles).

## daily — Daily driver starter

Full first-party utility suite + lightweight recon starter.

`cybersec-recon`, `cybersec-hashident`, `cybersec-encoder`, `cybersec-subnet`, `cybersec-jwt`, `cybersec-secrets`, `cybersec-headers`, `cybersec-urlx`, `cybersec-tls`, `cybersec-passcheck`, `cybersec-scope`, `cybersec-webscan`, `cybersec-authprobe`, `nmap`

## recon — Recon / enumeration

Core discovery and subdomain / HTTP probe tools.

`cybersec-recon`, `nmap`, `masscan`, `naabu`, `amass`, `subfinder`, `httpx`, `theharvester`

## web — Web application testing

Scanners and first-party web/appsec helpers for authorized assessments.

`nuclei`, `httpx`, `ffuf`, `sqlmap`, `nikto`, `wpscan`, `testssl`, `mitmproxy`, `cybersec-headers`, `cybersec-jwt`, `cybersec-urlx`, `cybersec-tls`, `cybersec-webscan`, `cybersec-authprobe`, `cybersec-scope`

## password — Password / hash helpers

`cybersec-hashident`, `hashcat`, `john`, `hydra`

## forensics — DFIR essentials

`volatility3`, `binwalk`, `sleuthkit`, `foremost`

## offensive — AUTHORIZED ONLY

Metasploit, sqlmap, hydra, nuclei, and related tools. **Unauthorized use is illegal.** Install prints a warning; launches still need `--i-am-authorized`.

`metasploit-framework`, `sqlmap`, `hydra`, `nuclei`, `nikto`, `set`, `exploitdb`, `netexec`, `cybersec-scope`, `cybersec-webscan`, `cybersec-msf`, `cybersec-bruteforce`, `cybersec-sqli`

```bash
cybersec install --profile offensive
cybersec launch hydra --i-am-authorized -- -h
cybersec workflow run offensive-web --i-am-authorized --var target=https://authorized.example
```

See [Responsible Use](/responsible-use) and [Tool Catalog](/tool-catalog).
