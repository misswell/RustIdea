#!/bin/bash
# Capture one pinned OpenIDEA reference through the real dev window.
#   tests/visual/capture-openidea.sh 04-java-editor
#
# OPENIDEA_MCP_PORT defaults to 9223. The app must be the dev build whose
# identifier starts with ai.l0ng.openidea.dev, at the pinned source commit.
set -euo pipefail

scenario="${1:?scenario id}"
root="$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)"
state="$root/tests/visual/openidea-states/$scenario.js"
output="$root/tests/visual-baselines/openidea/$scenario.png"
temporary="$(mktemp -t openidea-reference).png"
trap 'rm -f "$temporary"' EXIT

OPENIDEA_SOURCE="${OPENIDEA_SOURCE:-/Users/guofeng/Code/solo/openidea}" \
    "$root/tests/visual/verify-openidea-app.sh"
[[ -f "$state" ]] || {
    echo "FAIL: no reproducible state script at $state" >&2
    exit 1
}

node="$HOME/.volta/tools/image/node/22.23.2/bin/node"
mcp="$root/tests/visual/openidea-mcp.mjs"
"$node" "$mcp" resize --width 1600 --height 900 >/dev/null
"$node" "$mcp" eval --file "$state" >/dev/null
ready=false
for _ in $(seq 1 120); do
    response="$("$node" "$mcp" eval --script 'window.__rustideaState ?? null')"
    status="$(python3 -c 'import json,sys; print(json.load(sys.stdin).get("status", ""))' <<<"$response")"
    if [[ "$status" == "ok" ]]; then
        ready=true
        break
    fi
    if [[ "$status" == "error" ]]; then
        "$node" "$mcp" eval --script 'window.__rustideaState' >&2
        exit 1
    fi
    sleep 0.5
done
if [[ "$ready" != true ]]; then
    echo "FAIL: scenario state did not become ready" >&2
    exit 1
fi
"$node" "$mcp" shot --out "$temporary" >/dev/null
python3 "$root/tests/visual/normalize_window.py" "$temporary" "$output" \
    --width 1600 --height 900 >/dev/null
echo "$output"
