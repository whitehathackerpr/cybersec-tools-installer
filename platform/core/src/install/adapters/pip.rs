use std::path::PathBuf;

use async_trait::async_trait;

use super::{run_cmd, AdapterResult, Artifact, InstallAdapter};
use crate::error::Result;
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

pub struct PipAdapter;

async fn ensure_venv(paths: &PlatformPaths) -> Result<PathBuf> {
    let venv = &paths.venv;
    let python = if which::which("python3").is_ok() {
        "python3"
    } else {
        "python"
    };
    if !venv.join("pyvenv.cfg").exists() {
        std::fs::create_dir_all(venv)?;
        run_cmd(python, &["-m", "venv", &venv.display().to_string()]).await?;
    }
    Ok(venv.clone())
}

fn pip_bin(venv: &std::path::Path) -> PathBuf {
    if cfg!(windows) {
        venv.join("Scripts").join("pip.exe")
    } else {
        venv.join("bin").join("pip")
    }
}

fn scripts_dir(venv: &std::path::Path) -> PathBuf {
    if cfg!(windows) {
        venv.join("Scripts")
    } else {
        venv.join("bin")
    }
}

#[async_trait]
impl InstallAdapter for PipAdapter {
    fn name(&self) -> &'static str {
        "pip"
    }

    fn available(&self, host: &HostPlatform) -> bool {
        host.has_python
    }

    async fn install(
        &self,
        manifest: &PluginManifest,
        paths: &PlatformPaths,
        _host: &HostPlatform,
    ) -> Result<AdapterResult> {
        let pkg = manifest
            .install
            .as_ref()
            .and_then(|i| i.package.clone())
            .ok_or_else(|| crate::Error::msg(format!("no pip package for {}", manifest.id)))?;

        let venv = ensure_venv(paths).await?;
        let pip = pip_bin(&venv);
        run_cmd(
            &pip.display().to_string(),
            &["install", "--upgrade", &pkg],
        )
        .await?;

        let binary_name = manifest
            .launch_binary()
            .map(|s| s.to_string())
            .unwrap_or_else(|| pkg.clone());
        let script = scripts_dir(&venv).join(if cfg!(windows) {
            format!("{binary_name}.exe")
        } else {
            binary_name.clone()
        });

        let mut artifacts = vec![Artifact {
            path: pkg.clone(),
            kind: "package".into(),
        }];

        let binary_path = if script.exists() {
            #[cfg(unix)]
            {
                let link = paths.bin.join(&binary_name);
                let _ = std::fs::remove_file(&link);
                std::os::unix::fs::symlink(&script, &link)?;
                artifacts.push(Artifact {
                    path: link.display().to_string(),
                    kind: "symlink".into(),
                });
            }
            #[cfg(windows)]
            {
                // Write a small cmd shim
                let shim = paths.bin.join(format!("{binary_name}.cmd"));
                std::fs::write(
                    &shim,
                    format!("@echo off\r\n\"{}\" %*\r\n", script.display()),
                )?;
                artifacts.push(Artifact {
                    path: shim.display().to_string(),
                    kind: "symlink".into(),
                });
            }
            Some(script.display().to_string())
        } else {
            which::which(&binary_name)
                .ok()
                .map(|p| p.display().to_string())
        };

        Ok(AdapterResult {
            method: "pip".into(),
            binary_path,
            install_path: Some(venv.display().to_string()),
            artifacts,
        })
    }

    async fn uninstall(
        &self,
        manifest: &PluginManifest,
        paths: &PlatformPaths,
        artifacts: &[Artifact],
    ) -> Result<()> {
        let venv = &paths.venv;
        if venv.join("pyvenv.cfg").exists() {
            if let Some(pkg) = manifest.install.as_ref().and_then(|i| i.package.clone()) {
                let pip = pip_bin(venv);
                let _ = run_cmd(&pip.display().to_string(), &["uninstall", "-y", &pkg]).await;
            }
        }
        for a in artifacts.iter().filter(|a| a.kind == "symlink") {
            let _ = std::fs::remove_file(&a.path);
        }
        Ok(())
    }
}
