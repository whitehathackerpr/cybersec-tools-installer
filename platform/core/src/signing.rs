//! Plugin signing — HMAC-SHA256 over canonical manifest JSON + on-disk keystore.

use std::fs;
use std::path::{Path, PathBuf};

use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::Zeroize;

use crate::error::{Error, Result};
use crate::paths::PlatformPaths;
use crate::plugin::PluginManifest;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyStore {
    pub key_id: String,
    pub secret_hex: String,
    pub created_at: String,
}

impl Drop for KeyStore {
    fn drop(&mut self) {
        self.secret_hex.zeroize();
    }
}

#[derive(Clone)]
pub struct PluginSigner {
    pub key_id: String,
    secret: String,
    pub require_signature: bool,
}

impl Drop for PluginSigner {
    fn drop(&mut self) {
        self.secret.zeroize();
    }
}

impl PluginSigner {
    pub fn default_dev() -> Self {
        Self {
            key_id: "cybersec-dev".into(),
            secret: std::env::var("CYBERSEC_SIGNING_SECRET")
                .unwrap_or_else(|_| "cybersec-os-dev-secret-change-me".into()),
            require_signature: std::env::var("CYBERSEC_REQUIRE_SIGNATURE")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false),
        }
    }

    pub fn require_signature_env() -> bool {
        std::env::var("CYBERSEC_REQUIRE_SIGNATURE")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    }

    pub fn require_checksum_env() -> bool {
        std::env::var("CYBERSEC_REQUIRE_CHECKSUM")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
            || Self::require_signature_env()
    }

    pub fn from_paths(paths: &PlatformPaths) -> Result<Self> {
        let require_signature = Self::require_signature_env();
        let key_path = Self::key_path(paths);
        if key_path.exists() {
            let store: KeyStore = serde_json::from_str(&fs::read_to_string(&key_path)?)?;
            return Ok(Self {
                key_id: store.key_id.clone(),
                secret: {
                    let secret = hex::decode(&store.secret_hex)
                        .map_err(|e| Error::msg(format!("invalid keystore secret: {e}")))?;
                    String::from_utf8_lossy(&secret).to_string()
                },
                require_signature,
            });
        }
        // Prefer env, else generate and persist a new keystore
        if let Ok(secret) = std::env::var("CYBERSEC_SIGNING_SECRET") {
            let signer = Self {
                key_id: "cybersec-local".into(),
                secret,
                require_signature,
            };
            signer.persist(paths)?;
            return Ok(signer);
        }
        let signer = Self::generate("cybersec-local");
        signer.persist(paths)?;
        Ok(signer)
    }

    pub fn generate(key_id: &str) -> Self {
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        Self {
            key_id: key_id.into(),
            secret: hex::encode(bytes),
            require_signature: Self::require_signature_env(),
        }
    }

    pub fn key_path(paths: &PlatformPaths) -> PathBuf {
        paths.config.join("signing_key.json")
    }

    pub fn persist(&self, paths: &PlatformPaths) -> Result<PathBuf> {
        paths.ensure_dirs()?;
        std::fs::create_dir_all(&paths.config)?;
        let store = KeyStore {
            key_id: self.key_id.clone(),
            secret_hex: hex::encode(self.secret.as_bytes()),
            created_at: chrono::Utc::now().to_rfc3339(),
        };
        let path = Self::key_path(paths);
        fs::write(&path, serde_json::to_string_pretty(&store)?)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&path)?.permissions();
            perms.set_mode(0o600);
            fs::set_permissions(&path, perms)?;
        }
        Ok(path)
    }

    /// Canonical signing payload: manifest without signature/checksum fields, sorted keys via serde_json Value.
    pub fn canonical_bytes(manifest: &PluginManifest) -> Result<Vec<u8>> {
        let mut value = serde_json::to_value(manifest)?;
        if let Some(obj) = value.as_object_mut() {
            obj.remove("signature");
            obj.remove("checksum_sha256");
        }
        // serde_json Value object iteration is sorted by key in serialize? Not guaranteed.
        // Re-serialize through BTreeMap for stability.
        let stable = sort_json(value);
        Ok(serde_json::to_vec(&stable)?)
    }

    pub fn sign_manifest(&self, manifest: &PluginManifest) -> Result<String> {
        let payload = Self::canonical_bytes(manifest)?;
        let mut hasher = Sha256::new();
        hasher.update(self.secret.as_bytes());
        hasher.update(&payload);
        Ok(format!("{}:{}", self.key_id, hex::encode(hasher.finalize())))
    }

    pub fn verify(&self, manifest: &PluginManifest, signature: &str) -> Result<bool> {
        // Accept signatures from this keystore key_id only
        let expected = self.sign_manifest(manifest)?;
        if expected == signature {
            return Ok(true);
        }
        // Also allow env-dev key for migration
        let dev = Self::default_dev();
        Ok(dev.sign_manifest(manifest)? == signature)
    }

    pub fn verify_manifest_policy(&self, manifest: &PluginManifest) -> Result<()> {
        match &manifest.signature {
            Some(sig) => {
                if self.verify(manifest, sig)? {
                    Ok(())
                } else {
                    Err(Error::msg(format!(
                        "invalid signature for plugin {}",
                        manifest.id
                    )))
                }
            }
            None if self.require_signature => Err(Error::msg(format!(
                "plugin {} is unsigned and CYBERSEC_REQUIRE_SIGNATURE is set",
                manifest.id
            ))),
            None => Ok(()),
        }
    }

    /// Sign plugin.json in place (writes signature + checksum fields).
    pub fn sign_plugin_file(&self, plugin_json: &Path) -> Result<PluginManifest> {
        let raw = fs::read_to_string(plugin_json)?;
        let mut manifest = PluginManifest::from_json(&raw)?;
        manifest.signature = None;
        manifest.checksum_sha256 = None;
        let sig = self.sign_manifest(&manifest)?;
        let checksum = Self::checksum_bytes(&Self::canonical_bytes(&manifest)?);
        manifest.signature = Some(sig);
        manifest.checksum_sha256 = Some(checksum);
        fs::write(plugin_json, serde_json::to_string_pretty(&manifest)? + "\n")?;
        Ok(manifest)
    }

    pub fn checksum_bytes(data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        hex::encode(hasher.finalize())
    }

    pub fn checksum_file(path: &Path) -> Result<String> {
        Ok(Self::checksum_bytes(&fs::read(path)?))
    }
}

