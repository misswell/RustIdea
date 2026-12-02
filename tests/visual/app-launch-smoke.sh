#!/bin/bash
# Launch the packaged bundle the way Finder does and require OpenIDEA's
# Welcome window to be created. LaunchServices starts bundles with `/` as the
# working directory; treating that as a project opened Home and blocked the
# first window behind a home-wide project scan (the "app starts, then hangs"
# bug).
#
# Usage: tests/visual/app-launch-smoke.sh "dist/RustIdea Zed Preview.app"
set -euo pipefail

app="${1:?usage: app-launch-smoke.sh <app bundle>}"
app="$(CDPATH= cd -- "$(dirname -- "$app")" && pwd)/$(basename "$app")"
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
binary="$app/Contents/MacOS/rustidea-zed-workbench"
[[ -x "$binary" ]] || { echo "Missing $binary" >&2; exit 1; }

# A locked display cannot present GPUI frames, so the window assertion only
# runs on an unlocked GUI session. The launch-mode and liveness checks below
# never depend on the window server and still gate the startup regression.
locked=0
if ! swift "$here/session-locked.swift" >/dev/null 2>&1; then
  locked=1
  echo "The GUI session is locked: verifying launch mode without the window check." >&2
fi

scratch="$(mktemp -d -t rustidea-launch-smoke)"
pid=""
cleanup() {
  if [[ -n "$pid" ]]; then
    kill -TERM "$pid" 2>/dev/null || true
    for _ in $(seq 1 10); do
      kill -0 "$pid" 2>/dev/null || break
      sleep 0.5
    done
    kill -KILL "$pid" 2>/dev/null || true
  fi
  rm -rf "$scratch"
}
trap cleanup EXIT
mkdir -p "$scratch/config" "$scratch/data" "$scratch/local-data" "$scratch/log"
log="$scratch/app.log"

pkill -f "$binary" 2>/dev/null || true
sleep 0.5

open -n "$app" \
  --stdout "$log" --stderr "$log" \
  --env "OPENIDEA_CONFIG_DIR=$scratch/config" \
  --env "OPENIDEA_DATA_DIR=$scratch/data" \
  --env "OPENIDEA_LOCAL_DATA_DIR=$scratch/local-data" \
  --env "OPENIDEA_LOG_DIR=$scratch/log"

for _ in $(seq 1 40); do
  pid="$(pgrep -f "$binary" | head -1 || true)"
  [[ -n "$pid" ]] && break
  sleep 0.25
done
[[ -n "$pid" ]] || { echo "The bundle never started" >&2; exit 1; }

for _ in $(seq 1 60); do
  grep -q 'WORKBENCH_LAUNCH_MODE welcome' "$log" 2>/dev/null && break
  if ! kill -0 "$pid" 2>/dev/null; then
    echo "The app exited during startup:" >&2
    tail -20 "$log" >&2 || true
    exit 1
  fi
  sleep 0.5
done
grep -q 'WORKBENCH_LAUNCH_MODE welcome' "$log" 2>/dev/null || {
  echo "A bundle launch without arguments did not select Welcome" >&2
  tail -20 "$log" >&2 || true
  exit 1
}

if ! kill -0 "$pid" 2>/dev/null; then
  echo "The app exited after selecting Welcome" >&2
  tail -20 "$log" >&2 || true
  exit 1
fi
for _ in $(seq 1 60); do
  grep -q 'WORKBENCH_WELCOME_WINDOW_READY' "$log" 2>/dev/null && break
  if ! kill -0 "$pid" 2>/dev/null; then
    echo "The app exited before creating the Welcome window:" >&2
    tail -20 "$log" >&2 || true
    exit 1
  fi
  sleep 0.5
done
grep -q 'WORKBENCH_WELCOME_WINDOW_READY' "$log" 2>/dev/null || {
  echo "The Welcome window was never created" >&2
  sample "$pid" 2 -file "$scratch/sample.txt" >/dev/null 2>&1 || true
  tail -20 "$log" >&2 || true
  exit 1
}

if [[ "$locked" == 1 ]]; then
  echo "Bundle launch created the Welcome window (window-server check skipped: locked session, pid $pid)"
  exit 0
fi

# The runner may not hold screen-recording permission, so entry in the window
# list is reported rather than required: window creation is already proven by
# WORKBENCH_WELCOME_WINDOW_READY, and real pixels are gated by the visual suite.
info=""
for _ in $(seq 1 20); do
  info="$(swift "$here/window.swift" "RustIdea" "Welcome to OpenIDEA" 2>/dev/null | head -1 || true)"
  [[ -n "$info" ]] && break
  sleep 0.5
done
if [[ -n "$info" ]]; then
  echo "Bundle launch opened the Welcome window (pid $pid)"
else
  echo "Bundle launch created the Welcome window; the window server did not list it for this process (pid $pid)" >&2
fi
