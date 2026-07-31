use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::cache::DownloadCache;
use crate::db::Database;
use crate::error::Result;
use crate::events::EventBus;
use crate::install::InstallEngine;
use crate::paths::PlatformPaths;
use crate::platform::HostPlatform;
use crate::plugin::PluginRegistry;
use crate::signing::PluginSigner;

pub struct Platform {
    pub paths: PlatformPaths,
    pub host: HostPlatform,
    pub db: Database,
    pub registry: PluginRegistry,
    pub engine: InstallEngine,
    pub events: EventBus,
    pub signer: PluginSigner,
}

impl Platform {
    pub async fn bootstrap(plugin_dirs: &[PathBuf]) -> Result<Self> {
        let paths = PlatformPaths::detect()?;
        paths.ensure_dirs()?;
        let host = HostPlatform::detect();
        let db = Database::open(&paths.db).await?;
        let events = EventBus::new();
        let mut registry = PluginRegistry::new();

        // Default bundled plugin locations relative to cwd / executable.
        // Later directories win — first-party must beat user data copies for signing/source paths.
        let mut dirs = plugin_dirs.to_vec();
        dirs.push(paths.plugins.clone());
        dirs.push(PathBuf::from("platform/plugins/catalog"));
        dirs.push(PathBuf::from("platform/plugins/first-party"));

        // Also search next to the binary
        if let Ok(exe) = std::env::current_exe() {
            if let Some(parent) = exe.parent() {
                dirs.push(parent.join("plugins"));
                dirs.push(parent.join("../plugins/catalog"));
            }
        }

        for d in dirs {
            let n = registry.load_dir(&d)?;
            if n > 0 {
                tracing::info!("loaded {n} plugins from {}", d.display());
            }
        }

        for plugin in registry.list() {
            let _ = db.upsert_plugin(plugin, "first-party").await;
        }

        let engine = InstallEngine::new(paths.clone(), host.clone(), db.clone(), events.clone());
        let signer = PluginSigner::from_paths(&paths).unwrap_or_else(|e| {
            tracing::warn!("signing keystore unavailable ({e}); using ephemeral key");
            PluginSigner::default_dev()
        });

        // Ensure platform bin is usable in this process
        prepend_path(&paths.bin);

        Ok(Self {
            paths,
            host,
            db,
            registry,
            engine,
            events,
            signer,
        })
    }

    pub async fn install(&self, id: &str, force: bool) -> Result<crate::install::InstallResult> {
        let manifest = self.registry.require(id)?;
        self.signer.verify_manifest_policy(manifest)?;
        self.engine
            .install_with_signer(&self.registry, id, force, &self.signer)
            .await
    }

    pub async fn update(&self, id: &str) -> Result<crate::install::InstallResult> {
        let manifest = self.registry.require(id)?;
        self.signer.verify_manifest_policy(manifest)?;
        self.engine.update(&self.registry, id).await
    }

    pub async fn install_profile(
        &self,
        profile: &str,
        force: bool,
    ) -> Result<Vec<crate::install::InstallResult>> {
        let ids = crate::profiles::resolve(profile)?;
        let mut results = Vec::new();
        for id in ids {
            match self.install(&id, force).await {
                Ok(r) => results.push(r),
                Err(e) => results.push(crate::install::InstallResult {
                    plugin_id: id,
                    method: "unknown".into(),
                    status: "failed".into(),
                    binary_path: None,
                    message: e.to_string(),
                }),
            }
        }
        Ok(results)
    }

    pub async fn remove(&self, id: &str) -> Result<crate::install::InstallResult> {
        self.engine.remove(&self.registry, id).await
    }

    pub async fn verify(&self, id: &str) -> Result<(bool, Option<String>)> {
        self.engine.verify(&self.registry, id).await
    }

    pub async fn install_category(&self, category: &str, force: bool) -> Result<Vec<crate::install::InstallResult>> {
        let mut results = Vec::new();
        for plugin in self.registry.by_category(category) {
            if !plugin.supports_os(self.host.os) {
                continue;
            }
            match self.install(&plugin.id, force).await {
                Ok(r) => results.push(r),
                Err(e) => results.push(crate::install::InstallResult {
                    plugin_id: plugin.id.clone(),
                    method: "unknown".into(),
                    status: "failed".into(),
                    binary_path: None,
                    message: e.to_string(),
                }),
            }
        }
        Ok(results)
    }

    pub async fn install_all(&self, force: bool) -> Result<Vec<crate::install::InstallResult>> {
        let mut results = Vec::new();
        for plugin in self.registry.list() {
            if !plugin.supports_os(self.host.os) {
                continue;
            }
            match self.install(&plugin.id, force).await {
                Ok(r) => results.push(r),
                Err(e) => results.push(crate::install::InstallResult {
                    plugin_id: plugin.id.clone(),
                    method: "unknown".into(),
                    status: "failed".into(),
                    binary_path: None,
                    message: e.to_string(),
                }),
            }
        }
        Ok(results)
    }

    pub fn launch(&self, id: &str, args: &[String]) -> Result<std::process::ExitStatus> {
        self.launch_with_auth(id, args, false)
    }

    /// Launch a plugin binary. When `authorized` is false and the plugin is
    /// offensive-tagged, returns an error (also accepts CYBERSEC_I_AM_AUTHORIZED=1).
    pub fn launch_with_auth(
        &self,
        id: &str,
        args: &[String],
        authorized: bool,
    ) -> Result<std::process::ExitStatus> {
        let manifest = self.registry.require(id)?;
        if crate::ethics::plugin_requires_authorization(manifest) {
            if !crate::ethics::is_authorized(authorized) {
                crate::ethics::print_warning();
                return Err(crate::Error::msg(crate::ethics::deny_message(&format!(
                    "launch {id}"
                ))));
            }
            crate::ethics::print_warning();
        }

        let bin = manifest
            .launch_binary()
            .ok_or_else(|| crate::Error::msg(format!("no launch entrypoint for {id}")))?;

        let resolved = which::which(bin)
            .ok()
            .or_else(|| {
                let p = self.paths.bin.join(bin);
                if p.exists() {
                    Some(p)
                } else {
                    None
                }
            })
            .or_else(|| {
                #[cfg(windows)]
                {
                    let p = self.paths.bin.join(format!("{bin}.cmd"));
                    if p.exists() {
                        return Some(p);
                    }
                }
                None
            })
            .ok_or_else(|| crate::Error::msg(format!("{id} is not installed (binary: {bin})")))?;

        let status = std::process::Command::new(resolved)
            .args(args)
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()?;
        Ok(status)
    }

    pub fn cache(&self) -> DownloadCache {
        DownloadCache::new(self.paths.cache.clone())
    }

    pub fn find_plugins_root() -> Option<PathBuf> {
        let candidates = [
            PathBuf::from("platform/plugins"),
            PathBuf::from("../platform/plugins"),
        ];
        candidates.into_iter().find(|p| p.exists())
    }
}

fn prepend_path(dir: &Path) {
    let dir_s = dir.display().to_string();
    if let Ok(path) = std::env::var("PATH") {
        let sep = if cfg!(windows) { ";" } else { ":" };
        if !path.split(sep).any(|p| p == dir_s) {
            std::env::set_var("PATH", format!("{dir_s}{sep}{path}"));
        }
    } else {
        std::env::set_var("PATH", dir_s);
    }
}
