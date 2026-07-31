use sha2::{Digest, Sha256};

use crate::error::Result;
use crate::plugin::PluginManifest;

/// Dev/local plugin signing helper. Production marketplace uses asymmetric keys.
#[derive(Clone)]
pub struct PluginSigner {
    pub key_id: String,
    secret: String,
}

impl PluginSigner {
    pub fn default_dev() -> Self {
        Self {
            key_id: "cybersec-dev".into(),
            secret: std::env::var("CYBERSEC_SIGNING_SECRET")
                .unwrap_or_else(|_| "cybersec-os-dev-secret-change-me".into()),
        }
    }

    pub fn sign_manifest(&self, manifest: &PluginManifest) -> Result<String> {
        let payload = serde_json::to_string(manifest)?;
        let mut hasher = Sha256::new();
        hasher.update(self.secret.as_bytes());
        hasher.update(payload.as_bytes());
        Ok(format!("{}:{}", self.key_id, hex::encode(hasher.finalize())))
    }

    pub fn verify(&self, manifest: &PluginManifest, signature: &str) -> Result<bool> {
        let expected = self.sign_manifest(manifest)?;
        Ok(expected == signature)
    }

    pub fn checksum_bytes(data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        hex::encode(hasher.finalize())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::{Entrypoints, PluginManifest};

    #[test]
    fn sign_roundtrip() {
        let signer = PluginSigner::default_dev();
        let m = PluginManifest {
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
        };
        let sig = signer.sign_manifest(&m).unwrap();
        assert!(signer.verify(&m, &sig).unwrap());
    }
}
