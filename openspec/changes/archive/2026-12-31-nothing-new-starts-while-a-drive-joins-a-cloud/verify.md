# Verify: nothing-new-starts-while-a-drive-joins-a-cloud

Verified on `change/nothing-new-starts-while-a-drive-joins-a-cloud` at `dafa7cde`, 2026-12-31, against `bolt/your-plan-outlives-a-restart` at `58bfddc5`, which this branch holds. The gate passes, by reading the work meets its specs, and no demand of a rule is left without a task. Nothing of the code changed since the last report, at `b8b8310e`.

## The two findings of the last report

1. **A planned unit for each part that is left out.** `proposal.md` and `design.md` now name both, by task 7.1. `rollway-asks-weir-whether-a-drive-is-joining` of `boomdrivedev/rollway` holds the body of `answer` in `crates/rollway-command/src/new_work.rs`, line 28, with Weir's pin and the seam's suite. `a-drives-owner-begins-its-join-to-a-cloud-and-can-give-it-up` of `boomdrivedev/boomdrive` holds the command that begins a join and gives it up. That each is planned rests on two answers of Boomdrive's planner of 2026-12-31, which flume keeps at this place. This computer lists no drive that holds either unit, so this stage did not see them in a plan.
2. **Standing requirements that the archived specs would contradict.** The delta of `unit-runs` now modifies four, by task 7.2. This stage searched the other standing specs for words that a join makes false, and found none.

## The gate

`sluice exec bolt/your-plan-outlives-a-restart` ran once, with no command after it, and exited 0: "passed: 7 tasks (5 replayed)", "recorded 2 results under their keys for dafa7cd".

The gate of a bolt runs no test of the crates, and this stage ran none. A test named below was read against its scenario. That it passes rests on the ticked tasks of the apply stage, and on the gate of main, which runs them.

## OpenSpec

- `openspec instructions apply --change nothing-new-starts-while-a-drive-joins-a-cloud --json`: 21 of 21 tasks done, as flume reads them too.
- `openspec validate nothing-new-starts-while-a-drive-joins-a-cloud --strict`: "Change 'nothing-new-starts-while-a-drive-joins-a-cloud' is valid".
- Each requirement that a delta modifies was compared with its spec: no scenario is lost.
- `openspec archive nothing-new-starts-while-a-drive-joins-a-cloud --yes`: "Specs updated successfully", seven specs, 10 requirements added and 9 modified.

## Requirements and scenarios

Files are under `crates/rollway-command/src` where no other folder is named.

