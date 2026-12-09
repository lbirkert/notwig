# Build a Windows Notwig installer with NSIS.
#
# Requirements:
#   - Rust MSVC toolchain and Visual Studio Build Tools (Desktop C++ workload).
#   - NSIS (makensis) on PATH, or set NOTWIG_MAKENSIS to its full path.
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File scripts/build-windows-installer.ps1
#   $env:NOTWIG_APP_FEATURES = "lv2"; scripts/build-windows-installer.ps1
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Push-Location $Root
$Version = if ($env:NOTWIG_VERSION) {
    $env:NOTWIG_VERSION
} else {
    (Select-String -Path "$Root\Cargo.toml" -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches.Groups[1].Value
}
$Features = $env:NOTWIG_APP_FEATURES
$SourceDir = Join-Path $Root "target\release"
$OutFile = if ($env:NOTWIG_INSTALLER_OUT) {
    $env:NOTWIG_INSTALLER_OUT
} else {
    Join-Path $Root "target\windows\Notwig-$Version-Setup.exe"
}
$MakeNsis = if ($env:NOTWIG_MAKENSIS) {
    $env:NOTWIG_MAKENSIS
} else {
    (Get-Command makensis -ErrorAction SilentlyContinue).Source
}
if (-not $MakeNsis) {
    throw "makensis is required; install NSIS or set NOTWIG_MAKENSIS to its path"
}

$BuildArgs = @("build", "--release", "-p", "notwig-app")
if ($Features) {
    $BuildArgs += @("--features", $Features)
}
& cargo @BuildArgs
if ($LASTEXITCODE -ne 0) {
    throw "cargo build failed"
}

$OutDir = Split-Path -Parent $OutFile
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

& $MakeNsis `
    /DVERSION="$Version" `
    /DSRCDIR="$SourceDir" `
    /DOUTFILE="$OutFile" `
    (Join-Path $Root "package\windows\notwig.nsi")
if ($LASTEXITCODE -ne 0) {
    throw "makensis failed"
}

Write-Host "built $OutFile"
