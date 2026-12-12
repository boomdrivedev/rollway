# Tasks

Work in the place on `change/rollways-flake-gives-its-plugin-beside-its-command`,
cut from `bolt/rollway-is-released-by-timbers-publish`. Every command
runs inside the devenv shell, as each check names it. The plugin's
files are taken from boomdrivedev/boom at `aeab020f` and `61a172c2`, and
`plugins/validate.sh` from boomdrivedev/flume at `450ee442`; each opening
comment names that revision and what differs for Rollway.

## 1. The plugin

- [x] 1.1 Add `plugins/claude-code/.claude-plugin/plugin.json`, naming the plugin `rollway`, its description, author `agentplot`, homepage and repository `https://github.com/boomdrivedev/rollway`, license `MIT OR Apache-2.0`, and no version (design 1). Add the moon project `claude-code` to `.moon/workspace.yml`, and `plugins/claude-code/moon.yml` with `format` and `lint` by Biome (design 5); include the manifest in `biome.json` and in `treefmt.nix`'s Biome; and list every project of `.moon/workspace.yml` in `CLAUDE.md` (design 7). Check: `devenv shell -- moon run claude-code:format claude-code:lint`.
- [x] 1.2 Pin Claude Code `2.1.327` in `devenv.nix` as boom's is pinned, with its four checksums, on the shell's packages; add `plugins/claude.sh`, boom's, and `plugins/validate.sh`, flume's, each with a scratch folder of Rollway's name; and add `claude-code:typecheck`, `bash ../validate.sh .`, tagged `check-fast` and `check-static` (design 4). Check: `devenv shell -- moon run claude-code:typecheck`.
- [x] 1.3 Write `plugins/claude-code/skills/using-rollway/SKILL.md`: its `name` and its `description` with when to load it, and its six sections in Plain, each command, flag and draft field as `crates/rollway/src/main.rs` and `crates/rollway/src/draft.rs` give it, each section naming the claims it rests on (design 2). Check: `devenv shell -- moon run claude-code:typecheck`.
- [x] 1.4 Add `plugins/claude-code/tests/skills.sh`, boom's form, which finds `skills/using-rollway/SKILL.md` and reads none of its words, and `claude-code:test`, tagged `check-fast`; name the plugin's Biome and strict validation under `check-static`, and its test under `check-fast`, in `CLAUDE.md`'s table of checks (design 5, 7). Check: `devenv shell -- moon run claude-code:test`.

## 2. The flake

- [x] 2.1 Add `nix/packages/claude-plugin.nix`, boom's at `61a172c2`, giving `name = "rollway-claude-plugin"`, no version, `passthru.revision` and the folder copied whole; in `flake.nix`, bind `revision` once, hand it to `rollway` and to `rollway-claude-plugin` for each system, and say so in the opening comment; list `rollway-claude-plugin` in `nix/tests/lib.nix`'s packages; and say in `README.md`'s Installing section that the flake gives the plugin beside `rollway` from one revision (design 3, 6, 7). Check: `devenv shell -- moon run nix:lint nix:typecheck`.
- [x] 2.2 Give `outputsAt` in `nix/tests/lib.nix`, boom's at `61a172c2`, and add to `nix/tests/packages.nix` the cases "The plugin is the tree's" and "The plugin is at rollway's revision", the second with a `rev` and with a `dirtyRev`, holding the plugin's `revision` and `rollway`'s `ROLLWAY_REVISION` to each (design 6). Check: `devenv shell -- moon run nix:test`.
- [x] 2.3 Take in `bolt/rollway-is-released-by-timbers-publish` at `8eccd53`, whose flake reads no version and whose `rollway` carries `passthru.revision`: resolve `CLAUDE.md`, `README.md`, `flake.nix`, `nix/tests/lib.nix` and `nix/tests/packages.nix` with the plugin kept beside `rollway`; hand `nix/packages/claude-plugin.nix` `rollway` and give its `revision` as the plugin's, boom's form at `48c111ca`; and in `nix/tests/packages.nix` take the bolt's `rev`, `dirtyRev` and `outputsAt`, and hold the plugin to `rollway`'s revision of a commit, of a tree with changes and of a tree that git does not hold (design 3, 6). Check: `devenv shell -- moon run nix:lint nix:typecheck nix:test`.

## Workflow follow-up

- The verify stage runs the checks of the bolt once, after every task.
