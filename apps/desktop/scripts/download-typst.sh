#!/usr/bin/env bash
# Usage: download-typst.sh [rust-target]   (Linux, macOS, and Windows through Git Bash)
set -euo pipefail

TYPST_VERSION="0.15.1"
TARGET="${1:-$(rustc -vV | tr -d '\r' | sed -n 's/^host: //p')}"
BINARIES_DIR="$(dirname "$0")/../src-tauri/binaries"
mkdir -p "$BINARIES_DIR"

EXE=""
EXT="tar.xz"
case "$TARGET" in *windows*) EXE=".exe" EXT="zip" ;; esac

DEST="$BINARIES_DIR/typst-$TARGET$EXE"
if [ -s "$DEST" ]; then
    echo "typst-$TARGET$EXE déjà présent, skip."
    exit 0
fi

# Sous Linux, Typst ne publie que des builds statiques (musl), valables partout.
NAME="typst-${TARGET/linux-gnu/linux-musl}"
URL="https://github.com/typst/typst/releases/download/v$TYPST_VERSION/$NAME.$EXT"
TMP=$(mktemp -d)
echo "Téléchargement de $URL..."
curl -sSfL --retry 3 "$URL" -o "$TMP/typst.$EXT"
if [ "$EXT" = "zip" ]; then
    unzip -q "$TMP/typst.$EXT" -d "$TMP"
else
    tar -xJf "$TMP/typst.$EXT" -C "$TMP"
fi
cp "$TMP/$NAME/typst$EXE" "$DEST"
chmod +x "$DEST"
rm -rf "$TMP"
echo "Typst installé dans $DEST"
