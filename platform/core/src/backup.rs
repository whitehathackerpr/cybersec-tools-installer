//! Encrypted backup / restore of CyberSec OS managed state.

use std::path::{Path, PathBuf};

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::Argon2;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

use crate::error::{Error, Result};
use crate::paths::PlatformPaths;

const MAGIC: &[u8; 8] = b"CSOSBK01";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const KEY_LEN: usize = 32;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupInfo {
    pub path: PathBuf,
    pub created_at: String,
    pub size_bytes: u64,
    pub includes: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct BackupOptions {
    pub password: String,
    pub include_cache: bool,
}

impl Drop for BackupOptions {
    fn drop(&mut self) {
        self.password.zeroize();
    }
}

fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; KEY_LEN]> {
    let mut key = [0u8; KEY_LEN];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| Error::msg(format!("argon2 failed: {e}")))?;
    Ok(key)
}

fn collect_paths(paths: &PlatformPaths, include_cache: bool) -> Vec<(PathBuf, String)> {
    let mut items = Vec::new();
    let candidates = [
        (paths.db.clone(), "cybersec.db".into()),
        (paths.plugins.clone(), "plugins".into()),
        (paths.bin.clone(), "bin".into()),
        (paths.config.clone(), "config".into()),
        (paths.tools.clone(), "tools".into()),
    ];
    for (p, name) in candidates {
        if p.exists() {
            items.push((p, name));
        }
    }
    if include_cache && paths.cache.exists() {
        items.push((paths.cache.clone(), "cache".into()));
    }
    items
}

fn tar_gz_bytes(items: &[(PathBuf, String)]) -> Result<Vec<u8>> {
    let buf = Vec::new();
    let enc = GzEncoder::new(buf, Compression::default());
    let mut builder = tar::Builder::new(enc);
    for (path, name) in items {
        if path.is_file() {
            builder
                .append_path_with_name(path, name)
                .map_err(|e| Error::msg(e.to_string()))?;
        } else if path.is_dir() {
            builder
                .append_dir_all(name, path)
                .map_err(|e| Error::msg(e.to_string()))?;
        }
    }
    let enc = builder.into_inner().map_err(|e| Error::msg(e.to_string()))?;
    let buf = enc.finish().map_err(|e| Error::msg(e.to_string()))?;
    Ok(buf)
}

