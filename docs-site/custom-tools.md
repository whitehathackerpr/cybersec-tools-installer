# CyberSec OS Custom Tools

First-party utilities live under [`platform/plugins/first-party/`](https://github.com/whitehathackerpr/cybersec-tools-installer/tree/main/platform/plugins/first-party) with shared logic in `_lib/cybersec_tools/`.

Root `custom_tools/` contains **compatibility shims** only — do not add new logic there.

## Tool matrix

| Tool | Purpose | JSON | Findings |
|------|---------|------|----------|
| `cybersec-recon` | DNS (A/AAAA/MX/NS/TXT/CNAME/SOA), ports, HTTP, TLS (verify default), RDAP | yes | security headers |
| `cybersec-webscan` | Modular authorized web assessment: CORS, open redirect, methods, surface, tech, sensitive paths | yes | yes |
| `cybersec-authprobe` | Auth surface discovery (login forms, WWW-Authenticate, common auth paths) — non-brute | yes | yes |
| `cybersec-msf` | Consent-gated Metasploit pass-through (no bundled payloads) | yes | — |
| `cybersec-bruteforce` | Consent-gated Hydra pass-through (operator wordlists) | yes | — |
| `cybersec-sqli` | Consent-gated sqlmap pass-through | yes | — |
| `cybersec-hashident` | Ranked hash/token ID + hashcat/john fields | yes | — |
| `cybersec-encoder` | Chain encode/decode, binary I/O, detect | yes | — |
| `cybersec-subnet` | CIDR calc/expand/split/summarize/discover | yes | — |
| `cybersec-jwt` | JWT inspect (alg=none, kid, expiry, roles) | yes | yes |
| `cybersec-secrets` | Repo secret scan (regex + entropy) | yes | yes |
| `cybersec-headers` | HTTP headers + cookie flags | yes | yes |
| `cybersec-urlx` | URL unfurl, redirects, phishing heuristics | yes | yes |
| `cybersec-tls` | Cert/protocol/expiry | yes | yes |
| `cybersec-passcheck` | Password entropy/policy + optional HIBP | yes | yes |
| `cybersec-scope` | Engagement allow/deny guardrail | yes | yes |

## JSON envelope

```json
{
  "tool": "cybersec-jwt",
  "version": "1.1.0",
  "ok": true,
  "data": {},
  "errors": [],
  "findings": [
    {
      "title": "...",
      "severity": "high",
      "description": "...",
      "remediation": "...",
      "cwe": "CWE-347",
      "mitre": "T1550"
    }
  ],
  "meta": { "timestamp": "..." }
}
```

Exit codes: `0` ok, `1` soft fail / out of scope, `2` usage/error (including missing `--i-am-authorized` on active scanners).

## Ethics

Use recon, webscan, authprobe, headers, urlx, tls, and discovery **only** on systems you are authorized to test.

- Prefer `cybersec-scope` with an allowlist before network workflows.
- `cybersec-webscan` and `cybersec-authprobe` **require** `--i-am-authorized` (hard fail without it).
- `cybersec-msf`, `cybersec-bruteforce`, and `cybersec-sqli` **require** `--i-am-authorized` and only forward to installed catalog binaries.
- These tools find misconfigurations / launch third-party scanners; CyberSec OS does **not** embed custom malware or shell droppers.
- Full policy: [Responsible Use](/responsible-use).

## Examples

```bash
python platform/plugins/first-party/cybersec-hashident/cybersec_hashident.py 5f4dcc3b5aa765d61d8327deb882cf99 --json
python platform/plugins/first-party/cybersec-encoder/cybersec_encoder.py -e base64,url 'hello' --json
python platform/plugins/first-party/cybersec-jwt/cybersec_jwt.py "$TOKEN" --json
python platform/plugins/first-party/cybersec-scope/cybersec_scope.py --scope scope.json app.example.com --json
python platform/plugins/first-party/cybersec-webscan/cybersec_webscan.py https://example.com --i-am-authorized --only cors,tech --json
python platform/plugins/first-party/cybersec-authprobe/cybersec_authprobe.py https://example.com --i-am-authorized --json
```

## Tests

```bash
pip install -e "platform/plugins/first-party/_lib[dev]"
pytest platform/plugins/first-party/_lib/tests -q
```

Network-dependent checks are optional; default CI stays offline.

## Related

- [Plugin Guide](/plugin-guide)
- [Workflows](/workflows)
- [Responsible Use](/responsible-use)
