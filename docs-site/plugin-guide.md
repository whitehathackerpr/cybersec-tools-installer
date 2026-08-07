# Plugin Author Guide

## Quick start

1. Create `my-plugin/plugin.json` (see schema in [`platform/shared/schemas/plugin.schema.json`](https://github.com/whitehathackerpr/cybersec-tools-installer/blob/main/platform/shared/schemas/plugin.schema.json)).
2. Implement entrypoints (native binary, Python script, or Docker image).
3. Validate: `cybersec plugin validate my-plugin`
4. Install from a directory: place under `platform/plugins/` or pass `--plugin-dir`.

## Signing

```bash
cybersec plugin keygen
cybersec plugin sign my-plugin
cybersec plugin verify my-plugin
```

Set `CYBERSEC_REQUIRE_SIGNATURE=1` to reject unsigned installs. See [Signing](/signing).

## Docker plugins

Declare `"docker": { "image": "...", "tag": "latest" }` then:

```bash
cybersec docker install my-plugin
cybersec docker run my-plugin -- --help
```

## Python SDK

```bash
pip install -e platform/sdk/python
```

```python
from cybersec_sdk import PluginBase, PluginContext, run_plugin_cli

class MyPlugin(PluginBase):
    plugin_id = "my-plugin"
    name = "My Plugin"
    version = "0.1.0"

    def install(self, ctx: PluginContext):
        return {"status": "installed"}

    def launch(self, args, ctx: PluginContext) -> int:
        print(args)
        return 0

if __name__ == "__main__":
    run_plugin_cli(MyPlugin)
```

See [SDKs](/sdks) and [`examples/echo_plugin.py`](https://github.com/whitehathackerpr/cybersec-tools-installer/tree/main/platform/sdk/python).

## Related

- [Custom Tools](/custom-tools)
- [Architecture](/architecture)
- [Contributing](/contributing)
