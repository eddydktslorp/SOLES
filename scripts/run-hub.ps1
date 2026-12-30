param(
    [int]$Port = 8787,
    [string]$BindHost = "0.0.0.0",
    [string]$Token = "soles-local-demo",
    [string]$Database = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$cargo = Join-Path $env:USERPROFILE ".cargo\bin"
$env:PATH = "$cargo;$env:PATH"
$env:TEMP = Join-Path $root "target"
$env:TMP = $env:TEMP
$env:TMPDIR = $env:TEMP
if ([string]::IsNullOrWhiteSpace($Database)) {
    $Database = Join-Path $env:USERPROFILE "Documents\SOLES\datos\soles.sqlite"
}
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Database) | Out-Null
Set-Location $root
Write-Host "Hub local en http://${BindHost}:$Port · token: $Token"
Write-Host "Emulador Android: http://10.0.2.2:$Port"
cargo +stable-x86_64-pc-windows-gnu run -p soles-hub -- --db $Database --host $BindHost --port $Port --token $Token
