#!/bin/sh
# Build a double-clickable Noto.app with the Noto icon.
# Output: dist/macos/Noto.app
set -eu

cd "$(dirname "$0")/.."

VERSION="${NOTO_VERSION:-0.1.0}"
OUTPUT="${NOTO_OUTPUT:-dist/macos}"

moui package macos . \
  --name "Noto" \
  --bundle-id "cn.wflixu.noto" \
  --version "$VERSION" \
  --icon "assets/AppIcon.icns" \
  --output "$OUTPUT" \
  "$@"

# The built-in sample document references assets/demo-banner.png relative to
# its base directory; carry it inside the bundle so Noto.app shows it too.
APP="$OUTPUT/Noto.app"
mkdir -p "$APP/Contents/Resources/assets"
cp "assets/demo-banner.png" "$APP/Contents/Resources/assets/demo-banner.png"
cp "assets/icon.svg" "$APP/Contents/Resources/assets/icon.svg"
cp "assets/app-icon.png" "$APP/Contents/Resources/assets/app-icon.png"
cp "assets/app-icon-40.png" "$APP/Contents/Resources/assets/app-icon-40.png"
echo "bundled sample asset -> $APP/Contents/Resources/assets/demo-banner.png"
