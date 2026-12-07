#!/usr/bin/env bash
set -euo pipefail

ACTION="start"
FORCE=0
for arg in "$@"; do
  case "$arg" in
    --force) FORCE=1 ;;
    start|up) ACTION="start" ;;
    stop|down) ACTION="stop" ;;
    status) ACTION="status" ;;
    *)
      echo "[lumex-ci-vnc] Unknown argument: $arg" >&2
      exit 2
      ;;
  esac
done

ENABLE_VNC="${LUMEX_ENABLE_VNC:-0}"
AUTO_INSTALL="${LUMEX_AUTO_INSTALL_VNC_DEPS:-1}"
DISPLAY_NUM="${LUMEX_VNC_DISPLAY:-:99}"
VNC_PORT="${LUMEX_VNC_PORT:-5900}"
SCREEN_GEOM="${LUMEX_VNC_GEOM:-1280x720x24}"
STATE_DIR="${LUMEX_VNC_STATE_DIR:-$HOME/.lumex/vnc}"
DISPLAY_ID="${DISPLAY_NUM#:}"

if [[ -z "$DISPLAY_ID" ]]; then
  echo "[lumex-ci-vnc] Invalid LUMEX_VNC_DISPLAY: $DISPLAY_NUM" >&2
  exit 2
fi

if ! [[ "$VNC_PORT" =~ ^[0-9]+$ ]] || (( VNC_PORT < 1 || VNC_PORT > 65535 )); then
  echo "[lumex-ci-vnc] Invalid LUMEX_VNC_PORT: $VNC_PORT" >&2
  exit 2
fi

mkdir -p "$STATE_DIR"
XVFB_PID_FILE="$STATE_DIR/xvfb.pid"
X11VNC_PID_FILE="$STATE_DIR/x11vnc.pid"
XVFB_LOG="$STATE_DIR/xvfb.log"
X11VNC_LOG="$STATE_DIR/x11vnc.log"

pid_is_running() {
  local pid_file="$1"
  [[ -f "$pid_file" ]] && kill -0 "$(cat "$pid_file")" 2>/dev/null
}

stop_vnc() {
  for pid_file in "$XVFB_PID_FILE" "$X11VNC_PID_FILE"; do
    if [[ -f "$pid_file" ]]; then
      kill "$(cat "$pid_file")" 2>/dev/null || true
      rm -f "$pid_file"
    fi
  done
  pkill -f "x11vnc.*${DISPLAY_NUM}" 2>/dev/null || true
  echo "[lumex-ci-vnc] Stopped DISPLAY=$DISPLAY_NUM VNC port=$VNC_PORT"
}

show_status() {
  if pid_is_running "$XVFB_PID_FILE"; then
    echo "[lumex-ci-vnc] Xvfb running (PID=$(cat "$XVFB_PID_FILE"))"
  else
    echo "[lumex-ci-vnc] Xvfb not running"
  fi
  if pid_is_running "$X11VNC_PID_FILE"; then
    echo "[lumex-ci-vnc] x11vnc running (PID=$(cat "$X11VNC_PID_FILE")) on 127.0.0.1:$VNC_PORT"
  else
    echo "[lumex-ci-vnc] x11vnc not running"
  fi
}

if [[ "$ACTION" == "stop" ]]; then
  stop_vnc
  exit 0
fi

if [[ "$ACTION" == "status" ]]; then
  show_status
  exit 0
fi

if [[ "$ENABLE_VNC" != "1" && "$FORCE" != "1" ]]; then
  echo "[lumex-ci-vnc] Skipped (set LUMEX_ENABLE_VNC=1 or pass --force to start VNC)."
  exit 0
fi

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "[lumex-ci-vnc] Warning: automatic Xvfb/x11vnc bootstrap is configured for Linux runners." >&2
  exit 0
fi

if pid_is_running "$XVFB_PID_FILE" && pid_is_running "$X11VNC_PID_FILE"; then
  echo "[lumex-ci-vnc] Already running on DISPLAY=$DISPLAY_NUM, VNC port=$VNC_PORT"
  exit 0
fi

if ! command -v Xvfb >/dev/null 2>&1 || ! command -v x11vnc >/dev/null 2>&1; then
  if [[ "$AUTO_INSTALL" == "1" ]] && command -v apt-get >/dev/null 2>&1; then
    echo "[lumex-ci-vnc] Installing xvfb and x11vnc..."
    if command -v sudo >/dev/null 2>&1; then
      sudo apt-get update -y >/dev/null
      sudo apt-get install -y xvfb x11vnc >/dev/null
    else
      apt-get update -y >/dev/null
      apt-get install -y xvfb x11vnc >/dev/null
    fi
  else
    echo "[lumex-ci-vnc] Error: xvfb or x11vnc not found." >&2
    exit 1
  fi
fi

Xvfb "$DISPLAY_NUM" -screen 0 "$SCREEN_GEOM" -nolisten tcp >"$XVFB_LOG" 2>&1 &
XVFB_PID=$!
echo "$XVFB_PID" >"$XVFB_PID_FILE"

for _ in $(seq 1 30); do
  if [[ -S "/tmp/.X11-unix/X$DISPLAY_ID" ]]; then
    break
  fi
  sleep 0.1
done

if ! kill -0 "$XVFB_PID" 2>/dev/null; then
  echo "[lumex-ci-vnc] Error: Xvfb failed to start; see $XVFB_LOG" >&2
  exit 1
fi

VNC_ARGS=(-display "$DISPLAY_NUM" -rfbport "$VNC_PORT" -shared -forever -localhost)
if [[ -n "${LUMEX_VNC_PASSWORD:-}" ]]; then
  mkdir -p "$HOME/.vnc"
  x11vnc -storepasswd "$LUMEX_VNC_PASSWORD" "$HOME/.vnc/passwd" >/dev/null 2>&1
  VNC_ARGS=(-display "$DISPLAY_NUM" -rfbport "$VNC_PORT" -rfbauth "$HOME/.vnc/passwd" -shared -forever -localhost)
fi

x11vnc "${VNC_ARGS[@]}" >"$X11VNC_LOG" 2>&1 &
X11VNC_PID=$!
echo "$X11VNC_PID" >"$X11VNC_PID_FILE"

if ! kill -0 "$X11VNC_PID" 2>/dev/null; then
  echo "[lumex-ci-vnc] Error: x11vnc failed to start; see $X11VNC_LOG" >&2
  exit 1
fi

if [[ -n "${GITHUB_ENV:-}" ]]; then
  echo "DISPLAY=$DISPLAY_NUM" >>"$GITHUB_ENV"
  echo "LUMEX_VNC_PORT=$VNC_PORT" >>"$GITHUB_ENV"
  echo "LUMEX_VNC_DISPLAY=$DISPLAY_NUM" >>"$GITHUB_ENV"
fi

echo "[lumex-ci-vnc] Started on DISPLAY=$DISPLAY_NUM, VNC port=$VNC_PORT (Xvfb PID=$XVFB_PID, x11vnc PID=$X11VNC_PID)"
