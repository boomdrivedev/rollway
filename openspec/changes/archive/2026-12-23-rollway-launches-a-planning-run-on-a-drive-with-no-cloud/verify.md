# Verification

Verified at 9d59ef9, against `bolt/rollway-plans-a-drive-with-no-cloud` from their merge base 382a8d4.

**Outcome: the checks pass and the work meets each requirement, so the change is archived.**

## The gate

`sluice exec bolt/rollway-plans-a-drive-with-no-cloud`, run once with no command after it: exit 0, `passed: 28 tasks (16 replayed)`.

## OpenSpec

- `openspec instructions apply --change rollway-launches-a-planning-run-on-a-drive-with-no-cloud --json`: `all_done`, 18 of 18 tasks complete.
- `openspec validate rollway-launches-a-planning-run-on-a-drive-with-no-cloud --strict`: the change is valid.

## What is due is refused at its place

`compose` refuses a list that is the whole text or an entry of another list, so an object given as a list of its values is refused at its place. A case and its snapshot hold this for the whole text, a repository, a reason, a claim, a claim's intent and a due intent, in the machine's build and in the module.

The module that the gate built, `target/wasm/rollway-brief`, was also given 168 texts by a script that is not kept, each with one fault in a text that composes. The faults cover each of its 9 objects: the object as a list of its values, each field missing, each field as a number, an empty object, an object and a nested list, and a field that is not taken. Each text was refused in words that hold the place of the fault.

## The requirements

Each was read against the code and its tests, and is met.

| Spec | Requirement | Evidence |
|---|---|---|
| planning-briefs | Takes what is due and gives the brief | `tests/composed.rs`, `tests/properties.rs` |
| planning-briefs | What is due is refused in words that name its field | cases of `tests/composed/`, the 168 texts above |
| planning-briefs | One repository, and one claim, due for several reasons is one entry | cases of `tests/composed/`, `tests/properties.rs` |
| planning-briefs | A claim or an intent given two ways is refused | cases of `tests/composed/` |
| planning-briefs | A brief fits a launch's parameters | `a_brief_at_the_bound_and_one_past_it` |
| planning-briefs | The module composes and reads; one script builds each module | `crates/brief/tests/wasm/cases.test.mjs`, `rules:test` |
| planning-briefs | The flake gives the brief's module | `nix/tests/lib.nix`, `nix/tests/packages.nix` |
| planning-asks | Each requirement | `ask::tests::brief`, `ask::tests::launch`, `ask_takes_a_repository_and_claims`, `an_ask_end_to_end` |
| planning-runs | The run's place from flume | the unit tests `the_runs_place_*` |

## What was not run

- The flake's package `rollway-brief-wasm` was evaluated and not built.
- No launch was made against the real flume. The fields that the ask reads of `boom repo show`, `boom query` and `flume clone` are in the answers of this host's programs, and `flume launch` lists each option that the ask gives. This host has no Boom store for the drive `local`, so Boom's answers were read from the drive that `BOOM_DRIVE` names.
