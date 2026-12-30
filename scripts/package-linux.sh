#!/usr/bin/env bash
# Packs a release build of Lyrarc for Linux: a .deb for Debian and Ubuntu, and a tarball with an
# install script for everything else. Both carry the GNOME top bar extension and every licence.
# Cargo still names the binary `sonora`; it is installed as `lyrarc`.
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: $0 <binary> <output folder>" >&2
  exit 1
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BINARY="$(realpath "$1")"
mkdir -p "$2"
OUT="$(realpath "$2")"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
ARCH="$(uname -m)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
umask 022

TREE="$WORK/tree"
install -Dm755 "$BINARY" "$TREE/bin/lyrarc"
strip "$TREE/bin/lyrarc"
install -Dm644 "$ROOT/assets/linux/sonora.desktop" "$TREE/share/applications/lyrarc.desktop"
install -Dm644 "$ROOT/assets/linux/sonora.svg" \
  "$TREE/share/icons/hicolor/scalable/apps/lyrarc.svg"
for png in "$ROOT"/assets/linux/icons/hicolor/*/apps/sonora.png; do
  size="$(basename "$(dirname "$(dirname "$png")")")"
  install -Dm644 "$png" "$TREE/share/icons/hicolor/$size/apps/lyrarc.png"
done
EXTENSION=lyrarc-controls@lyrarc
install -d "$TREE/share/gnome-shell/extensions/$EXTENSION"
install -m644 "$ROOT/packaging/gnome/$EXTENSION"/* "$TREE/share/gnome-shell/extensions/$EXTENSION/"
"$ROOT/scripts/install-licenses.sh" "$TREE/share/doc/lyrarc"
install -m644 "$ROOT/packaging/linux/copyright" "$TREE/share/doc/lyrarc/copyright"

NAME="lyrarc-$VERSION-linux-$ARCH"
cp -r "$TREE" "$WORK/$NAME"
install -m755 "$ROOT/packaging/linux/install.sh" "$WORK/$NAME/install.sh"
tar -C "$WORK" --owner=0 --group=0 --numeric-owner -czf "$OUT/$NAME.tar.gz" "$NAME"

DEB="$WORK/deb"
DEB_ARCH="$(dpkg --print-architecture)"
install -d "$DEB/DEBIAN"
cp -r "$TREE" "$DEB/usr"
sed -e "s/@VERSION@/$VERSION/" -e "s/@ARCH@/$DEB_ARCH/" \
  -e "s/@SIZE@/$(du -sk "$DEB/usr" | cut -f1)/" \
  "$ROOT/packaging/linux/control" > "$DEB/DEBIAN/control"
dpkg-deb --root-owner-group --build "$DEB" "$OUT/lyrarc_${VERSION}_$DEB_ARCH.deb" > /dev/null

(cd "$OUT" && sha256sum "$NAME.tar.gz" "lyrarc_${VERSION}_$DEB_ARCH.deb" > SHA256SUMS)
