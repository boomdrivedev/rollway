# Verification

Verified at dcbb5814, against `bolt/rollway-starts-any-piece-from-words` at bafa8842.

**Outcome: the checks pass and the work meets each requirement.**

## The gate

`sluice exec bolt/rollway-starts-any-piece-from-words`, run once with no command after it: exit 0, `passed: 19 tasks (3 replayed)`, `recorded 16 results under their keys for dcbb581`. Sluice itself ran `rules:lint` again inside that run, since it held no recorded result for it, and it passed. The gate holds the static layer and the specs: format, lint, type checks, licenses, commits and `root:openspec`. It runs no test.

## OpenSpec

- `openspec instructions apply --change rollway-stands-on-the-present-weir --json`: `all_done`, 19 of 19 tasks done.
- `openspec validate rollway-stands-on-the-present-weir --strict`: the change is valid.

## The requirements

Each was read against the code and the tests named here, and is met. The tests were read and not run in this stage.

| Spec | Requirement | Code | Tests |
|---|---|---|---|
| unit-runs | Each call to flume ends at its limit | `LAUNCH_FOR`, `SUBMIT_FOR` and `asked` in `flume.rs`; a stopped call takes the path of a refusal | `the_limit_of_each_call` |
| unit-runs | A read begins past the greatest number that Rollway holds | `flume_position` and `raised` in `tables.rs`, `judged` in `materialize.rs` | `an_end_read_once`, `a_start_and_an_end_in_one_read`, `the_position_selects_each_run_that_carries_a_number` |
| planning-asks | An ask's calls end at their limits | `ran` in `ask.rs` | the tests' `Keeping`, which holds each call of an ask to its limit |
| drive-store | The tables hold the position and when each unit entered the plan | `raised`, and the column `entered` of `units` | `the_position_is_the_greatest_number_of_a_run`, `when_a_unit_entered_the_plan` |
| drive-store | The store speaks versions 1, 2, 4 and 5, and a bolt's hold and release name their maker | `spoken` in `store/mod.rs` | `a_commit_of_another_version`, `the_makers_of_the_stores_events`, `a_policy_and_an_approval_in_one_commit`, `a_proposal_and_a_bolts_owner_in_one_commit`, `a_proposal_and_its_parts_in_one_commit` |

## The design

- Every weir crate in `Cargo.lock` is at 6d8c5e7f and every livestore crate at edeedc8a.
- Whether a bolt waits for an approval is decided in `due.rs` alone, and the match of flume's records in `records.rs` alone. `needs_approval`, `bound` and `literal`, and the store's `listed`, are gone.
- No commit of this change touches `sheet.rs`. It differs from the bolt's branch by 944f65a5, which came with a merge of earlier work.

## What was not run

- No test ran in this stage. The tasks record the apply stage's runs of them.
- No test holds the words of an ask's call that is stopped at its limit. The code names the call and the limit.
- No command was run against the real flume or boom.
