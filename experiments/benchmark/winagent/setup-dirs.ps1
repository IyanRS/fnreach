# Prepares C:\lodbench for the lodagent account. Run as the normal (not elevated) user, after
# create-account.ps1. Safe to run again: it refreshes the copies and the permissions.
#
#   C:\lodbench\toolchain  copy of the Rust toolchain (no docs)   lodagent: read + run
#   C:\lodbench\bin        fxmap.exe                                lodagent: read + run
#   C:\lodbench\cargo      CARGO_HOME with the registry cache     lodagent: modify
#   C:\lodbench\work       workspaces and target dirs             lodagent: modify
#   C:\lodbench\home       USERPROFILE / APPDATA for builds       lodagent: modify
#   C:\lodbench\tmp        TEMP                                   lodagent: modify
#
# C:\lodbench itself does not inherit from C:\ (which would give every account modify rights).
# Undo: Remove-Item -Recurse -Force C:\lodbench
param([string]$Root = "C:\lodbench", [string]$Agent = "lodagent")
$ErrorActionPreference = "Stop"

$repo = Resolve-Path "$PSScriptRoot\..\..\.."
$rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { "$HOME\.rustup" }
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$HOME\.cargo" }
$toolchain = Get-ChildItem "$rustupHome\toolchains" -Directory | Where-Object Name -like "stable-*-msvc" | Select-Object -First 1
if (-not $toolchain) { throw "no stable MSVC toolchain under $rustupHome\toolchains" }
$fxmap = Join-Path $repo "target\release\fxmap.exe"
if (-not (Test-Path $fxmap)) { throw "build fxmap first: cargo build --release (missing $fxmap)" }

New-Item -ItemType Directory -Force $Root | Out-Null
$me = [System.Security.Principal.WindowsIdentity]::GetCurrent().User.Value
# Owner-only base permissions, then per-folder grants below.
icacls $Root /inheritance:r /grant:r "*S-1-5-18:(OI)(CI)F" "*S-1-5-32-544:(OI)(CI)F" "*${me}:(OI)(CI)F" | Out-Null
if ($LASTEXITCODE -ne 0) { throw "icacls on $Root failed" }

foreach ($d in "toolchain", "bin", "cargo", "work", "home", "tmp", "home\AppData\Roaming", "home\AppData\Local") {
    New-Item -ItemType Directory -Force (Join-Path $Root $d) | Out-Null
}

Write-Host "copying toolchain $($toolchain.Name) ..."
robocopy $toolchain.FullName "$Root\toolchain" /MIR /XD "$($toolchain.FullName)\share\doc" /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy toolchain failed ($LASTEXITCODE)" }
Write-Host "copying cargo registry cache ..."
robocopy "$cargoHome\registry" "$Root\cargo\registry" /MIR /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy registry failed ($LASTEXITCODE)" }
Copy-Item $fxmap "$Root\bin\fxmap.exe" -Force

$sid = try { (Get-LocalUser $Agent -ErrorAction Stop).SID.Value } catch { $null }
if (-not $sid) { Write-Host "account $Agent not found: copies done, permissions for it skipped"; exit 1 }
foreach ($d in "toolchain", "bin") {
    icacls "$Root\$d" /grant:r "*${sid}:(OI)(CI)RX" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "icacls $d failed" }
}
foreach ($d in "cargo", "work", "home", "tmp") {
    icacls "$Root\$d" /grant:r "*${sid}:(OI)(CI)M" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "icacls $d failed" }
}
# The root itself: the agent may list it (to reach the folders above), nothing more.
icacls $Root /grant:r "*${sid}:RX" | Out-Null
Write-Host "ok: $Root ready for $Agent"
