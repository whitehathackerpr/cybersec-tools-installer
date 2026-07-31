use async_trait::async_trait;

use super::{command_exists, run_cmd, AdapterResult, Artifact, InstallAdapter};
use crate::docker::{self, DockerRunProfile};
use crate::error::Result;
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

pub struct DockerAdapter;

#[async_trait]
impl InstallAdapter for DockerAdapter {
    fn name(&self) -> &'static str {
        "docker"
    }

    fn available(&self, host: &HostPlatform) -> bool {
        host.has_docker || host.has_podman
    }

    async fn install(
        &self,
        manifest: &PluginManifest,
        paths: &PlatformPaths,
        host: &HostPlatform,
    ) -> Result<AdapterResult> {
        let profile = DockerRunProfile::from_manifest(manifest)?;
        docker::pull(host, &profile.image)?;
        let shim = docker::write_docker_shim(paths, host, manifest)?;

        Ok(AdapterResult {
            method: "docker".into(),
            binary_path: Some(shim.display().to_string()),
            install_path: Some(profile.image.clone()),
            artifacts: vec![
                Artifact {
                    path: profile.image,
                    kind: "package".into(),
                },
                Artifact {
                    path: shim.display().to_string(),
                    kind: "symlink".into(),
                },
            ],
        })
    }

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
        _manifest: &PluginManifest,
        _paths: &PlatformPaths,
        artifacts: &[Artifact],
    ) -> Result<()> {
        let rt = if command_exists("docker") {
            "docker"
        } else if command_exists("podman") {
            "podman"
        } else {
            return Ok(());
        };
        for a in artifacts {
            match a.kind.as_str() {
                "package" => {
                    let _ = run_cmd(rt, &["rmi", &a.path]).await;
                }
                "symlink" | "binary" => {
                    let _ = std::fs::remove_file(&a.path);
                }
                _ => {}
            }
        }
        Ok(())
    }
}
