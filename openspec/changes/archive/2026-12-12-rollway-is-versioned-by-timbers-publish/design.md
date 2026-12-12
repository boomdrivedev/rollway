# Design

## Context

See proposal.md for why. Today:

- `Cargo.toml`'s `[workspace.package]` gives `version = "0.0.0"`, and
  `crates/rollway`, `crates/rules` and `plugins/boomdrive` each take it
  by `version.workspace = true`. `Cargo.lock` gives `rollway`,
  `rollway-rules` and `rollway-boomdrive` `0.0.0`. No code reads
  `CARGO_PKG_VERSION`.
- `flake.nix` reads `[workspace.package]`'s `version` and gives it to
  the package, and `nix/tests/packages.nix` holds the package to it.
  `nix:typecheck`, which the gate runs, takes `Cargo.toml` among its
  inputs.
- `crates/rollway/build.rs` and `build/revision.rs` give the binary
  `ROLLWAY_REVISION` and `ROLLWAY_BUILD`, and `src/main.rs` declares
  `version = VERSION`, `revision <ROLLWAY_REVISION>, built by
  <ROLLWAY_BUILD>`. So `rollway --version` prints the family's line,
  the line of timber's binary
  (`timbers-binary-names-its-revision-and-its-build@0961172594e9`), and
  `binary::the_version_names_the_revision_and_the_build` holds it.
- `.github/workflows/release.yml`, the tree's one workflow, releases
  each landing in which git-cliff finds a new version: it writes the
  version with `set-version.sh`, commits it off main, tags that commit,
  builds the binaries from it and publishes a GitHub release. It made
  `v0.1.0` to `v0.2.2`. `check-versions.sh` (`root:versions`) holds the
  tree to `0.0.0`, and `check-release.sh` (`root:release`) holds the
  workflow to its steps. Both tasks are `check-fast` alone.
- `cliff.toml` holds the notes' template, millpond's, and a `[bump]`
  table, a `tag_pattern` and no output.
- timber's publish derives a version under the rule that
  `.config/timber.toml`'s `[version]` gives, or its given rule where the
  repository keeps no such file, and passes the bump settings to
  git-cliff itself. It renders a version's notes under the
  `cliff.toml` that the landed revision holds
  (`a-versions-notes-are-rendered-by-the-version-rules-tool@69f971311f1b`,
  `a-version-belongs-to-a-declared-component@599ce9146994`).
- The bolt `rollway-is-released-by-timbers-publish` holds two other
  open changes. `boom-gives-rollway-at-its-tags-version` takes the
  version out of the flake: its package gives no version and carries
  the flake's revision, and its delta of `release-version` replaces
  "The flake gives rollway at the tree's version".
  `rollways-flake-gives-its-plugin-beside-its-command` adds a Claude
  Code plugin whose manifest names no version.

## Goals / Non-Goals

**Goals:**

- No manifest of Rollway's tree names a version, and no script,
  workflow or task of the tree makes or tags one.
- The tree holds what timber's publish reads to name and note a
  version: Conventional Commits, which the commit-msg hook already
  holds, and `cliff.toml`.
- Rollway takes no release commit.

**Non-Goals:**

- The run of timber's publish on each landing of main. The proposal
  names what it holds and what it waits on.
- The flake, its package, its cases and `nix/moon.yml`. They are
  `boom-gives-rollway-at-its-tags-version`'s.
- The binary's line. It already names the revision and the build, and
  a test holds it.
- A version that Rollway reads at run time. Rollway has no resident and
  gives no hello, and
  `a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`
  binds boom, flume, sluice and weir, not Rollway.

## Decisions

### 1. Each manifest leaves its version out

`[workspace.package]` keeps `edition` and drops `version`. The
`[package]` of `rollway`, `rollway-rules` and `rollway-boomdrive` drops
`version.workspace = true`. Cargo has read a manifest with no version
as `0.0.0` since 1.75, and Rollway pins Rust 1.99.1.

