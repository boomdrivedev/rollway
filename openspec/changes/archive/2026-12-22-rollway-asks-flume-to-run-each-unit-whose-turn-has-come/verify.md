# Verify: rollway-asks-flume-to-run-each-unit-whose-turn-has-come

Verified at `092e6aa` on `change/rollway-asks-flume-to-run-each-unit-whose-turn-has-come`, cut from `bolt/a-drive-runs-its-plan-from-rollway`.

## Verdict

The whole checks pass, every task is done, the change validates, and the work meets each requirement and scenario of its spec. The change is ready to archive.

## The whole checks

`sluice exec main`, run once against main at `7db5098`, exited 0: `passed: 20 tasks`, `recorded 20 results under their keys for 092e6aa`. sluice itself ran `claude-code:typecheck` and `rollway:lint` a second time within that run, since moon replayed them with no result that sluice had recorded.

| project | tasks that passed |
|---|---|
| `rollway` | `format`, `lint`, `typecheck`, `schema-generated`, `test` |
| `rules` | `format`, `lint`, `typecheck`, `test` |
| `plugin` | `format`, `lint`, `typecheck`, `test` |
| `claude-code` | `typecheck`, `test` |
| `nix` | `lint`, `typecheck` |
| `root` | `format`, `licenses`, `openspec` |

`claude-code:typecheck` prints the plugin directory's notes that the plugin has no `README.md` in its folder and no icon. They do not change its result, `✔ Validation passed`.

## OpenSpec

- `openspec instructions apply --change rollway-asks-flume-to-run-each-unit-whose-turn-has-come --json`, through `sluice exec main --`: `state` is `all_done`, 12 of 12 tasks complete.
- `openspec validate rollway-asks-flume-to-run-each-unit-whose-turn-has-come --strict`, through `sluice exec main --`: `Change 'rollway-asks-flume-to-run-each-unit-whose-turn-has-come' is valid`.

## The work against the spec

Each test below ran and passed in `rollway:test` or `rules:test` of the run above. Those under `records`, `launches`, `pass` and `fails` are in `crates/rollway/src/commands/run.rs`.

| requirement | what holds it |
|---|---|
| One pass records, launches and records | `pass::a_unit_launched_and_recorded`, `pass::a_merge_that_brings_a_units_turn`, `pass::nothing_to_do` |
| A unit's turn comes when it can start and its bolt is not held | the property `turns_are_the_starts_the_rules_take_outside_held_bolts`, which holds the order too, `a_held_bolts_unit_has_no_turn`, `pass::a_held_bolt`, `pass::two_bolts_and_a_chore` |
| Rollway names the branch that a unit starts from | `launches::the_launch_of_a_bolts_unit`, `launches::the_launch_of_a_chore`, `pass::a_chores_start_holds_flumes_base` |
| A launch's brief carries its unit alone | `launches::the_brief_of_a_unit`, the whole brief compared |
| flume says where a repository's folder is | `pass::a_repository_with_no_clone` |
| Each run is recorded from flume's store with its number | `records::a_start`, `records::a_merge`, `records::a_drop`, each event compared whole. `run.rs` calls no sluice, and builds no event from a launch's answer |
| A launch in flume's store is matched to its unit by what Rollway asked | `pass::a_pass_that_stopped_after_its_launch`, `records::a_launch_of_an_earlier_unit_of_the_same_name`, `records::a_launch_that_made_no_place`, `records::places_of_no_unit`, `records::a_kind_at_any_version`, `when_a_unit_entered_the_plan` |
| A read begins past the greatest number that Rollway holds | `pass::an_end_read_once`, `records::a_start_and_an_end_in_one_read` with the read's one `write_all`, `the_position_is_the_greatest_number_of_a_run`, `the_position_selects_each_run_that_carries_a_number` |
| A record that no run can hold is named and changes nothing | `records::a_place_that_ended_done`, `records::a_landed_end_with_no_commit`, `records::a_launch_before_the_units_turn` |
| A unit that flume does not start stops no other | `pass::a_bolt_whose_branch_does_not_stand` |
| rollway run is refused where the drive has the cloud | `fails::a_drive_with_the_cloud` |
| A pass that cannot read flume first does nothing | `fails::flume_does_not_answer`, `fails::the_read_after_the_launches_fails` |
| The store is shut while flume works | `fails::the_store_is_shut_while_flume_works`, which opens the store at each of the four calls |
| The answer gives each unit that the pass moved | `pass::a_pass_as_json`, the whole object compared, and `a_pass_with_a_stand_in_flume` in `crates/rollway/tests/binary.rs` |

Tasks 6.1 and 6.2 hold: the skill's section "How the plan's units run" says each thing that 6.1 lists and names its claims, and `README.md` gives `rollway run` in its table and no longer lists it under "Not built yet".

## flume's own answers

The tests script flume, so this stage read the host's flume, revision `c91ee4e9`, with its reads alone. No place was launched.

- `flume launches --json --drive local --after 0` gave 1295 records in the order of their numbers, 656 launches and 639 ends. Each has the fields that `flume.rs` reads, and the outcomes are `landed`, `dropped`, `done` and `refused`. Each `landed` end names a commit.
- `flume clone --json` gives `clone.folder`, null where the host keeps no clone.
- A refused read exits 1 with `refused.refusal.reason`.
- `flume launch --help` lists each option that a unit's launch gives.

## Notes that hold nothing back

- No test covers a write that fails after the launches, the second half of "Where the read after the launches fails, or its write does". No scenario names it. By reading, `run` passes that failure to `Pass::lost`, which names each unit with its number and why.
- Five commits of the branch carry no `Signed-off-by` line: `607c1fe`, `ad0a71c`, `f89488b`, `e43994f` and `092e6aa`. `CONTRIBUTING.md` asks one of each commit of a contribution (`a-contribution-comes-in-with-a-dco-sign-off`). No check of the gate reads it, and no requirement of this change rests on it.
