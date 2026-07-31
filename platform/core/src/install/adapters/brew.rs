use async_trait::async_trait;

use super::{run_cmd, AdapterResult, Artifact, InstallAdapter};
use crate::error::Result;
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

pub struct BrewAdapter;

#[async_trait]
impl InstallAdapter for BrewAdapter {
    fn name(&self) -> &'static str {
        "brew"
    }

    fn available(&self, host: &HostPlatform) -> bool {
        host.has_brew
    }

    async fn install(
        &self,
        manifest: &PluginManifest,
        _paths: &PlatformPaths,
        host: &HostPlatform,
    ) -> Result<AdapterResult> {
        let pkg = manifest
            .package_for_os(host.os)
            .or_else(|| manifest.install.as_ref().and_then(|i| i.package.clone()))
            .ok_or_else(|| crate::Error::msg(format!("no brew package for {}", manifest.id)))?;

        run_cmd("brew", &["install", &pkg]).await?;
        let binary = manifest
            .launch_binary()
            .and_then(|b| which::which(b).ok())
            .map(|p| p.display().to_string());
        Ok(AdapterResult {
            method: "brew".into(),
            binary_path: binary,
            install_path: None,
            artifacts: vec![Artifact {
                path: pkg,
                kind: "package".into(),
            }],
        })
    }

    async fn update(
        &self,
        manifest: &PluginManifest,
        paths: &PlatformPaths,
        host: &HostPlatform,
    ) -> Result<AdapterResult> {
        if let Some(pkg) = manifest.package_for_os(host.os) {
            let _ = run_cmd("brew", &["upgrade", &pkg]).await;
        }
        self.install(manifest, paths, host).await
    }

    async fn uninstall(
        &self,
        _manifest: &PluginManifest,
        _paths: &PlatformPaths,
        artifacts: &[Artifact],
    ) -> Result<()> {
        if let Some(pkg) = artifacts.iter().find(|a| a.kind == "package") {
            let _ = run_cmd("brew", &["uninstall", &pkg.path]).await;
        }
        Ok(())
    }
}
