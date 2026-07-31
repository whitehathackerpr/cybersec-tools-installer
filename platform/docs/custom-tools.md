# CyberSec OS Custom Tools

First-party utilities live under `platform/plugins/first-party/` with shared logic in `_lib/cybersec_tools/`.

Root `custom_tools/` contains **compatibility shims** only — do not add new logic there.

## Tool matrix

| Tool | Purpose | JSON | Findings |
|------|---------|------|----------|
| `cybersec-recon` | DNS (A/AAAA/MX/NS/TXT/CNAME/SOA), ports, HTTP, TLS (verify default), RDAP | yes | security headers |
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

Exit codes: `0` ok, `1` soft fail / out of scope, `2` usage/error.

## Ethics

Use recon, headers, urlx, tls, and discovery **only** on systems you are authorized to test. Prefer `--i-am-authorized` and `cybersec-scope` with a signed allowlist before workflows that touch the network.

## Examples

```bash
python platform/plugins/first-party/cybersec-hashident/cybersec_hashident.py 5f4dcc3b5aa765d61d8327deb882cf99 --json
python platform/plugins/first-party/cybersec-encoder/cybersec_encoder.py -e base64,url 'hello' --json
python platform/plugins/first-party/cybersec-jwt/cybersec_jwt.py "$TOKEN" --json
python platform/plugins/first-party/cybersec-scope/cybersec_scope.py --scope scope.json app.example.com --json
```

## Tests

```bash
pip install -e "platform/plugins/first-party/_lib[dev]"
pytest platform/plugins/first-party/_lib/tests -q
```

Network-dependent checks are optional; default CI stays offline.
