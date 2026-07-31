# Scope file format for cybersec-scope

```json
{
  "engagement": "Example Corp web app pentest",
  "allow": ["*.example.com", "10.0.0.0/8"],
  "deny": ["admin.example.com", "192.168.99.0/24"]
}
```

- `allow` empty means allow all except deny
- Patterns: exact host, `*.domain`, or CIDR
- Example file: `scope.example.json`
