# Plugin Author Guide

## Quick start

1. Create `my-plugin/plugin.json` (see schema in `platform/shared/schemas/plugin.schema.json`).
2. Implement entrypoints (native binary, Python script, or Docker image).
3. Validate: `cybersec plugin validate my-plugin`
4. Install from a directory: place under `platform/plugins/` or pass `--plugin-dir`.

## Python SDK

```bash
pip install -e platform/sdk/python
```

```python
from cybersec_sdk import PluginBase

class MyPlugin(PluginBase):
    plugin_id = "my-plugin"
    name = "My Plugin"
    version = "0.1.0"

    def install(self, ctx):
        return {"status": "installed"}

    def launch(self, args, ctx):
        print(args)
        return 0
```

## Permissions

Declare only what you need: `net`, `fs:read`, `fs:write`, `process:spawn`, `pkg:*`, `docker`, `root`.

## Signing

```bash
cybersec plugin sign my-plugin
```

Set `CYBERSEC_SIGNING_SECRET` for non-default HMAC material.
