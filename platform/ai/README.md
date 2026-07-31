# CyberSec OS AI Agents

Built-in agents (routed by `cybersec ai chat`):

| Agent | Trigger keywords |
|---|---|
| Installation | install |
| Update | update |
| Plugin | plugin |
| Recon | recon, scan, nmap |
| Web Security | web, xss, sqli |
| Cloud | cloud, aws, k8s |
| Forensics | forensic, memory |
| Reporting | report |
| Learning | learn, tutorial |
| Documentation | (default) |
| DevOps | docker, ci |

Optional LLM provider:

```bash
export CYBERSEC_AI_URL=https://your-provider/v1/chat
export CYBERSEC_AI_KEY=...
cybersec ai chat "recommend a web scanning workflow"
```

Offline mode uses heuristic recommendations from the plugin registry.
