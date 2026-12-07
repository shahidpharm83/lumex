# Builds the Lumex Android APK (x86_64 emulator target) from the Rust renderer.
# Usage: powershell -ExecutionPolicy Bypass -File package.ps1
# Output: build\lumex-debug.apk
$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$sdk = "C:\Users\md.shahidul\Android"
$ndkBin = "$sdk\ndk\28.2.13676358\toolchains\llvm\prebuilt\windows-x86_64\bin"
$buildTools = "$sdk\build-tools\37.0.0"
$androidJar = "$sdk\platforms\android-36\android.jar"
$jdkBin = "C:\Users\md.shahidul\AppData\Local\Programs\Microsoft\jdk-17.0.18.8-hotspot\bin"
$out = Join-Path $root "build"
New-Item -ItemType Directory -Force -Path $out | Out-Null

# Toolchain for the Rust build (ring needs clang, the host build needs MinGW gcc + dlltool).
$env:PATH = "C:\Users\md.shahidul\mingw64\bin;C:\Users\md.shahidul\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained;$jdkBin;" + $env:PATH
$env:CC_x86_64_linux_android = "$ndkBin\x86_64-linux-android21-clang.cmd"
$env:AR_x86_64_linux_android = "$ndkBin\llvm-ar.exe"
$env:CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER = "$ndkBin\x86_64-linux-android21-clang.cmd"

Push-Location $root
try {
    cargo build --release --target x86_64-linux-android
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
} finally {
    Pop-Location
}
$so = Join-Path $root "target\x86_64-linux-android\release\liblumex_android.so"

# 1. Link the manifest into a base APK.
$base = Join-Path $out "base.apk"
Remove-Item -ErrorAction SilentlyContinue $base
& "$buildTools\aapt2.exe" link -o $base --manifest (Join-Path $root "AndroidManifest.xml") -I $androidJar --min-sdk-version 26 --target-sdk-version 36
if ($LASTEXITCODE -ne 0) { throw "aapt2 link failed" }

# 2. Add the native library, stored uncompressed so it can be mapped directly.
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::Open($base, [System.IO.Compression.ZipArchiveMode]::Update)
try {
    $entry = $zip.CreateEntry("lib/x86_64/liblumex_android.so", [System.IO.Compression.CompressionLevel]::NoCompression)
    $src = [System.IO.File]::OpenRead($so)
    $dst = $entry.Open()
    $src.CopyTo($dst)
    $dst.Close(); $src.Close()
} finally {
    $zip.Dispose()
}

# 3. Align to 16 KB pages, then sign with a debug key (created once).
$aligned = Join-Path $out "aligned.apk"
& "$buildTools\zipalign.exe" -P 16 -f 4 $base $aligned
if ($LASTEXITCODE -ne 0) { throw "zipalign failed" }

$keystore = Join-Path $out "debug.keystore"
if (-not (Test-Path $keystore)) {
    & "$jdkBin\keytool.exe" -genkeypair -keystore $keystore -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Lumex Debug, O=Lumex, C=US"
    if ($LASTEXITCODE -ne 0) { throw "keytool failed" }
}
$apk = Join-Path $out "lumex-debug.apk"
& cmd /c "`"$buildTools\apksigner.bat`" sign --ks `"$keystore`" --ks-pass pass:android --key-pass pass:android --ks-key-alias androiddebugkey --out `"$apk`" `"$aligned`""
if ($LASTEXITCODE -ne 0) { throw "apksigner failed" }
Write-Output "Built $apk"
