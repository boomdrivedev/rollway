# Verify: rollway-is-versioned-by-timbers-publish

Verified at `431863c` on `change/rollway-is-versioned-by-timbers-publish`,
against `bolt/rollway-is-released-by-timbers-publish`, on 2026-12-12.

Verdict: the checks pass and the work meets every requirement and
scenario of the change's specs. The change is ready to archive.

## Checks

`sluice exec bolt/rollway-is-released-by-timbers-publish`, run once with
no command: **passed, 12 tasks**, recorded under their keys for
`431863c`.

| project | tasks |
|---|---|
| `rollway` | format, lint, typecheck |
| `rules` | format, lint, typecheck |
| `plugin` | format, lint, typecheck |
| `nix` | lint, typecheck |
| `root` | format |

## OpenSpec

- `openspec instructions apply --change rollway-is-versioned-by-timbers-publish --json`:
  state `all_done`, 6 of 6 tasks complete.
- `openspec validate rollway-is-versioned-by-timbers-publish --strict`:
  `Change 'rollway-is-versioned-by-timbers-publish' is valid`.

## Tasks

Each task's own check, run again on the head:

| task | check | result |
|---|---|---|
| 1.1 | `git ls-files .github` | nothing |
| 1.1 | `git ls-files '*.sh'` | `check-changes.sh`, `crates/rules/build-wasm.sh`, `crates/rules/test-wasm.sh`, `nix/check.sh` |
| 1.1 | grep of `moon.yml`, `.moon`, `*.sh` for git-cliff, tags, releases, the writer and its checks | nothing |
| 1.1 | root's moon tasks | `changes format specs` |
| 2.1 | grep of `cliff.toml` for `[bump]`, `tag_pattern`, `output` | nothing |
| 2.1 | `git ls-files CHANGELOG.md` | nothing |
| 2.1 | `git-cliff --config cliff.toml --unreleased` | `## Unreleased`, then 60 lines under Breaking changes, Features, Refactors and Documentation; each line ends in its link `https://github.com/boomdrivedev/rollway/commit/<id>`; no `chore` line and no `Co-Authored-By` line |
| 3.1 | `git grep -n workspace.package -- flake.nix nix` | nothing |
| 3.2 | grep of the four manifests for `^version` | nothing |
| 3.2 | `Cargo.lock` against the bolt | no difference |
| 3.2 | `rollway:typecheck`, `plugin:typecheck`, `nix:typecheck` | passed, in the sluice run |
| 4.1 | grep of `README.md` for the old release's words | nothing; `rollway/v0.2.2` on the example's line (34) |
| 4.2 | grep of `CLAUDE.md` for the old release's words | nothing; the sentence on a git pin and `git-crates.nix` kept (line 104) |

## Specs

### versioning (added)

- **No manifest names Rollway's version.** `Cargo.toml`'s
  `[workspace.package]` holds `edition` alone, with its comment naming
  `no-file-of-a-tree-carries-a-version`. `crates/rollway`,
  `crates/rules` and `plugins/boomdrive` hold no `version` key.
  Scenario "The manifests": the crates check in the sluice run, and
  `Cargo.lock` gives `rollway`, `rollway-rules` and `rollway-boomdrive`
  `0.0.0`, unchanged from the bolt. Met.
- **The tree makes no version and no tag.** The tree holds no workflow:
  no `.github`, and no other CI file. A grep of the whole tree, outside
  `openspec/`, for `set-version`, `check-versions`, `check-release`,
  `release.yml`, `gh release`, `git tag` and `refs/tags/` finds nothing.
  The root project's tasks are `changes`, `format` and `specs`.
  Scenario "The workflows, the scripts and the tasks": met.
- **cliff.toml is the template of Rollway's notes.** `[changelog]` and
  `[git]` stay. The groups are breaking changes, features, fixes,
  performance, refactors and documentation, ordered by their HTML
  comments. `conventional_commits` and `filter_unconventional` are on,
  `chore` and every other commit are skipped, the `Co-Authored-By`
  preprocessor takes each trailer out, and each line links to
  `boomdrivedev/rollway`. Scenario "The notes of the unreleased commits":
  the render above. Scenario "No rule of the version in the template":
  no `[bump]` and no `tag_pattern`. Met.
- **Rollway takes no release commit.** `[changelog]` names no `output`,
  and the tree holds no `CHANGELOG.md`. Scenario "No output": met.

### release-version (modified)

The five requirements that the delta removes are each gone from the
work. `main's tree names no release` and `One writer writes a release's
version, all or none`: `set-version.sh`, `check-versions.sh` and
`root:versions` are removed. `A landing with a new version is released`,
`A release's tag names a release commit off main` and `A release's
binaries run with no Nix`: `.github/workflows/release.yml`,
`check-release.sh` and `root:release` are removed. The requirements that
stay ("The binary names its revision", "Each git crate is fetched by the
hash its tree has", and the flake's two) are untouched: the change
touches no `build.rs`, no source and no file of `nix/`.

## Design

Each decision holds in the work: 1, the manifests leave the version out
and the lock stays; 2, the bolt's flake was taken in before the manifests
changed (`bdc46cb`), and the flake reads no `workspace.package`; 3, the
version line of `rollway --version` and `build.rs` are untouched; 4, the
workflow, its scripts and their tasks are gone; 5, `cliff.toml` as above;
6, no task checks the manifests or the workflows in their place; 7, the
README, `CLAUDE.md`, `Cargo.toml`, `cliff.toml`, `moon.yml` and
`.moon/workspace.yml` say how Rollway is versioned now; 8, the specs as
above.

## Note

`release-version`'s Purpose still describes a release as a tag on a
release commit off main. An OpenSpec delta carries requirements, not a
Purpose, so the archive leaves it as it is. It binds nothing, and a later
change to `release-version`, such as the one that runs timber's publish
for Rollway, rewrites it.
