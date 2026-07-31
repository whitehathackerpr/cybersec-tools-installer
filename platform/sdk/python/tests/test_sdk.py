from cybersec_sdk import PluginBase, PluginContext, load_manifest, validate_manifest
from cybersec_sdk.base import PluginError


class Dummy(PluginBase):
    plugin_id = "dummy"
    name = "Dummy"
    version = "0.1.0"

    def install(self, ctx):
        return {"status": "installed"}

    def launch(self, args, ctx):
        return 0


def test_validate_and_manifest():
    p = Dummy()
    assert p.validate()
    m = p.to_manifest()
    validate_manifest(m)
    assert m["id"] == "dummy"


def test_health_and_ai():
    p = Dummy()
    ctx = PluginContext.from_env()
    assert p.health_check(ctx)["healthy"] is True
    assert p.ai_context(ctx)["id"] == "dummy"
