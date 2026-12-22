# Verify: rollways-flake-gives-its-plugin-beside-its-command

Verified on `change/rollways-flake-gives-its-plugin-beside-its-command` at `e8e785d`, against `bolt/rollway-is-released-by-timbers-publish` at `8eccd53`, 2026-12-12. The branch holds the bolt's head: its merge base with the bolt is `8eccd53`. The work holds. The change is ready to archive.

## The checks

The checks ran once, through sluice, with no command: `sluice exec bolt/rollway-is-released-by-timbers-publish`. sluice ran the tasks tagged `check-static` that `.config/sluice.toml` requires, for the projects that the head touched. All 15 tasks passed: `passed: 15 tasks`, and sluice recorded 15 results under their keys for `e8e785d`.

| Task | Outcome |
|---|---|
| `claude-code:format`, `claude-code:lint` (Biome) | pass |
| `claude-code:typecheck` (`bash ../validate.sh .`) | pass: the pinned Claude Code validated a scratch copy with `--strict`, `✔ Validation passed`, and found `skills: rollway:using-rollway` |
| `nix:lint` (statix) | pass |
| `nix:typecheck` | pass: `nix: typecheck: every case holds` |
| `root:format` (treefmt) | pass: 278 files, 0 changed |
| `rollway:format`, `rollway:lint`, `rollway:typecheck` | pass |
| `rules:format`, `rules:lint`, `rules:typecheck` | pass |
| `plugin:format`, `plugin:lint`, `plugin:typecheck` | pass |

`claude-code:test` and `nix:test` are tagged `check-fast` alone, so this run did not hold them, and this stage ran no other check. The scenarios that name them were checked by reading their cases against the code below. moon's state for this place records the apply stage's runs: `nix:test` at 18:57:15, `nix: test: every case holds`, twelve seconds before `e8e785d` was committed at 18:57:27, and `claude-code:test` at 18:36, exit 0, `claude-code: skills: each skill is at its path`, after which no file of `plugins/claude-code` changed.

## OpenSpec

- `openspec instructions apply --change rollways-flake-gives-its-plugin-beside-its-command --json`: `state: all_done`, 7 of 7 tasks done: 1.1, 1.2, 1.3, 1.4, 2.1, 2.2 and 2.3.
- `openspec validate rollways-flake-gives-its-plugin-beside-its-command --strict`: `Change 'rollways-flake-gives-its-plugin-beside-its-command' is valid`.

## The tasks against the work

| Task | Holds |
|---|---|
| 1.1 The manifest and the project | yes: `plugins/claude-code/.claude-plugin/plugin.json` names `rollway`, a description, author `agentplot`, homepage and repository `https://github.com/boomdrivedev/rollway`, license `MIT OR Apache-2.0`, and no `version`. `.moon/workspace.yml` lists `claude-code: 'plugins/claude-code'`. `plugins/claude-code/moon.yml` gives `format` (`biome format .`) and `lint` (`biome lint .`), each tagged `check-fast` and `check-static`. `biome.json` includes `plugins/claude-code/**`, and `treefmt.nix`'s Biome includes `plugins/claude-code/.claude-plugin/*.json`. `CLAUDE.md` lists `rollway`, `rules`, `plugin`, `claude-code`, `nix` and `root`, the six projects of `.moon/workspace.yml`. |
| 1.2 The pinned Claude Code and its scripts | yes: `devenv.nix` pins `claudeVersion = "2.1.327"` with four platforms' `sha256` on the shell's packages. `plugins/claude.sh` (boom's at `aeab020f`) runs `claude` with a scratch `HOME` named `rollway-claude`. `plugins/validate.sh` (flume's at `450ee442`) copies the plugin into a scratch folder named `rollway-validate`, writes `"version": "0.1.0"` into the copy's manifest where it names none, runs `claude.sh plugin validate --strict` on the copy, and removes the scratch folder as it ends. `claude-code:typecheck` is `bash ../validate.sh .`, tagged `check-fast` and `check-static`. |
| 1.3 The skill | yes: `skills/using-rollway/SKILL.md` gives `name: using-rollway` and a `description` that says when to load it, and six sections, each with a `Claims:` line. Each command and flag it names is one that `crates/rollway/src/main.rs` gives: `plan`, `proposals [--all]`, `show <proposal>`, `propose [--place] [<draft>]`, `approve`, `send-back` and `drop` with `--notes` and `--key`, `planning walk <brief>` and `planning propose <brief>`, and the global `--drive` and `--json`. Each draft field is one that `crates/rollway/src/draft.rs` reads: `reasons` of `why` and a present `link`; `bolts` of `repository`, `name`, `goal`; `units` of `repository`, a present `bolt`, `name`, `kind`, `words`, `points`, `claims` and `waits`. Neither file has changed since the skill was written, but for the version that the bolt's merge took out of `Cargo.toml`. Each claim that the skill names is in Boom with an accepted version; `a-drive-plans-in-rollway` and `move-to-the-next-parser` are a bolt's and a unit's names in its example draft, not claims. |
| 1.4 The test and the table of checks | yes: `plugins/claude-code/tests/skills.sh` tests that `skills/using-rollway/SKILL.md` is a file and reads none of it. `claude-code:test` is `bash tests/skills.sh`, tagged `check-fast` alone. `CLAUDE.md`'s table names the plugin's Biome format and lint and its strict validation under `check-static`, and its test under `check-fast`. |
| 2.1 The package and the flake | yes: `nix/packages/claude-plugin.nix` gives `name = "rollway-claude-plugin"`, no `version`, `meta.license` MIT and Apache-2.0, and copies `$src` whole into `$out`. `flake.nix` binds `revision = self.rev or self.dirtyRev or "unknown"` once in its `let`, hands it to `rollway`, and hands `rollway` to `rollway-claude-plugin` (`src = ./plugins/claude-code`) for each system; its opening comment says that the flake gives the plugin from the same tree at the same revision. `nix/tests/lib.nix` lists `rollway-claude-plugin` among `packages`. `README.md`'s Installing section says that the flake gives `rollway-claude-plugin` beside `rollway`, from one revision. |
| 2.2 The flake's cases | yes: `nix/tests/lib.nix` gives `outputsAt = attrs: (at attrs).outputs`, the outputs with a `self` that also carries `attrs`. `nix/tests/packages.nix` holds "The plugin is the tree's" and "The plugin is at rollway's revision", the second over a `rev` of 40 hex digits and a `dirtyRev` with `-dirty`, and "The package carries the flake's revision" holds `rollway`'s `revision` and `ROLLWAY_REVISION` to each. |
| 2.3 The bolt taken in | yes: `9116454` merges the bolt at `8eccd53`. `CLAUDE.md` keeps the bolt's Releases section and its `check-fast` row, with the plugin's tasks in it. `README.md` keeps the bolt's Installing section, with the plugin beside `rollway`. `flake.nix` reads no version and gives `rollway` the one `revision`. `nix/packages/claude-plugin.nix` takes `rollway` and gives `passthru = { inherit (rollway) revision; }`, boom's form at `48c111ca`. `nix/tests/packages.nix` takes the bolt's `rev`, `dirtyRev`, `outputsAt` and its cases, and "The plugin is at rollway's revision" holds the plugin to `rev`, to `dirtyRev` and to `unknown` for `outputs`, whose `self` carries neither. |

