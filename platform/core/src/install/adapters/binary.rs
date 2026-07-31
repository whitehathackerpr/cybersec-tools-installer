use std::path::PathBuf;

use async_trait::async_trait;
use futures_util::StreamExt;

use super::{AdapterResult, Artifact, InstallAdapter};
use crate::cache::DownloadCache;
use crate::error::{Error, Result};
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginManifest;

pub struct BinaryAdapter;

fn resolve_url(manifest: &PluginManifest, host: &HostPlatform) -> Result<String> {
    let install = manifest
        .install
        .as_ref()
        .ok_or_else(|| Error::msg("missing install spec"))?;

    if let Some(map) = &install.download_urls {
        let key = format!("{}/{}", host.os.as_str(), host.arch.as_str());
        if let Some(v) = map.get(&key).and_then(|v| v.as_str()) {
            return Ok(v.to_string());
        }
        if let Some(v) = map.get(host.os.as_str()).and_then(|v| v.as_str()) {
            return Ok(v.to_string());
        }
    }

    if let Some(url) = &install.download_url {
        return Ok(url.clone());
    }

    Err(Error::msg(format!(
        "no download_url for {} on {}/{}",
        manifest.id,
        host.os,
        host.arch.as_str()
    )))
}

async fn download_to(url: &str, dest: &PathBuf) -> Result<()> {
    let client = reqwest::Client::builder()
        .user_agent(format!("cybersec-os/{}", crate::VERSION))
        .build()?;
    let resp = client.get(url).send().await?.error_for_status()?;
    let mut stream = resp.bytes_stream();
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut file = tokio::fs::File::create(dest).await?;
    use tokio::io::AsyncWriteExt;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        file.write_all(&chunk).await?;
    }
    file.flush().await?;
    Ok(())
}

#[async_trait]
impl InstallAdapter for BinaryAdapter {
    fn name(&self) -> &'static str {
        "binary"
    }

    fn available(&self, _host: &HostPlatform) -> bool {
        true
    }

    async fn install(
        &self,
        manifest: &PluginManifest,
        paths: &PlatformPaths,
        host: &HostPlatform,
    ) -> Result<AdapterResult> {
        let url = resolve_url(manifest, host)?;
        let expected = manifest
            .install
            .as_ref()
            .and_then(|i| i.checksum_sha256.clone());

        let cache = DownloadCache::new(paths.cache.clone());
        cache.ensure_root()?;

        let cached = if let Some(p) = cache.get_if_present(&url) {
            p
        } else {
            let tmp = paths.cache.join(format!("{}.partial", DownloadCache::key_for_url(&url)));
            download_to(&url, &tmp).await?;
            cache.store_from_temp(&url, &tmp)?
        };

        if let Some(exp) = &expected {
            DownloadCache::verify_file(&cached, exp)?;
        } else if crate::signing::PluginSigner::require_checksum_env() {
            return Err(Error::msg(format!(
                "plugin {} binary download missing install.checksum_sha256 (CYBERSEC_REQUIRE_CHECKSUM/SIGNATURE set)",
                manifest.id
            )));
        }

        let binary_name = manifest
            .launch_binary()
            .unwrap_or(manifest.id.as_str())
            .to_string();
        let dest_dir = paths.tools.join(&manifest.id);
        std::fs::create_dir_all(&dest_dir)?;

        let ext = cached
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        let mut artifacts = vec![Artifact {
            path: dest_dir.display().to_string(),
            kind: "directory".into(),
        }];

        let binary_path = if matches!(ext.as_str(), "zip" | "gz" | "tgz" | "xz") {
            let archive_dest = dest_dir.join(cached.file_name().unwrap());
            std::fs::copy(&cached, &archive_dest)?;
            artifacts.push(Artifact {
                path: archive_dest.display().to_string(),
                kind: "file".into(),
            });
            Some(archive_dest.display().to_string())
        } else {
            let bin_dest = if cfg!(windows) && !binary_name.ends_with(".exe") {
                dest_dir.join(format!("{binary_name}.exe"))
            } else {
                dest_dir.join(&binary_name)
            };
            std::fs::copy(&cached, &bin_dest)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = std::fs::metadata(&bin_dest)?.permissions();
                perms.set_mode(0o755);
                std::fs::set_permissions(&bin_dest, perms)?;
                let link = paths.bin.join(&binary_name);
                let _ = std::fs::remove_file(&link);
                std::os::unix::fs::symlink(&bin_dest, &link)?;
                artifacts.push(Artifact {
                    path: link.display().to_string(),
                    kind: "symlink".into(),
                });
            }
            #[cfg(windows)]
            {
                let shim = paths.bin.join(format!("{binary_name}.cmd"));
                std::fs::write(
                    &shim,
                    format!("@echo off\r\n\"{}\" %*\r\n", bin_dest.display()),
                )?;
                artifacts.push(Artifact {
                    path: shim.display().to_string(),
                    kind: "symlink".into(),
                });
            }
            artifacts.push(Artifact {
                path: bin_dest.display().to_string(),
                kind: "binary".into(),
            });
            Some(bin_dest.display().to_string())
        };

        Ok(AdapterResult {
            method: "binary".into(),
            binary_path,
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
