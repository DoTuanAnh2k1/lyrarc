#!/bin/sh
# Installs Lyrarc for the current user, or under the prefix given as the first argument.
# `./install.sh --uninstall` takes it away again and leaves your settings and sign-ins alone.
set -eu

HERE="$(cd "$(dirname "$0")" && pwd)"
REMOVE=no
if [ "${1:-}" = "--uninstall" ]; then
  REMOVE=yes
  shift
fi
PREFIX="${1:-$HOME/.local}"

cd "$HERE"
find bin share -type f | while read -r file; do
  case "$REMOVE" in
    yes) rm -f "$PREFIX/$file" ;;
    no)
      mkdir -p "$PREFIX/$(dirname "$file")"
      # A new file takes the old one's place, so a running copy is left alone.
      rm -f "$PREFIX/$file"
      cp -p "$file" "$PREFIX/$file"
      ;;
  esac
done

ENTRY="$PREFIX/share/applications/lyrarc.desktop"
if [ "$REMOVE" = no ]; then
  # The menu entry finds the app even where its folder is not on the PATH.
  sed "s|^Exec=lyrarc|Exec=\"$PREFIX/bin/lyrarc\"|" "$HERE/share/applications/lyrarc.desktop" > "$ENTRY"
fi

case "$REMOVE" in
  yes) echo "Lyrarc is gone from $PREFIX." ;;
  no) echo "Lyrarc is installed. Start it from your applications, or run $PREFIX/bin/lyrarc" ;;
esac
