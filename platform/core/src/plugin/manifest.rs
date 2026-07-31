use serde::{Deserialize, Serialize};

use crate::platform::OsKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    pub license: String,
    pub min_platform_version: String,
    pub os: Vec<String>,
    pub permissions: Vec<String>,
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub dependencies: Vec<PluginDependency>,
    #[serde(default)]
    pub install: Option<InstallSpec>,
    pub entrypoints: Entrypoints,
    #[serde(default)]
    pub docker: Option<DockerSpec>,
    #[serde(default)]
    pub ai: Option<AiMeta>,
    #[serde(default)]
    pub documentation: Option<String>,
    #[serde(default)]
    pub examples: Vec<String>,
    #[serde(default)]
    pub update_url: Option<String>,
    #[serde(default)]
    pub signature: Option<String>,
    #[serde(default)]
    pub checksum_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PluginDependency {
    pub id: String,
    #[serde(default)]
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Entrypoints {
    #[serde(default)]
    pub install: Option<String>,
    #[serde(default)]
    pub uninstall: Option<String>,
    #[serde(default)]
    pub update: Option<String>,
    #[serde(default)]
    pub launch: Option<String>,
    #[serde(default)]
    pub configure: Option<String>,
    #[serde(default)]
    pub validate: Option<String>,
    #[serde(rename = "healthCheck", default)]
    pub health_check: Option<String>,
    #[serde(rename = "selfTest", default)]
    pub self_test: Option<String>,
    #[serde(rename = "generateReport", default)]
    pub generate_report: Option<String>,
    #[serde(rename = "aiContext", default)]
    pub ai_context: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InstallSpec {
    pub method: String,
    #[serde(default)]
    pub package: Option<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub go_package: Option<String>,
    #[serde(default)]
    pub repository: Option<String>,
    #[serde(default)]
    pub git_host: Option<String>,
    #[serde(default)]
    pub download_url: Option<String>,
    #[serde(default)]
    pub download_urls: Option<serde_json::Map<String, serde_json::Value>>,
    #[serde(default)]
    pub binary: Option<String>,
    #[serde(default)]
    pub version_args: Vec<String>,
    #[serde(default)]
    pub checksum_sha256: Option<String>,
    #[serde(default)]
    pub snap_flags: Vec<String>,
    #[serde(default)]
    pub script_path: Option<String>,
    #[serde(default)]
    pub docker_image: Option<String>,
    /// Cross-platform package map: {"linux":"nmap","macos":"nmap","windows":"Nmap.Nmap"}
    #[serde(default)]
    pub packages: Option<serde_json::Map<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DockerSpec {
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub entrypoint: Option<String>,
    #[serde(default)]
    pub ports: Vec<String>,
    #[serde(default)]
    pub volumes: Vec<String>,
    #[serde(default)]
    pub env: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    pub network: Option<String>,
    #[serde(default)]
    pub workdir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiMeta {
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub mitre: Vec<String>,
    #[serde(default)]
    pub owasp: Vec<String>,
}

impl PluginManifest {
    pub fn from_json(s: &str) -> crate::Result<Self> {
        Ok(serde_json::from_str(s)?)
    }

    pub fn from_path(path: &std::path::Path) -> crate::Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        Self::from_json(&raw)
    }

    pub fn supports_os(&self, os: OsKind) -> bool {
        self.os.iter().any(|o| o.eq_ignore_ascii_case(os.as_str()))
    }

    pub fn launch_binary(&self) -> Option<&str> {
        self.entrypoints
            .launch
            .as_deref()
            .or_else(|| self.install.as_ref().and_then(|i| i.binary.as_deref()))
    }

    pub fn package_for_os(&self, os: OsKind) -> Option<String> {
        let install = self.install.as_ref()?;
        if let Some(packages) = &install.packages {
            if let Some(v) = packages.get(os.as_str()) {
                if let Some(s) = v.as_str() {
                    return Some(s.to_string());
                }
            }
        }
        install.package.clone()
    }

    pub fn validate_basic(&self) -> crate::Result<()> {
        if self.id.is_empty() || self.name.is_empty() {
            return Err(crate::Error::msg("plugin id and name are required"));
        }
        if self.os.is_empty() {
            return Err(crate::Error::msg("plugin must declare at least one OS"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minimal_manifest() {
        let json = r#"{
            "id": "nmap",
            "name": "Nmap",
            "version": "1.0.0",
            "author": "CyberSec OS",
            "description": "Network scanner",
            "license": "Nmap",
            "min_platform_version": "0.1.0",
            "os": ["linux", "macos", "windows"],
            "permissions": ["pkg:apt", "pkg:brew", "pkg:winget"],
            "category": "network",
            "install": {
                "method": "apt",
                "package": "nmap",
                "binary": "nmap",
                "packages": {"linux": "nmap", "macos": "nmap", "windows": "Nmap.Nmap"}
            },
            "entrypoints": {"launch": "nmap"}
        }"#;
        let m = PluginManifest::from_json(json).unwrap();
        assert_eq!(m.id, "nmap");
        assert!(m.supports_os(OsKind::Windows));
        assert_eq!(m.package_for_os(OsKind::Windows).as_deref(), Some("Nmap.Nmap"));
    }
}
