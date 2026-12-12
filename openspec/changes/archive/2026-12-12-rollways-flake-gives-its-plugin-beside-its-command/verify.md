# Verify: rollways-flake-gives-its-plugin-beside-its-command

Verified on `change/rollways-flake-gives-its-plugin-beside-its-command` at `36e7356`, against `bolt/rollway-is-released-by-timbers-publish`, 2026-12-12. The work holds. The change is ready to archive.

## The checks

The checks ran once, through sluice, with no command: `sluice exec bolt/rollway-is-released-by-timbers-publish`. sluice ran the tasks tagged `check-static` that `.config/sluice.toml` requires, for the projects that the head touched. All 15 tasks passed, none replayed from the cache: `passed: 15 tasks`, and sluice recorded 15 results under their keys for `36e7356`.

| Task | Outcome |
|---|---|
| `claude-code:format`, `claude-code:lint` (Biome) | pass: 1 file checked, no fixes |
| `claude-code:typecheck` (`bash ../validate.sh .`) | pass: the pinned Claude Code validated a scratch copy with `--strict`, `✔ Validation passed`, and found `skills: rollway:using-rollway` |
| `nix:lint` (statix) | pass |
| `nix:typecheck` | pass: `nix: typecheck: every case holds` |
| `root:format` (treefmt) | pass: 280 files, 0 changed |
| `rollway:format`, `rollway:lint`, `rollway:typecheck` | pass |
| `rules:format`, `rules:lint`, `rules:typecheck` | pass |
| `plugin:format`, `plugin:lint`, `plugin:typecheck` | pass |

`claude-code:test` and `nix:test` are tagged `check-fast` alone, so this run did not hold them, and this stage ran no other check. The scenarios that name them were checked by reading their cases against the code below. The apply stage ticked tasks 1.4 and 2.2 on them passing, and moon's state for this place records both runs, before the last commit was made: `claude-code:test` at 18:36, exit 0, `claude-code: skills: each skill is at its path`, and `nix:test` at 18:37, `nix: test: every case holds`.

## OpenSpec

- `openspec instructions apply --change rollways-flake-gives-its-plugin-beside-its-command --json`: `state: all_done`, 6 of 6 tasks done: 1.1, 1.2, 1.3, 1.4, 2.1 and 2.2.
- `openspec validate rollways-flake-gives-its-plugin-beside-its-command --strict`: `Change 'rollways-flake-gives-its-plugin-beside-its-command' is valid`.

## The tasks against the work

