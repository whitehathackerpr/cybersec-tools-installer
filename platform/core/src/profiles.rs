//! Curated daily-driver install profiles.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallProfile {
    pub id: String,
    pub name: String,
    pub description: String,
    pub tools: Vec<String>,
}

fn builtin_profiles() -> BTreeMap<String, InstallProfile> {
    let mut m = BTreeMap::new();
    let add = |m: &mut BTreeMap<String, InstallProfile>, p: InstallProfile| {
        m.insert(p.id.clone(), p);
    };

    add(
        &mut m,
        InstallProfile {
            id: "daily".into(),
            name: "Daily driver starter".into(),
            description: "Full first-party utility suite + lightweight recon starter".into(),
            tools: vec![
                "cybersec-recon".into(),
                "cybersec-hashident".into(),
                "cybersec-encoder".into(),
                "cybersec-subnet".into(),
                "cybersec-jwt".into(),
                "cybersec-secrets".into(),
                "cybersec-headers".into(),
                "cybersec-urlx".into(),
                "cybersec-tls".into(),
                "cybersec-passcheck".into(),
                "cybersec-scope".into(),
                "cybersec-webscan".into(),
                "cybersec-authprobe".into(),
                "nmap".into(),
            ],
        },
    );
    add(
        &mut m,
        InstallProfile {
            id: "recon".into(),
            name: "Recon / enumeration".into(),
            description: "Core discovery and subdomain / HTTP probe tools".into(),
            tools: vec![
                "cybersec-recon".into(),
                "nmap".into(),
                "masscan".into(),
                "naabu".into(),
                "amass".into(),
                "subfinder".into(),
                "httpx".into(),
                "theharvester".into(),
            ],
        },
    );
    add(
        &mut m,
        InstallProfile {
            id: "web".into(),
            name: "Web application testing".into(),
            description: "Scanners and first-party web/appsec helpers for authorized assessments".into(),
            tools: vec![
                "nuclei".into(),
                "httpx".into(),
                "ffuf".into(),
                "sqlmap".into(),
                "nikto".into(),
                "wpscan".into(),
                "testssl".into(),
                "mitmproxy".into(),
                "cybersec-headers".into(),
                "cybersec-jwt".into(),
                "cybersec-urlx".into(),
                "cybersec-tls".into(),
                "cybersec-webscan".into(),
                "cybersec-authprobe".into(),
                "cybersec-scope".into(),
            ],
        },
    );
    add(
        &mut m,
        InstallProfile {
            id: "password".into(),
            name: "Password / hash helpers".into(),
            description: "Cracking and hash identification utilities".into(),
            tools: vec![
                "cybersec-hashident".into(),
                "hashcat".into(),
                "john".into(),
                "hydra".into(),
            ],
        },
    );
    add(
        &mut m,
        InstallProfile {
            id: "forensics".into(),
            name: "DFIR essentials".into(),
            description: "Memory and disk forensics starters".into(),
            tools: vec![
                "volatility3".into(),
                "binwalk".into(),
                "sleuthkit".into(),
                "foremost".into(),
            ],
        },
    );
    add(
        &mut m,
        InstallProfile {
            id: "offensive".into(),
            name: "Offensive / authorized pentest".into(),
            description: "AUTHORIZED TESTING ONLY — Metasploit, sqlmap, hydra, nuclei, and related tools. Unauthorized use is illegal.".into(),
            tools: vec![
                "metasploit-framework".into(),
                "sqlmap".into(),
                "hydra".into(),
                "nuclei".into(),
                "nikto".into(),
                "set".into(),
                "exploitdb".into(),
                "netexec".into(),
                "cybersec-scope".into(),
                "cybersec-webscan".into(),
                "cybersec-msf".into(),
                "cybersec-bruteforce".into(),
                "cybersec-sqli".into(),
            ],
        },
    );
    m
}

fn profile_search_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("platform/plugins/profiles"),
        PathBuf::from("plugins/profiles"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("profiles"));
            dirs.push(parent.join("../plugins/profiles"));
        }
    }
    dirs
}

fn load_file_profiles() -> BTreeMap<String, InstallProfile> {
    let mut m = BTreeMap::new();
    for dir in profile_search_dirs() {
        if !dir.is_dir() {
            continue;
        }
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(p) = load_profile_file(&path) {
                m.insert(p.id.clone(), p);
            }
        }
    }
    m
}

pub fn load_profile_file(path: &Path) -> Result<InstallProfile> {
    let raw = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&raw)?)
}

pub fn all() -> BTreeMap<String, InstallProfile> {
    let mut m = builtin_profiles();
    for (k, v) in load_file_profiles() {
        m.insert(k, v);
    }
    m
}

pub fn list() -> Vec<InstallProfile> {
    all().into_values().collect()
}

pub fn resolve(id: &str) -> Result<Vec<String>> {
    let profiles = all();
    let profile = profiles
        .get(id)
        .ok_or_else(|| Error::msg(format!("unknown profile '{id}' (try: {})", known_ids().join(", "))))?;
    Ok(profile.tools.clone())
}

pub fn known_ids() -> Vec<String> {
    all().keys().cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_resolve() {
        assert!(resolve("daily").unwrap().contains(&"cybersec-recon".into()));
        assert!(resolve("web").unwrap().contains(&"nuclei".into()));
        assert!(resolve("offensive").unwrap().contains(&"metasploit-framework".into()));
        assert!(resolve("nope").is_err());
    }
}
