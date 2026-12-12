# Design

## Context

See proposal.md for why. Today:

- `flake.nix` reads `version` from `Cargo.toml`'s `[workspace.package]`
  and hands it to `nix/packages/rollway.nix`, whose
  `buildRustPackage` takes `pname = "rollway"` and that `version`.
- `flake.nix` already hands the package
  `revision = self.rev or self.dirtyRev or "unknown"`, and the package
  hands it to its build as `env.ROLLWAY_REVISION`, which
  `crates/rollway/build.rs` reads. The binary names that revision and
  its build, and never a version.
- `nix:test` holds the package to `Cargo.toml`'s version with the case
  "The package's version is the tree's" in `nix/tests/packages.nix`.
  `nix/check.sh` evaluates the cases against no store.
  `nix/tests/lib.nix` calls the flake's outputs with a `self` that is
  the tree by its path, with no `rev` and no `dirtyRev`.
- The test task's inputs in `nix/moon.yml` hold `/Cargo.toml`, since
  its cases read the version there.

The claims that bind this change:

- `rollway-is-released-as-millpond-is@0196bde8ebd9`, the brief's
  decision. Its "boom's flake gives rollway at the tag's version" is
  Rollway's flake in boom's shape: its version `bcfa4a386ce2` said "its
  flake, boom's". It follows
  `millpond-is-released-as-boom-is@5fc3d61c2de4`.
- `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`.
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`.
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`.
- `a-tools-flake-takes-each-git-dependency-from-its-lock@39cf83003b1d`,
  which this change keeps as it is.
