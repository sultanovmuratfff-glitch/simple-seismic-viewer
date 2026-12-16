#!/usr/bin/env bash
set -euo pipefail

APP_NAME="Simple Seismic Viewer"
BIN_NAME="simple-seismic-viewer"
ARCHIVE_PREFIX="SimpleSeismicViewer"
BUNDLE_ID="com.simpleseismicviewer.app"
VERSION=""
ARCH="arm64"
OUT_DIR="dist"

usage() {
  cat <<'EOF'
Usage: package-macos.sh [--version <ver>] [--arch <arm64|x86_64|universal>] [--out <dir>]
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version)
      VERSION="$2"
      shift 2
      ;;
    --arch)
      ARCH="$2"
      shift 2
      ;;
    --out)
      OUT_DIR="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown argument: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${ROOT_DIR}"

if [[ -z "${VERSION}" ]]; then
  VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)"
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "Error: macOS packaging requires macOS (Darwin)." >&2
  exit 1
fi

mkdir -p "${OUT_DIR}"
OUT_ABS="$(cd "${OUT_DIR}" && pwd)"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "${WORK_DIR}"' EXIT

export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-12.0}"

build_target() {
  local target="$1"
  if ! rustup target list --installed | grep -qx "${target}"; then
    rustup target add "${target}"
  fi
  cargo build --release --locked --target "${target}"
}

BIN_PATH="${WORK_DIR}/${APP_NAME}"
case "${ARCH}" in
  arm64)
    build_target "aarch64-apple-darwin"
    cp "target/aarch64-apple-darwin/release/${BIN_NAME}" "${BIN_PATH}"
    ;;
  x86_64)
    build_target "x86_64-apple-darwin"
    cp "target/x86_64-apple-darwin/release/${BIN_NAME}" "${BIN_PATH}"
    ;;
  universal)
    build_target "aarch64-apple-darwin"
    build_target "x86_64-apple-darwin"
    lipo -create \
      "target/aarch64-apple-darwin/release/${BIN_NAME}" \
      "target/x86_64-apple-darwin/release/${BIN_NAME}" \
      -output "${BIN_PATH}"
    ;;
  *)
    echo "Unsupported macOS arch: ${ARCH} (expected arm64, x86_64, or universal)" >&2
    exit 1
    ;;
esac

strip -x "${BIN_PATH}" || true
chmod +x "${BIN_PATH}"

# Build .icns icon from assets/icon.png
ICONSET_DIR="${WORK_DIR}/AppIcon.iconset"
ICNS_PATH="${WORK_DIR}/AppIcon.icns"
mkdir -p "${ICONSET_DIR}"
for spec in "16:icon_16x16.png" "32:icon_16x16@2x.png" "32:icon_32x32.png" "64:icon_32x32@2x.png" "128:icon_128x128.png" "256:icon_128x128@2x.png" "256:icon_256x256.png" "512:icon_256x256@2x.png" "512:icon_512x512.png"; do
  size="${spec%%:*}"
  name="${spec#*:}"
  sips -z "${size}" "${size}" "assets/icon.png" --out "${ICONSET_DIR}/${name}" >/dev/null
done
iconutil -c icns "${ICONSET_DIR}" -o "${ICNS_PATH}"

# Assemble .app bundle
STAGE_DIR="${WORK_DIR}/dmg-stage"
APP_BUNDLE="${STAGE_DIR}/${APP_NAME}.app"
mkdir -p "${APP_BUNDLE}/Contents/MacOS" "${APP_BUNDLE}/Contents/Resources"

cp "${BIN_PATH}" "${APP_BUNDLE}/Contents/MacOS/${APP_NAME}"
cp "${ICNS_PATH}" "${APP_BUNDLE}/Contents/Resources/AppIcon.icns"

cat > "${APP_BUNDLE}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleExecutable</key>
  <string>${APP_NAME}</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundleIdentifier</key>
  <string>${BUNDLE_ID}</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>${APP_NAME}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

codesign --force --deep --sign - "${APP_BUNDLE}"

# Create .tar.gz archive
TAR_NAME="${ARCHIVE_PREFIX}-${VERSION}-macos-${ARCH}.tar.gz"
tar -C "${STAGE_DIR}" -czf "${OUT_ABS}/${TAR_NAME}" "${APP_NAME}.app"
(cd "${OUT_ABS}" && shasum -a 256 "${TAR_NAME}" > "${TAR_NAME}.sha256")

# Create .dmg image (retry once if macOS disk arbitration reports Resource busy)
ln -s /Applications "${STAGE_DIR}/Applications"
DMG_NAME="${ARCHIVE_PREFIX}-${VERSION}-macos-${ARCH}.dmg"
rm -f "${OUT_ABS}/${DMG_NAME}"
if ! hdiutil create -volname "${APP_NAME}" -srcfolder "${STAGE_DIR}" -ov -format UDZO "${OUT_ABS}/${DMG_NAME}" >/dev/null; then
  sleep 2
  rm -f "${OUT_ABS}/${DMG_NAME}"
  hdiutil create -volname "${APP_NAME}" -srcfolder "${STAGE_DIR}" -ov -format UDZO "${OUT_ABS}/${DMG_NAME}" >/dev/null
fi
(cd "${OUT_ABS}" && shasum -a 256 "${DMG_NAME}" > "${DMG_NAME}.sha256")

echo "Created macOS artifacts in ${OUT_ABS}:"
ls -lh "${OUT_ABS}/${TAR_NAME}" "${OUT_ABS}/${DMG_NAME}"
