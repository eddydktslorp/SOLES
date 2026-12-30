param([string]$Apk = "")

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($Apk)) {
    $Apk = Join-Path $root "android\app\build\outputs\apk\debug\app-debug.apk"
}
$adb = Join-Path $env:LOCALAPPDATA "Android\Sdk\platform-tools\adb.exe"
if (-not (Test-Path -LiteralPath $Apk)) { throw "No existe el APK: $Apk. Ejecuta scripts\build-android.ps1." }
if (-not (Test-Path -LiteralPath $adb)) { throw "No se encontró adb en $adb." }
$devices = & $adb devices | Select-String "device$"
if (-not $devices) {
    throw "No hay emulador/dispositivo conectado. Abre Android Studio > Device Manager y arranca Medium_Phone, Medium_Phone_2 o Medium_Phone_3; luego ejecuta adb devices."
}
& $adb install -r $Apk
if ($LASTEXITCODE -ne 0) { throw "adb install falló." }
& $adb shell am start -n app.soles.mobile/.MainActivity
