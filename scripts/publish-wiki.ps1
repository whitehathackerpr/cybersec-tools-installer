# Publish local wiki markdown to the GitHub Wiki remote.
# Prerequisite: create the first page once in the GitHub UI (Wiki must exist):
#   https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/_new
#
# Usage (from repo root):
#   .\scripts\publish-wiki.ps1
#   .\scripts\publish-wiki.ps1 -WikiDir "..\cybersec-tools-installer.wiki"

param(
  [string]$WikiDir = (Join-Path (Split-Path (Split-Path $PSScriptRoot -Parent) -Parent) "cybersec-tools-installer.wiki")
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path $WikiDir)) {
  throw "Wiki directory not found: $WikiDir"
}

Set-Location $WikiDir
$credOut = "protocol=https`nhost=github.com`n`n" | git credential fill 2>$null
$token = ($credOut | Where-Object { $_ -match '^password=' }) -replace '^password=', ''
if (-not $token) { throw "No GitHub credentials from git credential fill" }

$probe = git ls-remote "https://x-access-token:${token}@github.com/whitehathackerpr/cybersec-tools-installer.wiki.git" HEAD 2>&1 | Out-String
if ($probe -notmatch '[0-9a-f]{40}') {
  throw @"
Wiki git remote does not exist yet.
Open https://github.com/whitehathackerpr/cybersec-tools-installer/wiki/_new while signed in,
save a Home page once, then re-run this script.
"@
}

git add -A
$status = git status --porcelain
if ($status) {
  git -c user.email="ivanakandwanaho15@gmail.com" -c user.name="whitehathackerpr" commit -m "Update CyberSec OS wiki"
}

$pushUrl = "https://x-access-token:${token}@github.com/whitehathackerpr/cybersec-tools-installer.wiki.git"
git push -u $pushUrl HEAD:master
Write-Host "Published: https://github.com/whitehathackerpr/cybersec-tools-installer/wiki"
