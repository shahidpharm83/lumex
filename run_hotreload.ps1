# PowerShell hot-reload wrapper for Lumex IDE
param(
    [switch]$Watch,
    [switch]$Web,
    [switch]$Windows
)

function Start-Web {
    $proc = & .\sdk-rust\ui-renderer\target\debug\lumex-ui.exe --source lumex_projects\lumex_ide\lib\frontend\screens\ide_screen.lumex --platform web --serve --port 4174 --dark 2>&1 &
    $pid = $proc.Id
    Write-Host "Web UI started on http://127.0.0.1:4174 (PID $pid)"
    if ($Watch) {
        do {
            Start-Sleep -Seconds 1
            $current = (Get-Item "lumex_projects\lumex_ide\lib\frontend\screens\ide_screen.lumex").LastWriteTime
            if ($current -ne $lastWriteTime) {
                Write-Host "Change detected – restarting web UI..."
                taskkill //PID $pid //F 2>$null
                Start-Sleep 1
                & .\sdk-rust\ui-renderer\target\debug\lumex-ui.exe --source lumex_projects\lumex_ide\lib\frontend\screens\ide_screen.lumex --platform web --serve --port 4174 --dark > NUL 2>&1 &
                $pid = (Get-Process lumex-ui).Id
                Write-Host "Web UI restarted (PID $pid)"
                $lastWriteTime = $current
            }
        } until $false
    }
}

function Start-Windows {
    $proc = & .\sdk-rust\ui-renderer\target\debug\lumex-ui.exe --source lumex_projects\lumex_ide\lib\frontend\screens\ide_screen.lumex --platform windows --run --dark 2>&1 &
    $pid = $proc.Id
    Write-Host "Windows UI started (PID $pid)"
    if ($Watch) {
        do {
            Start-Sleep -Seconds 1
            $current = (Get-Item "lumex_projects\lumex_ide\lib\frontend\screens\ide_screen.lumex").LastWriteTime
            if ($current -ne $lastWriteTime) {
                Write-Host "Change detected – restarting Windows UI..."
                taskkill //PID $pid //F 2>$null
                Start-Sleep 1
                & .\sdk-rust\ui-renderer\target\debug\lumex-ui.exe --source lumex_projects\lumex_ide\lib\frontend\screens\ide_screen.lumex --platform windows --run --dark > NUL 2>&1 &
                $pid = (Get-Process lumex-ui).Id
                Write-Host "Windows UI restarted (PID $pid)"
                $lastWriteTime = $current
            }
        } until $false
    }
}

if ($Web -and $Windows) { Write-Error "Choose either -Web or -Windows, not both."; return }
if (-not ($Web -or $Windows)) { Write-Error "Specify -Web or -Windows."; return }

$lastWriteTime = (Get-Item "lumex_projects\lumex_ide\lib\frontend\screens\ide_screen.lumex").LastWriteTime

if ($Watch) {
    if ($Web) { Start-Web }
    elseif ($Windows) { Start-Windows }
} else {
    if ($Web) { & .\sdk-rust\ui-renderer\target\debug\lumex-ui.exe --source lumex_projects\lumex_ide\lib\frontend\screens\ide_screen.lumex --platform web --serve --port 4174 --dark }
    elseif ($Windows) { & .\sdk-rust\ui-renderer\target\debug\lumex-ui.exe --source lumex_projects\lumex_ide\lib\frontend\screens\ide_screen.lumex --platform windows --run --dark }
}
