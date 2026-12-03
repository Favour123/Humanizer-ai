<#
.SYNOPSIS
    Cross-platform PowerShell installer for the Humanizer Agent Skill and optional Rust CLI (Windows).
.EXAMPLE
    .\scripts\install.ps1 -AllSkills -Cli
.EXAMPLE
    .\scripts\install.ps1 -Claude -Cursor -Project C:\path\to\workspace
#>
[CmdletBinding()]
param(
    [switch]$Claude,
    [switch]$Cursor,
    [switch]$Gemini,
    [switch]$Antigravity,
    [switch]$Codex,
    [switch]$AllSkills,
    [switch]$Cli,
    [string]$Project = ""
)

$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$SkillSrc = Join-Path $RepoRoot "skills\humanizer"

if (-not ($Claude -or $Cursor -or $Gemini -or $Antigravity -or $Codex -or $AllSkills -or $Cli)) {
    Write-Host "Humanizer Installer (Windows PowerShell)"
    Write-Host "Usage: .\scripts\install.ps1 [-Claude] [-Cursor] [-Gemini] [-Antigravity] [-Codex] [-AllSkills] [-Project <DIR>] [-Cli]"
    exit 0
}

if ($AllSkills) {
    $Claude = $true
    $Cursor = $true
    $Gemini = $true
    $Antigravity = $true
    $Codex = $true
}

function Install-SkillTo {
    param([string]$Destination)
    $parent = Split-Path -Parent $Destination
    if (-not (Test-Path $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    if (Test-Path $Destination) {
        Remove-Item -Recurse -Force $Destination
    }
    Copy-Item -Recurse -Path $SkillSrc -Destination $Destination
    Write-Host "Installed Humanizer skill to $Destination"
}

if ($Project -ne "") {
    if ($Claude) { Install-SkillTo (Join-Path $Project ".claude\skills\humanizer") }
    if ($Cursor) { Install-SkillTo (Join-Path $Project ".cursor\skills\humanizer") }
    if ($Gemini) { Install-SkillTo (Join-Path $Project ".gemini\skills\humanizer") }
    if ($Antigravity -or $Codex) { Install-SkillTo (Join-Path $Project ".agents\skills\humanizer") }
} else {
    $HomeDir = $env:USERPROFILE
    if ($Claude) { Install-SkillTo (Join-Path $HomeDir ".claude\skills\humanizer") }
    if ($Cursor) { Install-SkillTo (Join-Path $HomeDir ".cursor\skills\humanizer") }
    if ($Gemini) { Install-SkillTo (Join-Path $HomeDir ".gemini\skills\humanizer") }
    if ($Antigravity) { Install-SkillTo (Join-Path $HomeDir ".gemini\config\skills\humanizer") }
    if ($Codex) {
        $CodexBase = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $HomeDir ".codex" }
        Install-SkillTo (Join-Path $CodexBase "skills\humanizer")
    }
}

if ($Cli) {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "cargo is not installed. Install Rust from https://rustup.rs first."
    }
    Write-Host "Building and installing Rust CLI 'humanizer'..."
    & cargo install --path $RepoRoot --locked
    if ($LASTEXITCODE -ne 0) {
        throw "cargo install failed with exit code $LASTEXITCODE"
    }
    Write-Host "Installed 'humanizer' CLI. Run 'humanizer version' to verify."
}
