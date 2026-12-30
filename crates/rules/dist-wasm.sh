#!/bin/sh
# The archive of one of Rollway's WebAssembly modules, which a version carries
# and the page and the cloud take by its hash: the module, its bindings for a
# JavaScript host and the types of each, packed alone into
# crates/<rules|brief>/dist/<crate>-wasm.tar.gz, the task's one output, which
# timber's publish takes from the cache entry that the pool pushed.
#
# The crate's test-wasm.sh builds the module once and holds it to the cases of
# the machine's build, and the files that it tested are the ones packed here
# (each-file-is-built-once-and-taken-everywhere-by-its-digest). Where the build
# or a case fails, or a file is missing, no archive stays, an earlier one
# neither. No file of it names a version.
#
# Usage: sh crates/rules/dist-wasm.sh rollway-rules|rollway-brief
set -eu

fail() {
  echo "dist-wasm: $*" >&2
  exit 1
}

crate=${1:-}
case $crate in
rollway-rules) folder=crates/rules ;;
rollway-brief) folder=crates/brief ;;
*)
  echo "usage: sh crates/rules/dist-wasm.sh rollway-rules|rollway-brief" >&2
  exit 2
  ;;
esac
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

archive=$folder/dist/$crate-wasm.tar.gz
rm -f "$archive"
target=$(cargo metadata --format-version 1 --no-deps |
  sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')
[ -n "$target" ] || fail "cargo names no target folder; it packed nothing"
built=$target/wasm/$crate
rm -rf "$built"

sh "$folder/test-wasm.sh" || fail "the test of $crate's module failed; it packed nothing"

name=$(printf '%s' "$crate" | tr - _)
set -- "${name}_bg.wasm" "${name}_bg.wasm.d.ts" "$name.js" "$name.d.ts"
for file in "$@"; do
  [ -f "$built/$file" ] || fail "the build left no $file; it packed nothing"
done

# macOS's tar would pack each file's extended attributes as a file of its own,
# but for COPYFILE_DISABLE.
mkdir -p "$folder/dist"
COPYFILE_DISABLE=1 tar -czf "$archive" -C "$built" "$@" || {
  rm -f "$archive"
  fail "tar could not pack $crate's module"
}
echo "dist-wasm: $archive holds $*"
