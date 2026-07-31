use async_trait::async_trait;

use super::{run_cmd, AdapterResult, Artifact, InstallAdapter};
use crate::error::Result;
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

pub struct GitAdapter;

#[async_trait]
impl InstallAdapter for GitAdapter {
    fn name(&self) -> &'static str {
        "git"
    }

    fn available(&self, host: &HostPlatform) -> bool {
        host.has_git
    }

    async fn install(
        &self,
        manifest: &PluginManifest,
        paths: &PlatformPaths,
        _host: &HostPlatform,
    ) -> Result<AdapterResult> {
        let install = manifest
            .install
            .as_ref()
            .ok_or_else(|| crate::Error::msg("missing install spec"))?;
        let repo = install
            .repository
            .clone()
            .ok_or_else(|| crate::Error::msg(format!("no repository for {}", manifest.id)))?;
        let host_name = install.git_host.clone().unwrap_or_else(|| "github.com".into());
        let url = format!("https://{host_name}/{repo}.git");
        let dest = paths.tools.join(&manifest.id);

        if dest.exists() {
            run_cmd(
                "git",
                &["-C", &dest.display().to_string(), "pull", "--ff-only"],
            )
            .await?;
        } else {
            std::fs::create_dir_all(paths.tools.as_path())?;
            run_cmd(
                "git",
                &["clone", "--depth", "1", &url, &dest.display().to_string()],
            )
            .await?;
        }

        let req = dest.join("requirements.txt");
        if req.exists() {
            let python = if which::which("python3").is_ok() {
                "python3"
            } else if which::which("python").is_ok() {
                "python"
            } else {
                ""
            };
            if !python.is_empty() {
                let venv = &paths.venv;
                if !venv.join("pyvenv.cfg").exists() {
                    let _ = run_cmd(python, &["-m", "venv", &venv.display().to_string()]).await;
                }
                let pip = if cfg!(windows) {
                    venv.join("Scripts").join("pip.exe")
                } else {
                    venv.join("bin").join("pip")
                };
                if pip.exists() {
                    let _ = run_cmd(
                        &pip.display().to_string(),
                        &["install", "-r", &req.display().to_string()],
                    )
                    .await;
                }
            }
        }

        let binary_path = manifest.launch_binary().and_then(|b| {
            let candidate = dest.join(b);
            if candidate.exists() {
                Some(candidate.display().to_string())
            } else {
                which::which(b).ok().map(|p| p.display().to_string())
            }
        });

        Ok(AdapterResult {
            method: "git".into(),
            binary_path,
            install_path: Some(dest.display().to_string()),
            artifacts: vec![Artifact {
                path: dest.display().to_string(),
                kind: "directory".into(),
            }],
        })
    }

    async fn uninstall(
        &self,
        _manifest: &PluginManifest,
        _paths: &PlatformPaths,
        artifacts: &[Artifact],
    ) -> Result<()> {
        for a in artifacts.iter().filter(|a| a.kind == "directory") {
            let _ = std::fs::remove_dir_all(&a.path);
        }
        Ok(())
    }
}
