# Verification

Verified at 21ac55b, against `bolt/rollway-plans-a-drive-with-no-cloud` at 382a8d4.

**Outcome: the work falls short of one requirement, so the change is not archived.**

## What falls short

`planning-briefs`, "What is due is refused in words that name its field": the composition SHALL refuse what is due where it "gives a field in another form than the brief's". The brief's form of what is due, of a repository, a reason, a claim and an intent is a JSON object with named fields. `compose` takes a JSON list of the fields' values, in the order of the Rust struct, in place of the object, and gives a brief.

The module that the gate built, `target/wasm/rollway-brief`, was given what is due with one object replaced by a list of its values:

| What is due gives | Answer |
|---|---|
| `repositories[1].claims[0]` as `["a-b@3a91c0d2e8f4", "s", false, [...]]` | a brief, where a refusal that names `repositories[1].claims[0]` is due |
| `repositories[1].reasons[0]` as `["asked", null]` | a brief, where a refusal that names `repositories[1].reasons[0]` is due |
| `repositories[1]` as `["a/c", null, [...], [...]]` | a brief, where a refusal that names `repositories[1]` is due |
| the whole text as `["local", ["change"], [...], [...]]` | a brief, where a refusal is due |

The brief given is the right one for the values, so nothing wrong reaches a launch. What fails is the refusal.

The cause is that a derived `Deserialize` of a struct takes a sequence as well as a map. It holds for `Due` in `crates/brief/src/compose.rs`, and for `GivenRepository`, `Reason`, `GivenClaim`, `GivenIntent` and `GivenDueIntent` in `crates/brief/src/read.rs`. By the same derive, an entry of a claim's `intents` and of the due `intents` is open to it too; those two were not run. The case `text-that-is-a-list` gives `[]`, which is refused for its length alone, so no check fails.

`read` shares those structs. This requirement does not bind `read`, and task 2.4 keeps its 22 cases and their snapshots as they are.

## The gate

`sluice exec bolt/rollway-plans-a-drive-with-no-cloud`, run once with no command after it: exit 0, `passed: 28 tasks (4 replayed)`.

## OpenSpec

- `openspec instructions apply --change rollway-launches-a-planning-run-on-a-drive-with-no-cloud --json`: `all_done`, 17 of 17 tasks complete.
- `openspec validate rollway-launches-a-planning-run-on-a-drive-with-no-cloud --strict`: the change is valid.

## The rest of the requirement

A field of another type, one that is missing and one that is not taken were each given to the same module, at the top and in the second repository's lists. Each is refused at its place, such as `repositories[1].claims[0].held`. The snapshots hold the same for a field given twice.

## The other requirements

Each was read against the code and its tests, and is met.

| Spec | Requirement | Evidence |
|---|---|---|
| planning-briefs | Takes what is due and gives the brief | `tests/composed.rs`, `tests/properties.rs` |
| planning-briefs | One repository, and one claim, due for several reasons is one entry | cases of `tests/composed/`, `tests/properties.rs` |
| planning-briefs | A claim or an intent given two ways is refused | cases of `tests/composed/` |
| planning-briefs | A brief fits a launch's parameters | `a_brief_at_the_bound_and_one_past_it` |
| planning-briefs | The module composes and reads; one script builds each module | `crates/brief/tests/wasm/cases.test.mjs`, `rules:test` |
| planning-briefs | The flake gives the brief's module | `nix/tests/lib.nix`, `nix/tests/packages.nix`, evaluated and not built |
| planning-asks | Each requirement | `ask::tests::brief`, `ask::tests::launch`, `ask_takes_a_repository_and_claims`, `an_ask_end_to_end` |
| planning-runs | The run's place from flume | the unit tests `the_runs_place_*` |

The fields that the ask reads of `boom repo show`, `boom query` and `flume clone` are in the answers of this host's programs. No launch was made against the real flume.
