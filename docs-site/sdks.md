# SDKs

Plugin manifests are language-agnostic (`plugin.json`). SDKs help implement lifecycle hooks.

## Python (ships first)

Install:

```bash
pip install -e platform/sdk/python
```

Implement a plugin:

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

Lifecycle commands:

```bash
python my_plugin.py install
python my_plugin.py launch -- --help
python my_plugin.py health
python my_plugin.py self-test
python my_plugin.py manifest
python my_plugin.py ai-context
```

Source: [`platform/sdk/python`](https://github.com/whitehathackerpr/cybersec-tools-installer/tree/main/platform/sdk/python).

## Go (stub)

Python SDK ships first. The Go SDK will expose the same lifecycle:

`Install`, `Uninstall`, `Update`, `Launch`, `Configure`, `Validate`, `HealthCheck`, `SelfTest`, `GenerateReport`, `AIContext`.

Source: [`platform/sdk/go`](https://github.com/whitehathackerpr/cybersec-tools-installer/tree/main/platform/sdk/go).

## Node.js (stub)

Coming after the Python SDK. Manifests remain language-agnostic.

Source: [`platform/sdk/node`](https://github.com/whitehathackerpr/cybersec-tools-installer/tree/main/platform/sdk/node).

## Related

- [Plugin Guide](/plugin-guide)
- [Custom Tools](/custom-tools)
- [Contributing](/contributing)
