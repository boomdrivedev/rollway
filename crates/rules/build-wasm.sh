#!/bin/sh
# Builds Rollway's rules as the WebAssembly module that a JavaScript host
# loads, in release from the lock, and writes its bindings for the web into
# the folder that its one argument names, with the wasm-bindgen CLI that
# devenv.nix pins. It is the module's one recipe: the module's test builds
# with it
# (rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun).
set -eu
if [ "$#" -ne 1 ]; then
  echo "usage: crates/rules/build-wasm.sh <folder>" >&2
  exit 2
fi
case $1 in
/*) out=$1 ;;
*) out="$PWD/$1" ;;
esac
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

cargo build --release --locked -p rollway-rules --target wasm32-unknown-unknown
target=$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)
wasm-bindgen --target web --out-dir "$out" \
  "$target/wasm32-unknown-unknown/release/rollway_rules.wasm"
