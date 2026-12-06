#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

echo "[1/3] Compilation Bevy + Rapier3D vers WebAssembly (wasm32-unknown-unknown)..."
rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true
cargo build --target wasm32-unknown-unknown --profile web-fast

echo "[2/3] Génération des bindings JS WebGL2/WGPU via wasm-bindgen..."
mkdir -p web/pkg
WASM_BINDGEN_BIN="${HOME}/.cargo/bin/wasm-bindgen"
if ! command -v "$WASM_BINDGEN_BIN" >/dev/null 2>&1; then
  WASM_BINDGEN_BIN="wasm-bindgen"
fi
"$WASM_BINDGEN_BIN" --no-typescript --out-dir web/pkg --target web \
  target/wasm32-unknown-unknown/web-fast/abyssal_wake.wasm

echo "[3/3] Synchronisation du dossier assets/..."
ln -sfn ../assets web/assets
echo "Prêt ! Lancez : python3 serve_preview.py"
