use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::{Error, Result};

pub struct DownloadCache {
    root: PathBuf,
}

impl DownloadCache {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn key_for_url(url: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(url.as_bytes());
        hex::encode(hasher.finalize())
    }

    pub fn cached_path(&self, url: &str) -> PathBuf {
        self.root.join(Self::key_for_url(url))
    }

    pub fn ensure_root(&self) -> Result<()> {
        std::fs::create_dir_all(&self.root)?;
        Ok(())
    }

    pub fn get_if_present(&self, url: &str) -> Option<PathBuf> {
        let p = self.cached_path(url);
        if p.exists() {
            Some(p)
        } else {
            None
        }
    }

    pub fn store_from_temp(&self, url: &str, tmp: &Path) -> Result<PathBuf> {
        self.ensure_root()?;
        let dest = self.cached_path(url);
        if dest.exists() {
            let _ = std::fs::remove_file(&dest);
        }
        std::fs::rename(tmp, &dest).or_else(|_| {
            std::fs::copy(tmp, &dest)?;
            let _ = std::fs::remove_file(tmp);
            Ok::<(), std::io::Error>(())
        })?;
        Ok(dest)
    }

    pub fn clear(&self) -> Result<()> {
        if self.root.exists() {
            std::fs::remove_dir_all(&self.root)?;
            std::fs::create_dir_all(&self.root)?;
        }
        Ok(())
    }

    pub fn size_bytes(&self) -> Result<u64> {
        let mut total = 0u64;
        if !self.root.exists() {
            return Ok(0);
        }
        for entry in walkdir::WalkDir::new(&self.root)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                total += entry.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
        Ok(total)
    }

    pub fn verify_file(path: &Path, expected_sha256: &str) -> Result<()> {
        let data = std::fs::read(path)?;
        let mut hasher = Sha256::new();
        hasher.update(&data);
        let actual = hex::encode(hasher.finalize());
        if !actual.eq_ignore_ascii_case(expected_sha256) {
            return Err(Error::ChecksumMismatch {
                path: path.display().to_string(),
                expected: expected_sha256.to_string(),
                actual,
            });
        }
        Ok(())
    }

    pub fn sha256_file(path: &Path) -> Result<String> {
        let data = std::fs::read(path)?;
        let mut hasher = Sha256::new();
        hasher.update(&data);
        Ok(hex::encode(hasher.finalize()))
    }
}
