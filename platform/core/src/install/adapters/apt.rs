use async_trait::async_trait;

use super::{run_cmd, AdapterResult, Artifact, InstallAdapter};
use crate::error::Result;
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

pub struct AptAdapter;

#[async_trait]
impl InstallAdapter for AptAdapter {
    fn name(&self) -> &'static str {
        "apt"
    }

    fn available(&self, host: &HostPlatform) -> bool {
        host.has_apt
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
            .ok_or_else(|| crate::Error::msg(format!("no apt package for {}", manifest.id)))?;

        let mut packages = vec![pkg.clone()];
        if let Some(install) = &manifest.install {
            packages.extend(install.aliases.clone());
        }

        let mut last_err = None;
        for p in &packages {
            match run_cmd("apt-get", &["install", "-y", p]).await {
                Ok(_) => {
                    let binary = manifest
                        .launch_binary()
                        .map(|b| which::which(b).ok().map(|p| p.display().to_string()))
                        .flatten();
                    return Ok(AdapterResult {
                        method: "apt".into(),
                        binary_path: binary,
                        install_path: None,
                        artifacts: vec![Artifact {
                            path: p.clone(),
                            kind: "package".into(),
                        }],
                    });
                }
                Err(e) => last_err = Some(e),
            }
        }
        Err(last_err.unwrap_or_else(|| crate::Error::msg("apt install failed")))
    }

    async fn uninstall(
        &self,
        manifest: &PluginManifest,
        _paths: &PlatformPaths,
        artifacts: &[Artifact],
    ) -> Result<()> {
        let pkg = artifacts
            .iter()
            .find(|a| a.kind == "package")
            .map(|a| a.path.clone())
            .or_else(|| manifest.install.as_ref().and_then(|i| i.package.clone()));
        if let Some(p) = pkg {
            let _ = run_cmd("apt-get", &["remove", "-y", &p]).await;
        }
        Ok(())
    }
}
