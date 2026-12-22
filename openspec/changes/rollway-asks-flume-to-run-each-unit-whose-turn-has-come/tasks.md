# Tasks

Work in the place, on
`change/rollway-asks-flume-to-run-each-unit-whose-turn-has-come`. Each
test that a task names is new, and its name is the one that the check
runs. A check that runs no test does not pass its task: read the count.

## 1. The units whose turn has come

- [x] 1.1 Add `turns(&Standing)` to `crates/rules` and export it, giving each queued unit whose start the judge takes and whose bolt is not held, in the order of design 2. Add to `crates/rules/tests/properties.rs` the property `turns_are_the_starts_the_rules_take_outside_held_bolts`, over the generator's standings, and beside it the example `a_held_bolts_unit_has_no_turn`. Check: `sluice exec main -- moon run rules:test-files -- --test properties turn`.

## 2. What a pass reads from Rollway's store

- [x] 2.1 Give `Reading` in `crates/rollway/src/store/drive_store.rs` the method `position`, the greatest `seq` of the events that the constant `RUNS` names, or 0 (design 5). Add the unit tests `the_position_is_the_greatest_number_of_a_run`, over an empty log, a log of version 1's runs and a log of version 2's, and `the_position_selects_each_run_that_carries_a_number`, which holds `RUNS` to the names of the Rust's list whose schema has `seq`. Check: `sluice exec main -- moon run rollway:test-files -- the_position`.
- [x] 2.2 Give `Reading` the method `runs`: each started unit's place and branch, and the moment each queued unit entered the plan, the `at` of its `v1.UnitAdded` or of the last `v1.ProposalAnswered` or `v5.PartAnswered` of its proposal, each named by its generated type (design 4). Add the unit test `when_a_unit_entered_the_plan`, with a unit added by a member, one approved whole and one approved by parts. Check: `sluice exec main -- moon run rollway:test-files -- when_a_unit_entered_the_plan`.

## 3. The calls to flume

- [x] 3.1 Add `crates/rollway/src/flume.rs`: the calls `flume launches`, `flume clone` and `flume launch` with their arguments, each run through weir-resident's seam `Run`, and the reader of each answer, which gives flume's `reason` for a refusal, and standard error where standard output is no JSON. Each read has the limit `weir_bounded::TRY_FOR`, and the launch has none. The file names no unit, bolt or pass (design 3). Add its unit tests on the kit's `Scripted`: `the_arguments_of_each_call`, `launches_and_ends_read`, `a_clone_with_a_folder_and_with_none`, `a_launch_taken`, `flumes_refusal_in_its_words` and `the_limit_of_each_call`, each answer in flume's own JSON. Check: `sluice exec main -- moon run rollway:test-files -- flume::`.
- [x] 3.2 Give `Host` the field `run`, the seam `Run`, bound in `main.rs` to `crates/rollway/src/programs.rs`, which runs each call through weir-resident's `Direct` on Rollway's state folder, and in `commands/support.rs` to the kit's `Scripted`, which the test holds a clone of. Check: `sluice exec main -- moon run rollway:lint`.
- [x] 3.3 Add `crates/rollway/src/commands/run.rs` with the launch of a unit and its brief, as design 3 gives them. Add its unit tests under `commands::run::launches`: `the_launch_of_a_bolts_unit`, which finds the bolt's name in no argument but the base and the brief and its id in none, `the_launch_of_a_chore` and `the_brief_of_a_unit`. Check: `sluice exec main -- moon run rollway:test-files -- commands::run::launches`.

## 4. From flume's records to runs

- [x] 4.1 Add to `crates/rollway/src/commands/run.rs` the function of design 4's table, from the standing, the units' runs and one read's records to the events to write, the standing they leave and the records that no run holds. Add its unit tests under `commands::run::records`: `a_start`, `a_merge`, `a_drop`, `a_start_and_an_end_in_one_read`, `a_kind_at_any_version`, `a_launch_of_an_earlier_unit_of_the_same_name`, `a_launch_that_made_no_place`, `places_of_no_unit`, `a_place_that_ended_done`, `a_landed_end_with_no_commit` and `a_launch_before_the_units_turn`. Check: `sluice exec main -- moon run rollway:test-files -- commands::run::records`.

## 5. The command

- [x] 5.1 Add the pass of design 1 to `commands/run.rs`, over `Host`, with its answer as text and as JSON (`started`, `merged`, `dropped`, `not_started`, `unrecorded`). Add its unit tests under `commands::run::pass`: `a_unit_launched_and_recorded`, `a_merge_that_brings_a_units_turn`, `nothing_to_do`, `a_held_bolt`, `two_bolts_and_a_chore`, `a_chores_start_holds_flumes_base`, `a_repository_with_no_clone`, `a_pass_that_stopped_after_its_launch`, `an_end_read_once`, `a_bolt_whose_branch_does_not_stand` and `a_pass_as_json`. Check: `sluice exec main -- moon run rollway:test-files -- commands::run::pass`.
- [x] 5.2 Have the pass refuse and fail as design 1 gives. Add the unit tests under `commands::run::fails`: `a_drive_with_the_cloud`, `flume_does_not_answer`, `the_read_after_the_launches_fails`, and `the_store_is_shut_while_flume_works`, whose `Run` opens the drive's store with no wait, on a thread and a runtime of its own, at each call, before `Scripted` answers. Check: `sluice exec main -- moon run rollway:test-files -- commands::run::fails`.
- [x] 5.3 Add `run`, with `--recipient`, to the command line in `main.rs`. Add to `crates/rollway/tests/binary.rs` the test `a_pass_with_a_stand_in_flume`: a scratch home whose store holds an approved plan of one unit, a stand-in `flume` script first on the `PATH` that answers `launches`, `clone` and `launch` in flume's JSON, then `rollway run --json` and `rollway plan --json`. Check: `sluice exec main -- moon run rollway:test-files -- --test binary a_pass_with_a_stand_in_flume`.

## 6. The skill

- [ ] 6.1 Say in `plugins/claude-code/skills/using-rollway/SKILL.md` what `rollway run` does, that it is refused on a drive with the cloud, that its answer names each unit that flume did not start, and that a planning run never runs it, each naming the claims it rests on. Check: `sluice exec main -- moon run claude-code:typecheck`.
- [ ] 6.2 Give `rollway run` in the table of `README.md`, and leave the launch of the plan's units out of its "Not built yet". Check: `git grep -n "rollway run" -- README.md`.
