#!/bin/sh
# Builds the crate that its first argument names, one of this workspace, as
# the WebAssembly module that a JavaScript host loads, for size from the
# lock, and writes its bindings for the web into the folder that its second
# argument names, with the wasm-bindgen CLI that devenv.nix and the flake
# pin. It is the one recipe of Rollway's two modules, the rules'
# (rollway-rules) and the planning brief's (rollway-brief): each module's
# test (test-wasm.sh of its crate) and the flake's package of it
# (nix/packages/rollway-wasm.nix) build with it, so the module that the
# cloud runs is the one that the test holds to the cases
# (a-tools-webassembly-module-has-one-recipe-built-for-size;
# rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun;
# rollways-flake-gives-its-rules-as-webassembly-built-for-size). boom's
# crates/judge/build-wasm.sh at boomdrivedev/boom 82fa703d, for a crate by
# its name.
set -eu
if [ "$#" -ne 2 ]; then
  echo "usage: crates/rules/build-wasm.sh <crate> <folder>" >&2
  exit 2
fi
crate=$1
case $2 in
/*) out=$2 ;;
*) out="$PWD/$2" ;;
esac
# cargo names the module's file for the crate, with `_` for each `-`.
module=$(printf '%s' "$crate" | tr - _)
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

# The profile wasm of Cargo.toml, optimised for size and stripped of its
# debug data (booms-webassembly-judge-is-built-for-size).
cargo build --profile wasm --locked -p "$crate" --target wasm32-unknown-unknown
target=$(cargo metadata --format-version 1 --no-deps | jq -r .target_directory)
wasm-bindgen --target web --out-dir "$out" \
  "$target/wasm32-unknown-unknown/wasm/$module.wasm"

# wasm-opt for size, with the binaryen that devenv.nix and the flake take
# from the flake's nixpkgs, over the module that wasm-bindgen wrote. It
# reads the features that rustc used from the module's section
# target_features, then strips that section, the names and the
# producers, so the module holds no custom section.
wasm-opt -Oz --strip-debug --strip-producers --strip-target-features \
  "$out/${module}_bg.wasm" -o "$out/${module}_bg.wasm"
