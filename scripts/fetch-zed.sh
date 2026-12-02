#!/bin/sh
set -eu

# Pin the exact Zed upstream used by the experiment. The checkout is not
# committed; this script recreates it from a clean RustIdea clone.
ZED_REV=2664a0aa1eae5dabf8f8273c03f88d53061ca7dc
ZED_DIR=${1:-third_party/zed}

if [ ! -d "$ZED_DIR/.git" ]; then
    mkdir -p "$(dirname "$ZED_DIR")"
    git init "$ZED_DIR"
    git -C "$ZED_DIR" remote add origin https://github.com/zed-industries/zed.git
fi

# The self-hosted runner's link to GitHub has dropped a shallow fetch near the
# end of the transfer (`curl 18 transfer closed`). A failed fetch leaves the
# repository unchanged, so retry instead of failing the release.
fetch_attempt=1
fetch_attempts="${ZED_FETCH_ATTEMPTS:-4}"
while :; do
    if git -C "$ZED_DIR" fetch --depth 1 origin "$ZED_REV"; then
        break
    fi
    if [ "$fetch_attempt" -ge "$fetch_attempts" ]; then
        echo "Fetching Zed failed after $fetch_attempt attempts." >&2
        exit 1
    fi
    echo "Fetching Zed failed (attempt $fetch_attempt); retrying in 20s." >&2
    fetch_attempt=$((fetch_attempt + 1))
    sleep 20
done
git -C "$ZED_DIR" checkout -q FETCH_HEAD
ZED_PATCH="$(cd "$(dirname "$0")/.." && pwd)/experiments/zed-poc/patches/zed-rustidea.patch"
if git -C "$ZED_DIR" apply --check "$ZED_PATCH" 2>/dev/null; then
    git -C "$ZED_DIR" apply "$ZED_PATCH"
else
    echo "RustIdea's Zed integration patch does not apply to $ZED_REV." >&2
    exit 1
fi
printf '%s\n' "$ZED_REV" > "$ZED_DIR/.rustidea-zed-rev"
