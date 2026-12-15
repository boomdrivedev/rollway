## ADDED Requirements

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
