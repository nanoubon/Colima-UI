#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}"

PROJECT="${REPO_ROOT}/ColimaUI.xcodeproj"
SCHEME="ColimaUI"
ENTITLEMENTS="${REPO_ROOT}/ColimaUI/App/ColimaUI.entitlements"
OUTPUT_DIR="${REPO_ROOT}/build/release"

UNSIGNED=false
SIGN_IDENTITY="${DEVELOPER_ID_APP:-}"
NOTARY_PROFILE="${NOTARY_PROFILE:-}"
TEAM_ID="${DEVELOPMENT_TEAM:-}"

usage() {
    cat <<EOF
Usage: $(basename "$0") [options]

Build a Release .dmg for Colima UI with optional Developer ID signing and notarization.

Options:
  --unsigned                  Build an unsigned/ad-hoc .dmg for local smoke testing (skips signing & notarization)
  --sign-identity <identity>  Developer ID Application signing identity (or set DEVELOPER_ID_APP)
  --notary-profile <profile>  Keychain profile name for xcrun notarytool (or set NOTARY_PROFILE)
  --team-id <team-id>         Apple Developer Team ID (or set DEVELOPMENT_TEAM)
  --output-dir <dir>          Output directory for archive, staging, and .dmg (default: ./build/release)
  -h, --help                  Show this help message

Environment variables:
  DEVELOPER_DIR               Xcode Developer directory (default: /Applications/Xcode.app/Contents/Developer)
  DEVELOPER_ID_APP            Developer ID Application certificate common name
  NOTARY_PROFILE              notarytool keychain profile created via 'xcrun notarytool store-credentials'
  DEVELOPMENT_TEAM            Apple Developer Team ID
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

ARCHIVE_PATH="${OUTPUT_DIR}/ColimaUI.xcarchive"
STAGING_DIR="${OUTPUT_DIR}/dmg-staging"
APP_NAME="ColimaUI.app"

rm -rf "$ARCHIVE_PATH" "$STAGING_DIR"
mkdir -p "$OUTPUT_DIR" "$STAGING_DIR"

echo "==> Archiving ${SCHEME} (Release)..."
ARCHIVE_ARGS=(
    -project "$PROJECT"
    -scheme "$SCHEME"
    -configuration Release
    -destination "generic/platform=macOS"
    -archivePath "$ARCHIVE_PATH"
    clean archive
)

if [[ "$UNSIGNED" == true ]]; then
    ARCHIVE_ARGS+=(
        CODE_SIGN_IDENTITY="-"
        CODE_SIGN_STYLE=Manual
        DEVELOPMENT_TEAM=""
    )
elif [[ -n "$TEAM_ID" ]]; then
    ARCHIVE_ARGS+=(
        DEVELOPMENT_TEAM="$TEAM_ID"
    )
fi

xcodebuild "${ARCHIVE_ARGS[@]}"

ARCHIVED_APP="${ARCHIVE_PATH}/Products/Applications/${APP_NAME}"
if [[ ! -d "$ARCHIVED_APP" ]]; then
    echo "Error: Archived app not found at ${ARCHIVED_APP}" >&2
    exit 1
fi

VERSION="$(/usr/libexec/PlistBuddy -c "Print :CFBundleShortVersionString" "${ARCHIVED_APP}/Contents/Info.plist" 2>/dev/null || echo "0.1.0")"
DMG_NAME="ColimaUI-${VERSION}.dmg"
DMG_PATH="${OUTPUT_DIR}/${DMG_NAME}"
rm -f "$DMG_PATH"

STAGED_APP="${STAGING_DIR}/${APP_NAME}"
ditto "$ARCHIVED_APP" "$STAGED_APP"

if [[ "$UNSIGNED" == false ]]; then
    echo "==> Signing ${APP_NAME} with Hardened Runtime..."
    codesign \
        --force \
        --deep \
        --options runtime \
        --entitlements "$ENTITLEMENTS" \
        --timestamp \
        --sign "$SIGN_IDENTITY" \
        "$STAGED_APP"

    echo "==> Verifying code signature..."
    codesign --verify --deep --strict --verbose=2 "$STAGED_APP"
else
    echo "==> Skipping Developer ID signing (--unsigned mode)..."
fi

ln -s /Applications "${STAGING_DIR}/Applications"

echo "==> Creating ${DMG_NAME}..."
hdiutil create \
    -volname "Colima UI" \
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
    else
        echo "==> Skipping notarization (no --notary-profile / NOTARY_PROFILE provided)."
    fi
fi

rm -rf "$STAGING_DIR"

echo "==> Build complete:"
echo "    App: ${ARCHIVED_APP}"
echo "    DMG: ${DMG_PATH}"
shasum -a 256 "$DMG_PATH"
