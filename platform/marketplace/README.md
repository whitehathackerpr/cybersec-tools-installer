# CyberSec OS Marketplace (local catalog index)

This directory hosts marketplace metadata. Phase 5 wires remote registry + ratings.

## Local install

Plugins in `../plugins/catalog` and `../plugins/first-party` are the local marketplace source.

```bash
cybersec marketplace search scanner
cybersec marketplace info nmap
cybersec install --tool nmap
```

## Verified authors

First-party plugins authored by `CyberSec OS` are treated as verified in the local index.
