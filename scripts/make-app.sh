#!/bin/zsh
# 把 noto 打成 Noto.app：生成图标、写入 Info.plist、放进 target/Noto.app。
#
#   ./scripts/make-app.sh            # 用 debug 构建（快）
#   ./scripts/make-app.sh --release  # 用 release 构建（慢，但体积小、启动快）
set -euo pipefail

cd "$(dirname "$0")/.."

if [[ "${1:-}" == "--release" ]]; then
  echo "==> cargo build --release"
  cargo build --release -p noto
  BIN=target/release/noto
else
  echo "==> cargo build"
  cargo build -p noto
  BIN=target/debug/noto
fi

APP=target/Noto.app
VERSION=$(cat VERSION)

echo "==> 生成图标"
ICONSET=target/AppIcon.iconset
rm -rf "$ICONSET" "$APP"
mkdir -p "$ICONSET"

# 由矢量图标渲染一张 1024 的底图（QuickLook 支持 SVG），再缩出各档尺寸。
qlmanage -t -s 1024 -o target crates/noto-app/assets/icon.svg >/dev/null 2>&1
MASTER=target/icon.svg.png
[[ -f "$MASTER" ]] || { echo "图标渲染失败"; exit 1; }

for size in 16 32 128 256 512; do
  sips -z $size $size "$MASTER" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
  sips -z $((size * 2)) $((size * 2)) "$MASTER" --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o target/AppIcon.icns

echo "==> 组装 $APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/noto"
cp target/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>zh_CN</string>
  <key>CFBundleDisplayName</key><string>Noto</string>
  <key>CFBundleName</key><string>Noto</string>
  <key>CFBundleExecutable</key><string>noto</string>
  <key>CFBundleIdentifier</key><string>cn.wflixu.noto</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSHumanReadableCopyright</key><string>GPL-3.0-or-later</string>
</dict>
</plist>
PLIST

echo "==> 临时签名"
codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || echo "（签名失败，仍可直接运行）"

echo "完成：$APP"
echo "  打开方式：open $APP"
