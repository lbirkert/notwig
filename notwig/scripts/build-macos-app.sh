#!/usr/bin/env bash
# Build a macOS Notwig.app bundle for Notwig.
#
# Requirements:
#   - Rust toolchain with the native build dependencies for notwig-app.
#   - macOS command-line tools (sips, iconutil) for icon generation.
#
# Usage:
#   scripts/build-macos-app.sh
#   NOTWIG_APP_FEATURES=lv2 scripts/build-macos-app.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${NOTWIG_APP_OUT:-$ROOT/target/macos/Notwig.app}"
APP_NAME="Notwig"
BUNDLE_ID="com.notwig.notwig"
FEATURES="${NOTWIG_APP_FEATURES:-}"
cd "$ROOT"

VERSION="${NOTWIG_VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -n1)}"
BUILD="${NOTWIG_BUILD:-1}"
ICON_SRC="$ROOT/brand/notwig-app-icon.png"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "error: macOS app bundles must be built on macOS" >&2
  exit 1
fi

build_args=(build --release -p notwig-app)
if [[ -n "$FEATURES" ]]; then
  build_args+=(--features "$FEATURES")
fi
cargo "${build_args[@]}"

rm -rf "$OUT"
mkdir -p "$OUT/Contents/MacOS" "$OUT/Contents/Resources"

cp "$ROOT/target/release/notwig" "$OUT/Contents/MacOS/notwig"

sed -e "s/__VERSION__/$VERSION/g" -e "s/__BUILD__/$BUILD/g" \
  "$ROOT/package/macos/Info.plist" > "$OUT/Contents/Info.plist"

if command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
  ICONSET="$ROOT/target/macos/notwig.iconset"
  rm -rf "$ICONSET"
  mkdir -p "$ICONSET"
  for size in 16 32 64 128 256 512; do
    sips -z "$size" "$size" "$ICON_SRC" \
      --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" "$ICON_SRC" \
      --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
  done
  iconutil -c icns "$ICONSET" -o "$OUT/Contents/Resources/notwig.icns"
else
  echo "warning: sips/iconutil not found; bundle will use the default icon" >&2
fi

if command -v codesign >/dev/null 2>&1 && [[ -n "${NOTWIG_CODESIGN_IDENTITY:-}" ]]; then
  codesign --force --deep --options runtime \
    --entitlements "$ROOT/package/macos/entitlements.plist" \
    --sign "$NOTWIG_CODESIGN_IDENTITY" "$OUT"
fi

echo "built $OUT"
