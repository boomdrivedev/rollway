## MODIFIED Requirements

### Requirement: The component's paths are what a host takes of Rollway at its tag

The paths of the component `rollway` SHALL hold each file that Rollway's flake builds `rollway` and its Claude Code plugin from, with the Boomdrive plugin's crate and its kind, and SHALL hold no file of the specs, the store's schema, the docs or the shell's tools, and neither `cliff.toml` nor the policy. A path matches as timber matches it, `*` matching `/` too. A case of `nix:test` SHALL report each file that falls on the wrong side.

#### Scenario: The files that a version is made from

- **WHEN** `nix:test` matches `flake.nix`, `flake.lock`, `nix/packages/rollway.nix`, `nix/packages/claude-plugin.nix`, `nix/packages/git-crates.nix`, `Cargo.toml`, `Cargo.lock`, `.prototools`, `crates/rollway/src/main.rs`, `crates/rollway/build.rs`, `crates/rules/src/events/v1.rs`, `crates/rules/src/lib.rs`, `plugins/boomdrive/Cargo.toml`, `plugins/boomdrive/kinds/plan@1/kind.toml`, `plugins/claude-code/.claude-plugin/plugin.json` and `plugins/claude-code/skills/using-rollway/SKILL.md` against the paths of the tree's policy
- **THEN** each lies under a path, and the case reports nothing

#### Scenario: The files that no host takes

- **WHEN** `nix:test` matches `README.md`, `CLAUDE.md`, `AGENTS.md`, `openspec/config.yaml`, `schema/v1/UnitAdded.schema.json`, `cliff.toml`, `.config/timber.toml`, `.config/sluice.toml`, `devenv.nix`, `rust-toolchain.toml`, `moon.yml`, `treefmt.nix` and `deny.toml` against the paths of the tree's policy
- **THEN** none lies under a path, and the case reports nothing

#### Scenario: Paths that leave out what a version is made from

- **WHEN** the case reads, each in place of the tree's policy, the component's paths with `crates/**` left out, with `nix/**` left out, with `plugins/**` left out, and with `"**"` added
- **THEN** it reports a line for each, naming the file that lies under no path, or the file that lies under one
