# Design

## Context

The family releases its tools one way. boom releases each landing on
main that has a new version (boomdrivedev/boom `c2e8baa3`:
`.github/workflows/release.yml`, `cliff.toml`, `set-version.sh`,
`check-versions.sh`, `check-release.sh`), and millpond took those files
on 2026-12-10, with a binary that names its revision
(boomdrivedev/millpond `bbe1a236`; `millpond-is-released-as-boom-is`).
Rollway's gate runs no tier on GitHub either: `.config/sluice.toml`
requires `#check-static` alone, and the user ruled on 2026-12-03 that no
test runs in a gate. So Rollway takes millpond's files, each file's
opening comment names millpond's revision and what differs, and this
design says why each difference holds.

The Boomdrive set takes each tool through the tool's own flake at a
release tag, and boom's flake is the family's model of one that follows
`a-tools-flake-takes-each-git-dependency-from-its-lock`
(boomdrivedev/boom `1cff1b1d`). Rollway takes boom's flake and its `nix`
project, for its one package.

The claims that bind this change: `a-release-tags-a-release-commit-off-main`,
`main-names-version-0-0-0`, `a-build-takes-its-version-from-its-tree`,
`a-tools-flake-takes-each-git-dependency-from-its-lock`,
`each-part-is-a-moon-project`, `one-task-per-check`,
`tools-at-their-pinned-versions`, `each-tracked-file-has-a-formatter`,
`no-task-reads-markdown`, `no-credential-in-the-repository` and
`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`. The decision
this design makes is proposed to Boom as
`rollway-is-released-as-millpond-is`.

## Decisions

### 1. millpond's workflow, job for job

The four jobs: `landing`, `version`, `binaries` and `release`, in one
concurrency group, `release`, with no run in progress cancelled. Only a
push that has a `Sluice-Tested` trailer is released. Rollway's landings
carry the trailer, as `1f6bbec` does.

The workflow builds Rollway and asks the binary its version. It plans
nothing, so it keeps `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`,
whose CI option was a job that plans after each merge.

### 2. Three lines carry the version

`Cargo.toml`'s `[workspace.package]` version, which both crates take,
and `Cargo.lock`'s entries for `rollway` and `rollway-rules`, the two
packages of the lock with no source. millpond's writer already writes
every package with no source, so it is unchanged but for its words.

### 3. The binary names the landing that it was built from

`rollway --version` says `rollway revision <commit>, built by <rustc>
for <target>`, as millpond's and timber's binaries do
(`timbers-binary-names-its-revision-and-its-build`, which quotes the
user on 2026-11-17: "we don't compile the version into the binary and
instead print the Git SHA"). The build script reads the checkout's
HEAD, or `ROLLWAY_REVISION` where the flake gives it, since a nix build
has no `.git`. The binaries job fails unless the binary says `rollway
revision $(git rev-parse HEAD), built by $(rustc -V) for $TARGET`: the
landing, the release commit's one parent.

The other path is boom's binary, which says its version. That compiles
the version into the binary against the user's words.

### 4. Rust from `rust-toolchain.toml`

The binaries job runs `rustup toolchain install`, which installs the
toolchain `rust-toolchain.toml` names, then adds the job's target, as
boom's does. Rollway's shell installs Rust the same way
(`rollway:proto:install`), and cargo in the checkout runs that
toolchain. millpond reads `.prototools` and sets `RUSTUP_TOOLCHAIN`,
since millpond has no `rust-toolchain.toml`.

### 5. No build is handed what it names itself

`check-release.sh` fails a workflow that names `--impure` or
`ROLLWAY_REVISION`. A release's binary takes its version from its tree
and its revision from its checkout.

### 6. boom's flake, for one package

`flake.nix` gives `packages.<system>.rollway` and `default` for
`aarch64-darwin`, `aarch64-linux` and `x86_64-linux`, built by the Rust
`.prototools` pins, at Cargo.toml's workspace version, with
`ROLLWAY_REVISION` set to the flake source's revision. The package takes
each git crate by `outputHashes` from `nix/packages/git-crates.nix`, and
fetches nothing while Nix evaluates
(`a-tools-flake-takes-each-git-dependency-from-its-lock`). millpond's
flake fetches with `allowBuiltinFetchGit`, which that claim names as
one to change, so Rollway takes boom's.

The flake gives no module. The set installs a tool where the host's
configuration turns it on (`each-tool-of-the-set-has-a-switch-of-its-own`),
and it can make that switch for a package, as it does for millpond.

### 7. The flake is the moon project `nix`

`nix:lint` runs statix. `nix:typecheck` evaluates every system's package
to a derivation and calls sluice's check of the git crates' hashes, and
`nix:test` holds each package to the tree's version, each offline
against a dummy store, as boom's do. The lint and type check are tagged
`check-static`, so a weir bump that leaves a hash behind fails in the
gate. `devenv.nix` pins nix 2.34.8 and statix by assertion, and
`devenv.yaml` takes sluice's tree at `v0.125.0` for its check alone,
whose files are the same as at boom's `v0.122.0`.

### 8. The first release is `v0.1.0`

Rollway has no tag. git-cliff, the flake's nixpkgs', gives its
`initial_tag`, `v0.1.0`, for the range of every commit.

## Risks

- The binaries' builds have not run on GitHub for Rollway. boom's and
  millpond's identical jobs build the same LiveStore and weir crates for
  the same three targets. A failed build fails the run before any tag is
  pushed, and the next landing releases the range again.
- The binary's revision is the landing's, not the tagged commit's. The
  release commit differs from the landing only in the version lines, and
  the binary carries no version.
