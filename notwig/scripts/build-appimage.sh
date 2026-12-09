#!/usr/bin/env bash
# Build a portable Linux AppImage for Notwig.
#
# Requirements:
#   - Rust toolchain and the native build dependencies for notwig-app.
#   - appimagetool on PATH, or APPIMAGETOOL=/path/to/appimagetool.
#
# Usage:
#   scripts/build-appimage.sh
#   NOTWIG_APPIMAGE_FEATURES=lv2 scripts/build-appimage.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${NOTWIG_APPIMAGE_OUT:-$ROOT/target/appimage/Notwig-x86_64.AppImage}"
APPDIR="$ROOT/target/appimage/Notwig.AppDir"
FEATURES="${NOTWIG_APPIMAGE_FEATURES:-}"
cd "$ROOT"

case "$(uname -m)" in
  x86_64|amd64) APPIMAGE_ARCH=x86_64 ;;
  aarch64|arm64) APPIMAGE_ARCH=aarch64 ;;
  *)
    echo "error: unsupported AppImage architecture $(uname -m)" >&2
    exit 1
    ;;
esac

tool="${APPIMAGETOOL:-}"
if [[ -z "$tool" ]]; then
  if command -v appimagetool >/dev/null 2>&1; then
    tool=appimagetool
  else
    echo "error: appimagetool is required; set APPIMAGETOOL to its path" >&2
    echo "       https://github.com/AppImage/appimagetool/releases" >&2
    exit 1
  fi
fi

build_args=(build --release -p notwig-app)
if [[ -n "$FEATURES" ]]; then
  build_args+=(--features "$FEATURES")
fi
cargo "${build_args[@]}"

rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/1024x1024/apps"
cp "$ROOT/target/release/notwig" "$APPDIR/usr/bin/notwig"
cp "$ROOT/package/linux/AppRun" "$APPDIR/AppRun"
cp "$ROOT/package/linux/notwig.desktop" "$APPDIR/notwig.desktop"
cp "$ROOT/package/linux/notwig.desktop" "$APPDIR/usr/share/applications/notwig.desktop"
cp "$ROOT/brand/notwig-app-icon.png" "$APPDIR/notwig.png"
cp "$ROOT/brand/notwig-app-icon.png" "$APPDIR/usr/share/icons/hicolor/1024x1024/apps/notwig.png"
ln -sf notwig.png "$APPDIR/.DirIcon"

mkdir -p "$(dirname "$OUT")"
ARCH="$APPIMAGE_ARCH" "$tool" "$APPDIR" "$OUT"
echo "built $OUT"
