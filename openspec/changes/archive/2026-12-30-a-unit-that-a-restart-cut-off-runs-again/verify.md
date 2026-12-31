# Verify: a-unit-that-a-restart-cut-off-runs-again

Verified on `change/a-unit-that-a-restart-cut-off-runs-again` at `7da054ff`, 2026-12-30. The gate passes, each requirement and scenario is met, and no demand is left without a task. The change is archived with this report.

## The gate

`sluice exec bolt/your-plan-outlives-a-restart` ran once, with no command after it, and exited 0: "passed: 7 tasks", "recorded 7 results under their keys for 7da054f".

The gate runs no test of the crates, and this stage ran none. Below, "test" names a test that was read against its scenario. That it passes rests on the ticked tasks 5.2 and 5.3 of the apply stage.

The bolt has moved on since this branch was cut, and that is not taken in here. `git merge-tree` finds no conflict, and none of the bolt's newer commits touches a file of this change or one of the three specs that it writes.

## OpenSpec

- `openspec instructions apply --change a-unit-that-a-restart-cut-off-runs-again --json`: `state` is `all_done`, 19 of 19 tasks.
- `openspec validate a-unit-that-a-restart-cut-off-runs-again --strict`: "Change 'a-unit-that-a-restart-cut-off-runs-again' is valid".

## Requirements and scenarios

The tests of `unit-runs` are in `commands/follow.rs` where no other file is named, and those of `plan-commands` in `commands/plan.rs`.

| Requirement | Scenario | Proof | Met |
|---|---|---|---|
| A follow starts work again that a restart cut off | A stage cut off before its first commit, and one after it | test `a_stage_that_a_restart_cut_off`, with the events of the store | yes |
| | A bolt and a fix cut off | test `a_bolt_and_a_fix_that_a_restart_cut_off` | yes |
| What no restart cut off waits as before | A question, and an agent lost for another reason | test `what_no_restart_cut_off`, also an unknown value and a hold | yes |
| | A single pass | the same test, its last part | yes |
| | A planning run that was cut off | test `a_planning_run_that_a_restart_cut_off` in `commands/ask.rs` | yes |
| One stop gives one retry | A run that ends before its answer | test `a_retry_whose_answer_no_run_read`, first case | yes |
| | An answer that never comes | the same test, second case | yes |
| | Two restarts within ten minutes | test `two_restarts_within_ten_minutes` | yes |
| A follow says that cut-off work goes on | A restart and a sign-out | test `a_stage_that_a_restart_cut_off` holds the whole text of the run | yes |
| A retry that flume keeps refusing is left to the person | Two refusals | test `a_retry_that_flume_refuses`, which also holds the 30 minutes with no answer | yes |
| | One refusal | the same test | yes |
| A retry holds back no other place | A slow retry beside another unit | test `a_slow_retry_beside_another_unit` | yes |
| | The limit of the retry | test `the_limit_of_each_call` in `flume.rs` | yes |
| Work that a run takes up again does not wait for the person | A cut-off unit beside a run | test `a_unit_that_a_restart_cut_off` | yes |
| | A cut-off unit with no run | the same test, also beside a single pass | yes |
| | A retry that flume refused | the same test, where the follow left it to the person | yes |
| | A cut-off fix of a bolt | test `a_fix_that_a_restart_cut_off` | yes |
| A place that stopped never reads as at work | An agent that stalled | as before: `place_stands` reaches it unless the run said last that the unit goes on | yes |
| | A cut-off agent whose status comes late | test `a_unit_that_a_restart_cut_off`, its last case, and `the_last_wait_of_a_place` in `commands/known.rs` | yes |
| A record keeps its first word | Work that goes on after a restart | test `a_record_keeps_its_first_word` | yes |
| | A landing in two looks, a record longer than the width | not changed by the work | yes |

`--json` gives `change` as `goes_on` by the name of `What::GoesOn`. No test holds that word as JSON.

## The design

Each of the six decisions is built as it is written. The choices that it left open stand under their tasks, each with its reason.

## The rules

- `rollway-has-a-resident-rollway-host@809eca224870`, point 6: kept. The retry names the question, and `cut_off_by` alone decides. The other points are the resident's, which the unit `rollway-host-goes-on-with-your-plan` of the same bolt holds, at work now (`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`).
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238`: kept. Work that goes on by itself is no wait on the person. Work left to them says so, with why and the command.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: kept. The key is read from Flume's store. Only the made-up Flume of the tests puts one together.
- `a-call-that-can-wait-never-holds-a-queue@86cf773b3995`: kept. Each ask is a task of its own, with five minutes for the retry and the family's limit for the read of the key. `hear` awaits only a task that has ended.
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`: kept. `hear` forgets what was read of the place, so a second ask follows a new read, 30 seconds later at the earliest.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: kept by `crates/rules/src/cut_off.rs`.
- `a-unit-that-came-back-is-tried-again-or-dropped@1836fc544649`: not touched. This is a retry of a stage inside a live place.
- `a-released-schema-version-only-grows@0255d45b5e20`: kept. No event, property or schema changes.
- `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`: the made-up Flume has no test of its own.
- `code-behaves-correctly-under-load@7802bfe8bd6c`: the tests force their orders of events on the kit's clock.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c` and `public-design-names-no-client@9af78a449ba8`: kept in what the change adds.
- `a-contribution-comes-in-with-a-dco-sign-off`: each commit is signed off.

Each demand of the brief is carried by a task: its four points of what becomes true by groups 2 to 4, what stays by 1.5 and 3.6, the traps by 2.2, 3.2, 3.3 and 3.5, the red tests by group 1, and the checks by group 5.

## The artifacts of the brief

The brief names no drawing, screen or other artifact that shows what the work builds. Its two claims opened with `boom show`, and its unit with `rollway show`.

## Not verified

- No published Flume gives `cut_off_by`, so the work was held against the forms that the brief fixes and a made-up Flume that answers in them, never against a real one. Flume's own commit, which the design cites, was not read here.

## Noted, and asked by no rule

- Where Flume says that it took a retry and still shows the same question 30 minutes later, the words are `Flume gave no answer to the retry for 30 minutes`, though it did answer. Decision 4 has these words wherever no ask was refused.