- `plugins-come-from-the-tools-flake@78305fd0bae0`.
- `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.

The comments of the flake's files cite
`a-build-takes-its-version-from-its-tree` and `main-names-version-0-0-0`.
Neither has an accepted version now.

The bolt `rollway-is-released-by-timbers-publish` holds this change and
two other open changes. `rollway-is-versioned-by-timbers-publish` takes
the version out of the tree and publishes each landing through timber's
publish. `rollways-flake-gives-its-plugin-beside-its-command` adds a
Claude Code plugin package to the flake. This change is the flake's
half of `rollway-is-released-as-millpond-is`. It changes no file that
the versioned change's brief names: no crate, workflow, `Cargo.toml`,
`cliff.toml`, root script or root task.

boom's change `booms-flake-gives-boom-and-its-plugin-at-one-revision`
made the same move for boom's flake. This design takes its shape for
Rollway's one package.

## Goals / Non-Goals

**Goals:**

- The flake evaluates whether `Cargo.toml` gives a version or not.
- `rollway` says which commit it was built from, as `revision`, and no
  version.
- Each case that `nix:test` runs proves one scenario of the delta, and
  the task's key moves only with what the cases read.

**Non-Goals:**

- The binary, its `build.rs` and its `--version`. They already name the
  revision that `ROLLWAY_REVISION` gives.
- Taking the version out of `Cargo.toml` and `Cargo.lock`, timber's
  publish, the release workflow and `set-version.sh`. The versioned
  change owns them.
- A version written beside the binary for a host that installs a tag.
  The proposed
  `a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`
  asks for one. It is not accepted, and it binds boom, flume, sluice and
  weir, not Rollway.
- The plugin package. Its change owns it.
- Boomdrive's set, which does not yet take Rollway.

## Decisions

### 1. The revision is timber's expression, once in the flake

`flake.nix` computes `revision = self.rev or self.dirtyRev or
"unknown"` once, in its `let`, beside `systems`, and hands it to the
package. The expression is the one that the flake already hands the
package, and the one that timber's, millpond's and boom's flakes give.
One binding names the commit for every package that the flake gives,
the plugin that the other change adds among them.

- Not taken: `self.shortRev`. The full commit names one tree in any
  repository, and the family's flakes give it.
- Not taken: the tag's name as the revision. Nix gives a flake the
  commit that it was fetched at, `self.rev`, and never the ref that
  named it.

### 2. The package gives no version and carries the revision

`nix/packages/rollway.nix` takes `name = "rollway"` in place of `pname`
and `version`, since `mkDerivation` needs a version beside a `pname`. It
gives `passthru.revision`, and keeps `env.ROLLWAY_REVISION`. The
derivation gives the variable as its attribute `ROLLWAY_REVISION`, which
the cases read.

A probe in a scratch copy of the tree evaluated this package against
the flake's nixpkgs, through the pinned nix and a dummy store, with
`Cargo.toml` giving no version: each system's `rollway` evaluated to a
derivation named `rollway` with no `version`, its `revision` and its
`ROLLWAY_REVISION` both `unknown`, and `nix:typecheck`'s cases held.

- Not taken: a placeholder version such as `0.0.0` or `unversioned`.
  It is a version in a file of the tree
  (`no-file-of-a-tree-carries-a-version`).
- Not taken: the revision as the package's `version`. A reader of
  `version`, such as Boomdrive's set, would order a commit as a version.
- Not taken: a version made of the date and the revision, such as
  `0-unstable-2026-12-12`. It is a version by another name.

### 3. A version is the tag a consumer takes the flake at

The flake gives no version, so a consumer names the version in its own
pin: `github:boomdrivedev/rollway/v<x.y.z>` gives rollway built from
the commit that the tag names, whose `revision` is that commit. This is
how the flake "gives rollway at the tag's version": the tag names the
commit (`a-versions-tag-names-the-commit-that-main-landed`), and the
flake builds the tree of that commit and nothing else
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

- Not taken: a file of versions that the release writes for the flake
  to read. It is the release commit that
  `no-file-of-a-tree-carries-a-version` ends.

### 4. The cases

- `nix/tests/lib.nix` gives `outputsAt`: the flake's outputs called
  with a `self` that also carries the attributes that it is given,
  such as `rev` or `dirtyRev`. Its `outputs` stay as they are, with
  neither.
- `nix/tests/packages.nix`:
  - "No package names a version" replaces "The package's version is
    the tree's". It reads every package of each system by its name, so
    a package that a later change adds is held to it too.
  - "The package carries the flake's revision": with `outputsAt { rev =
    <40 hex digits>; }`, and again with `outputsAt { dirtyRev = "<40
    hex digits>-dirty"; }`, each system's `rollway` gives that value as
    `revision` and as `ROLLWAY_REVISION`.
  - "A tree that git does not hold": with `outputs`, each system's
    `rollway` gives `unknown` as both.
  - "The default is rollway" and "Three systems" stay.
- `nix/tests/typecheck.nix` stays: it evaluates each system's packages
  to derivations, which proves "Every system's package".
- The test task in `nix/moon.yml` drops `/Cargo.toml` from its inputs,
  since no case and nothing that the cases evaluate reads it
  (`a-test-tasks-key-changes-only-with-what-its-tests-read`). The lint
  and type check tasks keep their inputs: the claim binds a test
  task's key alone.

### 5. The words in place

- The opening comments of `flake.nix`, `nix/packages/rollway.nix`,
  `nix/tests/lib.nix` and `nix/tests/packages.nix` say that the flake
  reads no version, that the package carries the flake's revision, and
  that a consumer takes a version as the tag it pins. They cite
  `rollway-is-released-as-millpond-is`,
  `no-file-of-a-tree-carries-a-version` and
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`
  in place of `a-build-takes-its-version-from-its-tree` and
  `main-names-version-0-0-0`
  (`a-code-comment-says-its-point-or-names-a-claim`).
- Those comments name no release workflow, `set-version.sh` or release
  commit, which the versioned change removes. Where a comment names the
  file of boom's that it follows, it names boom's change
  `booms-flake-gives-boom-and-its-plugin-at-one-revision`.
- The comment on `nix/moon.yml`'s test task says that its cases read
  the flake, its lock and `Cargo.lock`, and no version.

No claim of this change's is new. Each choice above applies an accepted
claim, and is recorded here.

## Risks / Trade-offs

- [The versioned change takes the version out of `Cargo.toml`, and
  today's flake reads it] → `nix:typecheck`, which the gate runs and
  whose inputs hold `Cargo.toml`, fails on a tree with no version until
  this change is beside it. This change holds whether `Cargo.toml`
  gives a version or not, so the bolt passes in either order once both
  are on it. A branch that takes the version out before this change is
  on the bolt carries this change's flake edit, or waits for it.
- [Both changes touch `release-version`] → This change removes "The
  flake gives rollway at the tree's version" and adds two requirements
  of the flake. The versioned change rewrites the release's
  requirements. Each validates alone against the tree's specs. The
  second to archive applies its delta to the specs that the first
  wrote, and its branch rewrites its delta where the first removed or
  rewrote a requirement that it names.
- [The plugin change adds a package to the flake] → "No package names
  a version" holds it to no version once both are on the bolt. Its
  package takes the flake's one `revision`, as boom's plugin takes
  boom's (`plugins-come-from-the-tools-flake`). A plugin package that
  gives a version fails `nix:test` at the bolt's verify.
- [The Purpose of `release-version` says that the flake gives `rollway`
  at the tree's version] → No delta carries a Purpose, and Rollway's
  CLAUDE.md lets no change edit a spec file directly. The phrase stays
  until a change may rewrite it. The versioned change makes more of the
  same Purpose false, so the two are one rewrite.
- [A flake of a tree that git does not hold gives `unknown`] → The
  binary then names `unknown`, as it does today.

## Migration Plan

No state moves. A consumer takes this change when it pins a tag of
Rollway past it, and reads `revision` where it read `version`. No
consumer pins Rollway yet. The rollback is a revert of the change.
