//! Docker / Podman runtime helpers for install + launch + workflow steps.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerRunProfile {
    pub image: String,
    #[serde(default)]
    pub entrypoint: Option<String>,
    #[serde(default)]
    pub ports: Vec<String>,
    #[serde(default)]
    pub volumes: Vec<String>,
    #[serde(default)]
    pub env: Vec<(String, String)>,
    #[serde(default)]
    pub network: Option<String>,
    #[serde(default)]
    pub workdir: Option<String>,
    #[serde(default)]
    pub remove: bool,
    #[serde(default)]
    pub tty: bool,
}

impl DockerRunProfile {
    pub fn from_manifest(manifest: &PluginManifest) -> Result<Self> {
        let docker = manifest.docker.clone().unwrap_or_default();
        let image = docker
            .image
            .or_else(|| {
                manifest
                    .install
                    .as_ref()
                    .and_then(|i| i.docker_image.clone())
            })
            .ok_or_else(|| Error::msg(format!("plugin {} has no docker image", manifest.id)))?;
        let tag = docker.tag.unwrap_or_else(|| "latest".into());
        let full = if image.contains(':') {
            image
        } else {
            format!("{image}:{tag}")
        };
        let env = docker
            .env
            .iter()
            .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
            .collect();
        Ok(Self {
            image: full,
            entrypoint: docker.entrypoint,
            ports: docker.ports,
            volumes: docker.volumes,
            env,
            network: docker.network,
            workdir: docker.workdir,
            remove: true,
            tty: false,
        })
    }

    pub fn build_args(&self, cmd_args: &[String], mount_cwd: Option<&Path>) -> Vec<String> {
        let mut args = vec!["run".to_string()];
        if self.remove {
            args.push("--rm".into());
        }
        if self.tty {
            args.push("-t".into());
        }
        for p in &self.ports {
            args.push("-p".into());
            args.push(p.clone());
        }
        for v in &self.volumes {
            args.push("-v".into());
            args.push(v.clone());
        }
        if let Some(cwd) = mount_cwd {
            args.push("-v".into());
            args.push(format!("{}:/work", cwd.display()));
            args.push("-w".into());
            args.push(self.workdir.clone().unwrap_or_else(|| "/work".into()));
        } else if let Some(w) = &self.workdir {
            args.push("-w".into());
            args.push(w.clone());
        }
        for (k, v) in &self.env {
            args.push("-e".into());
            args.push(format!("{k}={v}"));
        }
        if let Some(net) = &self.network {
            args.push("--network".into());
            args.push(net.clone());
        }
        if let Some(ep) = &self.entrypoint {
            args.push("--entrypoint".into());
            args.push(ep.clone());
        }
        args.push(self.image.clone());
        args.extend(cmd_args.iter().cloned());
        args
    }
}

pub fn runtime(host: &HostPlatform) -> Result<&'static str> {
    if host.has_docker {
        Ok("docker")
    } else if host.has_podman {
        Ok("podman")
    } else {
        Err(Error::AdapterUnavailable("docker/podman".into()))
    }
}

pub fn pull(host: &HostPlatform, image: &str) -> Result<()> {
    let rt = runtime(host)?;
    let status = std::process::Command::new(rt)
        .args(["pull", image])
        .status()
        .map_err(|e| Error::CommandFailed {
            cmd: format!("{rt} pull {image}"),
            detail: e.to_string(),
        })?;
    if !status.success() {
        return Err(Error::CommandFailed {
            cmd: format!("{rt} pull {image}"),
            detail: format!("exit {status}"),
        });
    }
    Ok(())
}

pub fn run_profile(
    host: &HostPlatform,
    profile: &DockerRunProfile,
    cmd_args: &[String],
    cwd: &Path,
) -> Result<(i32, String)> {
    let rt = runtime(host)?;
    let args = profile.build_args(cmd_args, Some(cwd));
    let output = std::process::Command::new(rt)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| Error::CommandFailed {
            cmd: format!("{rt} {}", args.join(" ")),
            detail: e.to_string(),
        })?;
    let mut text = String::from_utf8_lossy(&output.stdout).to_string();
    let err = String::from_utf8_lossy(&output.stderr);
    if !err.trim().is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&err);
    }
    Ok((output.status.code().unwrap_or(1), text))
}

pub fn run_plugin_container(
    host: &HostPlatform,
    _paths: &PlatformPaths,
    manifest: Option<&PluginManifest>,
    args: &[String],
    cwd: &Path,
) -> Result<(i32, String)> {
    let manifest = manifest.ok_or_else(|| Error::msg("docker step requires a plugin manifest"))?;
    let profile = DockerRunProfile::from_manifest(manifest)?;
    // Ensure image present (best-effort pull)
    let _ = pull(host, &profile.image);
    run_profile(host, &profile, args, cwd)
}

