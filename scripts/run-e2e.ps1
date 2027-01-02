$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$cargo = Join-Path $env:USERPROFILE ".cargo\bin"
$env:PATH = "$cargo;$env:PATH"
$env:TEMP = Join-Path $root "target"
$env:TMP = $env:TEMP
$env:TMPDIR = $env:TEMP
$e2e = Join-Path $root "artifacts\e2e"
$logs = Join-Path $root "artifacts\logs"
New-Item -ItemType Directory -Force -Path $e2e, $logs | Out-Null

$pidFile = Join-Path $e2e "hub.pid"
if (Test-Path -LiteralPath $pidFile) {
    $oldPid = [int](Get-Content -LiteralPath $pidFile)
    $old = Get-Process -Id $oldPid -ErrorAction SilentlyContinue
    if ($old -and $old.ProcessName -match "soles-hub") { Stop-Process -Id $oldPid -Force -ErrorAction SilentlyContinue }
}
foreach ($name in @("soles.sqlite", "hub.sqlite")) {
    foreach ($suffix in @("", "-wal", "-shm")) {
        $path = Join-Path $e2e "$name$suffix"
        if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path -Force }
    }
}

# 1) Binarios Rust actualizados
Push-Location $root
try { cargo +stable-x86_64-pc-windows-gnu build -p soles-hub -p soles-desktop --quiet } finally { Pop-Location }

# 2) Base canónica con datos de ejemplo del escritorio
$env:SOLES_DATA_DIR = $e2e
$env:SOLES_DEMO = "1"
$env:SOLES_START_SCREEN = "inicio"
$env:EFRAME_SCREENSHOT_TO = Join-Path $e2e "seed.png"
& (Join-Path $root "target\debug\soles.exe")
if ($LASTEXITCODE -ne 0) { throw "No se pudo sembrar la base del escritorio." }

# 3) Hub Rust real
$hubExe = Join-Path $root "target\debug\soles-hub.exe"
$dbFile = Join-Path $e2e "soles.sqlite"
$hubOut = Join-Path $logs "e2e-hub.out.log"
$hubErr = Join-Path $logs "e2e-hub.err.log"
$hub = Start-Process -FilePath $hubExe -ArgumentList @("--db", "`"$dbFile`"", "--host", "127.0.0.1", "--port", "8790", "--token", "e2e-soles-token") -RedirectStandardOutput $hubOut -RedirectStandardError $hubErr -PassThru -WindowStyle Hidden
Set-Content -LiteralPath $pidFile -Value $hub.Id
try {
    $ready = $false
    foreach ($attempt in 1..25) {
        try {
            $ping = Invoke-RestMethod -Uri "http://127.0.0.1:8790/api/ping" -TimeoutSec 2
            if ($ping.app -eq "soles") { $ready = $true; break }
        } catch { Start-Sleep -Milliseconds 400 }
    }
    if (-not $ready) { throw "El hub no respondió en 127.0.0.1:8790." }

    # 4) Prueba Android (Robolectric) contra el hub Rust real
    $jdk = Join-Path $env:USERPROFILE ".gradle\jdks\eclipse_adoptium-21-amd64-windows.2"
    if (-not (Test-Path -LiteralPath (Join-Path $jdk "bin\java.exe"))) { $jdk = $env:JAVA_HOME }
    if (-not $jdk) { throw "No se encontró JDK 21." }
    $env:JAVA_HOME = $jdk
    $env:ANDROID_HOME = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { Join-Path $env:LOCALAPPDATA "Android\Sdk" }
    $env:ANDROID_SDK_ROOT = $env:ANDROID_HOME
    $env:SOLES_E2E_HUB_URL = "http://127.0.0.1:8790"
    $env:SOLES_E2E_HUB_TOKEN = "e2e-soles-token"
    Push-Location (Join-Path $root "android")
    try {
        & .\gradlew.bat --no-daemon testDebugUnitTest --tests "app.soles.mobile.data.SyncClientE2ETest" --rerun-tasks --console=plain
        if ($LASTEXITCODE -ne 0) { throw "Falló SyncClientE2ETest." }
    } finally { Pop-Location }

    # 5) Comprobación independiente del libro canónico
    $inspect = @'
import sqlite3, sys
c = sqlite3.connect(sys.argv[1])
names = [r[0] for r in c.execute("select name from accounts order by rowid")]
tx = c.execute("select count(*) from transactions").fetchone()[0]
assert "Desde Android" in names, names
assert tx >= 9, tx
print("E2E OK · cuentas en hub:", names, "· movimientos:", tx)
'@
    $inspectFile = Join-Path $e2e "inspect_e2e.py"
    Set-Content -LiteralPath $inspectFile -Value $inspect -Encoding UTF8
    $python = Get-Command python -ErrorAction SilentlyContinue
    if ($python) { & $python.Source $inspectFile $dbFile } else { Write-Host "Prueba JUnit aprobada; no hay python para la comprobación extra del hub." }
} finally {
    if (-not $hub.HasExited) { Stop-Process -Id $hub.Id -Force -ErrorAction SilentlyContinue }
}
