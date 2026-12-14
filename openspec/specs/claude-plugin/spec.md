# claude-plugin Specification

## Purpose
Rollway's Claude Code plugin: what Rollway's flake gives beside `rollway`, from which tree and at which revision, its manifest and its validation, and the one skill that teaches an agent to read, propose and answer with Rollway.

## Requirements

### Requirement: The flake gives Rollway's plugin beside rollway

The flake SHALL give `rollway-claude-plugin` for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux`, beside `rollway`: the tree's `plugins/claude-code` copied whole, as a derivation that evaluates and that names no version.

#### Scenario: Every system's plugin

- **WHEN** `nix:typecheck` evaluates the flake against no store
- **THEN** each of the three systems gives `rollway-claude-plugin` as a derivation that evaluates

#### Scenario: The tree's plugin

- **WHEN** `nix:test` evaluates the flake against no store
- **THEN** each system's `rollway-claude-plugin` takes its source from the tree's `plugins/claude-code`, and gives no version

### Requirement: The plugin is at rollway's revision

Each system's `rollway-claude-plugin` SHALL give, as its `revision`, the `revision` that its system's `rollway` gives: the commit that the flake is evaluated at, the dirty revision of a tree with changes, or `unknown` for a tree that git does not hold.

#### Scenario: A commit

- **WHEN** `nix:test` evaluates the flake with a source whose `rev` is a commit
- **THEN** each system's `rollway-claude-plugin` gives that commit as its `revision`, the commit that `rollway` gives

#### Scenario: A tree with changes

- **WHEN** `nix:test` evaluates the flake with a source whose `dirtyRev` is a commit with `-dirty` after it
- **THEN** each system's `rollway-claude-plugin` gives that dirty revision as its `revision`, the dirty revision that `rollway` gives

#### Scenario: A tree that git does not hold

- **WHEN** `nix:test` evaluates the flake with a source that carries neither `rev` nor `dirtyRev`
- **THEN** each system's `rollway-claude-plugin` gives `unknown` as its `revision`, as `rollway` does

### Requirement: The manifest names no version and passes strict validation

The plugin's manifest SHALL name the plugin `rollway`, its license `MIT OR Apache-2.0`, and no version. The pinned Claude Code SHALL validate the plugin strictly, a warning counted as an error, over a scratch copy whose manifest names a version, as the package that timber packs names one; the tree's files SHALL be left as they were.

#### Scenario: The plugin validated

- **WHEN** `claude-code:typecheck` runs
- **THEN** the pinned Claude Code, with a scratch home, validates a copy of `plugins/claude-code` whose manifest names `0.1.0` with `--strict`, and passes, and no file of the tree changes

### Requirement: One skill teaches an agent to read, propose and answer with Rollway

The plugin SHALL hold one skill, `using-rollway`. It SHALL teach an agent to read a drive's plan and its proposals, to propose from a draft that names each bolt and unit by its name, and to set a bolt's policy with its place. It SHALL teach that approving, sending back and dropping a proposal, and approving a bolt, are a member's acts, signed by the member's security key, which an agent never runs.

#### Scenario: The skill at its path

- **WHEN** `claude-code:test` runs
- **THEN** it finds `skills/using-rollway/SKILL.md` in the plugin, and reads none of its words

#### Scenario: The skill read by Claude Code

- **WHEN** `claude-code:typecheck` validates the plugin
- **THEN** the pinned Claude Code reads the skill's name and description with no warning
