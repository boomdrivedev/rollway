# Proposal

## Why

Rollway has no release. Its tree names `0.0.0`, it has no tag, no
release workflow and no flake, and its binary cannot say what it was
built from. The Boomdrive set takes each tool of the family through the
tool's own flake at a release tag, so it cannot take Rollway. The
family releases its tools one way. boom releases each landing on main
that has a new version, and millpond took boom's release on 2026-12-10
(`millpond-is-released-as-boom-is`). This change gives Rollway the same
release, with boom's flake, so that the landing of this change cuts
Rollway's first release, `v0.1.0`.

## What Changes

- Every file that carries Rollway's version gives `0.0.0` on main:
  `Cargo.toml`'s workspace version and `Cargo.lock`'s entries for
  `rollway` and `rollway-rules`. `set-version.sh`, millpond's, writes a
  release's version into each, all or none, and lists them.
  `root:versions`, millpond's, holds them to `0.0.0` and holds the
  writer to its word.
- `.github/workflows/release.yml`, millpond's, releases each landing on
  main in which git-cliff (`cliff.toml`, millpond's) finds a new
  version. It builds each platform's binary by cargo from the landing
  with the version written, runs it on a runner with no Nix, commits the
  files as a release commit off main, tags it `v<x.y.z>`, pushes the tag
  alone and publishes the binaries and notes as the tag's GitHub
  release. Nothing is pushed to main. `root:release`, millpond's
  `check-release.sh`, holds the workflow to these steps.
- `rollway --version` names the revision the binary was built from and
  its build, never its version, as millpond's and timber's binaries do.
- `flake.nix`, boom's, gives `rollway` for the family's three systems,
  at the tree's version. Each git crate of `Cargo.lock` is fetched by
  the hash `nix/packages/git-crates.nix` holds, and `nix:typecheck` holds
  each hash to its tree by sluice's check.
- The flake is a moon project, `nix`, boom's: `nix:lint` (statix),
  `nix:typecheck` and `nix:test`, each evaluating offline against no
  store.
- `README.md` says how a machine installs a release. `CLAUDE.md` says
  that each landing with a new version is released.

## Capabilities

### New Capabilities

- `release-version`: what a Rollway release is: main's tree naming
  `0.0.0`, the files that carry the version and their writer, the
  landings that are released, a release's tag on a release commit off
  main, the binaries built by cargo and run with no Nix, the binary
  naming its revision, and the flake that gives `rollway` at the tree's
  version from each git crate's held hash.

### Modified Capabilities

None.

## Out of scope

- A Boomdrive set that takes Rollway at `v0.1.0`. That is
  boomdrivedev/boomdrive's change after this release.
- A host module, `services.rollway`. The set turns each tool on by a
  switch of its own, and Rollway's flake gives the package it installs.
- The rules built as WebAssembly as a package of the flake, for the
  cloud's shell. No caller takes it yet.

## Impact

- New at the root: `cliff.toml`, `set-version.sh`, `check-versions.sh`,
  `check-release.sh`, `.github/workflows/release.yml`, `flake.nix` and
  `flake.lock`.
- New under `nix/`: the package, the git crates' hashes, the inputs'
  reader, the checks and their cases, and the project's `moon.yml`.
- `moon.yml`: `root:versions` and `root:release`.
  `.moon/workspace.yml`: the project `nix`.
- `devenv.nix` and `devenv.yaml`: the pinned nix and statix, the flake's
  inputs, and sluice's check of the git crates at `v0.125.0`.
- `crates/rollway`: `build.rs` and `build/revision.rs`, and `--version`
  in `src/main.rs`, with its test in `tests/binary.rs`.
- `README.md` and `CLAUDE.md`.
