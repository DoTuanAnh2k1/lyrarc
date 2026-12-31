#!/usr/bin/env bash
# Packs release builds of Lyrarc for macOS: one app for Apple silicon and Intel, on a disk image.
# Cargo still names the binary `sonora`; it goes in as `lyrarc`. The app is signed ad hoc, since
# the project has no Apple certificate. It runs on macOS alone.
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "usage: $0 <Apple silicon binary> <Intel binary> <output folder>" >&2
  exit 1
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$3"

APP="$WORK/image/Lyrarc.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/lyrarc" "$1" "$2"
chmod +x "$APP/Contents/MacOS/lyrarc"
cp "$ROOT/assets/macos/sonora.icns" "$APP/Contents/Resources/lyrarc.icns"
"$ROOT/scripts/install-licenses.sh" "$APP/Contents/Resources"
cp "$ROOT/packaging/linux/copyright" "$APP/Contents/Resources/copyright"

PLIST="$APP/Contents/Info.plist"
sed "s/@VERSION@/$VERSION/g" "$ROOT/assets/macos/Info.plist" > "$PLIST"
plutil -replace CFBundleExecutable -string lyrarc "$PLIST"
plutil -replace CFBundleIconFile -string lyrarc "$PLIST"
# The compiled icon beside the .icns is still Sonora's, so nothing names it.
plutil -remove CFBundleIconName "$PLIST"
plutil -replace CFBundleIdentifier -string io.github.dotuananh2k1.lyrarc "$PLIST"
plutil -replace CFBundleName -string Lyrarc "$PLIST"
plutil -replace CFBundleDisplayName -string Lyrarc "$PLIST"
plutil -lint "$PLIST"

codesign --force --sign - "$APP"
codesign --verify --strict "$APP"

ln -s /Applications "$WORK/image/Applications"
hdiutil create -volname Lyrarc -srcfolder "$WORK/image" \
  -size "$(($(du -ms "$WORK/image" | cut -f1) + 64))m" -ov -format UDZO \
  "$3/lyrarc-$VERSION-macos.dmg"
