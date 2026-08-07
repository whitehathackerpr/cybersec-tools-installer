# Tool Catalog

CyberSec OS wraps third-party tools as catalog plugins and ships first-party Python utilities. Install individually (`--tool`) or via [Profiles](/profiles).

## First-party

| ID | Purpose |
|---|---|
| `cybersec-recon` | DNS, ports, HTTP, TLS, RDAP recon |
| `cybersec-webscan` | Modular authorized web assessment |
| `cybersec-authprobe` | Auth surface discovery (non-brute) |
| `cybersec-headers` | Security headers + cookie flags |
| `cybersec-tls` | Cert / protocol / expiry |
| `cybersec-urlx` | URL unfurl, redirects, phishing heuristics |
| `cybersec-jwt` | JWT inspect (alg=none, kid, roles) |
| `cybersec-secrets` | Repo secret scan |
| `cybersec-hashident` | Hash / token identification |
| `cybersec-encoder` | Chain encode / decode |
| `cybersec-subnet` | CIDR calc / expand / split |
| `cybersec-passcheck` | Password entropy + optional HIBP |
| `cybersec-scope` | Engagement allow / deny |
| `cybersec-msf` | Consent-gated Metasploit pass-through |
| `cybersec-bruteforce` | Consent-gated Hydra pass-through |
| `cybersec-sqli` | Consent-gated sqlmap pass-through |

JSON envelope and ethics: [Custom Tools](/custom-tools).

## Catalog by category

### network

`nmap`, `masscan`, `naabu`, `netdiscover`, `netcat`, `hping3`, `tcpdump`, `wireshark`, `mitmproxy`, `bettercap`, `ettercap`, `responder`, `snort`, `macchanger`, `yersinia`

### osint

`amass`, `subfinder`, `theharvester`, `recon-ng`, `spiderfoot`, `dnsenum`, `dmitry`, `eyewitness`, `gowitness`

### web

`httpx`, `nuclei`, `ffuf`, `gobuster`, `dirb`, `nikto`, `sqlmap`, `wpscan`, `whatweb`, `wapiti`, `wafw00f`, `commix`, `testssl`, `sslyze`, `burpsuite`, `zaproxy`, `beef-xss`

### passwords

`hashcat`, `john`, `hydra`, `medusa`, `crunch`, `hash-identifier`

### exploitation

`metasploit-framework`, `exploitdb`, `set`, `netexec`, `veil`

### forensics

`volatility3`, `binwalk`, `sleuthkit`, `foremost`, `autopsy`

### wireless

`aircrack-ng`, `wifite`, `kismet`, `reaver`, `bully`, `pixiewps`, `fern-wifi-cracker`

### social_engineering

`gophish`, `evilginx2`

### sdr / audit

`rtl-sdr`, `gqrx`, `lynis`

## Commands

```bash
cybersec search scanner
cybersec install --tool nmap
cybersec install --category web
cybersec launch nmap -- -F scanme.nmap.org
```

Gated tools need `--i-am-authorized`. See [Responsible Use](/responsible-use).
