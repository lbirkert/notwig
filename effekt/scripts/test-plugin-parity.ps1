# Windows-friendly plugin parity wrapper.
#
# The harness itself is a normal Cargo test target. This script only selects
# the default Windows plugin formats, cache path, and report directory.
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File effekt/scripts/test-plugin-parity.ps1
#   .\effekt\scripts\test-plugin-parity.ps1 -NoAudio -Quick
#   .\effekt\scripts\test-plugin-parity.ps1 -Filter surge -Jobs 8

param(
    [switch]$NoAudio,
    [switch]$NoGui,
    [switch]$Quick,
    [switch]$NoCache,
    [switch]$Rescan,
    [int]$Jobs = 4,
    [string]$Filter,
    [string]$Formats,
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$Extra
)

$ErrorActionPreference = "Stop"
$EffektRoot = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$Root = Split-Path -Parent $EffektRoot
$NotwigRoot = if (Test-Path (Join-Path $Root "notwig/Cargo.toml")) { Join-Path $Root "notwig" } else { $Root }
$Stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$RunDir = if ($env:NOTWIG_PLUGIN_PARITY_DIR) { $env:NOTWIG_PLUGIN_PARITY_DIR } else { Join-Path $Root "target/plugin-parity/run-$Stamp" }
$Report = if ($env:NOTWIG_PLUGIN_PARITY_REPORT) { $env:NOTWIG_PLUGIN_PARITY_REPORT } else { Join-Path $RunDir "report.json" }
$Artifacts = if ($env:NOTWIG_PLUGIN_PARITY_ARTIFACTS) { $env:NOTWIG_PLUGIN_PARITY_ARTIFACTS } else { Join-Path $RunDir "artifacts" }
New-Item -ItemType Directory -Force -Path $RunDir | Out-Null

$features = if ($env:NOTWIG_PLUGIN_PARITY_FEATURES) { $env:NOTWIG_PLUGIN_PARITY_FEATURES } elseif ($Formats) { $Formats } else { "clap,vst3,vst2" }
$harness = @("--jobs", "$Jobs")
if ($Quick) {
    $harness += @("--rounds", "1", "--seconds", "0.5", "--gui-settle-ms", "250", "--group-timeout-seconds", "60")
}
if (-not $NoCache) {
    $cache = if ($env:LOCALAPPDATA) { Join-Path $env:LOCALAPPDATA "notwig/plugin-cache.json" } else { Join-Path $Root "target/plugin-parity/plugin-cache.json" }
    if (-not (Test-Path $cache)) { $cache = Join-Path $Root "target/plugin-parity/plugin-cache.json" }
    $harness += @("--scan-cache", $cache)
}
if ($Rescan) { $harness += "--refresh-scan-cache" }
if ($NoAudio) { $harness += "--no-audio" }
if ($NoGui) { $harness += "--no-gui" }
if ($Filter) { $harness += "--filter=$Filter" }
if ($Extra) { $harness += $Extra }

$env:NOTWIG_PLUGIN_PARITY = "1"
$env:NOTWIG_PLUGIN_PARITY_REPORT = $Report
$env:NOTWIG_PLUGIN_PARITY_ARTIFACTS = $Artifacts
$env:NOTWIG_PLUGIN_PARITY_DIR = $RunDir

Write-Host "==> features: $features"
Write-Host "==> report: $Report"
Write-Host "==> artifacts: $Artifacts"
cargo test --manifest-path (Join-Path $NotwigRoot "Cargo.toml") -p notwig-engine --test plugin_format_parity --features $features -- @harness
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
