# versioning Specification

## Purpose
What Rollway's tree and its notes say of Rollway's version: no manifest
names one, nothing in the tree makes or tags one, `cliff.toml` gives the
notes and names no output, and only git-cliff, in timber's publish,
names a version (no-file-of-a-tree-carries-a-version;
a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it).

## Requirements

### Requirement: No manifest names Rollway's version

`Cargo.toml`'s `[workspace.package]` and the `[package]` of `rollway`, `rollway-rules` and `rollway-boomdrive` SHALL name no version. `Cargo.lock` SHALL keep the `0.0.0` that cargo records for a crate whose manifest names none, which no person and no script writes and nothing reads as Rollway's version.

#### Scenario: The manifests

- **WHEN** cargo checks the crates on the tree, with the lock as the tree holds it
- **THEN** each crate builds, no manifest holds a `version` key, and `Cargo.lock` gives `rollway`, `rollway-rules` and `rollway-boomdrive` `0.0.0`, as cargo writes it

### Requirement: The tree makes no version and no tag

No script, workflow or task of the tree SHALL reckon a version, write one into a file, commit a release, tag, push a tag or make a GitHub release. A version of Rollway SHALL be the name that git-cliff gives a landing of main in timber's publish, and its tag SHALL be timber's, on the commit that main landed.

#### Scenario: The workflows, the scripts and the tasks

- **WHEN** the tree's workflows, scripts and moon tasks are read
- **THEN** none runs git-cliff, `git tag`, a push of `refs/tags/` or `gh release`, none names `set-version`, the tree holds no workflow, and the root project has no task `versions` and no task `release`

### Requirement: cliff.toml is the template of Rollway's notes

`cliff.toml` SHALL hold git-cliff's `[changelog]` and `[git]` tables: a group for each of breaking changes, features, fixes, performance, refactors and documentation, in that order, conventional commits alone, a `chore` skipped, each `Co-Authored-By` trailer taken out, and each commit's link to Rollway's repository. It SHALL hold no `[bump]` table and no `tag_pattern`.

#### Scenario: The notes of the unreleased commits

- **WHEN** git-cliff renders the tree's unreleased commits under `cliff.toml`
- **THEN** each line under a group names its commit's subject and its link `https://github.com/boomdrivedev/rollway/commit/<id>`, and no `chore` commit and no `Co-Authored-By` line is among them

#### Scenario: No rule of the version in the template

- **WHEN** `cliff.toml` is read
- **THEN** it holds no `[bump]` table and no `tag_pattern`

### Requirement: Rollway takes no release commit

`cliff.toml` SHALL name no output, so that timber's publish makes no release commit for Rollway, and the tree SHALL keep no changelog file.

#### Scenario: No output

- **WHEN** `cliff.toml` is read
- **THEN** its `[changelog]` names no `output`, and the tree holds no `CHANGELOG.md`
