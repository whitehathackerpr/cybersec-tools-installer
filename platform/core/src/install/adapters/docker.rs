use async_trait::async_trait;

use super::{command_exists, run_cmd, AdapterResult, Artifact, InstallAdapter};
use crate::error::Result;
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

pub struct DockerAdapter;

fn runtime(host: &HostPlatform) -> Option<&'static str> {
    if host.has_docker {
        Some("docker")
    } else if host.has_podman {
        Some("podman")
    } else {
        None
    }
}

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
        _paths: &PlatformPaths,
        host: &HostPlatform,
    ) -> Result<AdapterResult> {
        let rt = runtime(host).ok_or_else(|| crate::Error::AdapterUnavailable("docker".into()))?;
        let image = manifest
            .docker
            .as_ref()
            .and_then(|d| d.image.clone())
            .or_else(|| {
                manifest
                    .install
                    .as_ref()
                    .and_then(|i| i.docker_image.clone())
            })
            .ok_or_else(|| crate::Error::msg(format!("no docker image for {}", manifest.id)))?;

        let tag = manifest
            .docker
            .as_ref()
            .and_then(|d| d.tag.clone())
            .unwrap_or_else(|| "latest".into());
        let full = if image.contains(':') {
            image
        } else {
            format!("{image}:{tag}")
        };

        run_cmd(rt, &["pull", &full]).await?;

        Ok(AdapterResult {
            method: "docker".into(),
            binary_path: Some(full.clone()),
            install_path: None,
            artifacts: vec![Artifact {
                path: full,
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
        let rt = if command_exists("docker") {
            "docker"
        } else if command_exists("podman") {
            "podman"
        } else {
            return Ok(());
        };
        for a in artifacts.iter().filter(|a| a.kind == "package") {
            let _ = run_cmd(rt, &["rmi", &a.path]).await;
        }
        Ok(())
    }
}
