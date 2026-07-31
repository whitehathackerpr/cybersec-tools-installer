use async_trait::async_trait;

use super::{run_cmd, AdapterResult, Artifact, InstallAdapter};
use crate::error::Result;
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

pub struct WingetAdapter;

#[async_trait]
impl InstallAdapter for WingetAdapter {
    fn name(&self) -> &'static str {
        "winget"
    }

    fn available(&self, host: &HostPlatform) -> bool {
        host.has_winget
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
            .ok_or_else(|| crate::Error::msg(format!("no winget package for {}", manifest.id)))?;

        run_cmd(
            "winget",
            &[
                "install",
                "--id",
                &pkg,
                "-e",
                "--accept-package-agreements",
                "--accept-source-agreements",
            ],
        )
        .await?;

        let binary = manifest
            .launch_binary()
            .and_then(|b| which::which(b).ok())
            .map(|p| p.display().to_string());

        Ok(AdapterResult {
            method: "winget".into(),
            binary_path: binary,
            install_path: None,
            artifacts: vec![Artifact {
                path: pkg,
                kind: "package".into(),
            }],
        })
    }

    async fn uninstall(
        &self,
        _manifest: &PluginManifest,
        _paths: &PlatformPaths,
        artifacts: &[Artifact],
    ) -> Result<()> {
        if let Some(pkg) = artifacts.iter().find(|a| a.kind == "package") {
            let _ = run_cmd(
                "winget",
                &["uninstall", "--id", &pkg.path, "-e"],
            )
            .await;
        }
        Ok(())
    }
}
