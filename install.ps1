# Installs doug on Windows, from a downloaded release (doug.exe beside this file) or a checkout
# (built with cargo). Uses no network of its own.
#   .\install.ps1 [-To DIR] [-AddPath] [-Skill] [-SkillTo DIR]
#     -To DIR       where the program goes (default %LOCALAPPDATA%\Programs\doug)
#     -AddPath      adds that folder to your user PATH
#     -Skill        also the agent skill, to -SkillTo (default ~\.claude\skills\doug-sprites)
param(
    [string]$To = (Join-Path $env:LOCALAPPDATA 'Programs\doug'),
    [switch]$AddPath,
    [switch]$Skill,
    [string]$SkillTo = (Join-Path $HOME '.claude\skills\doug-sprites')
)
$ErrorActionPreference = 'Stop'
$exe = Join-Path $PSScriptRoot 'doug.exe'
if (-not (Test-Path $exe)) {
    if (-not (Test-Path (Join-Path $PSScriptRoot 'Cargo.toml'))) { throw "No doug.exe and no Cargo.toml beside this file." }
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw "No doug.exe beside this file and no cargo to build it: get Rust from https://rustup.rs, or a release." }
    Push-Location $PSScriptRoot
    try { cargo build --release; if ($LASTEXITCODE) { throw "cargo build failed" } } finally { Pop-Location }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $PSScriptRoot 'target' }
    $exe = Join-Path $target 'release\doug.exe'
}
New-Item -ItemType Directory -Force $To | Out-Null
$dest = Join-Path $To 'doug.exe'
# A doug that is running (an MCP server) cannot be replaced, but it can be renamed.
$old = Join-Path $To 'doug.old.exe'
if (Test-Path $old) { try { Remove-Item $old -Force } catch { throw "Two older copies of doug are running; close the programs that use it and try again." } }
if (Test-Path $dest) { Move-Item $dest $old }
Copy-Item $exe $dest
& $dest help | Out-Null
if ($LASTEXITCODE) { throw "$dest does not run" }
try { if (Test-Path $old) { Remove-Item $old -Force } } catch { Write-Output "an older doug is still running; it goes on the next install" }
Write-Output "installed: $dest"
if ($Skill) {
    if (Test-Path $SkillTo) {
        $card = Join-Path $SkillTo 'SKILL.md'
        if (-not ((Test-Path $card) -and (Select-String -Path $card -Pattern '^name: doug-sprites$' -Quiet))) { throw "not touched: $SkillTo is there and is not this skill" }
        Remove-Item $SkillTo -Recurse -Force
    }
    New-Item -ItemType Directory -Force (Split-Path $SkillTo) | Out-Null
    Copy-Item (Join-Path $PSScriptRoot 'skills\doug-sprites') $SkillTo -Recurse
    Write-Output "installed: $SkillTo"
}
$user = [Environment]::GetEnvironmentVariable('Path', 'User')
if (($env:Path -split ';') -contains $To -or ($user -split ';') -contains $To) {
    Write-Output "next: doug setup (connect Claude or another agent), or: doug new golem -o rocky.char; doug make rocky.char"
} elseif ($AddPath) {
    [Environment]::SetEnvironmentVariable('Path', (@($user.TrimEnd(';'), $To) | Where-Object { $_ }) -join ';', 'User')
    Write-Output "added to your PATH; open a new terminal"
} else {
    Write-Output "not on your PATH: run again with -AddPath, or call $dest"
}
