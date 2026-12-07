# Runs a Lumex project on the Android emulator in hot reload mode.
# 1. Boots the emulator (lumex_d) if no device is attached.
# 2. Builds the APK (package.ps1) unless -SkipBuild, and installs it.
# 3. Pushes the project to the device and launches the app.
# 4. Watches the project on the host; each saved file is pushed to the device,
#    and the app's file watcher rebuilds the UI.
# Usage: powershell -ExecutionPolicy Bypass -File run-hot-reload.ps1 [-ProjectDir <path>] [-SkipBuild] [-DurationSeconds <n>]
param(
    [string]$ProjectDir = "D:\Documents\Docx Drive\lumex_sdk\lumex_projects\lumex_ide",
    [switch]$SkipBuild,
    [int]$DurationSeconds = 0
)

$ErrorActionPreference = "Stop"
$adb = "C:\Users\md.shahidul\Android\platform-tools\adb.exe"
$emulator = "C:\Users\md.shahidul\Android\emulator\emulator.exe"
$apk = Join-Path $PSScriptRoot "build\lumex-debug.apk"
$devRoot = "/data/local/tmp/lumex"
$devProject = "$devRoot/project"
$package = "com.lumex.android"
$skipDirs = @("build", "dist", "target", "node_modules", ".git")

$ProjectDir = (Resolve-Path -LiteralPath $ProjectDir).Path

function Ensure-Device {
    $devices = (& $adb devices) -join " "
    if ($devices -notmatch "emulator-\d+\s+device") {
        Write-Host "Starting emulator lumex_d..."
        Start-Process -FilePath $emulator -ArgumentList "-avd", "lumex_d", "-no-snapshot-load" -WindowStyle Minimized
    }
    for ($i = 0; $i -lt 120; $i++) {
        $boot = ((& $adb shell getprop sys.boot_completed 2>$null) -join "").Trim()
        if ($boot -eq "1") { Write-Host "Emulator ready."; return }
        Start-Sleep -Seconds 3
    }
    throw "Emulator did not finish booting."
}

function Get-Snapshot([string]$root) {
    $map = @{}
    $stack = New-Object System.Collections.Stack
    $stack.Push((Get-Item -LiteralPath $root))
    while ($stack.Count -gt 0) {
        $dir = $stack.Pop()
        foreach ($item in Get-ChildItem -LiteralPath $dir.FullName -Force -ErrorAction SilentlyContinue) {
            if ($item.PSIsContainer) {
                if ($skipDirs -notcontains $item.Name) { $stack.Push($item) }
            } else {
                $rel = $item.FullName.Substring($root.Length).TrimStart('\').Replace('\', '/')
                $map[$rel] = "$($item.LastWriteTimeUtc.Ticks)|$($item.Length)"
            }
        }
    }
    return $map
}

function Push-File([string]$rel) {
    $local = Join-Path $ProjectDir ($rel.Replace('/', '\'))
    $remote = "$devProject/$rel"
    $parent = $remote.Substring(0, $remote.LastIndexOf('/'))
    & $adb shell "mkdir -p '$parent'" | Out-Null
    & $adb push "$local" "$remote" | Out-Null
    if ($LASTEXITCODE -ne 0) { Write-Host "[error] push failed: $rel" }
}

Ensure-Device

if (-not $SkipBuild) {
    Write-Host "Building APK..."
    & powershell -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "package.ps1")
    if ($LASTEXITCODE -ne 0) { throw "APK build failed." }
}
if (-not (Test-Path $apk)) { throw "APK not found: $apk" }

Write-Host "Installing $apk ..."
& $adb install -r "$apk" | Out-Null
if ($LASTEXITCODE -ne 0) { throw "adb install failed." }

Write-Host "Pushing project to $devProject ..."
& $adb shell "rm -rf '$devProject'; mkdir -p '$devRoot'" | Out-Null
$state = Get-Snapshot $ProjectDir
foreach ($rel in $state.Keys) { Push-File $rel }
Write-Host ("Pushed {0} files." -f $state.Count)

& $adb shell am force-stop $package | Out-Null
& $adb shell monkey -p $package -c android.intent.category.LAUNCHER 1 | Out-Null
Write-Host "App launched. Hot reload active - save a .lumex file to update the device. Ctrl+C to stop."

$start = Get-Date
while ($true) {
    Start-Sleep -Seconds 1
    if ($DurationSeconds -gt 0 -and ((Get-Date) - $start).TotalSeconds -ge $DurationSeconds) { break }

    $current = Get-Snapshot $ProjectDir
    $changed = @()
    foreach ($key in $current.Keys) {
        if (-not $state.ContainsKey($key) -or $state[$key] -ne $current[$key]) { $changed += $key }
    }
    $removed = @()
    foreach ($key in $state.Keys) {
        if (-not $current.ContainsKey($key)) { $removed += $key }
    }
    foreach ($rel in $changed) {
        Push-File $rel
        Write-Host "[push]   $rel"
    }
    foreach ($rel in $removed) {
        & $adb shell "rm -f '$devProject/$rel'" | Out-Null
        Write-Host "[remove] $rel"
    }
    if (($changed.Count + $removed.Count) -gt 0) {
        Write-Host ("[reload] {0}" -f (Get-Date -Format "HH:mm:ss"))
    }
    $state = $current
}
Write-Host "Hot reload stopped."
