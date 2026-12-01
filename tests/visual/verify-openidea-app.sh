#!/bin/bash
# Verify the application used for reference captures is the version pinned in
# the manifest. This refuses the user's newer installed app, which renders
# different product chrome and must never become a visual baseline by accident.
set -euo pipefail

root="$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)"
manifest="$root/tests/visual-baselines/manifest.json"
expected="$(python3 - "$manifest" <<'PY'
import json, sys
print(json.load(open(sys.argv[1]))["reference"]["version"])
PY
)"

expected_commit="$(python3 - "$manifest" <<'PY'
import json, sys
print(json.load(open(sys.argv[1]))["reference"]["source_commit"])
PY
)"

source="${OPENIDEA_SOURCE:-}"
if [[ -n "$source" ]]; then
    actual_commit="$(git -C "$source" rev-parse HEAD)"
    actual="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["version"])' \
        "$source/package.json")"
    if [[ "$actual_commit" != "$expected_commit" ]]; then
        echo "FAIL: OpenIDEA source is $actual_commit, pinned to $expected_commit" >&2
        exit 1
    fi
    if [[ "$actual" != "$expected" ]]; then
        echo "FAIL: OpenIDEA source version is $actual, pinned to $expected" >&2
        exit 1
    fi
    echo "pinned OpenIDEA source: $source ($actual, $actual_commit)"
    [[ -n "${OPENIDEA_APP:-}" ]] || exit 0
fi

app="${OPENIDEA_APP:-/Applications/OpenIDEA.app}"
plist="$app/Contents/Info.plist"
if [[ ! -f "$plist" ]]; then
    echo "FAIL: pinned OpenIDEA app not found at $app" >&2
    exit 1
fi
actual="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$plist")"
if [[ "$actual" != "$expected" ]]; then
    echo "FAIL: $app is OpenIDEA $actual, but visual references are pinned to $expected" >&2
    exit 1
fi
echo "pinned OpenIDEA app: $app ($actual)"