## Requirements and scenarios

### claude-plugin

| Scenario | Proof | Holds |
|---|---|---|
| Every system's plugin | `nix/tests/typecheck.nix` "Every system's packages": the systems given are the three alone, and each package that `nix/tests/lib.nix` lists, `rollway-claude-plugin` among them, is a derivation whose `drvPath` evaluates | yes: `nix:typecheck` passed in the run above |
| The tree's plugin | "The plugin is the tree's": each system's plugin's `src` is the tree's `plugins/claude-code`; and "No package names a version": no package of any system, the plugin among them, has a `version` | yes, by reading: `flake.nix` gives `src = ./plugins/claude-code`, and `claude-plugin.nix` gives `name` alone, so `mkDerivation` adds no `version`. The apply stage's `nix:test` passed |
| A commit | "The plugin is at rollway's revision" with `outputsAt { rev = ...; }`, and "The package carries the flake's revision" with the same: the plugin's `revision`, `rollway`'s `revision` and its `ROLLWAY_REVISION` are the commit | yes, by reading: `rollway` takes the one binding `revision`, which is `self.rev` first, and the plugin takes `rollway`'s. The apply stage's `nix:test` passed |
| A tree with changes | the same cases with `outputsAt { dirtyRev = "...-dirty"; }` | yes, by reading: `revision` falls to `self.dirtyRev` where `self` has no `rev`. The apply stage's `nix:test` passed |
| A tree that git does not hold | "The plugin is at rollway's revision" over `outputs`, and "A tree that git does not hold" for `rollway`: each is `unknown` | yes, by reading: `revision` falls to `"unknown"` where `self` has neither. The apply stage's `nix:test` passed |
| The plugin validated | `claude-code:typecheck` runs `validate.sh`, which copies the plugin into a scratch folder, names `0.1.0` in the copy's manifest, and runs `claude.sh plugin validate --strict` on the copy, with a scratch `HOME` | yes: it passed in the run above, and `git status` showed no file of the tree changed after it |
| The skill at its path | `claude-code:test` runs `tests/skills.sh`, which tests `-f skills/using-rollway/SKILL.md` and reads none of its words | yes, by reading. The apply stage's run passed |
| The skill read by Claude Code | the strict validation above lists `skills: rollway:using-rollway` and passes, a warning counted as an error | yes |

## Notes for the landing

- **A decision waits on a member.** `rollways-plugin-teaches-an-agent-to-use-rollway-with-one-skill`, which `plugins/claude-code/moon.yml` and `tests/skills.sh` cite, is proposed in Boom and has no accepted version. Every other claim that the change's files cite has an accepted version.
- **The plugin directory's notes.** Claude Code's validation prints the plugin directory's checks, which do not change its result: no `README.md` in the plugin folder (`README_MISSING`), and no icon (`ICON_MISSING`). The spec asks for neither, and the set's marketplace, not the plugin directory, carries the plugin.
