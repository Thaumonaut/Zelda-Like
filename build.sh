#!/usr/bin/env bash
# Build the project to WASM and produce JS bindings for the browser.
#
# First-time setup (one time only):
#   rustup target add wasm32-unknown-unknown
#   cargo install -f wasm-bindgen-cli --version 0.2.89
#
# (The wasm-bindgen-cli version must match the wasm-bindgen crate version Bevy uses.
#  For Bevy 0.12, that's 0.2.89. `cargo build` will fail clearly if mismatched.)

set -euo pipefail

PROJECT_NAME="dungeon-test"
DIST_DIR="dist"

echo "==> Cleaning $DIST_DIR/"
rm -rf "$DIST_DIR"
mkdir -p "$DIST_DIR"

echo "==> Compiling to wasm32-unknown-unknown (release)"
cargo build --release --target wasm32-unknown-unknown

echo "==> Running wasm-bindgen to produce JS bindings"
wasm-bindgen \
  --no-typescript \
  --target web \
  --out-dir "$DIST_DIR" \
  --out-name "$PROJECT_NAME" \
  "target/wasm32-unknown-unknown/release/${PROJECT_NAME}.wasm"

echo "==> Copying index.html"
cp index.html "$DIST_DIR/"

echo "==> Build complete. Contents of $DIST_DIR:"
ls -lh "$DIST_DIR/"

cat <<EOF

Done. To run:

  cd $DIST_DIR && python3 -m http.server 8080

Then open http://localhost:8080 in a browser.

(You need a real HTTP server — WASM won't load from file://.)
EOF
