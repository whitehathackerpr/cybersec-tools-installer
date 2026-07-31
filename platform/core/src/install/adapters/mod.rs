use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub path: String,
    pub kind: String, // binary | symlink | directory | package | file
}

#[derive(Debug, Clone)]
pub struct AdapterResult {
    pub method: String,
    pub binary_path: Option<String>,
    pub install_path: Option<String>,
    pub artifacts: Vec<Artifact>,
}

#[async_trait]
pub trait InstallAdapter: Send + Sync {
    fn name(&self) -> &'static str;
    fn available(&self, host: &HostPlatform) -> bool;
    async fn install(
        &self,
        manifest: &PluginManifest,
        paths: &PlatformPaths,
        host: &HostPlatform,
    ) -> Result<AdapterResult>;
    async fn update(
        &self,
        manifest: &PluginManifest,
        paths: &PlatformPaths,
        host: &HostPlatform,
    ) -> Result<AdapterResult> {
        self.install(manifest, paths, host).await
    }
    async fn uninstall(
        &self,
        manifest: &PluginManifest,
        paths: &PlatformPaths,
        artifacts: &[Artifact],
    ) -> Result<()>;
}

pub mod apt;
pub mod binary;
pub mod brew;
pub mod docker;
pub mod git;
pub mod go;
pub mod pip;
pub mod python_plugin;
pub mod winget;

pub use apt::AptAdapter;
pub use binary::BinaryAdapter;
pub use brew::BrewAdapter;
pub use docker::DockerAdapter;
pub use git::GitAdapter;
pub use go::GoAdapter;
pub use pip::PipAdapter;
pub use python_plugin::PythonPluginAdapter;
pub use winget::WingetAdapter;

/// Resolve the best adapter for a plugin on this host.
pub fn resolve_adapter(
    method: &str,
    host: &HostPlatform,
) -> Option<Box<dyn InstallAdapter>> {
    let adapters: Vec<Box<dyn InstallAdapter>> = vec![
        Box::new(AptAdapter),
        Box::new(BrewAdapter),
        Box::new(WingetAdapter),
        Box::new(PipAdapter),
        Box::new(GoAdapter),
        Box::new(GitAdapter),
        Box::new(BinaryAdapter),
        Box::new(PythonPluginAdapter),
        Box::new(DockerAdapter),
    ];

    // Prefer exact method match when available
    for a in &adapters {
        if a.name() == method && a.available(host) {
            return Some(dyn_clone(a.name()));
        }
    }

    // Cross-platform remapping for package plugins
    if matches!(method, "apt" | "brew" | "winget" | "dnf" | "pacman") {
        match host.os {
            crate::platform::OsKind::Linux if host.has_apt => return Some(Box::new(AptAdapter)),
            crate::platform::OsKind::Macos if host.has_brew => return Some(Box::new(BrewAdapter)),
            crate::platform::OsKind::Windows if host.has_winget => {
                return Some(Box::new(WingetAdapter))
            }
            _ => {}
        }
    }

    None
}

fn dyn_clone(name: &str) -> Box<dyn InstallAdapter> {
    match name {
        "apt" => Box::new(AptAdapter),
        "brew" => Box::new(BrewAdapter),
        "winget" => Box::new(WingetAdapter),
        "pip" => Box::new(PipAdapter),
        "go" => Box::new(GoAdapter),
        "git" => Box::new(GitAdapter),
        "binary" => Box::new(BinaryAdapter),
        "python" => Box::new(PythonPluginAdapter),
        "docker" => Box::new(DockerAdapter),
        _ => Box::new(BinaryAdapter),
    }
}

pub async fn run_cmd(program: &str, args: &[&str]) -> Result<std::process::Output> {
    let output = tokio::process::Command::new(program)
        .args(args)
        .output()
        .await
        .map_err(|e| crate::Error::CommandFailed {
            cmd: format!("{program} {}", args.join(" ")),
            detail: e.to_string(),
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(crate::Error::CommandFailed {
            cmd: format!("{program} {}", args.join(" ")),
            detail: format!("status={} stderr={stderr} stdout={stdout}", output.status),
        });
    }
    Ok(output)
}

pub fn command_exists(name: &str) -> bool {
    which::which(name).is_ok()
}
