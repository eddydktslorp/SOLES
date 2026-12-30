param([switch]$Demo)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$cargo = Join-Path $env:USERPROFILE ".cargo\bin"
$env:PATH = "$cargo;$env:PATH"
$env:TEMP = Join-Path $root "target"
$env:TMP = $env:TEMP
$env:TMPDIR = $env:TEMP
if ($Demo) { $env:SOLES_DEMO = "1" } else { Remove-Item Env:SOLES_DEMO -ErrorAction SilentlyContinue }
Set-Location $root
cargo +stable-x86_64-pc-windows-gnu run -p soles-desktop
