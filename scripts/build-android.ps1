param([switch]$Tests)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$android = Join-Path $root "android"
$jdkCandidates = @(
    (Join-Path $env:USERPROFILE ".gradle\jdks\eclipse_adoptium-21-amd64-windows.2"),
    $env:JAVA_HOME
) | Where-Object { $_ -and (Test-Path -LiteralPath (Join-Path $_ "bin\java.exe")) }
$jdk = $jdkCandidates | Select-Object -First 1
if (-not $jdk) { throw "No se encontró un JDK 21. Define JAVA_HOME." }
$env:JAVA_HOME = $jdk
$env:ANDROID_HOME = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { Join-Path $env:LOCALAPPDATA "Android\Sdk" }
$env:ANDROID_SDK_ROOT = $env:ANDROID_HOME
Set-Location $android
if ($Tests) { & .\gradlew.bat --no-daemon testDebugUnitTest --console=plain }
& .\gradlew.bat --no-daemon assembleDebug --console=plain
if ($LASTEXITCODE -ne 0) { throw "Falló la compilación Android." }
Write-Host "APK: $(Join-Path $android 'app\build\outputs\apk\debug\app-debug.apk')"