`Cargo.lock` stays byte for byte. A probe in a scratch copy of the tree,
with the three manifests and the workspace naming no version, ran
`cargo metadata --locked --offline` in the devenv shell: it passed, and
the lock was left as it was, giving each crate `0.0.0`. No person and no
script writes that line, and nothing reads it as Rollway's version.
This departs from the letter of
`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`, which names `0.0.0`
in a tracked file as a break. The claim has a manifest leave its
version out "where its ecosystem allows it", and Cargo's lock format
holds a version for each package. millpond's, weir's and boom's changes
of this name read the claim the same way.

- Not taken: `0.0.0` kept in `[workspace.package]`. The claim names it
  as a break.
- Not taken: `Cargo.lock` left untracked. `--locked` builds and the
  flake's `cargoLock` need it.

### 2. The manifests change once the bolt holds the flake's change

Today's flake reads `Cargo.toml`'s version, so a tree whose manifests
name none fails `nix:typecheck`, which the gate runs for every
candidate that changes `Cargo.toml`. `boom-gives-rollway-at-its-tags-version`
has the flake read no version. So the task that takes the version out
of the manifests comes after every other task of the code. It first
takes the bolt in, where the bolt's `flake.nix` and `nix/` no longer
read `workspace.package`, with a merge whose subject is Conventional,
as the commit-msg hook asks. Where they still read it, the apply stage
stops short to the planner and names that change. boom's change of
this name takes the same course with its own flake's change.

- Not taken: this change edits the flake's read of the version. The
  sibling change rewrites those lines, and the two would collide.
- Not taken: the manifests left as they are until a later change. The
  brief's rule is that no file of the tree carries a version, and the
  bolt holds both halves.

### 3. The version line stays as it is

`build.rs`, `build/revision.rs`, `VERSION` in `src/main.rs` and its test
already give and hold the family's line, and none reads the manifests'
version. `release-version`'s "The binary names its revision" stays as
it is.

- Not taken: unit tests of clap's answer, as millpond's change adds.
  millpond had no test of its line, and Rollway's test already holds
  it.

### 4. Rollway's own workflow goes

`.github/workflows/release.yml` goes whole, and with it `.github/`,
which holds nothing else. `set-version.sh`, `check-versions.sh` and
`check-release.sh` go, and `moon.yml` loses the root's tasks `versions`
and `release`. The root keeps `changes`, `format` and `specs`.

- Not taken: the workflow kept until timber's publish runs. It writes a
  version into the tree and tags a commit off main, so each landing
  while it stays breaks
  `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac` and
  `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`.
- Not taken: the workflow rewritten to tag the landed commit with
  git-cliff's version. That makes Rollway's workflow a second tagger
  beside timber, which
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`
  gives the tag to, and the publish change would take it out again.
- Not taken: the run of timber's publish in this change, as sluice's
  change of this name runs it. It needs Rollway's registration with the
  drive, which ops makes, archives built by main's gate, which Rollway's
  gate does not build, and timber's signers for Rollway. Rollway is
  released as millpond is
  (`rollway-is-released-as-millpond-is@0196bde8ebd9`), and millpond's
  change of this name leaves the run to a later change.

### 5. `cliff.toml`: the notes, and no release commit

`cliff.toml` keeps its `[changelog]` and `[git]` tables: the body heads
each version and its date, then a group for each of breaking changes,
features, fixes, performance, refactors and documentation, in that
order. Each commit is a line of its scope, its subject and its link to
`https://github.com/boomdrivedev/rollway/commit/<id>`. It reads
conventional commits alone, skips a `chore`, and takes out each
`Co-Authored-By` trailer.

It drops the `[bump]` table and `tag_pattern`: timber's version rule
gives the bump, the initial version and the prefix, and a bump in
`cliff.toml` would be a second rule that timber does not read. It names
no `output`, so Rollway takes no release commit and keeps no changelog
file. Its opening comment says these three things and names
`a-versions-notes-are-rendered-by-the-version-rules-tool` and
`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`.

- Not taken: a release commit with `CHANGELOG.md`. Rollway keeps no
  changelog file, and each version would wait one more landing for its
  tag.
- Not taken: `cliff.toml` removed. timber's publish would render
  Rollway's notes in git-cliff's default form, with each landing's
  `chore` line, unlike the family's notes.

### 6. No check of the manifests or the workflows

