#!/bin/bash
# Capture the prepared RustIdea window for one scenario and write provenance.
#   tests/visual/capture-rustidea.sh 04-java-editor [output.png] [metadata.json]
#
# The caller must put the real app in the scenario's state at the declared
# geometry before invoking this script. The script never fabricates state.
set -euo pipefail

scenario="${1:?scenario id}"
root="$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)"
manifest="$root/tests/visual-baselines/manifest.json"
output="${2:-$root/tests/visual-baselines/rustidea/$scenario.png}"
metadata="${3:-$root/tests/visual-baselines/rustidea/$scenario.json}"

mkdir -p "$(dirname "$output")" "$(dirname "$metadata")"
temporary="$(mktemp -t rustidea-capture-metadata).json"
trap 'rm -f "$temporary"' EXIT

"$root/tests/visual/capture-window.sh" RustIdea "$output" "" "$temporary"

python3 - "$manifest" "$scenario" "$temporary" "$metadata" "$root" <<'PY'
import datetime
import json
import subprocess
import sys
from pathlib import Path

manifest_path, scenario_id, capture_path, metadata_path, root = sys.argv[1:]
manifest = json.load(open(manifest_path))
scenario = next((item for item in manifest["scenarios"] if item["id"] == scenario_id), None)
if scenario is None:
    raise SystemExit(f"unknown scenario {scenario_id!r}")
if scenario.get("status") != "captured-reference":
    raise SystemExit(f"{scenario_id} is not a captured-reference scenario")

capture = json.load(open(capture_path))
commit = subprocess.run(
    ["git", "-C", root, "rev-parse", "HEAD"], check=True, capture_output=True, text=True
).stdout.strip()
dirty = bool(
    subprocess.run(
        ["git", "-C", root, "status", "--porcelain"], check=True, capture_output=True, text=True
    ).stdout.strip()
)
capture.update(
    {
        "scenario": scenario_id,
        "openidea_commit": manifest["reference"]["source_commit"],
        "rustidea_commit": commit,
        "rustidea_worktree_dirty": dirty,
        "captured_at": datetime.datetime.now(datetime.timezone(datetime.timedelta(hours=8))).isoformat(
            timespec="seconds"
        ),
        "scenario_state": scenario["state"],
    }
)
Path(metadata_path).write_text(json.dumps(capture, indent=2) + "\n")
print(f"capture provenance: {metadata_path}")
PY
