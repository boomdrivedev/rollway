# Verify

The work meets the change. The change is not archived: one rule asks for planned work that the plan does not hold, and only an answer from outside this repository settles it.

## A demand that no task carried

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks that a planned piece of work holds each part of an accepted design that a change leaves out, before the change lands, or that a person agreed to leave the part out. The proposal and the design name two such parts:

1. The flake still compiles the package `rollway`. `nix-users-take-each-tool-from-the-boomdrive-flake@1153c086203e` says that a tool's own flake compiles nothing.
2. The page and the cloud do not yet take the two files by their hash. `a-tools-webassembly-module-has-one-recipe-built-for-size@194fc902d1e9` says so in its point 6. This is work of another repository.

Neither Rollway's plan nor its one waiting proposal has a unit for either. A plan kept elsewhere may hold them, which this stage could not see, and no text given to it says that a person agreed to leave them out.

## The checks

`sluice exec bolt/units-come-back-builds-return`, run once at `697b3501`: 19 tasks passed, and 19 results were recorded. They are the static layer and the specs' check, and run no tests.

## OpenSpec

- `openspec instructions apply`: every task is done, state `all_done`.
- `openspec validate --strict`: the change is valid.
- `check-openspec`: 23 specs and 1 open change are valid, and the change archives to specs that pass.
- The longest requirement has 495 characters, under the bound of 500.

## The requirements

| capability | met by |
|---|---|
| `module-archives`, the archive and the packing | the 4 cases of `dist-wasm.sh` in `recipe.test.mjs`, run in this stage, and the two archives that the apply stage's tasks left: four files each |
| `module-archives`, the pins | the 5 cases of `build-wasm.sh` in `recipe.test.mjs`, run in this stage: no refusal reaches cargo |
| `module-archives`, binaryen by its lockfile | the shell's package built both modules. The frozen install, run by hand in a scratch folder, gave the same files as the shell's package, and `wasm-opt version 132` |
| `module-archives`, the two tasks | the apply stage's last runs of `rules:dist-wasm` and `brief:dist-wasm`, whose inputs have not changed since: 317 and 213 tests, none failed |
| `module-archives`, the gate; `versioning` | the apply stage's last run of `nix:test`, "every case holds", and a reading of `.config/sluice.toml`, `.config/timber.toml` and `nix/tests/policy.nix` |
| `browser-rules`, `planning-briefs` | bun's cases over the packed modules. The flake and its cases name no module |

Not proved here: a run on the pool itself. Neither the pool's install of the tools nor the time that it takes was seen. The merge into the bolt is the first such run.

## The rules

Read against the work, and kept: the rules that the proposal names, `a-components-paths-hold-every-file-its-release-is-built-from@bffd7b8b4ee9`, `a-check-leaves-each-tracked-file-as-it-found-it@70d70824d076`, `each-tracked-file-has-a-formatter`, `wrong-input-is-one-table-of-cases-for-each-input` and `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.

The brief names no artifact to open.

## Beside the tasks

- `devenv.nix` also takes the folder of a person's own bun programs from its place before the tree's tools on `PATH`. No task or design text names this. It serves `tools-at-their-pinned-versions@274efe1244ff`, and the commit gives the reason.
- The scenario "A policy that is not one component of the three archives" keeps its old name, though the component has five. No rule asks for another.
