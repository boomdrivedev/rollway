#!/bin/sh
# The archive of rollway for <system>, which a person takes from the
# version's release: `rollway`, built for the system's target, static musl
# on Linux and aarch64-apple-darwin on macOS, --release --locked, in the
# target folder the task names, and packed alone into
# crates/rollway/dist/rollway-<system>.tar.gz, the task's one output,
# which timber's publish takes from the cache entry the pool pushed.
#
# `cargo zigbuild` builds it: zig compiles the C code of its crates, SQLite's
# among them, and links the binary, with the zig and the cargo-zigbuild that
# .prototools lists, on a host and on a pool set up by proto alike
# (the-linux-archives-build-with-zig-from-the-trees-pins). Before it builds,
# it fails unless the zig and the cargo-zigbuild it would run are those
# releases (tools-at-their-pinned-versions), since the pool runs this task
# alone and no other check holds its tools there.
#
# It builds an archive on a host of that system, and a Linux one on a Mac
# too, so a person can try a version before the pool builds it. It refuses
# any other host, naming both systems, and packs nothing. The files that a
# version carries are the pool's own, each built on its own system. It fails
# unless the binary it built names its tree
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree) and
# is linked as its system asks. A Linux binary asks for no program
# interpreter and names no library to load, so it is static. A macOS binary
# cannot be static: it links no library outside /usr/lib and /System, so it
# runs on any Mac of its processor, with no Nix and no library of a package
# manager. A Mac runs no Linux binary and has no readelf: there the script
# takes the tree from cargo's own message, holds the binary to it, and reads
# the binary's headers with objdump.
#
# It follows headwater's crates/headwater/dist.sh, as headwater's follows
# weir's, timber's and sluice's: a fix to one goes to each.
#
# Usage: sh crates/rollway/dist.sh x86_64-linux|aarch64-linux|aarch64-darwin
set -eu

fail() {
  echo "dist: $*" >&2
  exit 1
}

system=${1:-}
case $system in
x86_64-linux) target=x86_64-unknown-linux-musl ;;
aarch64-linux) target=aarch64-unknown-linux-musl ;;
aarch64-darwin) target=aarch64-apple-darwin ;;
*)
  echo "usage: sh crates/rollway/dist.sh x86_64-linux|aarch64-linux|aarch64-darwin" >&2
  exit 2
  ;;
esac

# The host's system, as the archives name systems.
case "$(uname -s) $(uname -m)" in
"Darwin arm64") host=aarch64-darwin ;;
"Darwin x86_64") host=x86_64-darwin ;;
"Linux x86_64") host=x86_64-linux ;;
"Linux aarch64" | "Linux arm64") host=aarch64-linux ;;
*) host="$(uname -s) $(uname -m)" ;;
esac
case "$host $system" in
"$system $system") crossed=false ;;
*-darwin\ *-linux) crossed=true ;;
*)
  case $system in
  *-linux) where="$system or a Mac" ;;
  *) where="$system alone" ;;
  esac
  fail "the archive for $system is built on $where, and this host is $host; it packed nothing"
  ;;
esac

: "${CARGO_TARGET_DIR:?the task names its target folder}"

# The release .prototools lists for the tool named `$1`, as the file
# writes its name.
listed() {
  sed -n "s/^$1 *= *\"\(.*\)\"\$/\1/p" .prototools
}

# The zig and the cargo-zigbuild, held to the releases .prototools lists.
# cargo-zigbuild runs zig by its own path. Where proto's shim stands for
# zig on PATH, as on the pool, the shim run from a folder outside the tree
# finds no .prototools to read the release from: `zig env`, run here,
# names the listed zig's own file, which cargo-zigbuild is given. It is
# given no Python, since it would take a Python ziglang package before any
# zig. The cargo-zigbuild asked is the one `cargo zigbuild` runs: cargo
# finds a subcommand in its home's bin before PATH, where a host's own may
# stand in for the listed one.
zig_listed=$(listed zig)
zigbuild_listed=$(listed '"cargo:cargo-zigbuild"')
[ -n "$zig_listed" ] || fail ".prototools lists no zig; it packed nothing"
[ -n "$zigbuild_listed" ] || fail ".prototools lists no cargo-zigbuild; it packed nothing"

