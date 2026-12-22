# Proposal

## Why

Rollway publishes each landing that makes a new version through timber,
and its flake, shaped as boom's, gives rollway at the tag's version
(`rollway-is-released-as-millpond-is@0196bde8ebd9`, which follows
`millpond-is-released-as-boom-is@5fc3d61c2de4`). A version's tag names a
commit that main landed (`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`),
no file of the tree carries a version
(`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`), and a build names
its revision and takes nothing from outside its tree
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).
Today `flake.nix` reads `Cargo.toml`'s workspace version and gives it to
`rollway`, so the flake depends on a version in the tree, and fails to
evaluate once the tree holds none.

## What Changes

- **The flake reads no version.** `flake.nix` no longer reads
  `Cargo.toml`. Each system's `rollway`, and its `default`, gives no
  `version`, and no package that the flake gives names one.
- **The package carries the flake's revision.** The revision is the
  commit that the flake is evaluated at, its dirty revision for a tree
  with changes, or `unknown`. `rollway` gives it as `revision`, and
  hands its build the same value as `ROLLWAY_REVISION`, as it does
  today. A consumer that takes the flake at a version's tag takes
  rollway built from the commit that the tag names, and reads that
  commit as `revision`.
- **BREAKING** A reader of `rollway`'s `version` finds none. It reads
  `revision`, or the version that it pinned the flake at.
- The comments of the flake's files, and the `nix:test` task's inputs,
  say what the flake reads now: no version, and no `Cargo.toml`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-version`: the flake gives `rollway` at its revision and no
  version, in place of `Cargo.toml`'s workspace version.

## Impact

- `flake.nix`, `nix/packages/rollway.nix`, `nix/tests/lib.nix`,
  `nix/tests/packages.nix` and `nix/moon.yml`. The moon project `nix`
  checks them.
- No crate, binary, workflow or root file changes. The binary already
  names the revision that `ROLLWAY_REVISION` gives it
  (`crates/rollway/build.rs`). The open change
  `rollway-is-versioned-by-timbers-publish`, of the same bolt, takes the
  version out of the tree and publishes each landing through timber's
  publish. The open change
  `rollways-flake-gives-its-plugin-beside-its-command`, of the same
  bolt, adds a plugin package to the flake.
- Boomdrive's set does not yet take Rollway. When it does, it reads
  `revision` from `rollway`, not `version`.
