#!/bin/bash
set -euo pipefail

repo_root="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
notary_profile="${NOTARY_PROFILE:-agentspace-notary}"
app_version="${APP_VERSION:-0.3.0}"
build_number="${BUILD_NUMBER:-1}"
dist_dir="$repo_root/dist"
app_name="RustIdea Zed Preview"
app_bundle="$dist_dir/$app_name.app"
archive="$dist_dir/RustIdea-Zed-Preview-$app_version-macos-arm64.zip"
upload_archive="$dist_dir/notary-submission.zip"
checksum_file="$archive.sha256"
identity="${DEVELOPER_ID_APPLICATION:-Developer ID Application: Guofeng Liu (U8U443D7ZL)}"
entitlements="$repo_root/scripts/zed-preview.entitlements"

cd "$repo_root"

notary_args=()
if [[ -n "${APPLE_API_KEY_PATH:-}" && -n "${APPLE_API_KEY_ID:-}" && -n "${APPLE_API_ISSUER_ID:-}" ]]; then
  notary_args=(--key "$APPLE_API_KEY_PATH" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER_ID")
  xcrun notarytool history "${notary_args[@]}" >/dev/null
elif [[ -n "${APPLE_ID:-}" && -n "${APPLE_TEAM_ID:-}" && -n "${APPLE_APP_SPECIFIC_PASSWORD:-}" ]]; then
  xcrun notarytool history \
    --apple-id "$APPLE_ID" --team-id "$APPLE_TEAM_ID" \
    --password "$APPLE_APP_SPECIFIC_PASSWORD" >/dev/null
else
  notary_args=(--keychain-profile "$notary_profile")
  xcrun notarytool history "${notary_args[@]}" >/dev/null
fi

APP_VERSION="$app_version" BUILD_NUMBER="$build_number" "$repo_root/scripts/package-zed-preview-macos.sh"

if [[ "$(lipo -archs "$app_bundle/Contents/MacOS/rustidea-zed-workbench")" != "arm64" ]]; then
  echo "Expected an arm64 Preview binary." >&2
  exit 1
fi

codesign --force --options runtime --timestamp \
  --entitlements "$entitlements" --sign "$identity" "$app_bundle"
codesign --verify --deep --strict --verbose=2 "$app_bundle"

signature_entitlements="$(codesign -d --entitlements - "$app_bundle" 2>/dev/null)"
if ! printf '%s\n' "$signature_entitlements" | grep -q 'com.apple.security.cs.allow-jit'; then
  echo "Signed app is missing the JIT entitlement required by Wasmtime." >&2
  exit 1
fi
if ! printf '%s\n' "$signature_entitlements" | grep -q 'com.apple.security.cs.allow-unsigned-executable-memory'; then
  echo "Signed app is missing the unsigned executable memory entitlement." >&2
  exit 1
fi

linked_libraries="$(otool -L "$app_bundle/Contents/MacOS/rustidea-zed-workbench")"
if printf '%s\n' "$linked_libraries" | grep -Eiq 'webkit|webview|javascriptcore|tauri|wry'; then
  echo "Forbidden WebView runtime linked into the Preview binary:" >&2
  printf '%s\n' "$linked_libraries" >&2
  exit 1
fi

ditto -c -k --keepParent "$app_bundle" "$upload_archive"
notary_result="$dist_dir/notary-result-zed-preview.json"
notary_attempt=1
notary_attempts="${NOTARY_SUBMIT_ATTEMPTS:-4}"
# The self-hosted runner has already aborted a multi-minute S3 multipart
# upload (`abortedUpload`) once. Re-submitting the same archive is safe and
# creates a new submission, so retry instead of failing the whole release.
while true; do
  if xcrun notarytool submit "$upload_archive" \
    "${notary_args[@]}" \
    --no-s3-acceleration --wait --timeout 1h --output-format json \
    > "$notary_result"; then
    break
  fi
  if [[ "$notary_attempt" -ge "$notary_attempts" ]]; then
    echo "Notarization upload failed after $notary_attempt attempts." >&2
    cat "$notary_result" >&2 || true
    exit 1
  fi
  echo "Notarization upload attempt $notary_attempt failed; retrying in 30s." >&2
  notary_attempt=$((notary_attempt + 1))
  sleep 30
done
jq -e '.status == "Accepted"' "$notary_result" >/dev/null

xcrun stapler staple "$app_bundle"
xcrun stapler validate "$app_bundle"
codesign --verify --deep --strict --verbose=2 "$app_bundle"
spctl --assess --type execute --verbose=4 "$app_bundle"

rm -f "$archive" "$checksum_file"
ditto -c -k --keepParent "$app_bundle" "$archive"
(cd "$dist_dir" && shasum -a 256 "$(basename "$archive")") | tee "$checksum_file"