/// Write a platform bin shim that launches the plugin via Docker/Podman.
pub fn write_docker_shim(
    paths: &PlatformPaths,
    host: &HostPlatform,
    manifest: &PluginManifest,
) -> Result<PathBuf> {
    let rt = runtime(host)?;
    let profile = DockerRunProfile::from_manifest(manifest)?;
    let name = manifest
        .launch_binary()
        .unwrap_or(manifest.id.as_str())
        .to_string();

    let run_args = profile.build_args(&[], None);
    // Replace trailing image-only with image + "$@"
    let image = profile.image.clone();

    #[cfg(windows)]
    {
        let shim = paths.bin.join(format!("{name}.cmd"));
        let ports = profile
            .ports
            .iter()
            .map(|p| format!("-p {p}"))
            .collect::<Vec<_>>()
            .join(" ");
        let vols = profile
            .volumes
            .iter()
            .map(|v| format!("-v \"{v}\""))
            .collect::<Vec<_>>()
            .join(" ");
        let content = format!(
            "@echo off\r\n{rt} run --rm {ports} {vols} {image} %*\r\n"
        );
        std::fs::write(&shim, content)?;
        let _ = run_args;
        Ok(shim)
    }
    #[cfg(unix)]
    {
        let shim = paths.bin.join(&name);
        let ports = profile
            .ports
            .iter()
            .map(|p| format!("-p {p}"))
            .collect::<Vec<_>>()
            .join(" ");
        let vols = profile
            .volumes
            .iter()
            .map(|v| format!("-v '{v}'"))
            .collect::<Vec<_>>()
            .join(" ");
        let content = format!(
            "#!/usr/bin/env bash\nset -euo pipefail\nexec {rt} run --rm {ports} {vols} {image} \"$@\"\n"
        );
        std::fs::write(&shim, content)?;
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&shim)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&shim, perms)?;
        let _ = run_args;
        Ok(shim)
    }
}

pub fn compose_up(host: &HostPlatform, file: &Path, profiles: &[&str]) -> Result<()> {
    let rt = runtime(host)?;
    let mut args = vec![
        "compose".into(),
        "-f".into(),
        file.display().to_string(),
        "up".into(),
        "-d".into(),
    ];
    for p in profiles {
        args.push("--profile".into());
        args.push((*p).into());
    }
    let status = std::process::Command::new(rt)
        .args(&args)
        .status()
        .map_err(|e| Error::msg(e.to_string()))?;
    if !status.success() {
        return Err(Error::msg(format!("compose up failed: {status}")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::{DockerSpec, Entrypoints, InstallSpec, PluginManifest};

    #[test]
    fn builds_run_args() {
        let profile = DockerRunProfile {
            image: "instrumentisto/nmap:latest".into(),
            entrypoint: None,
            ports: vec![],
            volumes: vec![],
            env: vec![],
            network: None,
            workdir: Some("/work".into()),
            remove: true,
            tty: false,
        };
        let args = profile.build_args(&["-F".into(), "scanme.nmap.org".into()], None);
        assert!(args.contains(&"run".into()));
        assert!(args.contains(&"--rm".into()));
        assert_eq!(args.last().map(String::as_str), Some("scanme.nmap.org"));
    }

    #[test]
    fn profile_from_manifest() {
        let m = PluginManifest {
            id: "nmap".into(),
            name: "Nmap".into(),
            version: "1.0.0".into(),
            author: "t".into(),
            description: "d".into(),
            homepage: None,
            icon: None,
            license: "Nmap".into(),
            min_platform_version: "0.1.0".into(),
            os: vec!["linux".into()],
            permissions: vec!["docker".into()],
            category: "network".into(),
            tags: vec![],
            dependencies: vec![],
            install: Some(InstallSpec {
                method: "docker".into(),
                docker_image: Some("instrumentisto/nmap".into()),
                ..Default::default()
            }),
            entrypoints: Entrypoints {
                launch: Some("nmap".into()),
                ..Default::default()
            },
            docker: Some(DockerSpec {
                image: Some("instrumentisto/nmap".into()),
                tag: Some("latest".into()),
                ..Default::default()
            }),
            ai: None,
            documentation: None,
            examples: vec![],
            update_url: None,
            signature: None,
            checksum_sha256: None,
        };
        let p = DockerRunProfile::from_manifest(&m).unwrap();
        assert_eq!(p.image, "instrumentisto/nmap:latest");
    }
}
