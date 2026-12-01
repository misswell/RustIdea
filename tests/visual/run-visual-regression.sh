#!/bin/bash
# Compare every required scenario against a real OpenIDEA reference and a real
# RustIdea capture at the same geometry/state. Missing evidence fails the gate:
# a required scenario is never "not run".
set -euo pipefail
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
root="$(CDPATH= cd -- "$here/../.." && pwd)"
manifest="$root/tests/visual-baselines/manifest.json"
out="$root/tests/visual-results"
mkdir -p "$out"

python3 - "$manifest" <<'PY' > /tmp/rustidea-visual-scenarios.txt
import json, sys
manifest = json.load(open(sys.argv[1]))
for scenario in manifest["scenarios"]:
    print(scenario["id"], scenario.get("openidea", ""), sep="\t")
PY

status=0
required=0
checked=0
reference_commit="$(python3 - "$manifest" <<'PY'
import json, sys
manifest = json.load(open(sys.argv[1]))
print(manifest["reference"]["source_commit"])
PY
)"
while IFS=$'\t' read -r id openidea; do
  rustidea="$root/tests/visual-baselines/rustidea/$id.png"
  metadata="$root/tests/visual-baselines/rustidea/$id.json"
  openidea="$root/tests/visual-baselines/$openidea"
  required=$((required + 1))
  if [[ -z "$openidea" || ! -f "$openidea" ]]; then
    echo "FAIL $id (missing OpenIDEA reference capture)" >&2
    status=1
    continue
  fi
  if [[ ! -f "$rustidea" ]]; then
    echo "FAIL $id (missing RustIdea capture at $rustidea)" >&2
    status=1
    continue
  fi
  if [[ ! -f "$metadata" ]]; then
    echo "FAIL $id (missing capture provenance $metadata)" >&2
    status=1
    continue
  fi
  if ! python3 - "$metadata" "$reference_commit" "$id" <<'PY'
import json, sys
metadata = json.load(open(sys.argv[1]))
expected_commit, scenario = sys.argv[2], sys.argv[3]
if metadata.get("scenario") != scenario:
    sys.exit(f"metadata scenario is {metadata.get('scenario')!r}, expected {scenario!r}")
if metadata.get("openidea_commit") != expected_commit:
    sys.exit(
        f"metadata OpenIDEA commit is {metadata.get('openidea_commit')!r}, "
        f"expected {expected_commit!r}"
    )
if not metadata.get("rustidea_commit"):
    sys.exit("metadata has no RustIdea commit")
if not metadata.get("captured_at"):
    sys.exit("metadata has no capture time")
PY
  then
    echo "FAIL $id (capture provenance does not match the pinned reference)" >&2
    status=1
    continue
  fi
  echo "== $id"
  python3 "$here/compare.py" "$openidea" "$rustidea" "$out/$id" \
    --masks "$(python3 - "$manifest" "$id" <<'PY'
import json, sys
manifest = json.load(open(sys.argv[1]))
scenario = next(s for s in manifest["scenarios"] if s["id"] == sys.argv[2])
print(json.dumps(scenario.get("masks", [])))
PY
  )" || status=1
  checked=$((checked + 1))
done < /tmp/rustidea-visual-scenarios.txt
if [[ $required -eq 0 || $checked -eq 0 ]]; then
  echo "FAIL: no required visual scenario was executed" >&2
  status=1
fi
echo "visual scenarios executed: $checked/$required"
exit $status
