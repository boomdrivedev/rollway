# Proposal

## Why

git-cliff, in timber's publish, names and tags each version of Rollway
(`no-file-of-a-tree-carries-a-version@18dd08b92756`). timber reads what
it releases from `.config/timber.toml` at a landed revision
(`the-policy-is-read-from-a-landed-revision@eb34397cb996`), and
Rollway's tree holds no such file. So timber takes the whole tree as one
component under its given rule: a landing of the specs alone makes a
version, and a breaking change makes Rollway 1.0.0. And `main` reaches
none of Rollway's tags, which name release commits off `main`, so
timber's first publish would claim `v0.1.0` again. Main's job that runs
`timber publish` and then `timber follow`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`) needs
the policy and the history first.

## What Changes

- **`.config/timber.toml` declares Rollway as one component.** Its name
  is `rollway`. It packs no output: a host takes Rollway through its
  flake at the version's tag, so a version is a name and a tag. Its
  paths are what Rollway's flake builds `rollway` and
  `rollway-claude-plugin` from, with the Boomdrive plugin's crate and
  its kind. Its prefix is `v`, as each tag of Rollway's has been.
- **The policy gives Rollway's bump.** Its `[version]` gives the bump
  that `cliff.toml`'s `[bump]` gave each version up to `v0.2.2`: a
  feature bumps the minor version, and a breaking change bumps the minor
  version while the major version is 0.
- **`main` reaches `v0.2.2`.** A merge of `v0.2.2`'s release commit, by
  git's `ours` strategy, keeps the tree as it is and writes no version
  into it. So timber's first publish of Rollway counts from `v0.2.2`,
  and no tag moves.
- **A case of `nix:test` holds the policy.** It reads
  `.config/timber.toml` as TOML and fails, naming the table or the key,
  where the policy is not one component `rollway` of no output with the
  prefix `v` and that bump, where a file that the flake builds from lies
  under no path, or where a file that no host takes lies under one.
- **The words of the tree name the policy.** `cliff.toml`'s opening
  comment, the README's Installing section and `CLAUDE.md`'s Releases
  section and its `check-fast` row say that `.config/timber.toml`
  declares what timber releases of Rollway.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `versioning`: timber's policy declares Rollway as one component of no
  output, with the paths that version it, its prefix and its bump, and a
  case of `nix:test` holds the policy to them.

## Impact

- Files: a new `.config/timber.toml`; a new `nix/tests/policy.nix`, run
  by `nix/tests/default.nix`'s `test`, and `/.config/timber.toml` among
  `nix:test`'s inputs in `nix/moon.yml`; `cliff.toml`'s comment;
  `README.md`; `CLAUDE.md`.
- History: one merge commit, whose second parent is `v0.2.2`'s release
  commit, `62b3b95`. Its tree is the tree before it.
- Other repositories: none. A host takes Rollway through its flake at a
  tag, as before. timber reads the policy once it lands on `main`.
- Out of scope: the signer of main's job, the claims that accept a
  version, any channel's policy and any installation, such as a GitHub
  release that follows a channel. They come with the job that runs
  timber's publish through timber's action. Until that job runs, nothing
  publishes Rollway, and `v0.2.2` stays Rollway's newest release.
