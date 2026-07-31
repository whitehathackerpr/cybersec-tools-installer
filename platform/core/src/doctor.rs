use serde::Serialize;

use crate::platform::HostPlatform;
use crate::paths::PlatformPaths;
use crate::Result;

#[derive(Debug, Serialize)]
pub struct DoctorReport {
    pub platform_version: String,
    pub os: String,
    pub arch: String,
    pub paths: DoctorPaths,
    pub runtimes: Vec<DoctorCheck>,
    pub package_managers: Vec<DoctorCheck>,
    pub ok: bool,
}

#[derive(Debug, Serialize)]
pub struct DoctorPaths {
    pub data: String,
    pub config: String,
    pub cache: String,
    pub bin: String,
    pub db: String,
}

#[derive(Debug, Serialize)]
pub struct DoctorCheck {
    pub name: String,
    pub available: bool,
    pub detail: String,
}

pub fn run_doctor(paths: &PlatformPaths, host: &HostPlatform) -> Result<DoctorReport> {
    let mut checks = Vec::new();
    let mut pms = Vec::new();

    let push = |list: &mut Vec<DoctorCheck>, name: &str, available: bool, detail: &str| {
        list.push(DoctorCheck {
            name: name.into(),
            available,
            detail: detail.into(),
        });
    };

    push(
        &mut checks,
        "python",
        host.has_python,
        if host.has_python { "found" } else { "missing" },
    );
    push(&mut checks, "git", host.has_git, if host.has_git { "found" } else { "missing" });
    push(&mut checks, "go", host.has_go, if host.has_go { "found" } else { "missing" });
    push(
        &mut checks,
        "docker",
        host.has_docker,
        if host.has_docker { "found" } else { "missing" },
    );
    push(
        &mut checks,
        "podman",
        host.has_podman,
        if host.has_podman { "found" } else { "missing" },
    );

    push(&mut pms, "apt", host.has_apt, host.os.as_str());
    push(&mut pms, "brew", host.has_brew, host.os.as_str());
    push(&mut pms, "winget", host.has_winget, host.os.as_str());
    push(&mut pms, "dnf", host.has_dnf, host.os.as_str());
    push(&mut pms, "pacman", host.has_pacman, host.os.as_str());
    push(&mut pms, "snap", host.has_snap, host.os.as_str());

    let ok = paths.data.exists() && (host.has_python || host.has_git);

    Ok(DoctorReport {
        platform_version: crate::VERSION.to_string(),
        os: host.os.to_string(),
        arch: host.arch.as_str().to_string(),
        paths: DoctorPaths {
            data: paths.data.display().to_string(),
            config: paths.config.display().to_string(),
            cache: paths.cache.display().to_string(),
            bin: paths.bin.display().to_string(),
            db: paths.db.display().to_string(),
        },
        runtimes: checks,
        package_managers: pms,
        ok,
    })
}
