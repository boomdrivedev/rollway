# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. Every command runs from the place's root. Each
comment that this change writes says its point or names the claims it
rests on, by the names design.md gives.

## 1. The history

- [x] 1.1 Before any other file of this change is written, with the
  worktree clean, the branch reaches `v0.2.2` by the merge of design
  decision 5, `git merge --no-ff -s ours "v0.2.2^{commit}"`, with the
  subject `chore(merge): main reaches v0.2.2, its newest release tag`
  and a body that says that `v0.2.2`'s tag names the release commit
  `62b3b95`, off `main`, whose parent is `main` at `a54d6c0`, which
  `HEAD` holds; that the merge by git's `ours` strategy keeps the tree
  as it was and writes no version into it, naming
  `no-file-of-a-tree-carries-a-version@18dd08b92756`; that timber's
  first publish of Rollway counts from `v0.2.2`; and that no tag is
  moved or made again, naming
  `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`. True
  when, right after the merge,
  `git merge-base --is-ancestor 62b3b95fad0d36140b7497da0a0e790dd2c5946d HEAD`
  passes, `git diff --quiet HEAD^1 HEAD` passes and
  `git describe --tags --abbrev=0 --match 'v*' HEAD` prints `v0.2.2`.

## 2. timber's policy for Rollway and its case

- [x] 2.1 `.config/timber.toml` declares what design decisions 1 to 4
  give: one `[[component]]`, `name = "rollway"`, `outputs = []`, the
  eight paths of decision 2 in that order and `prefix = "v"`, with no
  `projections`, no `[build.outputs]` and no top-level `outputs`; and
  `[version]` with `features_always_bump_minor = true` and
  `breaking_always_bump_major = false` and no other key. Its opening
  comment says that timber reads it at a landed revision of `main`, that
  timber's publish names, tags and records each version of Rollway from
  it and nothing of the tree does, and that main's job publishes each
  landing and then follows it, naming
  `the-policy-is-read-from-a-landed-revision`,
  `no-file-of-a-tree-carries-a-version`,
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`
  and `mains-ci-job-runs-timber-follow-after-its-publish`. The comment
  above `[[component]]` says why it packs no output, why its paths are
  those and why its prefix is `v`, naming
  `rollway-is-released-as-millpond-is`,
  `plugins-come-from-the-tools-flake` and
  `a-version-belongs-to-a-declared-component`; the comment above
  `[version]` says what the bump is and that `cliff.toml`'s `[bump]`
  gave it up to `v0.2.2`; and a last comment says that the signer, the
  acceptance and the installations come with main's job, and that until
  it lands nothing publishes Rollway. True when
  `devenv shell -- treefmt --ci .config/timber.toml` passes.
- [x] 2.2 A new `nix/tests/policy.nix` holds the spec `versioning`'s
  requirements "timber's policy declares Rollway as one component of no
  output", "The component's paths are what a host takes of Rollway at
  its tag" and "timber's policy gives Rollway's bump", as design
  decision 6 says. It takes `t`, as `nix/tests/packages.nix` does, and
  reads `../../.config/timber.toml` with `builtins.fromTOML`; its
  function `findings policy` gives one line for each break, naming the
  table or the key and, for a path, the file; its two lists of files are
  the spec's scenarios' "The files that a version is made from" and "The
  files that no host takes"; it matches a path as timber does, each
  character escaped for `builtins.match`, `*` and `**` read as `.*` and
  `?` as `.`. Its cases are `findings` of the tree's policy, which
  reports each line it gives, and one case for each break that the
  spec's scenarios "A policy that is not one component of no output",
  "Paths that leave out what a version is made from" and "Another bump"
  name, each `findings` of a copy of the tree's policy with that break,
  which reports a line where `findings` names no line of the break's
  table, key or file. Its opening comment says what it holds and names
  `a-version-belongs-to-a-declared-component` and
  `the-policy-is-read-from-a-landed-revision` (it reads the worktree's
  file and is no publish). `nix/tests/default.nix` adds `./policy.nix`
  to `test`, and its opening comment says that the cases read timber's
  policy too. `nix/moon.yml` adds `/.config/timber.toml` to `test`'s
  inputs, its comment saying that the cases read timber's policy for
  Rollway (`a-test-tasks-key-changes-only-with-what-its-tests-read`).
  True when `devenv shell -- moon run nix:test` passes,
  `devenv shell -- moon run nix:lint` passes and
  `devenv shell -- treefmt --ci nix/tests/policy.nix nix/tests/default.nix nix/moon.yml`
  passes.

## 3. The words of the tree

- [ ] 3.1 `cliff.toml`'s opening comment says that timber's policy,
  `.config/timber.toml`, gives the bump and the prefix of the tag, so
  this file names neither, and keeps the rest of what it says (design
  decision 7). True when `devenv shell -- treefmt --ci cliff.toml`
  passes and `git grep -nF '.config/timber.toml' -- cliff.toml` prints a
  line.
- [ ] 3.2 `flake.nix`'s opening comment says that the binaries of
  `v0.1.0` to `v0.2.2` were cargo's, on their GitHub releases, and that
  a version after `v0.2.2` carries no binary, so a host takes `rollway`
  from the flake at the tag, as `.config/timber.toml` declares, and
  keeps the rest of what it says (design decision 7). True when
  `devenv shell -- treefmt --ci flake.nix` passes and
  `git grep -nF 'v0.2.2' -- flake.nix` prints a line.
- [ ] 3.3 The README's Installing section says that a landing makes a
  version of Rollway where it changes what Rollway's flake builds, or
  the plugins that a host takes at the tag, as `.config/timber.toml`
  declares, and that a version after `v0.2.2` carries no binary and a
  machine installs it from the flake at its tag (design decision 7).
  True when `git grep -nF '.config/timber.toml' -- README.md` prints a
  line of the Installing section.
- [ ] 3.4 `CLAUDE.md`'s Releases section says that `.config/timber.toml`
  declares Rollway to timber as one component of no output, with the
  paths that version it, the prefix `v` and its bump, naming
  `a-version-belongs-to-a-declared-component`. Its `check-fast` row says
  that the flake's test holds timber's policy for Rollway (design
  decision 7). True when
  `git grep -nF '.config/timber.toml' -- CLAUDE.md` prints the
  section's line and `git grep -nF "timber's policy for Rollway" -- CLAUDE.md`
  prints the row.
