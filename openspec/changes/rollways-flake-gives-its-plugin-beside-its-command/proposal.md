# Proposal

## Why

Rollway's flake gives `rollway` alone. An agent learns how to propose,
read and answer with Rollway only from its session's brief, and a brief
loses rules. boom, timber, flume and sluice each ship a Claude Code
plugin from their own tree, and boom's flake gives boom's plugin beside
boom from one revision (`plugins-come-from-the-tools-flake`,
`a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision`).
The queued unit `the-set-carries-rollway-on-every-host`, boomdrive's,
needs Rollway's plugin from Rollway's flake, so that the set carries
both to every host.

## What Changes

- A Claude Code plugin, `plugins/claude-code`, named `rollway`. Its
  manifest names no version (`no-file-of-a-tree-carries-a-version`).
- One skill in it, `using-rollway`, which teaches an agent to read a
  drive's plan and its proposals, to propose from a draft that names
  bolts and units by name, and that an answer to a proposal is a
  member's act, signed by the member's security key.
- `flake.nix` gives `rollway-claude-plugin` for each of the family's
  three systems: `plugins/claude-code` of the flake's own tree, copied
  whole, at the revision that `rollway` carries.
- The plugin is a moon project of its own, `claude-code`: its JSON
  formatted and linted by Biome, the plugin validated strictly by the
  pinned Claude Code over a copy whose manifest names a version, and
  its skill held to its path.
- `devenv.nix` pins Claude Code at the release that boom's shell pins.
  `plugins/claude.sh` runs it with a scratch home, and
  `plugins/validate.sh`, flume's, validates a versioned copy through it.
- `nix:test` holds the plugin to the tree's folder and to `rollway`'s
  revision.
- `README.md` and `CLAUDE.md` name the plugin and the projects.

## Capabilities

### New Capabilities

- `claude-plugin`: Rollway's Claude Code plugin: what the flake gives
  beside `rollway` and at which revision, the manifest that names no
  version and passes Claude Code's strict validation, and the one skill
  that teaches an agent to read, propose and answer with Rollway.

### Modified Capabilities

None.

## Out of scope

- The set's marketplace entry and switch for Rollway. That is the unit
  `the-set-carries-rollway-on-every-host`, boomdrive's.
- A host module, `services.rollway`. The set's marketplace installs a
  tool's plugin, and only boom's plugin comes by a module of its own.
- The flake's `rollway` package with no version, and its revision as
  `passthru.revision`. That is the bolt's sibling change
  `rollway-is-versioned-by-timbers-publish`, which makes the flake read
  no version from the tree.
- A stage of the kind `rollway/plan` that loads `rollway:using-rollway`.
  Its model stages write answers to files, and run no `rollway` command.

## Impact

- New: `plugins/claude-code/` (manifest, skill, `moon.yml`, test),
  `plugins/claude.sh`, `plugins/validate.sh` and
  `nix/packages/claude-plugin.nix`.
- `flake.nix`: the package `rollway-claude-plugin`, at `rollway`'s
  revision.
- `nix/tests/lib.nix` and `nix/tests/packages.nix`: the plugin among
  the packages each system gives, and its cases.
- `.moon/workspace.yml`: the project `claude-code`.
- `devenv.nix`: Claude Code. `biome.json` and `treefmt.nix`: the
  plugin's JSON.
- `README.md` and `CLAUDE.md`.
