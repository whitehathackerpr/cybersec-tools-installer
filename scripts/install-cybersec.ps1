# CyberSec OS - one-command bootstrap installer (Windows PowerShell)
#
# Remote:
#   irm https://raw.githubusercontent.com/whitehathackerpr/cybersec-tools-installer/main/scripts/install-cybersec.ps1 | iex
#
# Local (from a clone):
#   .\scripts\install-cybersec.ps1
#
# Env overrides:
#   $env:CYBERSEC_REPO_URL, $env:CYBERSEC_BRANCH, $env:CYBERSEC_HOME, $env:CYBERSEC_BIN_DIR
#   $env:CYBERSEC_KEEP_LOCAL = "1" to abort instead of resetting a diverged managed checkout

[CmdletBinding()]
param(
    [string]$RepoUrl = $(if ($env:CYBERSEC_REPO_URL) { $env:CYBERSEC_REPO_URL } else { "https://github.com/whitehathackerpr/cybersec-tools-installer.git" }),
    [string]$Branch = $(if ($env:CYBERSEC_BRANCH) { $env:CYBERSEC_BRANCH } else { "main" }),
    [string]$InstallHome = $(if ($env:CYBERSEC_HOME) { $env:CYBERSEC_HOME } else { Join-Path $env:USERPROFILE ".cybersec-os\src" }),
    [string]$BinDir = $(if ($env:CYBERSEC_BIN_DIR) { $env:CYBERSEC_BIN_DIR } else { Join-Path $env:LOCALAPPDATA "cybersec-os\bin" })
)

$ErrorActionPreference = "Stop"
$KeepLocal = if ($env:CYBERSEC_KEEP_LOCAL) { $env:CYBERSEC_KEEP_LOCAL } else { "0" }

function Write-Info($msg) { Write-Host "[*] $msg" -ForegroundColor Cyan }
function Write-Ok($msg)   { Write-Host "[+] $msg" -ForegroundColor Green }
function Write-Warn($msg) { Write-Host "[!] $msg" -ForegroundColor Yellow }
function Write-Fail($msg) { Write-Host "[-] $msg" -ForegroundColor Red; exit 1 }

function Show-Banner {
    Write-Host @"

 ============================================================
   ______      __              _____            ____  _____
  / ____/_  __/ /_  ___  _____/ ___/___  _____/ __ \/ ___/
 / /   / / / / __ \/ _ \/ ___/\__ \/ _ \/ ___/ / / /\__ \
/ /___/ /_/ / /_/ /  __/ /   ___/ /  __/ /__/ /_/ /___/ /
\____/\__, /_.___/\___/_/   /____/\___/\___/\____//____/
     /____/   OS  --  one-command platform installer
 ============================================================

"@ -ForegroundColor Green
}

function Test-Command($name) {
    return [bool](Get-Command $name -ErrorAction SilentlyContinue)
}

function Ensure-Git {
    if (Test-Command git) {
        Write-Ok "Git: $(git --version)"
        return
    }
    Write-Fail "Git is required. Install from https://git-scm.com/download/win then re-run."
}

function Ensure-Python {
    if (Test-Command python) {
        Write-Ok "Python: $(python --version 2>&1)"
        return
    }
    if (Test-Command python3) {
        Write-Ok "Python: $(python3 --version 2>&1)"
        return
    }
    Write-Fail "Python 3.9+ is required. Install from https://www.python.org/downloads/ then re-run."
}

function Get-Python {
    if (Test-Command python) { return "python" }
    return "python3"
}

function Ensure-Rust {
    if ((Test-Command cargo) -and (Test-Command rustc)) {
        Write-Ok "Rust already installed: $(rustc --version)"
        return
    }
    Write-Info "Installing Rust via rustup (user install)..."
    $rustup = Join-Path $env:TEMP "rustup-init.exe"
    Invoke-WebRequest -Uri "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe" -OutFile $rustup
    & $rustup -y --default-toolchain stable
    $cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
    if (Test-Path $cargoBin) {
        $env:Path = "$cargoBin;$env:Path"
    }
    if (-not (Test-Command cargo)) {
        Write-Fail "Rust installed but cargo not on PATH. Open a new terminal and re-run."
    }
    Write-Ok "Rust installed: $(rustc --version)"
}

function Resolve-SourceDir {
    $scriptRoot = $PSScriptRoot
    if ($scriptRoot) {
        $repo = Split-Path $scriptRoot -Parent
        if ((Test-Path (Join-Path $repo "Cargo.toml")) -and (Test-Path (Join-Path $repo "platform\cli"))) {
            return $repo
        }
    }
    return $null
}

