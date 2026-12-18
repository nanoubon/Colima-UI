#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

if ! command -v cargo >/dev/null 2>&1; then
    export PATH="/opt/homebrew/opt/rustup/bin:${HOME}/.cargo/bin:${PATH}"
fi
if [[ -n "${SSL_CERT_FILE:-}" && -z "${CARGO_HTTP_CAINFO:-}" ]]; then
    export CARGO_HTTP_CAINFO="${SSL_CERT_FILE}"
fi

OUTPUT_DIR="${REPO_ROOT}/build/release"
APP_NAME="Colima.app"
BIN_NAME="colima-ui"
VERSION="$(awk -F'"' '/^version = "/ { print $2; exit }' "${REPO_ROOT}/Cargo.toml")"
if [[ -z "$VERSION" ]]; then
    echo "Error: Could not read package version from Cargo.toml" >&2
    exit 1
fi

UNSIGNED=false
SIGN_IDENTITY="${DEVELOPER_ID_APP:-}"
NOTARY_PROFILE="${NOTARY_PROFILE:-}"
TEAM_ID="${DEVELOPMENT_TEAM:-}"

usage() {
    cat <<EOF
Usage: $(basename "$0") [options]

Build a Release .dmg for Colima (Rust) with optional Developer ID signing and notarization.

Options:
  --unsigned                  Build an unsigned/ad-hoc .dmg for local smoke testing (skips signing & notarization)
  --sign-identity <identity>  Developer ID Application signing identity (or set DEVELOPER_ID_APP)
  --notary-profile <profile>  Keychain profile name for xcrun notarytool (or set NOTARY_PROFILE)
  --team-id <team-id>         Apple Developer Team ID (or set DEVELOPMENT_TEAM)
  --output-dir <dir>          Output directory for app bundle and .dmg (default: ./build/release)
  -h, --help                  Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --unsigned)
            UNSIGNED=true
            shift
            ;;
        --sign-identity)
            SIGN_IDENTITY="${2:-}"
            shift 2
            ;;
        --notary-profile)
            NOTARY_PROFILE="${2:-}"
            shift 2
            ;;
        --team-id)
            TEAM_ID="${2:-}"
            shift 2
            ;;
        --output-dir)
            OUTPUT_DIR="${2:-}"
            shift 2
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "Unknown option: $1" >&2
            usage >&2
            exit 1
            ;;
    esac
done

if [[ "$UNSIGNED" == false && -z "$SIGN_IDENTITY" ]]; then
    echo "Error: Developer ID signing identity is required unless --unsigned is passed." >&2
    echo "Pass --sign-identity \"Developer ID Application: ...\" or run with --unsigned for a local smoke test." >&2
    exit 1
fi

STAGING_DIR="${OUTPUT_DIR}/dmg-staging"
ICONSET_DIR="${OUTPUT_DIR}/AppIcon.iconset"
APP_DIR="${OUTPUT_DIR}/${APP_NAME}"
DMG_NAME="Colima-${VERSION}.dmg"
DMG_PATH="${OUTPUT_DIR}/${DMG_NAME}"

rm -rf "$APP_DIR" "$STAGING_DIR" "$ICONSET_DIR"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources" "$STAGING_DIR"

echo "==> Building ${BIN_NAME} (Release)..."
(cd "$REPO_ROOT" && cargo build --release)

RELEASE_BIN="${REPO_ROOT}/target/release/${BIN_NAME}"
if [[ ! -x "$RELEASE_BIN" ]]; then
    echo "Error: Release binary not found at ${RELEASE_BIN}" >&2
    exit 1
fi

cp "$RELEASE_BIN" "${APP_DIR}/Contents/MacOS/${BIN_NAME}"
chmod +x "${APP_DIR}/Contents/MacOS/${BIN_NAME}"

cat > "${APP_DIR}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>${BIN_NAME}</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>com.colimaui.app</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleDisplayName</key>
    <string>Colima</string>
    <key>CFBundleName</key>
    <string>Colima</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>14.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
EOF

SRC_ICON="${REPO_ROOT}/assets/app_icon.png"
if [[ -f "$SRC_ICON" ]] && command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
    echo "==> Generating AppIcon.icns..."
    mkdir -p "$ICONSET_DIR"
    sips -z 16 16     "$SRC_ICON" --out "${ICONSET_DIR}/icon_16x16.png" >/dev/null
    sips -z 32 32     "$SRC_ICON" --out "${ICONSET_DIR}/icon_16x16@2x.png" >/dev/null
    sips -z 32 32     "$SRC_ICON" --out "${ICONSET_DIR}/icon_32x32.png" >/dev/null
    sips -z 64 64     "$SRC_ICON" --out "${ICONSET_DIR}/icon_32x32@2x.png" >/dev/null
    sips -z 128 128   "$SRC_ICON" --out "${ICONSET_DIR}/icon_128x128.png" >/dev/null
    sips -z 256 256   "$SRC_ICON" --out "${ICONSET_DIR}/icon_128x128@2x.png" >/dev/null
    sips -z 256 256   "$SRC_ICON" --out "${ICONSET_DIR}/icon_256x256.png" >/dev/null
    sips -z 512 512   "$SRC_ICON" --out "${ICONSET_DIR}/icon_256x256@2x.png" >/dev/null
    sips -z 512 512   "$SRC_ICON" --out "${ICONSET_DIR}/icon_512x512.png" >/dev/null
    sips -z 1024 1024 "$SRC_ICON" --out "${ICONSET_DIR}/icon_512x512@2x.png" >/dev/null
    iconutil -c icns "$ICONSET_DIR" -o "${APP_DIR}/Contents/Resources/AppIcon.icns"
    rm -rf "$ICONSET_DIR"
fi

STAGED_APP="${STAGING_DIR}/${APP_NAME}"
ditto "$APP_DIR" "$STAGED_APP"

if [[ "$UNSIGNED" == false ]]; then
    echo "==> Signing ${APP_NAME} with Hardened Runtime..."
    codesign \
        --force \
        --deep \
        --options runtime \
        --timestamp \
        --sign "$SIGN_IDENTITY" \
        "$STAGED_APP"

    echo "==> Verifying code signature..."
    codesign --verify --deep --strict --verbose=2 "$STAGED_APP"
else
    echo "==> Applying ad-hoc signature (--unsigned mode)..."
    codesign --force --deep --sign - "$STAGED_APP" >/dev/null 2>&1 || true
fi

ln -s /Applications "${STAGING_DIR}/Applications"

echo "==> Creating ${DMG_NAME}..."
hdiutil create \
    -volname "Colima" \
    -srcfolder "$STAGING_DIR" \
    -ov \
    -format UDZO \
    "$DMG_PATH"

if [[ "$UNSIGNED" == false ]]; then
    echo "==> Signing ${DMG_NAME}..."
    codesign --force --timestamp --sign "$SIGN_IDENTITY" "$DMG_PATH"

    if [[ -n "$NOTARY_PROFILE" ]]; then
        echo "==> Submitting ${DMG_NAME} for notarization..."
        xcrun notarytool submit "$DMG_PATH" \
            --keychain-profile "$NOTARY_PROFILE" \
            --wait

        echo "==> Stapling notarization ticket..."
        xcrun stapler staple "$DMG_PATH"
        xcrun stapler validate "$DMG_PATH"
    fi
fi

rm -rf "$STAGING_DIR"

echo "==> Build complete:"
echo "    App: ${APP_DIR}"
echo "    DMG: ${DMG_PATH}"
shasum -a 256 "$DMG_PATH"