No task searches the manifests or the tree for a version or a
workflow. A pattern of the code lives in code that is written right,
and no gate task checks it
(`a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`). The person
refused such checks on 2026-12-02, in the words that the claim quotes,
for every task, in the gate or not. So `root:versions` and
`root:release` go and are not written again, as weir's, millpond's and
boom's changes decide.

This departs from `openspec/config.yaml`'s rule that each scenario is
one a moon task proves. The builds of "The manifests" are
`rollway:typecheck`'s and `plugin:typecheck`'s. The scenarios on what
the tree holds, its workflows, its tasks and `cliff.toml`, are proved
by the commands that their tasks name, once, when the change is
applied. Boom wins where the repository and Boom disagree.

### 7. The words of the tree

- The README's "Installing" section says that a version of Rollway is
  the name that git-cliff gives a landing of main in timber's publish,
  which tags the landed commit; that no file of the tree carries a
  version; that `rollway --version` names the revision and the build;
  and that timber's publish does not run for Rollway yet, so `v0.2.2`,
  whose GitHub release holds its binaries, stays the newest release.
  Its example installs the flake at `v0.2.2`.
- `CLAUDE.md`'s "Releases" section says the same in two sentences,
  names `cliff.toml` as the template of the notes, and keeps its
  sentence on a git pin and its hash. Its check table's `check-fast`
  row drops "the files that carry the version and the release
  workflow".
- The comments of `Cargo.toml`, `cliff.toml`, `moon.yml` and
  `.moon/workspace.yml` name the claims they rest on
  (`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`), and
  none names `0.0.0`, `set-version.sh`, a release workflow or a release
  commit as Rollway's.

### 8. The specs

`release-version` loses the five requirements of the release that
Rollway's own workflow made. "The binary names its revision" and "Each
git crate is fetched by the hash its tree has" stay, and the flake's
requirements are `boom-gives-rollway-at-its-tags-version`'s. `versioning`
holds what the tree and its notes say of a version.

- Not taken: `release-version` retired, as millpond's change retires
  its own. Its other requirements still hold, and the sibling change
  adds two of the flake's to it.

## Risks / Trade-offs

- [`release-version`'s Purpose still says that a release is a tag on a
  release commit off main] → No delta carries a Purpose of a spec that
  exists, and `CLAUDE.md` lets no change edit a spec file directly. The
  sibling change leaves the same Purpose for the same reason. It stays
  until a change may rewrite it.
- [No landing of Rollway takes a version until timber's publish runs
  for it] → The proposal names the gap and the change it waits on.
  `v0.2.2` stays the newest release, and its tag and binaries stay.
- [The bolt does not yet hold the flake's change when the apply stage
  reaches the manifests] → The task comes last among the code, and the
  stage stops short to the planner, naming the change.
- [timber's given rule differs from Rollway's old `[bump]` table: a
  breaking change bumps the major version, and a landing with no
  feature or fix is a prerelease of the next patch] → Both are timber's
  given rule. A `[version]` table in `.config/timber.toml`, in the
  publish change, sets them for Rollway.
- [Both this change and the sibling change touch `release-version`] →
  Each removes requirements the other does not name, and each archives
  alone into the tree's specs. The second to archive applies its delta
  to the specs that the first wrote.

## Migration Plan

- The change lands with its bolt, after the flake's change. Nothing on
  a host moves: the binary's line is the same, and a host that runs
  `v0.2.2` keeps it.
- The rollback is a revert of the change.

## Claims

This design's own choices, decisions 1 to 8, are proposed to Boom as
one decision that binds Rollway,
`rollway-names-no-version-in-its-tree-and-takes-no-release-commit`.

This design relies on:

- `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`, with the
  departure that decision 1 names.
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`.
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`.
- `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`.
- `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`.
- `a-versions-notes-are-rendered-by-the-version-rules-tool@69f971311f1b`
  and `a-version-belongs-to-a-declared-component@599ce9146994`, for
  what timber reads of the tree.
- `timbers-binary-names-its-revision-and-its-build@0961172594e9` and
  `rollway-is-released-as-millpond-is@0196bde8ebd9`, for the line and
  for the release that Rollway follows.
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`, for no check
  of the manifests, with the departure from `openspec/config.yaml` that
  decision 6 names.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`, for the
  comments.
- `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406` and
  `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`,
  for what this change leaves out.
