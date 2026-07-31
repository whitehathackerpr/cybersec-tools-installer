use std::path::PathBuf;

use crate::error::{Error, Result};

/// Cross-platform data directories for CyberSec OS.
#[derive(Debug, Clone)]
pub struct PlatformPaths {
    pub root: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
    pub plugins: PathBuf,
    pub tools: PathBuf,
    pub venv: PathBuf,
    pub bin: PathBuf,
    pub logs: PathBuf,
    pub reports: PathBuf,
    pub db: PathBuf,
    pub backups: PathBuf,
}

impl PlatformPaths {
    pub fn detect() -> Result<Self> {
        let data_home = dirs::data_dir()
            .ok_or_else(|| Error::msg("cannot resolve data directory"))?
            .join("cybersec-os");
        let config_home = dirs::config_dir()
            .ok_or_else(|| Error::msg("cannot resolve config directory"))?
            .join("cybersec-os");
        let cache_home = dirs::cache_dir()
            .unwrap_or_else(|| data_home.join("cache"))
            .join("cybersec-os");

        Ok(Self::from_roots(config_home, data_home, cache_home))
    }

    pub fn from_roots(config: PathBuf, data: PathBuf, cache: PathBuf) -> Self {
        let tools = data.join("tools");
        let plugins = data.join("plugins");
        let venv = data.join("venv");
        let bin = data.join("bin");
        let logs = data.join("logs");
        let reports = data.join("reports");
        let backups = data.join("backups");
        let db = data.join("cybersec.db");
        Self {
            root: data.clone(),
            config,
            data,
            cache,
            plugins,
            tools,
            venv,
            bin,
            logs,
            reports,
            db,
            backups,
        }
    }

    pub fn ensure_dirs(&self) -> Result<()> {
        for p in [
            &self.config,
            &self.data,
            &self.cache,
            &self.plugins,
            &self.tools,
            &self.bin,
            &self.logs,
            &self.reports,
            &self.backups,
        ] {
            std::fs::create_dir_all(p)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn creates_layout() {
        let dir = tempdir().unwrap();
        let paths = PlatformPaths::from_roots(
            dir.path().join("cfg"),
            dir.path().join("data"),
            dir.path().join("cache"),
        );
        paths.ensure_dirs().unwrap();
        assert!(paths.bin.exists());
        assert!(paths.tools.exists());
    }
}
