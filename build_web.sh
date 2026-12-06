#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

echo "[1/4] Compilation Bevy + Rapier3D vers WebAssembly (wasm32-unknown-unknown)..."
rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true
cargo build --target wasm32-unknown-unknown --profile web-fast

echo "[2/4] Génération des bindings JS WebGL2/WGPU via wasm-bindgen..."
mkdir -p web/pkg
WASM_BINDGEN_BIN="${HOME}/.cargo/bin/wasm-bindgen"
if ! command -v "$WASM_BINDGEN_BIN" >/dev/null 2>&1; then
  WASM_BINDGEN_BIN="wasm-bindgen"
fi
"$WASM_BINDGEN_BIN" --no-typescript --out-dir web/pkg --target web \
  target/wasm32-unknown-unknown/web-fast/abyssal_wake.wasm

echo "[3/4] Compression Gzip du binaire WebAssembly (abyssal_wake_bg.wasm.gz)..."
gzip -6 -f web/pkg/abyssal_wake_bg.wasm

echo "[4/4] Synchronisation optionnelle du dossier assets/..."
ln -sfn ../assets web/assets 2>/dev/null || true
echo "Prêt ! Lancez : python3 serve_preview.py"
