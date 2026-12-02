# Releasing RustIdea Preview

Releases are produced by GitHub Actions only. Do not upload a locally built
`.app` or split archives by hand: those bypass the reproducibility, signing and
notarization checks recorded in the release provenance.

## Trigger

- Push a tag matching `v*zed-preview*` (for example `v0.4.0-zed-preview.4`).
- Or run **Release RustIdea Preview** with `workflow_dispatch`, giving an
  existing tag and enabling `publish` once the build is validated.

Do not move or overwrite an existing tag. Every attempt gets a new tag.

## What the workflow does

1. Checks out the tag on the arm64 macOS runner.
2. Recreates the pinned Zed checkout with `scripts/fetch-zed.sh`
   (Zed `2664a0aa1eae5dabf8f8273c03f88d53061ca7dc`).
3. Builds `rustidea-zed-workbench` in release mode with the pinned
   `experiments/zed-poc/Cargo.lock`.
4. Packages the `.app` with `scripts/package-zed-preview-macos.sh`.
5. Imports the Developer ID certificate into a temporary keychain.
6. Signs the bundle with hardened runtime and the JIT entitlements in
   `scripts/zed-preview.entitlements`.
7. Submits the archive to Apple notarization, waits for `Accepted`, staples the
   ticket and verifies with `spctl`.
8. Extracts the shipped zip and launches the `.app` through LaunchServices with
   no project argument. The launch must create the Welcome window without
   opening Home as a project (that blocked the first window behind a home-wide
   project scan and looked like a hang). A locked session or a runner without
   screen-recording permission skips the window-server assertion; the window
   entity and process liveness are still required.
9. Uploads one zip and its SHA-256, then publishes the GitHub Release.
10. Deletes the temporary signing keychain.

## Required repository secrets

| Secret | Purpose |
| --- | --- |
| `APPLE_DEVELOPER_ID_P12_BASE64` | Developer ID Application certificate + private key (base64 PKCS#12) |
| `APPLE_DEVELOPER_ID_P12_PASSWORD` | Password of that PKCS#12 |
| `APPLE_SIGNING_IDENTITY` | Full identity, `Developer ID Application: Guofeng Liu (U8U443D7ZL)` |
| `APPLE_API_KEY_P8_BASE64` | App Store Connect API key (`AuthKey_*.p8`, base64) |
| `APPLE_API_KEY_ID` | Key ID of that API key |
| `APPLE_API_ISSUER_ID` | App Store Connect issuer UUID |

`scripts/release-zed-preview-macos.sh` also still supports a local
`notarytool --keychain-profile` or Apple ID credentials for debugging, but CI
uses the API key.

## Installing a released build

1. Download the single `RustIdea-Zed-Preview-<version>-macos-arm64.zip` asset.
2. Verify: `shasum -a 256 -c RustIdea-Zed-Preview-*.zip.sha256`.
3. Unzip and drag `RustIdea Zed Preview.app` to `/Applications`.
4. Open it: the app starts on the Welcome window. Open a project there, or
   launch directly with one:
   `open -a "RustIdea Zed Preview" --args /path/to/project`.

The app is Developer-ID signed and notarized, so Gatekeeper accepts it without
the right-click override.

## Verified release

`v0.4.0-zed-preview.11` was produced by this workflow and downloaded again for
verification: SHA-256 matched, `stapler validate` accepted the ticket and
`spctl` reported `Notarized Developer ID`.

## Runner requirement

The workflow needs an arm64 macOS runner labelled
`self-hosted, macOS, rustidea-visual`. GitHub-hosted macOS runners are not
provisioned for this repository (`macos-14` is rejected with
`configuration 'macos-14-arm64-us-default' is not supported`).
