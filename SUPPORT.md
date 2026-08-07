# Support

Thanks for using **CyberSec OS**. Use this guide to get help the right way.

## Before you ask

1. Read [Getting Started](https://whitehathackerpr.github.io/cybersec-tools-installer/getting-started) and [Responsible Use](https://whitehathackerpr.github.io/cybersec-tools-installer/responsible-use) (Wiki mirrors: [Getting Started](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/Getting-Started), [Responsible Use](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/Responsible-Use)).
2. Run `cybersec doctor` and include its output (redact secrets).
3. Search [existing issues](https://github.com/whitehathackerpr/cybersec-tools-installer/issues).
4. If the one-command installer fails on a rebuild (diverged `~/.cybersec-os/src`), reset the managed checkout then re-run: `git -C ~/.cybersec-os/src fetch origin && git -C ~/.cybersec-os/src reset --hard origin/main` — or wipe with `rm -rf ~/.cybersec-os/src` and install again.
5. If install finishes but you get `cybersec: command not found`, reload PATH in that shell: `source ~/.bashrc` (zsh: `source ~/.zshrc`), or open a new shell — then run `cybersec doctor`.

## Where to get help

| Topic | Where |
|---|---|
| How do I install / run the CLI? | [Docs: Getting Started](https://whitehathackerpr.github.io/cybersec-tools-installer/getting-started), [Docs: Workflows](https://whitehathackerpr.github.io/cybersec-tools-installer/workflows) |
| Custom / first-party tools | [Docs: Custom Tools](https://whitehathackerpr.github.io/cybersec-tools-installer/custom-tools) |
| Signing / trust | [Docs: Signing](https://whitehathackerpr.github.io/cybersec-tools-installer/signing), [Docs: Security](https://whitehathackerpr.github.io/cybersec-tools-installer/security) |
| Full documentation | [Docs site](https://whitehathackerpr.github.io/cybersec-tools-installer/) · [GitHub Wiki](https://github.com/whitehathackerpr/cybersec-tools-installer/wiki) |
| Bugs or feature requests | GitHub Issues (use the templates) |
| Security vulnerabilities in CyberSec OS | [SECURITY.md](SECURITY.md) — **private** advisory preferred |
| Contributing code | [Docs: Contributing](https://whitehathackerpr.github.io/cybersec-tools-installer/contributing) |
| Community behavior | [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) |

## What we will not help with

- Attacking systems **without** authorization
- Writing or debugging malware for illegal use
- Bypassing the `--i-am-authorized` consent gates for covert abuse

Authorized penetration testing questions (your lab, your client engagement with written permission) are welcome when framed clearly.

## Response expectations

This is an open-source project. Maintainers respond as bandwidth allows. Security reports are prioritized over general questions.
