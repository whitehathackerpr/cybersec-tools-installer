use async_trait::async_trait;

use super::{AdapterResult, Artifact, InstallAdapter};
use crate::error::Result;
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

/// Installs first-party Python capability plugins into the platform data dir.
pub struct PythonPluginAdapter;

#[async_trait]
impl InstallAdapter for PythonPluginAdapter {
    fn name(&self) -> &'static str {
        "python"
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
        let script_rel = manifest
            .install
            .as_ref()
            .and_then(|i| i.script_path.clone())
            .ok_or_else(|| crate::Error::msg(format!("no script_path for {}", manifest.id)))?;

        // Resolve relative to plugin source or repo root
        let candidates = [
            paths.plugins.join(&manifest.id).join(&script_rel),
            paths.plugins.join(&script_rel),
            std::env::current_dir()?.join(&script_rel),
            std::env::current_dir()?
                .join("platform/plugins/first-party")
                .join(&manifest.id)
                .join(&script_rel),
            std::env::current_dir()?.join("custom_tools").join(
                std::path::Path::new(&script_rel)
                    .file_name()
                    .unwrap_or_default(),
            ),
        ];

        let src = candidates
            .into_iter()
            .find(|p| p.exists())
            .ok_or_else(|| {
                crate::Error::msg(format!(
                    "python script not found for {}: {script_rel}",
                    manifest.id
                ))
            })?;

        let dest_dir = paths.plugins.join(&manifest.id);
        std::fs::create_dir_all(&dest_dir)?;
        let dest = dest_dir.join(src.file_name().unwrap());
        std::fs::copy(&src, &dest)?;

        // Copy plugin.json if present alongside
        if let Some(parent) = src.parent() {
            let pj = parent.join("plugin.json");
            if pj.exists() {
                let _ = std::fs::copy(&pj, dest_dir.join("plugin.json"));
            }
        }

        let binary_name = manifest
            .launch_binary()
            .unwrap_or(manifest.id.as_str())
            .to_string();
        let python = if which::which("python3").is_ok() {
            "python3"
        } else {
            "python"
        };

        let mut artifacts = vec![
            Artifact {
                path: dest.display().to_string(),
                kind: "file".into(),
            },
            Artifact {
                path: dest_dir.display().to_string(),
                kind: "directory".into(),
            },
        ];

        #[cfg(unix)]
        {
            let wrapper = paths.bin.join(&binary_name);
            std::fs::write(
                &wrapper,
                format!("#!/usr/bin/env bash\nexec {python} \"{}\" \"$@\"\n", dest.display()),
            )?;
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&wrapper)?.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&wrapper, perms)?;
            artifacts.push(Artifact {
                path: wrapper.display().to_string(),
                kind: "symlink".into(),
            });
        }
        #[cfg(windows)]
        {
            let wrapper = paths.bin.join(format!("{binary_name}.cmd"));
            std::fs::write(
                &wrapper,
                format!(
                    "@echo off\r\n{python} \"{}\" %*\r\n",
                    dest.display()
                ),
            )?;
            artifacts.push(Artifact {
                path: wrapper.display().to_string(),
                kind: "symlink".into(),
            });
        }

        Ok(AdapterResult {
            method: "python".into(),
            binary_path: Some(paths.bin.join(&binary_name).display().to_string()),
            install_path: Some(dest_dir.display().to_string()),
            artifacts,
        })
    }

    async fn uninstall(
        &self,
        _manifest: &PluginManifest,
        _paths: &PlatformPaths,
        artifacts: &[Artifact],
    ) -> Result<()> {
        for a in artifacts {
            match a.kind.as_str() {
                "directory" => {
                    let _ = std::fs::remove_dir_all(&a.path);
                }
                _ => {
                    let _ = std::fs::remove_file(&a.path);
                }
            }
        }
        Ok(())
    }
}
