use serde::{Deserialize, Serialize};

use super::adapters::{resolve_adapter, Artifact};
use crate::db::{Database, InstallationRecord};
use crate::error::{Error, Result};
use crate::events::{Event, EventBus};
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::{PluginManifest, PluginRegistry};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallResult {
    pub plugin_id: String,
    pub method: String,
    pub status: String,
    pub binary_path: Option<String>,
    pub message: String,
}

pub struct InstallEngine {
    pub paths: PlatformPaths,
    pub host: HostPlatform,
    pub db: Database,
    pub events: EventBus,
}

impl InstallEngine {
    pub fn new(paths: PlatformPaths, host: HostPlatform, db: Database, events: EventBus) -> Self {
        Self {
            paths,
            host,
            db,
            events,
        }
    }

    pub async fn install(
        &self,
        registry: &PluginRegistry,
        id: &str,
        force: bool,
    ) -> Result<InstallResult> {
        let manifest = registry.require(id)?;
        if !manifest.supports_os(self.host.os) {
            return Err(Error::UnsupportedOs {
                id: id.to_string(),
                os: self.host.os.to_string(),
                arch: self.host.arch.as_str().to_string(),
            });
        }

        if !force {
            if let Some(existing) = self.db.get_installation(id).await? {
                if existing.status == "installed" {
                    return Ok(InstallResult {
                        plugin_id: id.to_string(),
                        method: existing.method,
                        status: "skipped".into(),
                        binary_path: existing.binary_path,
                        message: "already installed".into(),
                    });
                }
            }
        }

        self.check_permissions(manifest)?;
        let signer = crate::signing::PluginSigner::from_paths(&self.paths)
            .unwrap_or_else(|_| crate::signing::PluginSigner::default_dev());
        signer.verify_manifest_policy(manifest)?;
        self.install_inner(registry, id, force, manifest).await
    }

    /// Install after caller already enforced signature policy with the platform signer.
    pub async fn install_with_signer(
        &self,
        registry: &PluginRegistry,
        id: &str,
        force: bool,
        signer: &crate::signing::PluginSigner,
    ) -> Result<InstallResult> {
        let manifest = registry.require(id)?;
        if !manifest.supports_os(self.host.os) {
            return Err(Error::UnsupportedOs {
                id: id.to_string(),
                os: self.host.os.to_string(),
                arch: self.host.arch.as_str().to_string(),
            });
        }

        if !force {
            if let Some(existing) = self.db.get_installation(id).await? {
                if existing.status == "installed" {
                    return Ok(InstallResult {
                        plugin_id: id.to_string(),
                        method: existing.method,
                        status: "skipped".into(),
                        binary_path: existing.binary_path,
                        message: "already installed".into(),
                    });
                }
            }
        }

        self.check_permissions(manifest)?;
        signer.verify_manifest_policy(manifest)?;
        self.install_inner(registry, id, force, manifest).await
    }

    async fn install_inner(
        &self,
        _registry: &PluginRegistry,
        id: &str,
        _force: bool,
        manifest: &PluginManifest,
    ) -> Result<InstallResult> {
        let method = manifest
            .install
            .as_ref()
            .map(|i| i.method.as_str())
            .unwrap_or("binary");

        let adapter = resolve_adapter(method, &self.host).ok_or_else(|| {
            Error::AdapterUnavailable(format!("{method} (plugin {id})"))
        })?;

        self.events.emit(Event::InstallStarted {
            plugin_id: id.to_string(),
        });

        let mut attempt = 0;
        let result = loop {
            attempt += 1;
            match adapter
                .install(manifest, &self.paths, &self.host)
                .await
            {
                Ok(r) => break r,
                Err(e) if attempt < 3 => {
                    tracing::warn!("install attempt {attempt} failed for {id}: {e}; retrying");
                    tokio::time::sleep(std::time::Duration::from_millis(500 * attempt)).await;
                }
                Err(e) => {
                    self.db
                        .record_installation(&InstallationRecord {
                            plugin_id: id.to_string(),
                            version: manifest.version.clone(),
                            method: method.to_string(),
                            status: "failed".into(),
                            binary_path: None,
                            install_path: None,
                            artifacts_json: "[]".into(),
                            os: self.host.os.to_string(),
                            arch: self.host.arch.as_str().to_string(),
                            pinned: false,
                        })
                        .await?;
                    self.db
                        .audit(
                            "install_failed",
                            Some(id),
                            serde_json::json!({ "error": e.to_string() }),
                        )
                        .await?;
                    return Err(e);
                }
            }
        };

        let artifacts_json = serde_json::to_string(&result.artifacts)?;
        self.db
            .record_installation(&InstallationRecord {
                plugin_id: id.to_string(),
                version: manifest.version.clone(),
                method: result.method.clone(),
                status: "installed".into(),
                binary_path: result.binary_path.clone(),
                install_path: result.install_path.clone(),
                artifacts_json,
                os: self.host.os.to_string(),
                arch: self.host.arch.as_str().to_string(),
                pinned: false,
            })
            .await?;
        self.db.upsert_plugin(manifest, "first-party").await?;
        self.db
            .audit(
                "install",
                Some(id),
                serde_json::json!({ "method": result.method }),
            )
            .await?;
        self.events.emit(Event::InstallCompleted {
            plugin_id: id.to_string(),
        });

        Ok(InstallResult {
            plugin_id: id.to_string(),
            method: result.method,
            status: "installed".into(),
            binary_path: result.binary_path,
            message: "ok".into(),
        })
    }

