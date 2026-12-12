# release-version Specification

## Purpose
What a Rollway release is: a tag on a release commit off main that writes its version, made from each landing on main that has a new version, whose binaries are cargo's, run with no Nix and name the landing they were built from, and Rollway's flake, which gives `rollway` at the tree's version from each git crate's held hash.

## Requirements

### Requirement: main's tree names no release

Every file of the tree that carries Rollway's version SHALL give `0.0.0`: the workspace's version in `Cargo.toml` and the lock's entries for `rollway` and `rollway-rules`.

#### Scenario: main's files

- **WHEN** `root:versions` runs on main's tree
- **THEN** it passes, each of the three versions giving `0.0.0`

#### Scenario: A file that gives another version

- **WHEN** `Cargo.toml` gives `0.1.0` under `[workspace.package]`
- **THEN** `root:versions` fails, naming `Cargo.toml`, the version it gives and main's `0.0.0`

### Requirement: One writer writes a release's version, all or none

`set-version.sh <major.minor.patch>` SHALL write the version into every file that carries Rollway's version and change nothing else, and `set-version.sh --files` SHALL list those files. It SHALL refuse a version that is not `major.minor.patch`, and a file in which it finds no version, naming it. On a refusal it SHALL leave every file as it was.

#### Scenario: A version written

- **WHEN** `set-version.sh 98.76.54` runs on a copy of the tree
- **THEN** each file that `--files` lists gives `98.76.54`, and differs from the tree's only in the lines that give the version

#### Scenario: Not a version

- **WHEN** `set-version.sh 0.98` runs on a copy of the tree
- **THEN** it exits non-zero saying `0.98` is not a version, and no file is changed and no scratch file is left

#### Scenario: A file with no version

- **WHEN** `set-version.sh 98.76.54` runs on a copy whose `Cargo.toml` holds no version
- **THEN** it exits non-zero naming `Cargo.toml`, and no file is changed and no scratch file is left

### Requirement: A landing with a new version is released

Each push to main that is a sluice landing, with `Sluice-Tested` on its head, SHALL be released when git-cliff finds a version that no tag names, from the Conventional Commits after the newest `v*` tag by version. Each run SHALL reckon its tag only after the run before it ends. A push that no landing made, or a landing with no new version, SHALL release nothing.

#### Scenario: Only a landing

- **WHEN** `root:release` checks the release workflow
- **THEN** the version job runs only where it reads the `Sluice-Tested` trailer of the head, reckons the tag with `git-cliff --unreleased --bumped-version`, and hands on no tag that exists

#### Scenario: One run at a time

- **WHEN** `root:release` checks the release workflow
- **THEN** the workflow has the concurrency group `release` at its top level, with `cancel-in-progress: false`, and no job has a concurrency group of its own

### Requirement: A release's tag names a release commit off main

A release SHALL be the tag `v<x.y.z>` on a commit whose one parent is the landing released and whose only change is the files that the writer lists, written with the release's version and committed by path as `chore(release): v<x.y.z>`. The tag SHALL be pushed alone and the GitHub release published at it. Nothing SHALL be committed to main or pushed to a branch.

#### Scenario: The release job

- **WHEN** `root:release` checks the release workflow
- **THEN** its release job runs the writer with the release's version, commits the files `--files` lists by path as `chore(release): <tag>`, tags that commit, pushes `refs/tags/<tag>` alone and publishes with `gh release create --verify-tag`, and the workflow pushes no branch

### Requirement: A release's binaries run with no Nix

A release's binaries SHALL be built by cargo, `--locked`, from the landing with the release's version written: x86_64 and aarch64 Linux static against musl, and aarch64 macOS. Each SHALL be run where it was built, on a runner that holds no Nix, and SHALL name the landing that it was built from and its build before the tag is pushed.

#### Scenario: The binaries job

- **WHEN** `root:release` checks the release workflow
- **THEN** its binaries job names only `-linux-musl` Linux targets, runs the writer before `cargo build --release --locked -p rollway --target`, holds the built binary's `--version` to `rollway revision <the landing>, built by <rustc> for <target>`, and installs no Nix and runs no `nix` command

#### Scenario: Nothing handed to the build

- **WHEN** `root:release` checks the release workflow
- **THEN** it holds no `--impure` and no `ROLLWAY_REVISION`

### Requirement: The binary names its revision

`rollway --version` SHALL print `rollway revision <commit>, built by <rustc> for <target>`, the commit that the binary was built from, and never a version.

#### Scenario: Asking the version

- **WHEN** `rollway --version` is run, in `rollway:test`, by a binary built in a checkout
- **THEN** it exits 0 and names the checkout's HEAD and the compiler that built it

### Requirement: Each git crate is fetched by the hash its tree has

The flake SHALL fetch each git package of `Cargo.lock` at the revision the lock names, by the hash `nix/packages/git-crates.nix` holds for it, and SHALL fetch nothing while Nix evaluates. `nix:typecheck` SHALL hold each entry to the lock and each hash to its tree by sluice's check.

#### Scenario: A hash that is not its tree's

- **WHEN** `nix/packages/git-crates.nix` holds a hash for a weir crate that is not the hash of weir's tree at the revision `Cargo.lock` names
- **THEN** `nix:typecheck` fails, naming the crate and the command that gives the tree's hash

### Requirement: The flake gives rollway at its revision

The flake SHALL give `rollway`, and `default` the same package, for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux` alone, each built from the tree that the flake is evaluated at. `rollway` SHALL carry the flake's revision as `revision`, the commit, the dirty revision of a tree with changes, or `unknown`, and SHALL hand its build that revision as `ROLLWAY_REVISION`. So the flake taken at a version's tag gives rollway built from the commit that the tag names.

#### Scenario: Every system's package

- **WHEN** `nix:typecheck` evaluates the flake against no store
- **THEN** each of the three systems gives `rollway` and `default` as derivations, and no other system is given

#### Scenario: The default is rollway

- **WHEN** `nix:test` evaluates the flake against no store
- **THEN** each system's `default` is that system's `rollway`

#### Scenario: The flake's revision

- **WHEN** `nix:test` evaluates the flake as the commit `C`, and again as a tree with changes whose dirty revision is `D`
- **THEN** each system's `rollway` gives `C` as its `revision` and hands its build `ROLLWAY_REVISION` as `C`, and then gives and hands `D`

#### Scenario: A tree that git does not hold

- **WHEN** `nix:test` evaluates the flake as a tree with neither a commit nor a dirty revision
- **THEN** each system's `rollway` gives `unknown` as its `revision` and hands its build `ROLLWAY_REVISION` as `unknown`

### Requirement: No package of the flake names a version

No package that the flake gives, for any system, SHALL give a `version`, and the flake SHALL read no version from a file of the tree. A version is the name of the tag that a consumer takes the flake at, and never a value that the flake gives.

#### Scenario: No version

- **WHEN** `nix:test` evaluates the flake against no store
- **THEN** no package of any of the three systems gives a `version`