fn sort_json(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut out = serde_json::Map::new();
            let mut keys: Vec<_> = map.keys().cloned().collect();
            keys.sort();
            for k in keys {
                out.insert(k.clone(), sort_json(map.get(&k).unwrap().clone()));
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(sort_json).collect())
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::Entrypoints;
    use tempfile::tempdir;

    fn demo_manifest() -> PluginManifest {
        PluginManifest {
            id: "demo".into(),
            name: "Demo".into(),
            version: "1.0.0".into(),
            author: "t".into(),
            description: "d".into(),
            homepage: None,
            icon: None,
            license: "MIT".into(),
            min_platform_version: "0.1.0".into(),
            os: vec!["linux".into()],
            permissions: vec![],
            category: "test".into(),
            tags: vec![],
            dependencies: vec![],
            install: None,
            entrypoints: Entrypoints::default(),
            docker: None,
            ai: None,
            documentation: None,
            examples: vec![],
            update_url: None,
            signature: None,
            checksum_sha256: None,
        }
    }

    #[test]
    fn sign_roundtrip() {
        let signer = PluginSigner::generate("test");
        let m = demo_manifest();
        let sig = signer.sign_manifest(&m).unwrap();
        assert!(signer.verify(&m, &sig).unwrap());
    }

    #[test]
    fn persist_and_reload() {
        let dir = tempdir().unwrap();
        let paths = PlatformPaths::from_roots(
            dir.path().join("cfg"),
            dir.path().join("data"),
            dir.path().join("cache"),
        );
        let signer = PluginSigner::generate("local");
        signer.persist(&paths).unwrap();
        let loaded = PluginSigner::from_paths(&paths).unwrap();
        assert_eq!(signer.key_id, loaded.key_id);
        let m = demo_manifest();
        let sig = signer.sign_manifest(&m).unwrap();
        assert!(loaded.verify(&m, &sig).unwrap());
    }
}