said=$(zig env 2>&1) || fail "zig did not answer zig env: $said"
zig=$(printf '%s\n' "$said" | sed -n 's/^ *\.zig_exe = "\(.*\)",$/\1/p')
[ -x "$zig" ] || fail "zig env names no zig_exe: $said"
said=$("$zig" version 2>&1) || fail "$zig did not answer zig version: $said"
[ "$said" = "$zig_listed" ] ||
  fail "zig is $said, where .prototools lists $zig_listed: $zig; it packed nothing"
CARGO_ZIGBUILD_ZIG_PATH=$zig
CARGO_ZIGBUILD_PYTHON_PATH=/dev/null/no-python
export CARGO_ZIGBUILD_ZIG_PATH CARGO_ZIGBUILD_PYTHON_PATH

# Both keep their caches in the home of the person who runs them, where
# sluice's sandbox lets nothing write, so they stand in the target folder.
# The paths are absolute, since a crate's C code compiles in its own folder.
mkdir -p "$CARGO_TARGET_DIR"
caches=$(cd "$CARGO_TARGET_DIR" && pwd)
CARGO_ZIGBUILD_CACHE_DIR=$caches/cargo-zigbuild
ZIG_GLOBAL_CACHE_DIR=$caches/zig
export CARGO_ZIGBUILD_CACHE_DIR ZIG_GLOBAL_CACHE_DIR

zigbuild=${CARGO_HOME:-$HOME/.cargo}/bin/cargo-zigbuild
[ -e "$zigbuild" ] || zigbuild=cargo-zigbuild
said=$("$zigbuild" --version 2>&1) || fail "$zigbuild did not answer --version: $said"
[ "$said" = "cargo-zigbuild $zigbuild_listed" ] ||
  fail "cargo-zigbuild is ${said#cargo-zigbuild }, where .prototools lists $zigbuild_listed: $zigbuild; it packed nothing"

built=$CARGO_TARGET_DIR/$target/release
if $crossed; then
  # Cargo's messages, one JSON object a line, give the variables that the
  # build script set, also where the build was fresh.
  said=$(cargo zigbuild --release --locked -p rollway --target "$target" --message-format=json-render-diagnostics)
  tree=$(printf '%s\n' "$said" | sed -n 's/.*\["ROLLWAY_TREE","\([^"]*\)"\].*/\1/p')
  line="rollway tree $tree"
  LC_ALL=C grep -aqF -e "$tree" "$built/rollway" ||
    fail "the rollway it built does not hold the tree that cargo gave it, $tree; it packed nothing"
else
  cargo zigbuild --release --locked -p rollway --target "$target"
  line=$("$built/rollway" --version)
fi

# The whole id is asked for, since a build that found none says unknown.
printf '%s\n' "$line" | grep -Eq '^rollway tree [0-9a-f]{40}([^0-9a-f]|$)' ||
  fail "the rollway it built says $line, where it names its tree; it packed nothing"
case $system in
*-linux)
  if $crossed; then
    said=$(objdump -p "$built/rollway" 2>&1) || fail "objdump could not read rollway for $system: $said"
  else
    said=$(readelf -l -d "$built/rollway" 2>&1) || fail "readelf could not read rollway for $system: $said"
  fi
  # Each program has a LOAD header, so an answer with none read no headers.
  printf '%s\n' "$said" | grep -q 'LOAD' ||
    fail "objdump or readelf shows no header of rollway for $system, so it may not be static; it packed nothing: $said"
  if printf '%s\n' "$said" | grep -q -e 'INTERP' -e 'NEEDED'; then
    fail "rollway for $system is linked dynamically, where a Linux archive's binary is static; it packed nothing"
  fi
  ;;
*-darwin)
  # otool names each library the binary loads on the lines after the
  # binary's own.
  said=$(otool -L "$built/rollway") || fail "otool could not read rollway for $system: $said"
  outside=$(printf '%s\n' "$said" | sed -n '2,$s/^[[:space:]]*\([^[:space:]]*\) (.*$/\1/p' |
    grep -v -e '^/usr/lib/' -e '^/System/') || true
  [ -z "$outside" ] ||
    fail "rollway for $system links $(printf '%s' "$outside" | tr '\n' ' '), where a macOS archive's binary links only the system's libraries, under /usr/lib and /System; it packed nothing"
  ;;
esac

# macOS's tar would pack the binary's extended attributes as a second file,
# ._rollway, but for COPYFILE_DISABLE.
mkdir -p crates/rollway/dist
COPYFILE_DISABLE=1 tar -czf "crates/rollway/dist/rollway-$system.tar.gz" -C "$built" rollway
echo "dist: crates/rollway/dist/rollway-$system.tar.gz holds rollway: $line"
