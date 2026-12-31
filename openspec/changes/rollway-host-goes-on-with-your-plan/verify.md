# Verify: rollway-host-goes-on-with-your-plan

Verified on `change/rollway-host-goes-on-with-your-plan` at `4070501b`, 2026-12-30, against `bolt/your-plan-outlives-a-restart` at `8de9f95f`. The checks pass and the work meets its specs. The change is not archived yet: the four units for the parts that it leaves out wait for a member's yes.

## What is open: a yes, or a person's word

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks that the plan holds a unit for each part before the change lands, or that a person agreed to leave the part out. Task 6.1 carries this, and its proposal is there: `01a2c9f71940ce13a5b53785b783f305` on the drive `local`, with `rollway-host-serves-the-plan`, `rollway-host-gives-way-to-a-newer-one`, `nothing-new-starts-while-a-drive-joins-a-cloud` and `a-yes-starts-no-process-of-its-own`.

At the end of the checks the proposal was still `waiting`, so the plan holds none of the four. `proposal.md` says that this change lands only after the yes, and that no agent gives it. Once this stage delivers, the change goes on into its bolt, and with no other unit in the plan the bolt goes on to main by itself. So the answer is needed before the archive. The apply stage has nothing to do for it.

## The gate

`sluice exec bolt/your-plan-outlives-a-restart` ran once, with no command after it, and exited 0: "passed: 9 tasks (1 replayed)", "recorded 8 results under their keys for 4070501".

The gate of a bolt runs no test of the crates, and this stage ran none. Below, a test is named where it was read against its scenario. That the tests pass rests on the ticked tasks 7.3, 7.4 and 7.5 of the apply stage, and on the gate of main, which runs them.

## OpenSpec

- `openspec instructions apply --change rollway-host-goes-on-with-your-plan --json`: `all_done`, 24 of 24 tasks.
- `openspec validate rollway-host-goes-on-with-your-plan --strict`: "Change 'rollway-host-goes-on-with-your-plan' is valid".
- Each requirement that a delta modifies was compared with its spec on this branch, which holds the bolt: no scenario is lost, and `A record keeps its first word` keeps `goes on` and its scenario.
- `openspec archive` was not run.

## What the last report found

- The parts left out have a task and a proposal. The yes is what is open.
- The bolt is merged in: its head is an ancestor of this branch, and no conflict mark is left.
- The delta of `terminal-output` holds what the bolt added.

## Requirements and scenarios

Files are under `crates/rollway-command/src` where no other folder is named.

| Requirement | Proof | Met |
|---|---|---|
| One resident runs for each user on a computer | `resident/lock.rs`: `a_second_resident`, `a_look_at_the_moment_of_a_start`; `command.rs`: `host_takes_no_drive`; `tests/end_to_end/resident.rs`: `a_resident_that_is_killed_twice` | yes |
| The resident keeps each drive that the computer lists | `resident/mod.rs`: `a_drive_that_is_added_and_one_that_goes`, `a_drive_that_fails_beside_another` | yes |
| The resident starts the run of a drive that has something due | `resident/drive.rs`: `a_run_that_was_killed`, `a_yes_at_the_moment_of_a_look` in both orders, `a_run_at_work_at_each_look` | yes |
| What is due is what a run would take further | `for_a_run` in `crates/rules/src/due.rs`; `store/drive_store.rs`: `the_places_of_the_bolts_by_the_store_alone` | yes |
| Work that waits for the person starts no run | `ten_looks_at_what_waits_for_the_person`, `an_approval_of_an_older_head` | yes |
| The resident starts nothing where a cloud leads or a file does not read | `a_drive_that_an_account_attaches`, `an_accounts_file_that_does_not_read` | yes |
| A run that ended is started again | `a_run_that_ends_with_a_silent_flume`; the limit by `how_a_run_ended` | yes |
| A run that ends soon is tried again later and later | `a_run_that_dies_at_its_start`; `crates/rules/tests/rules/pace.rs` | yes |
| A resident at rest starts no process | `ten_looks_at_what_waits_for_the_person`, `a_drive_with_no_store` | yes |
| The resident ends within its bound and takes its children with it | `a_resident_that_is_told_to_stop`, `a_resident_that_is_killed_twice`, `a_stop_while_timber_does_not_answer` | yes |
| The resident hears of news at its looks alone | no socket in the code, and a yes starts its run as before | yes |
| The lines after a pause say how long nothing ran | `commands/follow.rs`: `a_run_that_went_on_after_a_pause`, `a_new_yes_that_no_run_went_on_from`; `commands/idle.rs`: `how_much_a_run_went_on_with` | yes |
| A run that ends as the last one did adds no line | `ten_runs_with_the_same_end_and_their_kept_lines`; `background.rs`: the tests `kept_lines_…` | yes |
| A run's end says whether the store alone takes the plan further | `commands/follow.rs`: the tests with `settled` in their names; `commands/watch.rs`: `a_window_prints_nothing_of_a_settled_end` | yes |
| A yes starts the work in the background; an approval with no window; a run that dies loses nothing; a signed unit starts at once | `commands/watch.rs`: `an_answer_with_no_run_while_the_resident_runs`, `a_dead_run_while_the_resident_runs` | yes |
| An answer that approves names the command that follows the work | `commands/answer.rs`: `a_drop_that_approves_while_the_resident_runs` | yes |
| A command that reads the drive says first where nothing runs its work | `commands/idle.rs`: `nothing_is_said_of_a_run_while_the_resident_runs`; `commands/plan.rs`: `the_plan_while_the_resident_runs` | yes |
| The plan says why the resident starts no run; the JSON of a run gives the resident | `commands/idle.rs`: `a_drive_whose_run_ends_soon`; `commands/plan.rs`: `the_plan_of_a_drive_whose_run_ends_soon` | yes |
| A record keeps its first word | `a_run_that_went_on_after_a_pause`, for the line after a pause in both looks | yes |

The seven red tests of the brief are all there. Design decision 9, the resident's run beside a stage that a restart cut off, has `a_unit_cut_off_for_the_host_goes_on_after_the_pause` and `a_question_cut_off_for_the_host_is_not_settled`.

## The rules

No demand was found that no task carried.

- `rollway-has-a-resident-rollway-host@809eca224870`: points 3 and 5 and the look of each minute are built, and point 1 without the hand-over. The spec and `README.md` say that the resident serves no socket yet and hears of news at its looks alone. `proposal.md` names each part left out and its unit. Point 6 is built by the bolt's unit `a-unit-that-a-restart-cut-off-runs-again`, and the resident's run does it too.
- `the-service-manager-starts-each-resident@976f5b94d4e5`: kept in what is built. The resident does not end for being idle, and no read starts one.
- `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7b248f387bd7`: kept.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`: its bounds are kept, since the wait on Timber takes the stop's halt. Its text also says that a resident starts no command of another resident's tool. Where Timber's socket does not answer, the opening of the store runs Timber's command. `design.md`, decision 10, names that departure.
- `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`: kept by `read_host_drives`.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: kept by `due.rs` and `pace.rs` of the rules.

## Artifacts

The brief names no mockup or drawing. It names Millpond's resident at `8ec798d9` as the pattern of the code, and `mod.rs` and the first 200 lines of `drive.rs` were read there. The lock with the process ID, `Run::start` and `Run::stop`, `Children::own`, the three signals, one task for each drive and the look of each minute are the same. Two things differ. The stop waits for no run to end by itself, for the reason in `design.md`, decision 8. The lock is tried for a second, for the reason in decision 1.