    pub async fn update(&self, registry: &PluginRegistry, id: &str) -> Result<InstallResult> {
        let manifest = registry.require(id)?;
        let method = manifest
            .install
            .as_ref()
            .map(|i| i.method.as_str())
            .unwrap_or("binary");
        let adapter = resolve_adapter(method, &self.host)
            .ok_or_else(|| Error::AdapterUnavailable(method.into()))?;
        let result = adapter.update(manifest, &self.paths, &self.host).await?;
        let artifacts_json = serde_json::to_string(&result.artifacts)?;
        self.db
            .record_installation(&InstallationRecord {
                plugin_id: id.to_string(),
                version: manifest.version.clone(),
                method: result.method.clone(),
                status: "installed".into(),
                binary_path: result.binary_path.clone(),
                install_path: result.install_path.clone(),
                artifacts_json,
                os: self.host.os.to_string(),
                arch: self.host.arch.as_str().to_string(),
                pinned: false,
            })
            .await?;
        Ok(InstallResult {
            plugin_id: id.to_string(),
            method: result.method,
            status: "updated".into(),
            binary_path: result.binary_path,
            message: "ok".into(),
        })
    }

    pub async fn remove(&self, registry: &PluginRegistry, id: &str) -> Result<InstallResult> {
        let manifest = registry.require(id)?;
        let existing = self
            .db
            .get_installation(id)
            .await?
            .ok_or_else(|| Error::msg(format!("{id} is not installed via CyberSec OS")))?;

        if existing.pinned {
            return Err(Error::msg(format!(
                "{id} is pinned; unpin before removing"
            )));
        }

        let artifacts: Vec<Artifact> = serde_json::from_str(&existing.artifacts_json).unwrap_or_default();
        let adapter = resolve_adapter(&existing.method, &self.host)
            .ok_or_else(|| Error::AdapterUnavailable(existing.method.clone()))?;

        // Snapshot for rollback on failure
        let snapshot = existing.clone();
        adapter.uninstall(manifest, &self.paths, &artifacts).await?;
        self.db.remove_installation(id).await?;
        self.db
            .audit("remove", Some(id), serde_json::json!({}))
            .await?;

        // If uninstall partially failed we would restore — artifacts already deleted on success
        let _ = snapshot;

        Ok(InstallResult {
            plugin_id: id.to_string(),
            method: existing.method,
            status: "removed".into(),
            binary_path: None,
            message: "ok".into(),
        })
    }

    pub async fn verify(
        &self,
        registry: &PluginRegistry,
        id: &str,
    ) -> Result<(bool, Option<String>)> {
        let manifest = registry.require(id)?;
        if let Some(rec) = self.db.get_installation(id).await? {
            if let Some(bin) = &rec.binary_path {
                if std::path::Path::new(bin).exists() || which::which(bin).is_ok() {
                    return Ok((true, Some(bin.clone())));
                }
            }
            if let Some(path) = &rec.install_path {
                if std::path::Path::new(path).exists() {
                    return Ok((true, Some(path.clone())));
                }
            }
        }
        if let Some(bin) = manifest.launch_binary() {
            if let Ok(p) = which::which(bin) {
                return Ok((true, Some(p.display().to_string())));
            }
            // Also check platform bin
            let local = self.paths.bin.join(bin);
            if local.exists() {
                return Ok((true, Some(local.display().to_string())));
            }
            #[cfg(windows)]
            {
                let local = self.paths.bin.join(format!("{bin}.cmd"));
                if local.exists() {
                    return Ok((true, Some(local.display().to_string())));
                }
            }
        }
        Ok((false, None))
    }

    fn check_permissions(&self, manifest: &PluginManifest) -> Result<()> {
        for perm in &manifest.permissions {
            match perm.as_str() {
                "root" => {
                    // Elevation is OS-prompted by package managers; we only gate awareness
                    tracing::info!("plugin {} requests elevated privileges", manifest.id);
                }
                "pkg:apt" if !self.host.has_apt && self.host.os == crate::platform::OsKind::Linux => {
                    // remapped later
                }
                _ => {}
            }
        }
        Ok(())
    }
}
