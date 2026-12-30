#!/bin/sh
# Builds Rollway's rules as WebAssembly, for size, with the one
# recipe of Rollway's modules (build-wasm.sh), into wasm/rollway-rules of the target directory,
# and holds the module to the table of cases in bun
# (rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun).
# Its arguments go to `bun test`, as `-t <name>`, which runs the tests of that name.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

target=$(cargo metadata --format-version 1 --no-deps |
  sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')
module="$target/wasm/rollway-rules"
sh crates/rules/build-wasm.sh rollway-rules "$module"
ROLLWAY_RULES_WASM="$module" bun test crates/rules/tests/wasm "$@"
