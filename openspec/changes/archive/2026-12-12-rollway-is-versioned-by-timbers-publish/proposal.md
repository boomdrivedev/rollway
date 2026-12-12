# Proposal

## Why

No file of a tree carries a version. git-cliff, in timber's publish,
names the version of each landing, and timber tags the landed commit. A
binary names its revision and its build. A release commit holds only
git-cliff's outputs (design.md lists the claims).

Rollway's tree breaks these rules. `Cargo.toml` gives `0.0.0`, and each
of the three crates takes it. `.github/workflows/release.yml` writes
each version with `set-version.sh` into a commit off main, tags that
commit, and builds the binaries again from it. `root:versions` and
`root:release` hold the tree and the workflow to those steps. Only
`rollway --version` keeps the rules already: it names its revision and
its build.

## What Changes

- **No manifest names a version.** `Cargo.toml`'s `[workspace.package]`
  names none, and neither do `crates/rollway`, `crates/rules` and
  `plugins/boomdrive`. Cargo reads a manifest with no version as
  `0.0.0`, so `Cargo.lock` does not change.
- **BREAKING** Rollway's own workflow makes no version, no tag and no
  release. `.github/workflows/release.yml` goes, with `set-version.sh`,
  `check-versions.sh`, `check-release.sh`, and the tasks `root:versions`
  and `root:release`.
- **`cliff.toml` is the template of Rollway's notes, and nothing more.**
  It names no output, so Rollway takes no release commit and keeps no
  changelog file. It holds no bump settings and no tag pattern, which
  timber's version rule gives.
- The README, `CLAUDE.md`, and the comments of `Cargo.toml`,
  `cliff.toml`, `moon.yml` and `.moon/workspace.yml` say how Rollway is
  versioned now.

## Capabilities

### New Capabilities

- `versioning`: what Rollway's tree and its notes say of Rollway's
  version. No manifest names one, nothing in the tree makes or tags
  one, `cliff.toml` gives the notes and names no output, and only
  git-cliff, in timber's publish, names a version.

### Modified Capabilities

- `release-version`: the requirements of the release that Rollway's own
  workflow made go: main's `0.0.0`, the writer, the release of a
  landing, the release commit off main and its binaries.

## Impact

- `Cargo.toml`, `crates/rollway/Cargo.toml`, `crates/rules/Cargo.toml`
  and `plugins/boomdrive/Cargo.toml`. `Cargo.lock` stays byte for byte.
- `cliff.toml`, `moon.yml`, `.moon/workspace.yml`, `README.md` and
  `CLAUDE.md`.
- Removed: `.github/workflows/release.yml`, `set-version.sh`,
  `check-versions.sh` and `check-release.sh`.
- The binary, its `build.rs` and its test do not change.
- Releases: Rollway's tags `v0.1.0` to `v0.2.2`, and their GitHub
  releases, stay. They name release commits made before these rules,
  which `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
  allows.
- The bolt `rollway-is-released-by-timbers-publish`: the change
  `boom-gives-rollway-at-its-tags-version` takes the version out of the
  flake. Today's flake reads `Cargo.toml`'s version, so this change
  takes the version out of the manifests only once the bolt holds that
  change.

Out of scope: the run of timber's publish on each landing of main. That
is Rollway's `.config/timber.toml`, with its component, outputs,
signers, acceptance and `[version]` rule; main's job that runs `timber
publish` and then `timber follow`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`); the
archives that main's gate builds for timber to pack; and ops'
registration of Rollway with the drive
(`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).
It is a later change of Rollway's, as it is for millpond, which Rollway
is released as. Until it lands, no landing of Rollway takes a version,
and `v0.2.2` stays Rollway's newest release.
