# Team / organization features

Local schema already includes `organizations` and `users` tables (SQLite).

## Planned remote mode (Phase 5+)

- Organizations & shared workspaces
- RBAC roles: owner, admin, member, auditor
- Project assignments and comments
- Audit log streaming
- Optional PostgreSQL backend

## Local today

```bash
# projects stored in SQLite via core APIs
cybersec doctor
```

Collaboration APIs will expose CRUD on orgs/users once the team server ships.
