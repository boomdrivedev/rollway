# Verification

Verified at ea8b202, whose code is that of 87f9cc8, against `bolt/rollway-plans-a-drive-with-no-cloud` at 382a8d4.

**Outcome: the work falls short of one requirement, so the change is not archived.**

## What falls short

`planning-briefs`, "What is due is refused in words that name its field": the composition SHALL refuse what is due where it holds a field that it does not take, lacks one, or gives a field in another form than the brief's, and "the words SHALL name the field as the caller gave it, at its place in the caller's lists".

A field of the wrong JSON type is refused without its name. A nested field that is missing or not taken is refused by its name alone, without its place in the lists. Only the checks that run after serde has read the text name `repositories[1]…`. The module that the crate's script built, `target/wasm/rollway-brief`, gives these answers from `compose` for a change to the second repository or to the first due intent:

| What is due gives | Words of the refusal | Lacks |
|---|---|---|
| `repositories[1].claims[0].held` as `"no"` | ``what is due does not read: invalid type: string "no", expected a boolean at line 1 column 445`` | field and place |
| `repositories[1].claims[0].statement` as `7` | ``what is due does not read: invalid type: integer `7`, expected a string at line 1 column 430`` | field and place |
| `repositories[1].claims` as `null` | ``what is due does not read: invalid type: null, expected a sequence at line 1 column 388`` | field and place |
| `repositories[1].reasons[0].link` as `3` | ``what is due does not read: invalid type: integer `3`, expected a string at line 1 column 369`` | field and place |
| `repositories[1].claims[0].intents[0].state` as `1` | ``what is due does not read: invalid type: integer `1`, expected a string at line 1 column 502`` | field and place |
| `intents[0].state` as `1` | ``what is due does not read: invalid type: integer `1`, expected a string at line 1 column 578`` | field and place |
| `kinds` as `"change"` | ``what is due does not read: invalid type: string "change", expected a sequence at line 1 column 33`` | field |
| `drive` as `null` | ``what is due does not read: invalid type: null, expected a string at line 1 column 13`` | field |
| no `repositories[1].claims[0].held` | ``what is due does not read: missing field `held` at line 1 column 514`` | place |
| no `repositories[1].reasons[0].link` | ``what is due does not read: missing field `link` at line 1 column 361`` | place |
| `x` in `repositories[1].claims[0]` | ``what is due does not read: unknown field `x`, expected one of `claim`, `statement`, `held`, `intents` at line 1 column 530`` | place |

The cause is `parsed` in `crates/brief/src/read.rs`, which gives serde_json's own words. The table `crates/brief/tests/composed/` holds no case of a field of the wrong JSON type, or of a nested field missing or not taken other than `owner`, so no check fails. `read` shares `parsed`, and its 22 cases and their snapshots are to stay as they are.

## The gate

`sluice exec bolt/rollway-plans-a-drive-with-no-cloud`, run once with no command after it: exit 0, `passed: 28 tasks (24 replayed)`.

## OpenSpec

- `openspec instructions apply --change rollway-launches-a-planning-run-on-a-drive-with-no-cloud --json`: `all_done`, 16 of 16 tasks complete.
- `openspec validate rollway-launches-a-planning-run-on-a-drive-with-no-cloud --strict`: the change is valid.

## The other requirements

Each was read against the code and its tests, and is met.

| Spec | Requirement | Evidence |
|---|---|---|
| planning-briefs | Takes what is due and gives the brief | `tests/composed.rs`, `tests/properties.rs` |
| planning-briefs | One repository, and one claim, due for several reasons is one entry | cases of `tests/composed/`, `tests/properties.rs` |
| planning-briefs | A claim or an intent given two ways is refused | cases of `tests/composed/` |
| planning-briefs | A brief fits a launch's parameters | `a_brief_at_the_bound_and_one_past_it` |
| planning-briefs | The module composes and reads; one script builds each module | `crates/brief/tests/wasm/cases.test.mjs`, 41 pass; `rules:test`, 197 pass |
| planning-briefs | The flake gives the brief's module | `nix/tests/lib.nix`, `nix/tests/packages.nix`, evaluated and not built |
| planning-asks | Each requirement | `ask::tests::brief`, `ask::tests::launch`, `ask_takes_a_repository_and_claims`, `an_ask_end_to_end` |
| planning-runs | The run's place from flume | the unit tests `the_runs_place_*` |

The fields that the ask reads of `boom repo show`, `boom query` and `flume clone` are in the answers of this host's programs. No launch was made against the real flume.
