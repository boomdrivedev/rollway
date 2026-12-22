#!/bin/sh
# The nix project's type check and test (rollway-is-released-as-millpond-is):
# the nix devenv.nix pins, ROLLWAY_FLAKE_NIX, evaluates nix/tests, offline
# and read-only, against a dummy store whose store directory is none of the
# host's. So it computes every path and writes none, reads the flake's
# inputs where the devenv shell fetched them (ROLLWAY_FLAKE_INPUTS) as
# plain files, and needs neither the network nor the nix daemon, which the
# gate's sandbox denies. It reads the trees of Cargo.lock's git sources
# where the shell fetched them too (ROLLWAY_GIT_TREES), whose hashes the
# type check holds to the git crates' by sluice's check
# (ROLLWAY_GIT_CRATES_CHECK;
# a-tools-flake-takes-each-git-dependency-from-its-lock). Its
# configuration, caches and state are a scratch folder's, never the host's
# or the home's. Each failure is one line, nix: <case>: <what>.
#
# boom's nix/check.sh at boomdrivedev/boom 1cff1b1d, for Rollway's inputs,
# nix and store, with no shell lines' cases, since Rollway's flake gives no
# module.
set -eu

case ${1:-} in
typecheck | test) check=$1 ;;
*)
  echo "usage: sh nix/check.sh typecheck|test" >&2
  exit 2
  ;;
esac

if [ -z "${ROLLWAY_FLAKE_NIX:-}" ]; then
  echo "nix: $check: ROLLWAY_FLAKE_NIX is not set: the devenv shell sets it" >&2
  exit 1
fi
if [ -z "${ROLLWAY_FLAKE_INPUTS:-}" ]; then
  echo "nix: $check: ROLLWAY_FLAKE_INPUTS is not set: the devenv shell sets it" >&2
  exit 1
fi
if [ -z "${ROLLWAY_GIT_TREES:-}" ]; then
  echo "nix: $check: ROLLWAY_GIT_TREES is not set: the devenv shell sets it" >&2
  exit 1
fi
if [ -z "${ROLLWAY_GIT_CRATES_CHECK:-}" ]; then
  echo "nix: $check: ROLLWAY_GIT_CRATES_CHECK is not set: the devenv shell sets it" >&2
  exit 1
fi

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/conf"
unset NIX_CONFIG NIX_PATH
NIX_CONF_DIR="$scratch/conf"
NIX_USER_CONF_FILES="$scratch/conf/nix.conf"
XDG_CACHE_HOME="$scratch/cache"
XDG_CONFIG_HOME="$scratch/config"
XDG_DATA_HOME="$scratch/data"
XDG_STATE_HOME="$scratch/state"
export NIX_CONF_DIR NIX_USER_CONF_FILES XDG_CACHE_HOME XDG_CONFIG_HOME \
  XDG_DATA_HOME XDG_STATE_HOME

failures=$("$ROLLWAY_FLAKE_NIX" eval --raw --offline --read-only --impure \
  --store 'dummy://?store=/rollway-check/store' \
  --extra-experimental-features nix-command \
  --file nix/tests "$check")

if [ -n "$failures" ]; then
  printf '%s\n' "$failures"
  exit 1
fi
echo "nix: $check: every case holds"
