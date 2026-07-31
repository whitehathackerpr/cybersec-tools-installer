pub mod manifest;
pub mod registry;

pub use manifest::{DockerSpec, Entrypoints, InstallSpec, PluginManifest};
pub use registry::PluginRegistry;
