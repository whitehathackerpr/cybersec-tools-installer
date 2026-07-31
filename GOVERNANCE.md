# Governance

CyberSec OS is maintained as an open-source project under the MIT license.

## Roles

| Role | Responsibility |
|---|---|
| **Maintainers** | Merge PRs, release tags, enforce Code of Conduct and security policy |
| **CODEOWNERS** | Default review owners for paths under [`.github/CODEOWNERS`](.github/CODEOWNERS) |
| **Contributors** | Propose changes via pull requests; follow CONTRIBUTING and responsible-use rules |

## Decision making

- Day-to-day: maintainers accept or request changes on PRs.
- Breaking changes / trust model: discussed in the PR or a dedicated issue; prefer backward-compatible defaults.
- Security-sensitive changes: private coordination per [SECURITY.md](SECURITY.md).

## Releases

- `main` is protected; changes land via PR with required CI.
- Release tags matching `v*` are protected from force-update/deletion (see `.github/rulesets/`).

## Dual-use tooling policy

Offensive catalog plugins are allowed for **authorized** operator use. Product gates (`--i-am-authorized`, scope workflows, warnings) are intentional and must not be removed without maintainer consensus and updated docs. See [platform/docs/responsible-use.md](platform/docs/responsible-use.md).

## Code of Conduct

Participation is governed by [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
