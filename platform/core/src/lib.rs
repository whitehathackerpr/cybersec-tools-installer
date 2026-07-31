//! CyberSec OS platform core.
//!
//! Hexagonal architecture:
//! - Domain: plugins, installations, projects
//! - Ports: InstallAdapter, PluginStore, CacheStore
//! - Adapters: package managers, SQLite, HTTP cache

pub mod ai;
pub mod backup;
pub mod cache;
pub mod db;
pub mod doctor;
pub mod docker;
pub mod error;
pub mod ethics;
pub mod events;
pub mod install;
pub mod paths;
pub mod plugin;
pub mod platform;
pub mod profiles;
pub mod reporting;
pub mod services;
pub mod signing;
pub mod workflow;

pub use error::{Error, Result};
pub use paths::PlatformPaths;
pub use platform::{Arch, HostPlatform, OsKind};
pub use services::Platform;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MIN_PLUGIN_PLATFORM: &str = "0.1.0";
