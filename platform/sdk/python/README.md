# CyberSec OS Python Plugin SDK

## Install

```bash
pip install -e platform/sdk/python
```

## Implement a plugin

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

## Lifecycle commands

```bash
python my_plugin.py install
python my_plugin.py launch -- --help
python my_plugin.py health
python my_plugin.py self-test
python my_plugin.py manifest
python my_plugin.py ai-context
```

See `examples/echo_plugin.py`.
