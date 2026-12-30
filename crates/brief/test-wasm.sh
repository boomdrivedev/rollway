#!/bin/sh
# Builds the planning brief's crate as WebAssembly, for size, with the one
# recipe of Rollway's modules (crates/rules/build-wasm.sh), into
# wasm/rollway-brief of the target directory, and holds the module to the
# brief's two tables of cases in bun
# (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run;
# a-tools-webassembly-module-has-one-recipe-built-for-size).
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

target=$(cargo metadata --format-version 1 --no-deps |
  sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')
module="$target/wasm/rollway-brief"
sh crates/rules/build-wasm.sh rollway-brief "$module"
ROLLWAY_BRIEF_WASM="$module" bun test crates/brief/tests/wasm
