# Design

## Context

See proposal.md for why. Since `rollway-is-versioned-by-timbers-publish`,
no manifest of Rollway's names a version, `Cargo.lock` keeps cargo's
`0.0.0`, `rollway --version` names the revision and the build, and the
tree holds no workflow, script or task that makes a version, a tag or a
release. `cliff.toml` holds the template of Rollway's notes, and no bump
and no tag pattern. Rollway's flake gives `rollway` and
`rollway-claude-plugin` from one revision, and no package of it names a
version.

timber's policy profile alone reads `.config/timber.toml`, at a landed
revision of the branch that it governs
(`the-policy-is-read-from-a-landed-revision@eb34397cb996`). It answers
the repository's declarations: each `[[component]]` with its `name`,
`outputs`, `paths` and `prefix`, each output's projection and build
task, and the rule `[version]`
(`a-version-belongs-to-a-declared-component@599ce9146994`). A version is
derived for one component, over the commits since its last release tag
that touch its paths, against the tags that carry its prefix and that
the landed revision reaches. timber matches each path as a glob whose
`*` matches `/` too (`paths_hold` in timber's `timber-core`). With no
`[[component]]`, the tree is one component, `repository`, over `**`, and
`[version]` gives each key its default: both bump settings `true`.

The other tools of the family declare themselves the same way. crew
packs no output: a host takes crew through its flake at the version's
tag, so a version is a name and a tag. flume does the same, its paths
the inputs of its package's build
(`flume-is-one-timber-component-over-what-its-package-is-built-from@a0deb3a51559`,
proposed), and boom does the same, its paths what its flake builds from
(`boom-is-one-timber-component-over-what-a-host-takes-at-its-tag@b7a6b8e49366`,
proposed). boom holds its policy with a case of its `nix:test`, and
Rollway's `nix/tests` is boom's, for Rollway's flake.

A host takes Rollway through its flake at a release tag
(`rollway-is-released-as-millpond-is@0196bde8ebd9`), and its Claude Code
plugin from the same flake at the same tag
(`plugins-come-from-the-tools-flake@78305fd0bae0`). Rollway's flake
builds from `self`, the whole tree, and reads:

- `.prototools`, for the Rust release, and `flake.lock`;
- `nix/packages/rollway.nix`, `nix/packages/claude-plugin.nix` and
  `nix/packages/git-crates.nix`, the hash of each git crate;
- `Cargo.toml`, `Cargo.lock` and every member of the workspace, which
  cargo reads to build `-p rollway`: `crates/rollway`, `crates/rules`
  and `plugins/boomdrive`;
- `plugins/claude-code`, which `rollway-claude-plugin` copies whole.

`plugins/boomdrive` is Rollway's Boomdrive plugin, the package of the
kind `rollway/plan`, which flume reads from the plugin's `kinds` folder.
No build reads `schema/`: `crates/rollway/src/events` is the Rust that
weir generates from it, and `rollway:schema-generated` holds the two
alike. Rollway itself never runs in a repository's CI
(`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7616574a9089`):
main's job runs timber, which reads Rollway's policy and history.

Rollway's tags run from `v0.1.0` to `v0.2.2`. Each names a commit
`chore(release): v<x.y.z>` that Rollway's old workflow made off `main`,
and that writes the version into `Cargo.toml` and `Cargo.lock`. `main`
reaches none of them. `v0.2.2` names `62b3b95`, whose one parent is
`main` at `a54d6c0`, which `HEAD` holds.

The claims that bind this change:

- `no-file-of-a-tree-carries-a-version@18dd08b92756`
- `the-policy-is-read-from-a-landed-revision@eb34397cb996`
- `mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`
- `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`, for
  decision 5
- `a-version-belongs-to-a-declared-component@599ce9146994`
- `rollway-is-released-as-millpond-is@0196bde8ebd9`
- `rollway-names-no-version-in-its-tree-and-takes-no-release-commit@107ab92701b3`,
  proposed
- `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7616574a9089`
- `plugins-come-from-the-tools-flake@78305fd0bae0`
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`, for
  decisions 5 and 6
- `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`,
  for decision 6
- `no-task-reads-markdown@a25dda6425d7`, for decision 6
- `each-tracked-file-has-a-formatter@7bd720a7a6c1`: taplo claims the new
  TOML file, and nixfmt and deadnix the new Nix file
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`

## Goals / Non-Goals

**Goals:**

- timber's publish names, tags and records each version of Rollway from
  a policy that the tree declares, and from nothing a publisher
  supplies.
- A landing makes a version of Rollway where it changes what a host
  takes at Rollway's tag, and no other landing makes one.
- The first version that timber names counts on from `v0.2.2`, under
  the bump that each version before it took.

**Non-Goals:**

- The signer of main's job, `[signers.main]`, and `[acceptance]`. The
  signer is the workflow identity of the job that runs `timber publish`
  and `timber follow` by timber's own action
  (`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`).
  That job's change writes the job and names its identity.
- An installation, such as a GitHub release that follows a channel, and
  any channel's policy.
- Archives of Rollway for a host outside Nix, and the moon tasks and the
  pool that would build them.
- A change to what the flake builds.

## Decisions

### 1. One component, `rollway`, that packs no output

`.config/timber.toml` declares one `[[component]]`, named `rollway`,
with `outputs = []`, and no `projections` and no `[build.outputs]`. A
version of Rollway is a name and a tag, as a version of crew, flume and
boom is. A host takes the tagged tree through Rollway's flake, which
builds `rollway` and its plugin at the tag.

No gate of Rollway's builds anything: `.config/sluice.toml` requires
`#check-static` alone, by the person's ruling of 2026-12-03 that no
cargo, nix or site build runs in any gate. Main's publish job runs no
step of a build
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`), and
a publish takes each output from the cache entry that a passing verdict
names. So an archive needs a build task on its own system and a signer
of its verdict, and Rollway has neither. A version after `v0.2.2`
carries no binary. A later policy can add archives, and the versions
keep their names.

- Not taken: three archives, `rollway-<system>.tar.gz`, packed as
  `file`, as the old workflow's GitHub releases held them. Each needs a
  moon task that builds it on its own system and a verdict of that task
  signed by a pool on that system, and Rollway has neither.
- Not taken: no `[[component]]`. timber would take the whole tree as
  `repository`, so a landing of the specs or the README alone would
  make a version, and a breaking change would make Rollway 1.0.0.

### 2. The paths are what the flake builds from and what a host takes at the tag

```toml
paths = [
  ".prototools",
  "Cargo.lock",
  "Cargo.toml",
  "crates/**",
  "flake.lock",
  "flake.nix",
  "nix/**",
  "plugins/**",
]
```

These are what Rollway's flake reads, from the list in Context. So each
landing that changes what a version of Rollway is made from, or what a
host takes at its tag, moves the version, and no other landing makes
one. A path names a folder whole where the flake reads a folder: a file
that the flake comes to read in it, such as a new package under `nix/`
or a new crate under `crates/`, is held with no change to the policy.

The paths leave out:

- `schema/**`. No build reads it. A change of the store's events
  changes the Rust that weir generates under `crates/rollway/src/events`
  too, and `crates/**` holds that.
- `rust-toolchain.toml`, `devenv.nix`, `devenv.lock` and `devenv.yaml`.
  They give the shell its tools. The flake takes its Rust release from
  `.prototools`.
- The specs, the docs, the moon configuration, the checks' scripts at
  the root, `cliff.toml`, the policy itself, the other files of
  `.config/`, `deny.toml`, `treefmt.nix`, `biome.json`, `.versionrc`,
  the licenses and the pages at the root.

- Not taken: `nix/packages/**`, `plugins/claude-code/**` and
  `plugins/boomdrive/**` in place of `nix/**` and `plugins/**`. A
  landing of the flake's cases or of a plugin's check script alone would
  make no version. But a file that the flake comes to read elsewhere
  under `nix/` or `plugins/` would fall outside the component, and no
  host would take the change. A version that changes nothing a host
  runs costs a prerelease, which waits for the next release. boom and
  flume name `nix/**` and `plugins/**` too.
- Not taken: `schema/**` among the paths. A landing of the schema's
  examples or its words alone would make a version of Rollway that
  changes nothing a host runs.

### 3. The prefix is `v`

`prefix = "v"`, as each of Rollway's tags from `v0.1.0` has been, and as
the old `tag_pattern` read them. timber's derivation then finds `v0.2.2`
among the tags that carry the prefix and that `main` reaches, once
decision 5 holds.

### 4. The bump is the one that `cliff.toml`'s `[bump]` gave

```toml
[version]
features_always_bump_minor = true
breaking_always_bump_major = false
```

A feature bumps the minor version, and a breaking change bumps the minor
version while the major version is 0, as `cliff.toml`'s `[bump]` gave
each version up to `v0.2.2`. The table gives no `initial`: the component
has a release tag, and timber's given `0.1.0` is the old `initial_tag`
anyway. It gives no `prerelease`, so a prerelease is timber's given
`pre`. It gives no `prefix`, which only the one component of a policy
with no `[[component]]` takes.

- Not taken: timber's given rule. A breaking change would make Rollway
  1.0.0, which no one has decided.

### 5. `main` reaches `v0.2.2` by a merge that keeps the tree

The branch merges `v0.2.2`'s release commit by git's `ours` strategy:
`git merge --no-ff -s ours "v0.2.2^{commit}"`. The merge's tree is its
first parent's, so it writes no version into the tree
(`no-file-of-a-tree-carries-a-version@18dd08b92756`). Once it lands,
`main` reaches `v0.2.2`, and timber's first publish of Rollway counts
from it. No tag moves and no tag is made again: from that publish on,
each version's tag names a commit that main landed
(`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`, which
keeps the tags of a tool's older releases). `v0.1.0` to `v0.2.1` stay
where they are, off older mains, and neither `v0.2.2` nor `main` reaches
them. timber takes `v0.2.2` as the last release.

The merge is a commit of this change, and its check is git's own: after
it, `git merge-base --is-ancestor` finds `62b3b95` in `HEAD`'s history,
`git diff` finds no change from its first parent, and
`git describe --tags --abbrev=0 --match 'v*'` names `v0.2.2`.

- Not taken: a tag `v0.2.2` moved, or made again, onto a commit of
  `main`. A tag that a consumer pins never moves.
- Not taken: the policy's `initial` as `0.2.3`. It writes a version
  into a file of the tree, which
  `no-file-of-a-tree-carries-a-version@18dd08b92756` refuses. And timber
  would still find no tag that `main` reaches, so the first version's
  notes would hold each commit since the tree began.
- Not taken: a check of the history in a moon task, as flume's
  `root:release` holds its own. The merge is made once, and `main`
  keeps it for good. A script that checks it is more code to keep, which
  `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a` refuses, and
  the version's check of the history is timber's.

### 6. A case of `nix:test` holds the policy

`nix/tests/policy.nix` reads `../../.config/timber.toml` with
`builtins.fromTOML`, as boom's change gives boom's own. One function,
`findings policy`, gives a line for each break of the three requirements
that this change adds to `versioning`, each naming its table or its key
and, for a path, the file:

- one `[[component]]`, `name = "rollway"`, `outputs = []`, no
  `projections`, `prefix = "v"`, and no `[build.outputs]`;
- each file of the list of what a version is made from under a path, and
  no file of the list of what no host takes under one, each list as the
  spec's scenarios give it;
- `[version]` with the two bump settings.

A glob becomes a regular expression for `builtins.match`: each character
of the pattern escaped, `*` and `**` read as `.*`, and `?` as `.`,
since timber's `*` matches `/` too. The cases are `findings` of the
tree's policy, which must be empty, and of a copy of the policy for each
break of the spec's scenarios, which must name that break.
`nix/tests/default.nix` adds `./policy.nix` to `test`, and `nix/moon.yml`
adds `/.config/timber.toml` to `test`'s inputs, so the task's key
changes with the file that its cases read
(`a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`).
Each case gives `nix: <case>: <what>`, as the other cases do. It reads
the file in the worktree, not at a landed revision: it is not timber,
and it reads no policy for a publish. It reads no Markdown: a name such
as `SKILL.md` is a string that it matches, never a file that it opens
(`no-task-reads-markdown@a25dda6425d7`).

The case holds what the policy declares: which landings make a version
of Rollway, under which name and which bump. It checks no pattern of the
code, so `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a` does
not rule it out, and it runs in `check-fast`, not in a gate. Rollway's
specs ask a moon task to prove each scenario.

- Not taken: `root:release`, a shell script, as flume's is. Rollway
  removed its `root:versions` and `root:release` in
  `rollway-is-versioned-by-timbers-publish`, nix reads TOML with no
  other tool, and the flake's cases are where Rollway holds what its
  flake gives.
- Not taken: the files read from `git ls-files`. The cases run with no
  store and no program, so they take the lists that the spec gives.
- Not taken: the files read from the flake's inputs. The flake builds
  from `self`, the whole tree, so nix cannot tell which files it reads.

### 7. The words of the tree name the policy

- `cliff.toml`'s opening comment says that timber's policy,
  `.config/timber.toml`, gives the bump and the prefix of the tag, so
  this file names neither.
- `flake.nix`'s opening comment says that the binaries of `v0.1.0` to
  `v0.2.2` were cargo's, on their GitHub releases, and that a version
  after `v0.2.2` carries no binary: a host takes `rollway` from the
  flake at the tag.
- The README's Installing section says that a landing makes a version
  of Rollway where it changes what Rollway's flake builds, or the
  plugins that a host takes at the tag, as `.config/timber.toml`
  declares, and that a version after `v0.2.2` carries no binary and is
  installed from the flake at its tag.
- `CLAUDE.md`'s Releases section says that `.config/timber.toml`
  declares Rollway to timber as one component of no output, with the
  paths that version it, the prefix `v` and its bump, naming
  `a-version-belongs-to-a-declared-component`. Its `check-fast` row says
  that the flake's test holds timber's policy for Rollway.
- The policy's comments say what each table declares and why, naming
  the claims by name, in the form of crew's, flume's and sluice's, and
  say that the signer, the acceptance and the installations come with
  main's job.

### 8. The claim

Decisions 1 to 6 are proposed to Boom as one decision that binds
Rollway,
`rollway-is-one-timber-component-over-what-its-flake-builds-from@3009ca045614`,
with this design as its origin. It waits for the person's accept.

## Risks / Trade-offs

- [A landing of the crates' tests, the flake's cases or a plugin's check
  script alone makes a version, though nothing a host runs changes] →
  It is a prerelease unless its commits are a feature or a fix, and a
  prerelease waits for the next release. boom and flume take the same
  cost.
- [The flake comes to read a file outside the paths, such as a new file
  at the root] → The change that makes the flake read it adds it to the
  paths and to the case's list of what a version is made from. A folder
  that the flake reads is named whole, so a new file in it needs nothing.
- [The policy names no signer until main's job lands] → Nothing runs
  `timber publish` for Rollway before that job. The job's change adds
  `[signers.main]` and `[acceptance]`.
- [No version after `v0.2.2` carries a binary] → A host takes Rollway
  through its flake at the tag, as the README says.
- [The case reads the worktree's policy, which a submission can change
  with the case] → The case holds the spec, and the spec changes only
  through a change. timber reads the policy at a landed revision alone.
- [The merge brings `62b3b95` into `main`'s history, whose own tree
  names `0.2.2` in `Cargo.toml`] → The merge takes none of that tree.
  `git log` shows the commit, as it shows each commit that a merge took
  in, and no file of `main`'s tree changes.

## Migration Plan

The policy binds only once it lands on `main`, and timber reads it from
there. The first landing on `main` after main's job exists is the first
that timber publishes, at the version that the commits since `v0.2.2`
that touch the component's paths call for. To roll back the policy, a
change removes `.config/timber.toml` and its case. The merge stays: it
changed no file.
