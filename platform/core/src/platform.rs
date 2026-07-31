use std::env;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OsKind {
    Linux,
    Macos,
    Windows,
}

impl OsKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Macos => "macos",
            Self::Windows => "windows",
        }
    }

    pub fn detect() -> Self {
        match env::consts::OS {
            "linux" => Self::Linux,
            "macos" => Self::Macos,
            "windows" => Self::Windows,
            other => {
                tracing::warn!("unknown OS '{other}', treating as linux");
                Self::Linux
            }
        }
    }
}

impl std::fmt::Display for OsKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Arch {
    X86_64,
    Aarch64,
    Other,
}

impl Arch {
    pub fn detect() -> Self {
        match env::consts::ARCH {
            "x86_64" => Self::X86_64,
            "aarch64" => Self::Aarch64,
            _ => Self::Other,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64",
            Self::Aarch64 => "aarch64",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone)]
pub struct HostPlatform {
    pub os: OsKind,
    pub arch: Arch,
    pub has_apt: bool,
    pub has_brew: bool,
    pub has_winget: bool,
    pub has_dnf: bool,
    pub has_pacman: bool,
    pub has_snap: bool,
    pub has_pip: bool,
    pub has_python: bool,
    pub has_go: bool,
    pub has_git: bool,
    pub has_docker: bool,
    pub has_podman: bool,
}

impl HostPlatform {
    pub fn detect() -> Self {
        Self {
            os: OsKind::detect(),
            arch: Arch::detect(),
            has_apt: which::which("apt-get").is_ok() || which::which("apt").is_ok(),
            has_brew: which::which("brew").is_ok(),
            has_winget: which::which("winget").is_ok(),
            has_dnf: which::which("dnf").is_ok(),
            has_pacman: which::which("pacman").is_ok(),
            has_snap: which::which("snap").is_ok(),
            has_pip: which::which("pip3").is_ok() || which::which("pip").is_ok(),
            has_python: which::which("python3").is_ok() || which::which("python").is_ok(),
            has_go: which::which("go").is_ok(),
            has_git: which::which("git").is_ok(),
            has_docker: which::which("docker").is_ok(),
            has_podman: which::which("podman").is_ok(),
        }
    }

    pub fn package_manager_for(&self, preferred: &str) -> Option<&'static str> {
        match preferred {
            "apt" if self.has_apt => Some("apt"),
            "brew" if self.has_brew => Some("brew"),
            "winget" if self.has_winget => Some("winget"),
            "dnf" if self.has_dnf => Some("dnf"),
            "pacman" if self.has_pacman => Some("pacman"),
            "snap" if self.has_snap => Some("snap"),
            "pip" if self.has_python => Some("pip"),
            "go" if self.has_go => Some("go"),
            "git" if self.has_git => Some("git"),
            "docker" if self.has_docker || self.has_podman => Some("docker"),
            "binary" | "python" => Some(if preferred == "binary" {
                "binary"
            } else {
                "python"
            }),
            _ => None,
        }
    }
}
