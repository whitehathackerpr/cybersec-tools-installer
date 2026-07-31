use async_trait::async_trait;

use super::{run_cmd, AdapterResult, Artifact, InstallAdapter};
use crate::error::Result;
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

pub struct GoAdapter;

#[async_trait]
impl InstallAdapter for GoAdapter {
    fn name(&self) -> &'static str {
        "go"
    }

    fn available(&self, host: &HostPlatform) -> bool {
        host.has_go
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
            .and_then(|i| i.go_package.clone())
            .ok_or_else(|| crate::Error::msg(format!("no go_package for {}", manifest.id)))?;

        run_cmd("go", &["install", &pkg]).await?;

        let binary_name = manifest
            .launch_binary()
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                pkg.rsplit('/')
                    .next()
                    .unwrap_or("tool")
                    .split('@')
                    .next()
                    .unwrap_or("tool")
                    .to_string()
            });

        let gopath = std::env::var("GOPATH").unwrap_or_else(|_| {
            dirs::home_dir()
                .map(|h| h.join("go").display().to_string())
                .unwrap_or_else(|| "go".into())
        });
        let src = std::path::Path::new(&gopath).join("bin").join(&binary_name);
        let mut artifacts = vec![Artifact {
            path: pkg,
            kind: "package".into(),
        }];

        let binary_path = if src.exists() {
            #[cfg(unix)]
            {
                let dest = paths.bin.join(&binary_name);
                let _ = std::fs::remove_file(&dest);
                std::os::unix::fs::symlink(&src, &dest)?;
                artifacts.push(Artifact {
                    path: dest.display().to_string(),
                    kind: "symlink".into(),
                });
            }
            #[cfg(windows)]
            {
                let dest = paths.bin.join(format!("{binary_name}.exe"));
                std::fs::copy(&src, &dest)?;
                artifacts.push(Artifact {
                    path: dest.display().to_string(),
                    kind: "binary".into(),
                });
            }
            Some(src.display().to_string())
        } else {
            which::which(&binary_name)
                .ok()
                .map(|p| p.display().to_string())
        };

        Ok(AdapterResult {
            method: "go".into(),
            binary_path,
            install_path: Some(gopath),
            artifacts,
        })
    }

    async fn uninstall(
        &self,
        _manifest: &PluginManifest,
        _paths: &PlatformPaths,
        artifacts: &[Artifact],
    ) -> Result<()> {
        for a in artifacts.iter().filter(|a| a.kind == "symlink" || a.kind == "binary") {
            let _ = std::fs::remove_file(&a.path);
        }
        Ok(())
    }
}
