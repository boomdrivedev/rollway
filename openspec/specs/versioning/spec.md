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

### Requirement: timber's policy declares Rollway as one component of no output

`.config/timber.toml` SHALL declare one `[[component]]`, named `rollway`, with no output, no projection and the prefix `v`, and SHALL declare no `[build.outputs]`, so that a version of Rollway is a name and a tag on the commit that main landed. A case of `nix:test` SHALL hold the policy to this, with a line that names the table or the key for each break (`a-version-belongs-to-a-declared-component@599ce9146994`).

#### Scenario: The component as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml` as TOML
- **THEN** it finds one `[[component]]`, `rollway`, with `outputs = []`, no `projections` and `prefix = "v"`, and no `[build.outputs]`, and the case reports nothing

#### Scenario: A policy that is not one component of no output

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[[component]]`, one with a second `[[component]]`, the component named `cli`, `outputs = ["rollway.tar.gz"]`, `prefix = "rollway-v"`, and a `[build.outputs]` table
- **THEN** it reports a line for each, naming `[[component]]` with the component's name and the key, or naming `[build.outputs]`

### Requirement: The component's paths are what a host takes of Rollway at its tag

The paths of the component `rollway` SHALL hold each file that Rollway's flake builds `rollway` and its Claude Code plugin from, with the Boomdrive plugin's crate and its kind, and SHALL hold no file of the specs, the store's schema, the docs or the shell's tools, and neither `cliff.toml` nor the policy. A path matches as timber matches it, `*` matching `/` too. A case of `nix:test` SHALL report each file that falls on the wrong side.

#### Scenario: The files that a version is made from

- **WHEN** `nix:test` matches `flake.nix`, `flake.lock`, `nix/packages/rollway.nix`, `nix/packages/claude-plugin.nix`, `nix/packages/git-crates.nix`, `Cargo.toml`, `Cargo.lock`, `.prototools`, `crates/rollway/src/main.rs`, `crates/rollway/build.rs`, `crates/rollway/src/events/v1.rs`, `crates/rules/src/lib.rs`, `plugins/boomdrive/Cargo.toml`, `plugins/boomdrive/kinds/plan@1/kind.toml`, `plugins/claude-code/.claude-plugin/plugin.json` and `plugins/claude-code/skills/using-rollway/SKILL.md` against the paths of the tree's policy
- **THEN** each lies under a path, and the case reports nothing

#### Scenario: The files that no host takes

- **WHEN** `nix:test` matches `README.md`, `CLAUDE.md`, `AGENTS.md`, `openspec/config.yaml`, `schema/v1/UnitAdded.schema.json`, `cliff.toml`, `.config/timber.toml`, `.config/sluice.toml`, `devenv.nix`, `rust-toolchain.toml`, `moon.yml`, `treefmt.nix` and `deny.toml` against the paths of the tree's policy
- **THEN** none lies under a path, and the case reports nothing

#### Scenario: Paths that leave out what a version is made from

- **WHEN** the case reads, each in place of the tree's policy, the component's paths with `crates/**` left out, with `nix/**` left out, with `plugins/**` left out, and with `"**"` added
- **THEN** it reports a line for each, naming the file that lies under no path, or the file that lies under one

### Requirement: timber's policy gives Rollway's bump

`.config/timber.toml`'s `[version]` SHALL give `features_always_bump_minor = true` and `breaking_always_bump_major = false`, the bump that `cliff.toml`'s `[bump]` gave each version up to `v0.2.2`: a feature bumps the minor version, and a breaking change bumps the minor version while the major version is 0. A case of `nix:test` SHALL report each key that the table does not give so.

#### Scenario: The bump as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml`
- **THEN** its `[version]` gives both keys as this requirement says, and the case reports nothing

#### Scenario: Another bump

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[version]`, one with `breaking_always_bump_major = true`, and one with `features_always_bump_minor = false`
- **THEN** it reports a line for each, naming `[version]` and the key