| Task | Holds |
|---|---|
| 1.1 The manifest and the project | yes: `plugins/claude-code/.claude-plugin/plugin.json` names `rollway`, a description, author `agentplot`, homepage and repository `https://github.com/boomdrivedev/rollway`, license `MIT OR Apache-2.0`, and no `version`. `.moon/workspace.yml` lists `claude-code: 'plugins/claude-code'`. `plugins/claude-code/moon.yml` gives `format` (`biome format .`) and `lint` (`biome lint .`), each tagged `check-fast` and `check-static`. `biome.json` includes `plugins/claude-code/**`, and `treefmt.nix`'s Biome includes `plugins/claude-code/.claude-plugin/*.json`. `CLAUDE.md` lists `rollway`, `rules`, `plugin`, `claude-code`, `nix` and `root`, the six projects of `.moon/workspace.yml`. |
| 1.2 The pinned Claude Code and its scripts | yes: `devenv.nix` pins `claudeVersion = "2.1.327"` with four platforms' `sha256`, unpacks `claude.zst`, wraps the binary with `DISABLE_AUTOUPDATER=1` and `DISABLE_INSTALLATION_CHECKS=1`, and puts it on the shell's packages. `plugins/claude.sh` (boom's at `aeab020f`) runs `claude` with a scratch `HOME` under `SLUICE_TMP`, else `TMPDIR`, named `rollway-claude`, each `CLAUDE*` and `ANTHROPIC_*` variable unset, and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`. `plugins/validate.sh` (flume's at `450ee442`) copies the plugin into a scratch folder named `rollway-validate`, writes `"version": "0.1.0"` into the copy's manifest where it names none, and runs `claude.sh plugin validate --strict` on the copy. `claude-code:typecheck` is `bash ../validate.sh .`, tagged `check-fast` and `check-static`. |
| 1.3 The skill | yes: `skills/using-rollway/SKILL.md` gives `name: using-rollway` and a `description` that says when to load it. Its six sections are design 2's, each with a `Claims:` line. Each command and flag is one that `crates/rollway/src/main.rs` gives: `plan`, `proposals [--all]`, `show <proposal>`, `propose [--place] [<draft>]`, `approve`, `send-back` and `drop` with `<proposal>`, `--notes` and `--key`, `planning walk <brief>` and `planning propose <brief>`, and the global `--drive` and `--json`. Each draft field is one that `crates/rollway/src/draft.rs` reads: `reasons` (default empty) of `why` and a present `link`; `bolts` of `repository`, `name`, `goal`; `units` of `repository`, a present `bolt`, `name`, `kind`, `words`, `points`, and `claims` and `waits` (each default empty). The refusal's shape, `{"refused": {"rule", "words", "offer"}}`, is `crates/rollway/src/commands/mod.rs`'s, and the rules it names, `repository-waits` and `wait-across-bolts`, are rules that the code refuses under. Each claim that the skill names is in Boom. |
| 1.4 The test and the table of checks | yes: `plugins/claude-code/tests/skills.sh` tests that `skills/using-rollway/SKILL.md` is a file and reads none of it, and prints `claude-code: skills: <what>` where it fails. `claude-code:test` is `bash tests/skills.sh`, tagged `check-fast` alone. `CLAUDE.md`'s table names the plugin's Biome format and lint and its strict validation under `check-static`, and its test under `check-fast`. |
| 2.1 The package and the flake | yes: `nix/packages/claude-plugin.nix` (boom's at `61a172c2`) gives `name = "rollway-claude-plugin"`, no `version`, `passthru = { inherit revision; }`, `meta.license` MIT and Apache-2.0, and copies `$src` whole into `$out`. `flake.nix` binds `revision = self.rev or self.dirtyRev or "unknown"` once in its `let`, and hands it to `rollway` and to `rollway-claude-plugin` (`src = ./plugins/claude-code`) for each system; its opening comment says that the flake gives the plugin from the same tree at the same revision, one binding for both. `nix/tests/lib.nix` lists `rollway-claude-plugin` among `packages`. `README.md`'s Installing section says that the flake gives `rollway-claude-plugin` beside `rollway`, from one revision, and that the Boomdrive set takes both. |
| 2.2 The flake's cases | yes: `nix/tests/lib.nix` gives `outputsAt = attrs: (selfAt attrs).outputs`, where `selfAt` makes a `self` that is the outputs, the tree by its path and `attrs`. `nix/tests/packages.nix` holds "The plugin is the tree's" and "The plugin is at rollway's revision", the second over a `rev` of 40 hex digits and a `dirtyRev` of the same with `-dirty`, holding the plugin's `revision` and `rollway`'s `ROLLWAY_REVISION` to each. |

## Requirements and scenarios

### claude-plugin

| Scenario | Proof | Holds |
|---|---|---|
| Every system's plugin | `nix/tests/typecheck.nix` "Every system's packages": the systems given are the three alone, and each package that `nix/tests/lib.nix` lists, `rollway-claude-plugin` among them, is a derivation whose `drvPath` evaluates | yes: `nix:typecheck` passed in the run above |
| The tree's plugin | "The plugin is the tree's": for each system, the plugin's `src` is the path `../../plugins/claude-code` from `nix/tests`, the tree's `plugins/claude-code`, and `!plugin ? version` | yes, by reading: `flake.nix` gives `src = ./plugins/claude-code`, and `claude-plugin.nix` gives `name` alone, so `mkDerivation` adds no `version`. The apply stage's `nix:test` passed |
| A commit | "The plugin is at rollway's revision" with `outputsAt { rev = commit; }`: each system's plugin's `revision` and `rollway`'s `ROLLWAY_REVISION` are the commit | yes, by reading: both take the one binding `revision`, which is `self.rev` first. The apply stage's `nix:test` passed |
| A tree with changes | the same case with `outputsAt { dirtyRev = "${commit}-dirty"; }` | yes, by reading: `revision` falls to `self.dirtyRev` where `self` has no `rev`. The apply stage's `nix:test` passed |
| The plugin validated | `claude-code:typecheck` runs `validate.sh`, which copies the plugin into a scratch folder, names `0.1.0` in the copy's manifest, and runs `claude.sh plugin validate --strict` on the copy, with a scratch `HOME` | yes: it passed in the run above, and `git status` showed no file of the tree changed after it |
| The skill at its path | `claude-code:test` runs `tests/skills.sh`, which tests `-f skills/using-rollway/SKILL.md` and reads none of its words | yes, by reading. The apply stage's run passed |
| The skill read by Claude Code | the strict validation above lists `skills: rollway:using-rollway` and passes, a warning counted as an error | yes |

## Notes for the landing

- **The bolt has moved.** `bolt/rollway-is-released-by-timbers-publish` landed the sibling change `boom-gives-rollway-at-its-tags-version` (#11, `ca70acf`) after this branch was cut at `d34263e`. A merge of the two conflicts in `flake.nix`, `nix/tests/lib.nix` and `nix/tests/packages.nix`, by `git merge-tree`. The design names this risk: the second change to land takes the first's `rollway` call. After the merge, `rollway` gives `passthru.revision` and names no version, the case "The package's version is the tree's" goes, and the bolt's "No package names a version" reads `rollway-claude-plugin` too, which names none. The checks above ran on this branch's head, not on that merge.
- **A decision waits on a member.** `rollways-plugin-teaches-an-agent-to-use-rollway-with-one-skill`, which `plugins/claude-code/moon.yml` and `tests/skills.sh` cite, is proposed in Boom and has no accepted version. Every other claim that the change's files cite has an accepted version, except `a-build-takes-its-version-from-its-tree`, which `flake.nix` and `nix/tests/packages.nix` cited before this change and which the sibling change's merge removes.
- **The plugin directory's notes.** Claude Code's validation prints the plugin directory's checks, which do not change its result: no `README.md` in the plugin folder (`README_MISSING`), and no icon (`ICON_MISSING`). The spec does not ask for either, and the set's marketplace, not the plugin directory, carries the plugin.
