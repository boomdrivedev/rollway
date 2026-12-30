#!/bin/sh
# Builds the crate that its first argument names, one of this workspace, as
# the WebAssembly module that a JavaScript host loads, for size from the
# lock, and writes its bindings for the web into the folder that its second
# argument names. It is the one recipe of Rollway's two modules, the rules'
# (rollway-rules) and the planning brief's (rollway-brief): each module's
# test (test-wasm.sh of its crate) builds with it, and dist-wasm.sh packs the
# module that passed that test, so the module that the page and the cloud run
# is the one that the test holds to the cases
# (a-tools-webassembly-module-has-one-recipe-built-for-size;
# rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun).
#
# Before it builds, it fails unless the tools that it would run are at the
# tree's pins: bun at the release that .prototools lists, wasm-bindgen at the
# release of the crate that Cargo.lock locks, and the wasm-opt of the binaryen
# that crates/rules/wasm-opt/bun.lock locks (tools-at-their-pinned-versions).
# The pool runs it alone, and no other check holds its tools there.
#
# binaryen is the package that ROLLWAY_BINARYEN names, which the devenv shell
# sets. Where it is not set, as on the pool, the lockfile is installed into the
# target folder.
set -eu

fail() {
  echo "build-wasm: $*" >&2
  exit 1
}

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

# The target folder, as cargo names it. This cargo command builds nothing.
target_folder() {
  cargo metadata --format-version 1 --no-deps |
    sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p'
}

bun_pinned=$(sed -n 's/^bun *= *"\(.*\)"$/\1/p' .prototools)
[ -n "$bun_pinned" ] || fail ".prototools pins no bun"
said=$(bun --version) || fail "bun did not answer --version"
[ "$said" = "$bun_pinned" ] ||
  fail "bun is $said, where .prototools pins $bun_pinned"

bindgen_pinned=$(sed -n '/^name = "wasm-bindgen"$/{n;s/^version = "\(.*\)"$/\1/p;}' Cargo.lock)
[ -n "$bindgen_pinned" ] || fail "Cargo.lock pins no wasm-bindgen"
said=$(wasm-bindgen --version) || fail "wasm-bindgen did not answer --version"
[ "$said" = "wasm-bindgen $bindgen_pinned" ] ||
  fail "wasm-bindgen is ${said#wasm-bindgen }, where Cargo.lock pins $bindgen_pinned"

lock=crates/rules/wasm-opt/bun.lock
binaryen_pinned=$(sed -n 's/^ *"binaryen": \["binaryen@\([0-9.]*\)".*/\1/p' "$lock")
[ -n "$binaryen_pinned" ] || fail "$lock pins no binaryen"
target=
binaryen=${ROLLWAY_BINARYEN:-}
if [ -z "$binaryen" ]; then
  target=$(target_folder)
  [ -n "$target" ] || fail "cargo names no target folder"
  mkdir -p "$target/wasm-opt"
  cp crates/rules/wasm-opt/package.json "$lock" "$target/wasm-opt/"
  bun install --cwd "$target/wasm-opt" --frozen-lockfile --ignore-scripts ||
    fail "bun did not install $lock"
  binaryen=$target/wasm-opt/node_modules/binaryen
fi
# bun runs it, since its first line names node, which no pin gives.
wasm_opt() {
  bun --bun "$binaryen/bin/wasm-opt" "$@"
}
# wasm-opt names itself by the first number of the package's release.
release=${binaryen_pinned%%.*}
said=$(wasm_opt --version) || fail "wasm-opt did not answer --version"
[ "$said" = "wasm-opt version $release (version_$release)" ] ||
  fail "wasm-opt is ${said#wasm-opt version }, where $lock pins $binaryen_pinned"

# The profile wasm of Cargo.toml, optimised for size and stripped of its
# debug data (booms-webassembly-judge-is-built-for-size).
cargo build --profile wasm --locked -p "$crate" --target wasm32-unknown-unknown
[ -n "$target" ] || target=$(target_folder)
[ -n "$target" ] || fail "cargo names no target folder"
wasm-bindgen --target web --out-dir "$out" \
  "$target/wasm32-unknown-unknown/wasm/$module.wasm"

# wasm-opt for size, over the module that wasm-bindgen wrote. It reads the
# features that rustc used from the module's section target_features, then
# strips that section, the names and the producers, so the module holds no
# custom section.
wasm_opt -Oz --strip-debug --strip-producers --strip-target-features \
  "$out/${module}_bg.wasm" -o "$out/${module}_bg.wasm"
