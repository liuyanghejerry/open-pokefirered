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

echo "Step 1/3 — Compiling Rust → WASM ($BUILD_TYPE)..."
if [ "$BUILD_TYPE" = "release" ]; then
  cargo build -p "$CRATE_PKG" --target "$WASM_TARGET" --release \
    --manifest-path "$WORKSPACE_ROOT/Cargo.toml"
  WASM_BIN="$WORKSPACE_ROOT/target/$WASM_TARGET/release/${CRATE_LIB}.wasm"
else
  cargo build -p "$CRATE_PKG" --target "$WASM_TARGET" \
    --manifest-path "$WORKSPACE_ROOT/Cargo.toml"
  WASM_BIN="$WORKSPACE_ROOT/target/$WASM_TARGET/debug/${CRATE_LIB}.wasm"
fi
echo "✓ Rust compiled"
echo ""

echo "Step 2/3 — Generating JS bindings with wasm-bindgen..."
rm -rf "$PKG_DIR"
mkdir -p "$PKG_DIR"
wasm-bindgen \
  --target web \
  --no-typescript \
  --out-dir "$PKG_DIR" \
  "$WASM_BIN"
# Keep raw WASM for Studio's direct init(), and publish lossless gzip for Pages.
# An empty filename and zero mtime make the gzip header reproducible.
python3 - "$PKG_DIR/${CRATE_LIB}_bg.wasm" <<'PY'
import gzip
from pathlib import Path
import shutil
import sys

source = Path(sys.argv[1])
with source.open("rb") as raw, source.with_suffix(".wasm.gz").open("wb") as output:
    with gzip.GzipFile(filename="", mode="wb", fileobj=output, compresslevel=9, mtime=0) as compressed:
        shutil.copyfileobj(raw, compressed)
PY
cp "$WEB_DIR/index.html" "$PKG_DIR/"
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
