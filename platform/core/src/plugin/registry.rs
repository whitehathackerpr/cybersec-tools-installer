use std::collections::HashMap;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use super::manifest::PluginManifest;
use crate::error::{Error, Result};

#[derive(Debug, Default)]
pub struct PluginRegistry {
    plugins: HashMap<String, PluginManifest>,
    sources: HashMap<String, PathBuf>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_dir(&mut self, dir: &Path) -> Result<usize> {
        if !dir.exists() {
            return Ok(0);
        }
        let mut count = 0;
        for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.file_name().and_then(|n| n.to_str()) != Some("plugin.json") {
                continue;
            }
            match PluginManifest::from_path(path) {
                Ok(manifest) => {
                    if let Err(e) = manifest.validate_basic() {
                        tracing::warn!("skipping invalid plugin at {}: {e}", path.display());
                        continue;
                    }
                    self.sources
                        .insert(manifest.id.clone(), path.to_path_buf());
                    self.plugins.insert(manifest.id.clone(), manifest);
                    count += 1;
                }
                Err(e) => tracing::warn!("failed to load {}: {e}", path.display()),
            }
        }
        Ok(count)
    }

    pub fn get(&self, id: &str) -> Option<&PluginManifest> {
        self.plugins.get(id)
    }

    pub fn require(&self, id: &str) -> Result<&PluginManifest> {
        self.get(id)
            .ok_or_else(|| Error::PluginNotFound(id.to_string()))
    }

    pub fn list(&self) -> Vec<&PluginManifest> {
        let mut v: Vec<_> = self.plugins.values().collect();
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    }

    pub fn search(&self, query: &str) -> Vec<&PluginManifest> {
        let q = query.to_lowercase();
        self.list()
            .into_iter()
            .filter(|p| {
                p.id.to_lowercase().contains(&q)
                    || p.name.to_lowercase().contains(&q)
                    || p.description.to_lowercase().contains(&q)
                    || p.category.to_lowercase().contains(&q)
                    || p.tags.iter().any(|t| t.to_lowercase().contains(&q))
            })
            .collect()
    }

    pub fn by_category(&self, category: &str) -> Vec<&PluginManifest> {
        self.list()
            .into_iter()
            .filter(|p| p.category.eq_ignore_ascii_case(category))
            .collect()
    }

    pub fn insert(&mut self, manifest: PluginManifest) {
        self.plugins.insert(manifest.id.clone(), manifest);
    }

    pub fn len(&self) -> usize {
        self.plugins.len()
    }

    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
    }

    pub fn source_path(&self, id: &str) -> Option<&Path> {
        self.sources.get(id).map(|p| p.as_path())
    }
}
