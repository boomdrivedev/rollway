# Verify: rollway-host-goes-on-with-your-plan

Verified on `change/rollway-host-goes-on-with-your-plan` at `0633d724`, 2026-12-30. The gate passes and the work meets its specs. The change is not archived: one demand has no task, and the branch does not merge into its bolt.

## What was found

### 1. A demand that no task carried: a planned unit for each part that is left out

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: "A planned piece of work holds each such part before the change lands." The claim lets a part go without one where a person agreed to leave it out.

`proposal.md` names the parts, says that the plan holds no unit for them, and says that the rule asks for one before this lands. No task of `tasks.md` carries that. On 2026-12-30 the plan of the drive `local` still holds none: no unit is queued, and no proposal waits. These parts of `rollway-has-a-resident-rollway-host@809eca224870` have no unit:

- Points 2 and 4: the resident's socket, its lead of the stores, the commands that ask it, and the events by which it hears of news.
- Point 1: the hand-over to a newer resident, and the start by a command on a bare install (`the-service-manager-starts-each-resident@976f5b94d4e5`).
- Point 3: nothing new starts on a drive while it joins a cloud.
- Point 7: a yes starts no process of its own.

The brief says of point 4 and point 7 that a later plan holds them. It says nothing of the others.

What mends it: a task, and a proposal to Rollway with a unit for each part, or a person's word that a part is left out.

### 2. The branch conflicts with its bolt

`bolt/your-plan-outlives-a-restart` stands at `8de9f95f`, and this branch was cut at `8e0ac593`. `git merge-tree` finds conflicts in two files under `crates/rollway-command/src/commands/`:

- `follow.rs`, one place
- `plan.rs`, two places

The bolt holds the unit `a-unit-that-a-restart-cut-off-runs-again` since, which changes how a run and the plan read a place that a restart cut off. The gate's pass at `0633d724` says nothing of the two together. What mends it: take the bolt in with a merge, then run the checks and the tests of `command` and `rules` again.

### 3. The archive would undo a requirement of the bolt

The bolt's `openspec/specs/terminal-output/spec.md` has, in `A record keeps its first word`, the first word `goes on` and the scenario `Work that goes on after a restart`. This change's delta replaces the whole requirement, and holds neither. Archived over the bolt's spec, it takes both out while the code keeps them. What mends it: after the merge, write the delta from the bolt's text, with this change's `Nothing` and its scenario added.

The delta of `plan-commands` changes other requirements than the bolt did. The bolt changed none of the specs `background-runs`, `member-answers` and `unit-starts`.

## The gate

`sluice exec bolt/your-plan-outlives-a-restart` ran once, with no command after it, and exited 0: "passed: 9 tasks", "recorded 9 results under their keys for 0633d72".

The gate runs no test of the crates, and this stage ran none. Below, "test" names a test that was read against its scenario. That it passes rests on the apply stage's ticked tasks.

## OpenSpec

- `openspec instructions apply --change rollway-host-goes-on-with-your-plan --json`: `state` is `all_done`, 18 of 18 tasks.
- `openspec validate rollway-host-goes-on-with-your-plan --strict`: "Change 'rollway-host-goes-on-with-your-plan' is valid".
- `openspec archive` was not run.

## Requirements and scenarios

Each requirement has its code, and each scenario was held against a test. Files are under `crates/rollway-command/src` where no other folder is named.

