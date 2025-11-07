#!/usr/bin/env bash
set -euo pipefail; IFS=$'\n\t'
trap 'echo "ERROR $LINENO: $BASH_COMMAND" >&2' ERR

mode="${1:-web-dev}"  # web-dev | web-perf
case "$mode" in
  web-dev|dev)    profile=wasm-dev ;;
  web-perf|perf|release) profile=wasm-release ;;
  *) echo "Usage: $0 [web-dev|web-perf]" >&2; exit 2 ;;
esac

echo "Building game ($profile) -> wasm"
if [[ "$profile" == "wasm-dev" ]]; then
  # Debug web build: no WebGPU feature
  cargo build -p game --target wasm32-unknown-unknown --no-default-features --features web-debug --profile "$profile"
else
  cargo build -p game --target wasm32-unknown-unknown --profile "$profile"
fi

case "$profile" in
  wasm-dev)     wasm_in=target/wasm32-unknown-unknown/wasm-dev/game.wasm ;;
  wasm-release) wasm_in=target/wasm32-unknown-unknown/wasm-release/game.wasm ;;
esac
wasm_out=wasm/target
name=bevy_game
rm -rf "$wasm_out" && mkdir -p "$wasm_out"

wasm-bindgen --out-name "$name" --out-dir "$wasm_out" --target web "$wasm_in"

WASM_OPT_BIN=""
if command -v wasm-opt >/dev/null 2>&1; then
  WASM_OPT_BIN="wasm-opt"
elif [[ -x ./wasm-opt ]]; then
  WASM_OPT_BIN="./wasm-opt"
fi

if [[ -n "$WASM_OPT_BIN" && "$profile" == "wasm-release" ]]; then
  echo "Optimizing wasm ($WASM_OPT_BIN -O)"
  "$WASM_OPT_BIN" "$wasm_out/${name}_bg.wasm" -O2 -o "$wasm_out/${name}_bg_O2opt.wasm" || true
  if [[ -f "$wasm_out/${name}_bg_O2opt.wasm" ]]; then
    rm -f "$wasm_out/${name}_bg.wasm"
    mv -f "$wasm_out/${name}_bg_O2opt.wasm" "$wasm_out/${name}_bg.wasm"
  fi
fi


echo "Start scene file server (Python)"
SCENE_DIR="wasm/assets/custom_spawned_scenes"
PY_SCRIPT="scene_file_server.py"

if [[ -f "$SCENE_DIR/$PY_SCRIPT" ]]; then
  # Run from its own directory so relative paths work
  pushd "$SCENE_DIR" >/dev/null
  python3 "$PY_SCRIPT" &
  PY_PID=$!
  popd >/dev/null
  echo "scene_file_server.py started (PID $PY_PID) in $SCENE_DIR"

  cleanup() {
    echo "Stopping scene_file_server.py (PID $PY_PID)"
    kill "$PY_PID" 2>/dev/null || true
    wait "$PY_PID" 2>/dev/null || true
  }
  trap cleanup EXIT INT TERM
else
  echo "Warning: $SCENE_DIR/$PY_SCRIPT not found; skipping Python scene server" >&2
fi


echo "Serving from ./wasm"
if [[ ! -x target/release/server ]]; then
  cargo build -p server --release
fi
./target/release/server