| Requirement | Proof | Met |
|---|---|---|
| A unit's turn comes when it can start and its bolt has not come back | `crates/rules/src/turns.rs`; `properties.rs`: `new_work_that_may_not_start_is_held_back` | yes |
| A new unit makes the ask for a merge due to be taken back | `crates/rules/tests/rules/due.rs`: `new_work_alone_waits_for_a_join`; `commands/run.rs`: `joining_takes_no_merge_back` | yes |
| Nothing new starts while a drive joins a cloud | `commands/run.rs`: `joining_holds_back_what_never_started`, `joining_that_begins_during_a_pass`, `joining_that_begins_between_two_bolts`, `joining_that_nobody_knows_of` | yes |
| What has started goes on to its landing while a drive joins a cloud | `commands/follow.rs`: `joining_takes_a_bolt_at_work_to_its_landing`; `commands/run.rs`: `joining_leaves_a_start_that_flume_never_had` | yes |
| A follow ends where only a join holds the plan back | `commands/follow.rs`: `joining_that_is_given_up_while_a_unit_runs`, `joining_alone_is_left`, `joining_that_is_not_known_is_left` | yes |
| What is due is what a run would take further | `due.rs`, the same table; `resident/drive.rs`: `read` | yes |
| A resident at rest starts no process | `resident/drive.rs`: `joining_starts_no_run_for_what_never_started` | yes |
| The resident starts nothing new while a drive joins a cloud | `resident/drive.rs`: `joining_that_is_given_up_with_no_run_before`, `joining_that_is_given_up_after_a_run_ended_during_it`; `resident/mod.rs`: `joining_of_one_drive_beside_another` | yes |
| A run's end says whether the store alone takes the plan further | `background.rs`: `a_settled_end_of_an_older_file`; `commands/follow.rs`: `a_run_that_ends_during_a_join_is_settled`; `commands/watch.rs`, with `held` true | yes |
| A start by hand is refused while the drive joins a cloud | `commands/start.rs`: `joining_refuses_a_persons_start`, `joining_that_begins_during_a_start`, `joining_lets_a_session_with_a_place_propose` | yes |
| An ask is refused while the drive joins a cloud | `commands/ask.rs`: `joining_refuses_an_ask_before_any_call` | yes |
| The plan and the status say that a drive is joining a cloud | `commands/idle.rs`: `a_status_whose_unit_waits_for_a_join`; `commands/plan.rs`: `the_answer_by_which_a_unit_waits_for_a_join` | yes |
| A unit that waits for a join says so wherever the plan is shown | `commands/plan.rs`: `one_unit_of_three_waits_for_a_join`; `commands/unit.rs`: `a_unit_that_waits_for_a_join`; `commands/back.rs`: `a_unit_tried_again_waits_for_a_join` | yes |
| The JSON says whether new work may start | `commands/plan.rs`: `the_answer_by_which_a_unit_waits_for_a_join`, the drive with the cloud among its cases | yes |
| A yes says that its work waits for the drive's join to a cloud | `commands/answer.rs`: `joining_takes_a_yes_that_starts_nothing_yet`; `commands/approval.rs`: `joining_starts_no_unit_with_an_approval` | yes |
| One rule says what is due of a plan | `crates/rules/tests/rules/due.rs`: `each_case_is_due_as_its_snapshot`, `new_work_alone_waits_for_a_join` | yes |
| A pass takes the ask for a merge back for a new unit | `commands/run.rs`: `joining_takes_no_merge_back` | yes |
| A follow goes on until nothing of the plan is left to run | `commands/follow.rs`: `joining_alone_is_left`, `joining_beside_a_unit_that_came_back` | yes |
| A bolt from before its start was written goes on | `commands/run.rs`: `joining_holds_back_what_never_started`; `due.rs`, the rows of a bolt with no place | yes |

The six decisions of `design.md` are followed. The work does more in two places: a start is refused a second time where the join began while it was read, and the end of a join ends the resident's longer and longer wait after runs that died.

## The rules

Each claim that the change cites by version is accepted at that version.

- `rollway-has-a-resident-rollway-host@809eca224870`, point 3: the half behind the seam is built. It holds nothing back until `rollway-asks-weir-whether-a-drive-is-joining` lands, and nobody reads point 3 as done before.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: met by the planner's two answers, as said above.
- `each-answer-given-to-a-unit-becomes-a-claim-or-a-line-that-says-why-not@303e1904a833`: `design.md` has the line of the first answer. The two later answers name planned units alone, and a claim names no plan (`a-claim-or-narrative-describes-the-system-and-names-no-plan`), so no claim is proposed for them.
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238`: kept. A held unit names the join, and one that waits for something else as well names that.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: kept. `turns`, `held_back` and `due` decide from a value that they are given.
- `each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`: kept. `AskNewWork` is a field of each host.
- `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303` and `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: kept. Rollway reads no mark itself.
- `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4`: kept.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`: kept today. The question is asked in the look's own call. The seam takes no halt, so the unit that connects Weir must see that its answer can't hang.
- `a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec` and `every-tool-prints-an-error-in-one-json-form@964c1dff6018`: kept.
- `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`: the stand-in is a value with no logic and has no test. The seam's suite comes with the unit that connects Weir.

## Found beside the change

The proposal `01a2ca9e61786f6959ef3f892735fb10` of the drive `local` still waits for a member's yes. An earlier stage of this change made it for the part that asks Weir, and the planner has since said to leave that part for later. A yes would put that unit into this bolt, which would then wait for Weir. `rollway drop --drive local` drops it, signed by a member.

## Artifacts

The brief names no mockup or drawing, so none was opened.