function Fetch-OrUpdateRepo([string]$src) {
    if (Test-Path (Join-Path $src ".git")) {
        Write-Info "Updating existing checkout at $src..."
        Push-Location $src
        try {
            $prevEap = $ErrorActionPreference
            $ErrorActionPreference = "Continue"
            try {
                git fetch --depth 1 origin $Branch 2>$null
                if ($LASTEXITCODE -ne 0) {
                    git fetch origin $Branch
                    if ($LASTEXITCODE -ne 0) {
                        Write-Fail "Failed to fetch origin/$Branch"
                    }
                }
                git checkout $Branch 2>$null
                git pull --ff-only origin $Branch 2>$null
                $pulled = ($LASTEXITCODE -eq 0)
            } finally {
                $ErrorActionPreference = $prevEap
            }
            if (-not $pulled) {
                if ($KeepLocal -eq "1") {
                    Write-Fail @"
Could not fast-forward $src (diverged or dirty). Refusing to reset because CYBERSEC_KEEP_LOCAL=1.
Recover with:
  git -C $src fetch origin; git -C $src reset --hard origin/$Branch
or:
  Remove-Item -Recurse -Force $src
then re-run the installer (unset CYBERSEC_KEEP_LOCAL to auto-reset).
"@
                }
                Write-Warn "Could not fast-forward; resetting managed checkout to origin/$Branch"
                git reset --hard "origin/$Branch"
                if ($LASTEXITCODE -ne 0) {
                    Write-Fail "Failed to reset $src to origin/$Branch"
                }
            }
        } finally {
            Pop-Location
        }
    } else {
        Write-Info "Cloning CyberSec OS into $src..."
        $parent = Split-Path $src -Parent
        if (-not (Test-Path $parent)) { New-Item -ItemType Directory -Path $parent -Force | Out-Null }
        git clone --depth 1 --branch $Branch $RepoUrl $src
    }
}

function Get-DataDir {
    return Join-Path $env:LOCALAPPDATA "cybersec-os"
}

function Sync-Plugins([string]$src) {
    $dest = Join-Path (Get-DataDir) "plugins"
    New-Item -ItemType Directory -Path (Join-Path $dest "catalog") -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $dest "first-party") -Force | Out-Null
    Write-Info "Syncing plugin catalog -> $dest"
    Copy-Item -Path (Join-Path $src "platform\plugins\catalog\*") -Destination (Join-Path $dest "catalog") -Recurse -Force
    Copy-Item -Path (Join-Path $src "platform\plugins\first-party\*") -Destination (Join-Path $dest "first-party") -Recurse -Force
    Write-Ok "Plugins synced"
}

function Install-Binary([string]$src) {
    $built = Join-Path $src "target\release\cybersec.exe"
    if (-not (Test-Path $built)) {
        Write-Fail "Built binary not found at $built"
    }
    if (-not (Test-Path $BinDir)) {
        New-Item -ItemType Directory -Path $BinDir -Force | Out-Null
    }
    Copy-Item -Path $built -Destination (Join-Path $BinDir "cybersec.exe") -Force
    Write-Ok "Installed $(Join-Path $BinDir 'cybersec.exe')"
}

function Ensure-Path {
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($null -eq $userPath) { $userPath = "" }
    $parts = $userPath -split ";" | Where-Object { $_ -ne "" }
    if ($parts -contains $BinDir) {
        Write-Ok "$BinDir already on user PATH"
    } else {
        $newPath = if ($userPath.Trim().Length -eq 0) { $BinDir } else { "$BinDir;$userPath" }
        [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
        Write-Ok "Added $BinDir to user PATH"
    }
    $env:Path = "$BinDir;$env:Path"
}

Show-Banner
Ensure-Git
Ensure-Python
Ensure-Rust

$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if (Test-Path $cargoBin) { $env:Path = "$cargoBin;$env:Path" }

$src = Resolve-SourceDir
if (-not $src) {
    $src = $InstallHome
    Fetch-OrUpdateRepo $src
} else {
    Write-Ok "Using existing repo at $src"
}

Set-Location $src
Write-Info "Preparing plugin catalog..."
& (Get-Python) "platform\scripts\migrate_catalog.py"
if ($LASTEXITCODE -ne 0) { Write-Fail "migrate_catalog.py failed" }

Write-Info "Building release binary (this may take a few minutes)..."
cargo build -p cybersec --release
if ($LASTEXITCODE -ne 0) { Write-Fail "cargo build failed" }

Install-Binary $src
Sync-Plugins $src
Ensure-Path

Write-Info "Running doctor..."
$cybersec = Join-Path $BinDir "cybersec.exe"
& $cybersec doctor
if ($LASTEXITCODE -ne 0) {
    Write-Warn "doctor reported issues - open a new terminal and run: cybersec doctor"
}

Write-Host ""
Write-Host "CyberSec OS is ready." -ForegroundColor Green
Write-Host "  Binary:  $BinDir\cybersec.exe"
Write-Host "  Source:  $src"
Write-Host "  Data:    $(Get-DataDir)"
Write-Host ""
Write-Host "AUTHORIZED USE ONLY — unauthorized hacking is illegal." -ForegroundColor Yellow
Write-Host "Offensive tools require: cybersec launch <tool> --i-am-authorized"
Write-Host "See platform/docs/responsible-use.md"
Write-Host ""
Write-Host "Next (if cybersec is not found, open a new terminal so user PATH updates apply):"
Write-Host "  cybersec doctor"
Write-Host "  cybersec list"
Write-Host "  cybersec install --tool cybersec-recon"
Write-Host "Or use the full path in this session: $BinDir\cybersec.exe"
Write-Host ""
