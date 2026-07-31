//! Responsible-use / authorization gates for offensive tooling.

use crate::plugin::PluginManifest;

/// Short legal banner printed before high-risk actions.
pub const WARNING_BANNER: &str = "\
============================================================
  AUTHORIZED USE ONLY — CyberSec OS offensive capabilities
------------------------------------------------------------
  Unauthorized access to computer systems is illegal.
  Use these tools ONLY on systems you own or have explicit
  written permission to test. Misuse can cause harm and
  may result in civil and criminal liability.
  Pass --i-am-authorized (or set CYBERSEC_I_AM_AUTHORIZED=1)
  to acknowledge you are an authorized operator.
============================================================";

const OFFENSIVE_TAGS: &[&str] = &["offensive", "authorized-only", "high-risk"];
const OFFENSIVE_CATEGORIES: &[&str] = &["exploitation"];
const OFFENSIVE_IDS: &[&str] = &[
    "metasploit-framework",
    "hydra",
    "sqlmap",
    "set",
    "veil",
    "beef-xss",
    "netexec",
    "exploitdb",
    "cybersec-msf",
    "cybersec-bruteforce",
    "cybersec-sqli",
];

const OFFENSIVE_WORKFLOW_PREFIXES: &[&str] = &["offensive-"];

/// True when env acknowledges authorized testing.
pub fn env_authorized() -> bool {
    matches!(
        std::env::var("CYBERSEC_I_AM_AUTHORIZED").as_deref(),
        Ok("1") | Ok("true") | Ok("yes") | Ok("TRUE") | Ok("YES")
    )
}

pub fn is_authorized(flag: bool) -> bool {
    flag || env_authorized()
}

pub fn print_warning() {
    eprintln!("{WARNING_BANNER}");
}

/// Whether launching this plugin requires authorization acknowledgment.
pub fn plugin_requires_authorization(manifest: &PluginManifest) -> bool {
    if OFFENSIVE_IDS.contains(&manifest.id.as_str()) {
        return true;
    }
    if OFFENSIVE_CATEGORIES.contains(&manifest.category.as_str()) {
        return true;
    }
    manifest
        .tags
        .iter()
        .any(|t| OFFENSIVE_TAGS.iter().any(|o| t.eq_ignore_ascii_case(o)))
}

pub fn workflow_requires_authorization(workflow_id: &str) -> bool {
    let id = workflow_id.to_ascii_lowercase();
    OFFENSIVE_WORKFLOW_PREFIXES
        .iter()
        .any(|p| id.starts_with(p))
        || id == "web-deep-enum"
        || id == "web-full"
}

pub fn deny_message(what: &str) -> String {
    format!(
        "{what} requires authorization acknowledgment. \
         Re-run with --i-am-authorized or set CYBERSEC_I_AM_AUTHORIZED=1. \
         Unauthorized hacking is illegal. See platform/docs/responsible-use.md"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::{Entrypoints, PluginManifest};

    fn bare(id: &str, category: &str, tags: &[&str]) -> PluginManifest {
        PluginManifest {
            id: id.into(),
            name: id.into(),
            version: "1.0.0".into(),
            author: "t".into(),
            description: "t".into(),
            homepage: None,
            icon: None,
            license: "MIT".into(),
            min_platform_version: "0.1.0".into(),
            os: vec!["linux".into()],
            permissions: vec![],
            category: category.into(),
            tags: tags.iter().map(|s| (*s).into()).collect(),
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
    fn gates_known_ids_and_tags() {
        assert!(plugin_requires_authorization(&bare("hydra", "passwords", &[])));
        assert!(plugin_requires_authorization(&bare(
            "custom",
            "web",
            &["offensive"]
        )));
        assert!(plugin_requires_authorization(&bare(
            "msf",
            "exploitation",
            &[]
        )));
        assert!(!plugin_requires_authorization(&bare(
            "nmap",
            "network",
            &["network"]
        )));
    }

    #[test]
    fn gates_offensive_workflows() {
        assert!(workflow_requires_authorization("offensive-web"));
        assert!(workflow_requires_authorization("offensive-creds"));
        assert!(!workflow_requires_authorization("recon-basic"));
    }
}
