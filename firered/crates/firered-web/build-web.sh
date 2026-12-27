#!/usr/bin/env bash
# Build the FireRed web (wasm32) SPA into a self-contained `web/pkg/` folder
# — the same flow as pokered-web's, minus the Vite bundling (the static page
# in web/ is the whole shell).
#
# Usage: ./build-web.sh [release|debug]   (default: release)
set -euo pipefail

CRATE_PKG="firered-web"
CRATE_LIB="firered_web"
WASM_TARGET="wasm32-unknown-unknown"
WORKSPACE_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
CRATE_DIR="$(cd "$(dirname "$0")" && pwd)"
WEB_DIR="$CRATE_DIR/web"
PKG_DIR="$WEB_DIR/pkg"
BUILD_TYPE="${1:-release}"

echo "========================================="
echo "Pokémon FireRed Web Build (static SPA)"
echo "========================================="
echo ""

if ! command -v wasm-bindgen &>/dev/null; then
  echo "Error: wasm-bindgen not found."
  echo "  cargo install wasm-bindgen-cli"
  exit 1
fi

if ! rustup target list --installed | grep -q "$WASM_TARGET"; then
  echo "Error: $WASM_TARGET target not installed."
  echo "  rustup target add $WASM_TARGET"
  exit 1
fi

# Leave the working preview intact until bindings, audio and shell files exist.
STAGING_DIR="$(mktemp -d "$WEB_DIR/.pkg-build.XXXXXX")"
BACKUP_DIR=""
cleanup() {
  if [ -n "$BACKUP_DIR" ] && [ -d "$BACKUP_DIR/pkg" ] && [ ! -e "$PKG_DIR" ]; then
    mv "$BACKUP_DIR/pkg" "$PKG_DIR"
  fi
  rm -rf "$STAGING_DIR"
  if [ -n "$BACKUP_DIR" ]; then rm -rf "$BACKUP_DIR"; fi
}
trap cleanup EXIT

echo "Step 1/3 — Compiling Rust → WASM ($BUILD_TYPE)..."
BINDGEN_FLAGS=()
if [ "$BUILD_TYPE" = "release" ]; then
  cargo build --locked -p "$CRATE_PKG" --target "$WASM_TARGET" --release \
    --features split-bgm --message-format=json-render-diagnostics \
    --manifest-path "$WORKSPACE_ROOT/Cargo.toml" > "$STAGING_DIR/cargo.jsonl"
  WASM_BIN="$WORKSPACE_ROOT/target/$WASM_TARGET/release/${CRATE_LIB}.wasm"
  BINDGEN_FLAGS=(--remove-name-section --remove-producers-section)
else
  cargo build -p "$CRATE_PKG" --target "$WASM_TARGET" \
    --manifest-path "$WORKSPACE_ROOT/Cargo.toml"
  WASM_BIN="$WORKSPACE_ROOT/target/$WASM_TARGET/debug/${CRATE_LIB}.wasm"
fi
echo "✓ Rust compiled"
echo ""

echo "Step 2/3 — Generating JS bindings with wasm-bindgen..."
wasm-bindgen \
  --target web \
  --no-typescript \
  "${BINDGEN_FLAGS[@]}" \
  --out-dir "$STAGING_DIR" \
  "$WASM_BIN"
if [ "$BUILD_TYPE" = "release" ]; then
  python3 -B "$CRATE_DIR/pack-music.py" "$STAGING_DIR"
fi
# Keep raw WASM for Studio's direct init(), and publish lossless gzip for Pages.
# An empty filename and zero mtime make the gzip header reproducible.
python3 - "$STAGING_DIR/${CRATE_LIB}_bg.wasm" <<'PY'
import gzip
from pathlib import Path
import shutil
import sys

source = Path(sys.argv[1])
with source.open("rb") as raw, source.with_suffix(".wasm.gz").open("wb") as output:
    with gzip.GzipFile(filename="", mode="wb", fileobj=output, compresslevel=9, mtime=0) as compressed:
        shutil.copyfileobj(raw, compressed)
PY
cp "$WEB_DIR/index.html" "$WEB_DIR/navigation-pointer.js" "$WEB_DIR/game-audio.js" "$STAGING_DIR/"
for artifact in "${CRATE_LIB}.js" "${CRATE_LIB}_bg.wasm" "${CRATE_LIB}_bg.wasm.gz" index.html navigation-pointer.js game-audio.js; do
  test -s "$STAGING_DIR/$artifact"
done
if [ -e "$PKG_DIR" ]; then
  BACKUP_DIR="$(mktemp -d "$WEB_DIR/.pkg-backup.XXXXXX")"
  mv "$PKG_DIR" "$BACKUP_DIR/pkg"
fi
mv "$STAGING_DIR" "$PKG_DIR"
echo "✓ wasm-bindgen done → web/pkg/"
echo ""

echo "Step 3/3 — Done."
echo ""
echo "========================================="
echo "Build complete!"
echo "========================================="
echo ""
echo "Output: $PKG_DIR"
echo ""
echo "To preview locally (wasm needs http://, not file://):"
echo "  cd $PKG_DIR && python3 -m http.server 8080 --bind 127.0.0.1"
echo "  → http://127.0.0.1:8080"
echo ""