fn encrypt(password: &str, plaintext: &[u8]) -> Result<Vec<u8>> {
    let mut salt = [0u8; SALT_LEN];
    let mut nonce_bytes = [0u8; NONCE_LEN];
    rand::fill(&mut salt);
    rand::fill(&mut nonce_bytes);
    let mut key = derive_key(password, &salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| Error::msg(e.to_string()))?;
    key.zeroize();
    let nonce = Nonce::try_from(nonce_bytes.as_slice())
        .map_err(|_| Error::msg("invalid nonce length"))?;
    let ciphertext = cipher
        .encrypt(&nonce, plaintext)
        .map_err(|e| Error::msg(format!("encrypt failed: {e}")))?;

    let mut out = Vec::with_capacity(MAGIC.len() + SALT_LEN + NONCE_LEN + ciphertext.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

fn decrypt(password: &str, blob: &[u8]) -> Result<Vec<u8>> {
    if blob.len() < MAGIC.len() + SALT_LEN + NONCE_LEN + 16 {
        return Err(Error::msg("backup file too small or corrupt"));
    }
    if &blob[..MAGIC.len()] != MAGIC {
        return Err(Error::msg("not a CyberSec OS backup (bad magic)"));
    }
    let salt = &blob[MAGIC.len()..MAGIC.len() + SALT_LEN];
    let nonce_bytes = &blob[MAGIC.len() + SALT_LEN..MAGIC.len() + SALT_LEN + NONCE_LEN];
    let ciphertext = &blob[MAGIC.len() + SALT_LEN + NONCE_LEN..];
    let mut key = derive_key(password, salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| Error::msg(e.to_string()))?;
    key.zeroize();
    let nonce = Nonce::try_from(nonce_bytes)
        .map_err(|_| Error::msg("invalid nonce length"))?;
    cipher
        .decrypt(&nonce, ciphertext)
        .map_err(|_| Error::msg("decrypt failed — wrong password or corrupt backup"))
}

fn untar_gz_to(bytes: &[u8], dest: &Path) -> Result<Vec<String>> {
    std::fs::create_dir_all(dest)?;
    let dec = GzDecoder::new(bytes);
    let mut archive = tar::Archive::new(dec);
    let mut names = Vec::new();
    for entry in archive.entries().map_err(|e| Error::msg(e.to_string()))? {
        let mut entry = entry.map_err(|e| Error::msg(e.to_string()))?;
        let path = entry.path().map_err(|e| Error::msg(e.to_string()))?.to_path_buf();
        names.push(path.display().to_string());
        entry.unpack_in(dest).map_err(|e| Error::msg(e.to_string()))?;
    }
    Ok(names)
}

pub fn create_backup(paths: &PlatformPaths, opts: &BackupOptions) -> Result<BackupInfo> {
    if opts.password.len() < 8 {
        return Err(Error::msg("backup password must be at least 8 characters"));
    }
    paths.ensure_dirs()?;
    let items = collect_paths(paths, opts.include_cache);
    if items.is_empty() {
        return Err(Error::msg("nothing to back up"));
    }
    let includes: Vec<String> = items.iter().map(|(_, n)| n.clone()).collect();
    let tar_bytes = tar_gz_bytes(&items)?;
    let enc = encrypt(&opts.password, &tar_bytes)?;

    let stamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
    let out = paths.backups.join(format!("cybersec_backup_{stamp}.csosbak"));
    std::fs::create_dir_all(&paths.backups)?;
    std::fs::write(&out, &enc)?;

    Ok(BackupInfo {
        path: out.clone(),
        created_at: stamp.to_string(),
        size_bytes: enc.len() as u64,
        includes,
    })
}

pub fn restore_backup(
    paths: &PlatformPaths,
    archive: &Path,
    password: &str,
    force: bool,
) -> Result<Vec<String>> {
    if !archive.exists() {
        return Err(Error::msg(format!("backup not found: {}", archive.display())));
    }
    let blob = std::fs::read(archive)?;
    let tar_bytes = decrypt(password, &blob)?;

    let staging = paths.backups.join("_restore_staging");
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging)?;
    let names = untar_gz_to(&tar_bytes, &staging)?;

    // Apply into live paths
    let mapping = [
        ("cybersec.db", paths.db.clone()),
        ("plugins", paths.plugins.clone()),
        ("bin", paths.bin.clone()),
        ("config", paths.config.clone()),
        ("tools", paths.tools.clone()),
        ("cache", paths.cache.clone()),
    ];
    for (name, dest) in mapping {
        let src = staging.join(name);
        if !src.exists() {
            continue;
        }
        if dest.exists() {
            if !force {
                return Err(Error::msg(format!(
                    "refusing to overwrite {} without --force",
                    dest.display()
                )));
            }
            if dest.is_dir() {
                std::fs::remove_dir_all(&dest)?;
            } else {
                std::fs::remove_file(&dest)?;
            }
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // rename/copy tree
        if src.is_file() {
            std::fs::copy(&src, &dest)?;
        } else {
            copy_dir_all(&src, &dest)?;
        }
    }
    let _ = std::fs::remove_dir_all(&staging);
    Ok(names)
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in walkdir::WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
        let rel = entry.path().strip_prefix(src).unwrap();
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&target)?;
        } else if entry.file_type().is_file() {
            if let Some(p) = target.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

pub fn list_backups(paths: &PlatformPaths) -> Result<Vec<BackupInfo>> {
    let mut out = Vec::new();
    if !paths.backups.exists() {
        return Ok(out);
    }
    for entry in std::fs::read_dir(&paths.backups)?.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("csosbak") {
            continue;
        }
        let meta = entry.metadata()?;
        out.push(BackupInfo {
            path,
            created_at: meta
                .modified()
                .ok()
                .and_then(|t| {
                    t.duration_since(std::time::UNIX_EPOCH)
                        .ok()
                        .map(|d| d.as_secs().to_string())
                })
                .unwrap_or_default(),
            size_bytes: meta.len(),
            includes: vec![],
        });
    }
    out.sort_by(|a, b| b.path.cmp(&a.path));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn roundtrip_encrypt() {
        let dir = tempdir().unwrap();
        let paths = PlatformPaths::from_roots(
            dir.path().join("cfg"),
            dir.path().join("data"),
            dir.path().join("cache"),
        );
        paths.ensure_dirs().unwrap();
        std::fs::write(paths.db.as_path(), b"sqlite-demo").unwrap();
        std::fs::create_dir_all(&paths.bin).unwrap();
        std::fs::write(paths.bin.join("tool.txt"), b"x").unwrap();

        let opts = BackupOptions {
            password: "test-password-123".into(),
            include_cache: false,
        };
        let info = create_backup(&paths, &opts).unwrap();
        assert!(info.path.exists());

        // wipe and restore
        std::fs::remove_file(&paths.db).unwrap();
        restore_backup(&paths, &info.path, "test-password-123", true).unwrap();
        assert_eq!(std::fs::read(&paths.db).unwrap(), b"sqlite-demo");
    }
}
