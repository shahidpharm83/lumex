#!/usr/bin/bash
# Hot-reload wrapper for Lumex IDE
# Usage: ./lumex-watch.sh web   (or windows)
set -e

APP_DIR="lumex_projects/lumex_ide"
SCREEN="$APP_DIR/lib/frontend/screens/ide_screen.lumex"
BIN="./sdk-rust/ui-renderer/target/debug/lumex-ui.exe"

if [[ $1 == "web" ]]; then
    MODE="web"
    PORT=4174
    FLAGS="--platform web --serve --port $PORT --dark"
elif [[ $1 == "windows" ]]; then
    MODE="windows"
    FLAGS="--platform windows --run --dark"
else
    echo "Usage: $0 [web|windows]"
    exit 1
fi

# Start the binary in the background
$BIN $SCREEN $FLAGS > /dev/null 2>&1 &
PID=$!
Write-Host "Started PID $PID"  # Note: Write-Host is PowerShell, bash uses echo
echo "Started PID $PID"

last_mod=$(stat -c %Y "$SCREEN")

if [[ $1 == "watch" ]]; then
    while true; do
        sleep 1
        current_mod=$(stat -c %Y "$SCREEN")
        if [[ $current_mod -ne $last_mod ]]; then
            echo "Change detected – restarting..."
            kill $PID 2>/dev/null || true
            sleep 1
            $BIN $SCREEN $FLAGS > /dev/null 2>&1 &
            PID=$!
            last_mod=$current_mod
            echo "Restarted PID $PID"
        fi
    done
else
    # Without watch, just keep the process running
    wait $PID
fi