| Requirement | Proof | Met |
|---|---|---|
| One resident runs for each user on a computer | `resident/lock.rs`: `a_second_resident`, `a_look_at_the_moment_of_a_start`; `command.rs`: `host_takes_no_drive`; `tests/end_to_end/resident.rs`: `a_resident_that_is_killed_twice` | yes |
| The resident keeps each drive that the computer lists | `resident/mod.rs`: `a_drive_that_is_added_and_one_that_goes`, `a_drive_that_fails_beside_another` | yes |
| The resident starts the run of a drive that has something due | `resident/drive.rs`: `a_run_that_was_killed`, `a_yes_at_the_moment_of_a_look` in both orders, `a_run_at_work_at_each_look` | yes |
| What is due is what a run would take further | `for_a_run` in `crates/rules/src/due.rs`, with its table of plans in `crates/rules/tests/rules/due.rs` | yes |
| Work that waits for the person starts no run | `ten_looks_at_what_waits_for_the_person`, `an_approval_of_an_older_head` | yes |
| The resident starts nothing where a cloud leads or a file does not read | `a_drive_that_an_account_attaches`, `an_accounts_file_that_does_not_read` | yes |
| A run that ended is started again | `a_run_that_ends_with_a_silent_flume`; the limit by `how_a_run_ended` | yes |
| A run that ends soon is tried again later and later | `a_run_that_dies_at_its_start`; `crates/rules/tests/rules/pace.rs`, five values and one property | yes |
| A resident at rest starts no process | `ten_looks_at_what_waits_for_the_person`, whose store opens no more after the first look; `a_drive_with_no_store` | yes |
| The resident ends within its bound and takes its children with it | `a_resident_that_is_told_to_stop`, `a_resident_that_is_killed_twice`, `a_stop_while_timber_does_not_answer` | yes |
| The resident hears of news at its looks alone | no socket in the code, and the start of a run by a yes is unchanged | yes |
| The lines after a pause say how long nothing ran | `commands/follow.rs`: `a_run_that_went_on_after_a_pause`, `a_new_yes_that_no_run_went_on_from`; `commands/idle.rs`: `how_much_a_run_went_on_with` | yes |
| A run that ends as the last one did adds no line | `ten_runs_with_the_same_end_and_their_kept_lines`; `background.rs`: the three tests `kept_lines_…` | yes |
| A run's end says whether the store alone takes the plan further | `commands/follow.rs`: the six tests with `settled` in their names; `commands/watch.rs`: `a_window_prints_nothing_of_a_settled_end` | yes |
| A yes starts the work in the background; a run that dies loses nothing; a signed unit starts at once | `commands/watch.rs`: `an_answer_with_no_run_while_the_resident_runs`, `a_dead_run_while_the_resident_runs` | yes |
| An answer that approves names the command that follows the work | `commands/answer.rs`: `a_drop_that_approves_while_the_resident_runs` | yes |
| A command that reads the drive says first where nothing runs its work | `commands/idle.rs`: `nothing_is_said_of_a_run_while_the_resident_runs`, and the test of the plan with and without a resident | yes |
| The plan says why the resident starts no run; the JSON of a run gives the resident | `commands/idle.rs`: `a_drive_whose_run_ends_soon`; `commands/plan.rs`: `the_plan_of_a_drive_whose_run_ends_soon` | yes |
| A record keeps its first word | `a_run_that_went_on_after_a_pause`, for the line after a pause in both looks | yes, but see 3 |

The seven red tests that the brief asks for are all there.

## The design

The nine decisions are built as they are written.

## The rules

- `rollway-has-a-resident-rollway-host@809eca224870`: points 3 and 5 and the look of each minute are built, and point 1 without the hand-over. The spec, `README.md` and `proposal.md` say that the sockets and the events are not built, as the brief asks. Point 6 is the bolt's other unit.
- `the-service-manager-starts-each-resident@976f5b94d4e5`: kept in what is built. The resident does not end for being idle, and no read starts one.
- `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7b248f387bd7`: kept.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`: its bounds are kept, since the wait on Timber's command takes the stop's halt. Its text also says that a resident starts no command of another resident's tool. Where Timber's socket does not answer, the opening of the store runs Timber's command. `design.md` names that departure and why.
- `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`: kept by `read_host_drives`.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: kept by `due.rs` and `pace.rs` of the rules.
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238`, `a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec`, `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`: kept by the note and the log.

## Artifacts

The brief names no artifact that shows what the work builds. It names Millpond's resident as the pattern of the code, which this stage did not open.
