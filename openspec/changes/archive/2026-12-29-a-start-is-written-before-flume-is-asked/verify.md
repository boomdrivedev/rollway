# Verification Report: a-start-is-written-before-flume-is-asked

Read at `40c9462f`, against `bolt/rollway-plans-itself-without-help` at `e0db6be7`, which the branch holds by a merge.

## Summary

| Dimension | Status |
|---|---|
| Completeness | 23/23 tasks; 27 requirements added or modified, each found; 3 removals confirmed |
| Correctness | 27/27 requirements hold in the code, by reading; two of their tests were run here |
| Coherence | The ten decisions of the design are followed |

No critical issue. One thing waits outside this change, under "Before the bolt lands".

## The checks

- `sluice exec bolt/rollway-plans-itself-without-help`: passed, 9 tasks, two of them replayed and run again since sluice had no result of them: format and lint of `rules` and `command`, lint of `rollway`, `claude-code:typecheck`, `nix:typecheck`, `root:format`, `root:openspec`.
- `openspec instructions apply --json`: `all_done`, 23 of 23.
- `openspec validate --strict`: valid. `root:openspec` found that the change archives to specs that pass it.
- These checks run no test, since no gate requires one. Two were run here by name, on the merged tree, and passed: `stopped_at_each_point_and_started_again` and `the_launch_of_a_bolts_unit`. For every other test this report says that it exists and what it holds, not that it was run here. The tasks record their runs.

## The requirements

| Requirement | Where it is built | What holds it |
|---|---|---|
| A unit's start is in the plan before its launch is asked for | `Plan::launch`, `Plan::start`, `Plan::ask` in `commands/run.rs` | `a_start_is_in_the_plan_while_flume_is_asked`, `a_unit_moved_before_its_start_is_written` |
| The launch of a unit's try has one id | `Plan::start`, `launch_of` | `a_unit_launched_and_recorded`, `a_second_try_has_another_id` |
| A start whose launch flume does not hold is asked for again | `Plan::unasked` | `a_start_whose_launch_flume_does_not_hold`, `a_start_whose_launch_flume_holds` |
| A pass that stops at any point starts no unit twice and loses none | the order of `Plan::launch` | `stopped_at_each_point_and_started_again`, each call, before and after, taken and refused |
| A unit's launch is never asked for without its id | `flume::launch`; the fallback is in `Bolts::start` | `the_id_of_a_launch`, `a_bolts_launch_whose_id_flume_does_not_take` |
| flume says which branch is a repository's default | `flume::default_branch`, `Asking::branch` | `the_default_branch_of_a_repository`, `a_unit_with_no_bolt_starts_from_the_default_branch`, `a_default_branch_that_flume_does_not_give` |
| A launch is matched by what Rollway asked | `Places`, `ended_unit`, `unread_unit` in `crates/rules/src/records.rs` | `a_record_is_a_units_by_its_launchs_id`, `a_launch_by_hand_of_a_units_name`, the tests of `commands::run::records` |
| A unit that flume does not start stops no other | `Plan::ask`, `Plan::refused` | `a_bolt_whose_branch_does_not_stand`, `a_kind_that_no_lock_records_and_then_does`, `a_flume_that_did_not_run` |
| The answer, and a read that fails after the launches | `Pass::took`, `Pass::numbered`, `Pass::answer` | `a_pass_as_json`, `the_read_after_the_launches_fails` |
| A follow under a slow flume, and what reads as not recorded | `running`, `over`, `passed` in `commands/follow.rs` | `a_start_that_no_pass_read`, `a_slow_flume_at_a_pass`, `a_follow_names_a_start_that_flume_does_not_take` |
| Work dropped, moved or changed during a pass | `Plan::passed_over` | `work_dropped_while_a_pass_launches` |
| The start of a unit's try, and of a bolt's | `tries::start` in `crates/rules/src/tries.rs` | `a_start_names_its_launch_and_its_number`, `a_bolts_start_changes_nothing`, two cases with snapshots, the properties |
| The tables hold the plan, each try, and grow with each event | `store/materialize.rs`, `store/tables.rs`, `store/drive_store.rs` | `a_units_try_read_back`, `a_start_that_the_rules_refuse_is_passed_over`, `the_runs_of_units_by_launch_and_by_place` |
| A start passes the kind on as it was typed | `commands/start.rs` | `a_kind_that_flume_refuses`, whose unit came back |

The merge with the bolt keeps both sides. A unit's launch gives its start's id and branch, and the title that its work lands under. The default branch and the kinds come from one call of flume. Each modified requirement was compared with the spec as it stands: none takes out words that the bolt added, and `unit-starts` keeps the sentence on a kind that lands nothing.

The other modified requirements of `unit-runs` keep their behavior in new words, and their tests stand.

Removed, and gone from the code: a dropped unit named as flume was asked for it, and `launched` and `launched_unread` of a drop.

## The rules

- `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4` and `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`: kept for a unit. No unit is found by a name, a kind, a branch or a time. Each ask has a limit, and a second one gives the same id.
- Both claims bind a bolt too. The change leaves that part out, as the answer to the propose stage's question settled, and the proposal and the design name it. The answer picks what this unit builds and is no rule for other work, so it needs no claim.
- The other rules that the proposal and the design name were held against the code, and none is broken.
- No demand was found that no task carried.

The brief names no artifact that shows what the work builds, so none was opened.

## Before the bolt lands

The bolt's part is in no plan yet. `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks for a planned unit before the change lands. `a-bolts-start-is-written-before-flume-is-asked` is not in the drive's plan, and no proposal waits. The answer to the propose stage says that it is written in the second plan, which comes before the bolt lands, so no task of this change carries it.

## Suggestions

- No test runs a whole pass over a flume that does not know `--id`. The test of the call shows that it is asked once and gives no refusal, and `a_flume_that_did_not_run` shows what a pass does with such an answer.
- `rollway plan --json` now reads flume's store from its start wherever a unit has started, as decision 9 says. Its cost on a working drive was not measured.
