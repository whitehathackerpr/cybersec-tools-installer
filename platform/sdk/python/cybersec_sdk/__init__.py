"""CyberSec OS Python Plugin SDK."""

from .base import PluginBase
from .manifest import load_manifest

__all__ = ["PluginBase", "load_manifest"]
__version__ = "0.1.0"
