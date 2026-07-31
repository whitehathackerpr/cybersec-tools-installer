pub mod manifest;
pub mod registry;

pub use manifest::{InstallSpec, PluginManifest, Entrypoints};
pub use registry::PluginRegistry;
