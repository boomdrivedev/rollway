# Verification report: rollway-host-gives-way-to-a-newer-one

The checks pass, each task is done, and the work meets each requirement as read in the code. No demand of the brief or of a rule was left without a task or a named departure. The change can be archived.

## Summary

| Dimension | Status |
|---|---|
| Completeness | 28 of 28 tasks done; each requirement of the three specs found in the code |
| Correctness | Each requirement is met; one scenario has no test of its own |
| Coherence | The design is followed, and each departure from a rule is named with why |

## The checks

`sluice exec bolt/your-plan-outlives-a-restart` was run once at 019acef9 and exited 0: "passed: 16 tasks (7 replayed)", "recorded 9 results under their keys for 019acef". These are the format, lint, type, license and spec checks that a merge into the bolt requires of what the change touched. They hold no tests, and this stage ran none. That the tests pass rests on the "Done when" of each task, which the apply stage ticked, and on `#check-fast` at the merge into main.

## OpenSpec

- `openspec instructions apply --change rollway-host-gives-way-to-a-newer-one --json`: state `all_done`, 28 of 28 tasks complete.
- `openspec validate rollway-host-gives-way-to-a-newer-one --strict`: "Change 'rollway-host-gives-way-to-a-newer-one' is valid".
- `openspec status`: proposal, specs, design and tasks are done.

## A read says that no resident runs

`the-service-manager-starts-each-resident@976f5b94d4e5` demands: "Where none answers a read, the client says that no resident runs." Section 8 of the tasks carries it.

- `next` in `crates/rules/src/reach.rs` gives a read `NoneRuns`, `NoneOfTheService` or `TooOld`. `Quiet` is left to `Own`, which the property test `over_all_facts` holds.
- `crates/rollway-command/src/store/reach.rs` says the words at once, once for a command, on standard error. `a_read_after_the_last_one_ended`, `none_beside_a_service` and `an_older_command_with_none_running` hold them.
- `a_first_yes_starts_the_resident` holds the line for `proposals`, `show`, `plan` and `status` of the program, and its absence with `--json` and beside a resident.
- With `--json` no line is said. The plan, the status and the proposals of a drive with no cloud give `run.resident` null; `show` and a drive with a cloud give nothing. Decision 8 of the design names this departure, with why.

## The requirements

This was read in the code and the tests.

### resident-reach

| Requirement | Where | Tests |
|---|---|---|
| A newer command has an older resident end | `store/reach.rs` `goes_on`, `asks` | `an_update`, `an_older_command_beside_a_resident`, `one_that_runs_on`, `a_newer_command_takes_over` |
| A process that Rollway starts by itself has no resident end | `Way::of`, `command.rs` `part_of` | `a_process_of_its_own`, `each_command_has_its_part` |
| A command waits for the service's next resident | `rules/src/reach.rs` | `the_service_starts_the_next_one`, `the_service_starts_none` |
| A service that starts the older version again is named | `keeps_the_ask`, `was_asked` | `a_service_that_was_not_updated`, `an_ask_that_says_nothing` |
| The first command that changes something starts the resident | `starts`, `resident/start.rs` `comes_up` | `the_first_that_changes_something`, `two_commands_at_once`, `one_that_does_not_come_up`, `a_first_yes_starts_the_resident` |
| A command starts no resident where a service keeps it | `lock::last_kept_by` | `none_beside_a_service` |
| A read that no resident answers says that none runs | `Reason::NoneRuns`, `says_why` | `a_read_after_the_last_one_ended`, `the_first_that_changes_something`, `a_first_yes_starts_the_resident` |
| An older command starts no resident | Weir's `reach` | `an_older_command_with_none_running` |
| The service manager starts the resident that a command wakes | `resident/start.rs` | `by_launchd`, `by_systemd`, `the_job_of_launchd`, `the_path`, `no_variable_of_the_command` |
| A service manager that refuses leaves the command to itself | `Starter::start` | `a_refusal`, `a_service_manager_that_refuses` |
| A resident of another folder or with no service manager is the command's own | `chosen`, `background::begin_host` | `what_starts_it`, and the resident's session in two end-to-end tests |
| What a command says of the resident is no part of its answer | `Reaching::says` | `an_older_command_with_none_running`, `a_first_yes_starts_the_resident`, `the_services_resident_takes_the_place_of_a_commands` |

### resident

| Requirement | Where | Tests |
|---|---|---|
| One resident runs for each user on a computer | `resident/lock.rs`, `host --managed` | `a_second_resident`, `host_alone_is_managed`, `a_plan_that_is_done` |
| The resident ends for a newer version | `resident/ending.rs`, `resident/asks.rs` | the tests with `give_way` in their names |
| A hand-over ends the resident as a stop does | `Host::until`, by Weir's `Run::stop` | `give_way_while_flume_and_timber_say_nothing`, `a_newer_command_takes_over` |
| The service's resident takes the place of a command's | `lock::take`, `Holder` | the tests of `resident/lock.rs`, `the_services_resident_takes_the_place_of_a_commands` |
| A resident that no service keeps ends for being idle | `resident/idle.rs`, `rules/src/rest.rs` | the tests of `resident/idle.rs` and `rest::` |

### drive-store

**A command of another build borrows the store**: `store/drive_store.rs` goes the way to the resident first, and then borrows as before.

## The rules

Each claim version that the proposal, the design and the tasks cite is the newest accepted one.

- `rollway-has-a-resident-rollway-host@809eca224870`: the rest of its point 1 is built. Its point 7 is with the unit `a-yes-starts-no-process-of-its-own`, which stands next in this bolt, as `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks.
- `the-service-manager-starts-each-resident@976f5b94d4e5`: met, with the departure for `--json` above. The design also goes one step past it: a command that finds none where a service kept the last one starts none, as the brief asks.
- `an-older-client-never-ends-a-newer-resident@6fc174497d27`: Weir judges the versions at both ends. For an hour after a service brought an older version back, that one serves newer commands. The design names this departure, with why.
- `a-resident-that-the-service-manager-runs-belongs-to-the-host@8988bb02fd47`: launchd and systemd get the program, `host`, the made `PATH` and the log alone. Where they refuse, nothing else is tried.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`: a hand-over goes through the one stop of 10 seconds, tested with a silent Flume and a silent Timber.
- `a-resident-writes-why-it-ends@9ad81850ea26`: each end has Weir's line.
- `a-tool-reads-its-version-from-the-package-that-installed-it@aaa7de0c898b`: both ends give the installer's version, and a command of none ends nothing.

## Artifacts

The brief names no artifact that shows what the work builds, so none was opened.

## Notes that hold nothing back

- **A hand-over beside a yes's run** has no test of its own. A yes's run is in a session of its own and no child of the resident, and `an_agent_at_work_for_an_hour` has a resident start none beside a run that holds the lock.
- Where approved work waits and none runs, `rollway proposals` says `No rollway host runs` before `Nothing runs on this drive`. The spec `plan-commands` asks that it say the second "first". Both come before the answer, and decision 8 of the design chooses both lines.
- No gate starts a resident by the real launchd or systemd, and systemd's part was not tried on a computer. The design names that risk.
- A computer's service has to run `rollway host --managed`. Its definition is in no file of this repository. Until it has the flag, commands take it that no service keeps the resident.

## Final assessment

No critical issue. Ready for archive.
