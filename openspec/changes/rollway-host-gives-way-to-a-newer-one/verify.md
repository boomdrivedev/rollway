# Verification report: rollway-host-gives-way-to-a-newer-one

The change is not archived. One demand of an accepted decision was carried by no task, and no text of the change names it as left out.

## Found work

### A demand that no task carried: a read says that no resident runs

`the-service-manager-starts-each-resident@976f5b94d4e5`, which the brief names, says of a client that no resident answers:

- "Any other says at once that none answers." This is a client that knows of a service, and did not see its resident end.
- "Where none answers a read, the client says that no resident runs."
- "On a bare install, a read after the resident ended for being idle says that no resident runs, until a change starts one."

Point 3 of the brief asks the same beside a service: no command starts one, and it "waits for the next one or says that none answers".

What was built says nothing on a read:

- `crates/rules/src/reach.rs:109` gives `Alone(Quiet)` for `Reads` with none running, and line 114 is reached there only after a hand-over. So a read beside a stopped service is silent too.
- `none_beside_a_service` and `the_first_that_changes_something` in `crates/rollway-command/src/store/reach.rs` hold that a read tells an empty text.
- The line that stood before, `Nothing runs on this drive`, comes only where approved work waits (`crates/rollway-command/src/commands/idle.rs`, `waits_for_a_person`). A resident ends for being idle only where none waits, so after that end no read says anything in its text.
- With `--json`, `run.resident` is null in the plan, the status and the proposals of a drive with no cloud. That part holds. `show` gives no such field, and a drive with a cloud has `run` null.

The texts of the change ask for this silence, and none names the departure:

- `specs/resident-reach/spec.md`, **The first command that changes something starts the resident**, scenario **A read on a bare install**: "each answers as it does with no resident".
- `specs/resident-reach/spec.md`, **A command starts no resident where a service keeps it**: only "one that can change something" says that none answers.
- `design.md`, decision 5 and the table of decision 8: no words for a read.

To mend it, the change needs a requirement with scenarios for a read that no resident answers, on a bare install and beside a service, the words, and a task. Or it names the departure from the decision, with why.

## Summary

| Dimension | Status |
|---|---|
| Completeness | 23 of 23 tasks done; 17 requirements added or modified, each found in the code |
| Correctness | Each requirement is met as the change words it; one scenario has no test of its own |
| Coherence | The design is followed; one demand of a named decision is not carried |

## The checks

`sluice exec bolt/your-plan-outlives-a-restart` was run once at a96662e6 and exited 0: "passed: 16 tasks", "recorded 16 results under their keys for a96662e". These are the checks of format, lint, types, licenses and specs that a merge into the bolt requires of what the change touched. They hold no tests.

## OpenSpec

- `openspec instructions apply --change rollway-host-gives-way-to-a-newer-one --json`: state `all_done`, 23 of 23 tasks complete, none open.
- `openspec validate rollway-host-gives-way-to-a-newer-one --strict`: "Change 'rollway-host-gives-way-to-a-newer-one' is valid".
- `openspec status`: proposal, specs, design and tasks are done.
- `openspec archive` was not run.

## The requirements

This was read in the code and the tests. A merge into the bolt runs no tests, and this stage ran none beside the checks above.

### resident-reach

| Requirement | Where | Tests |
|---|---|---|
| A newer command has an older resident end | `store/reach.rs` `goes_on`, `asks` | `an_update`, `an_older_command_beside_a_resident`, `one_that_runs_on`, `a_newer_command_takes_over` |
| A process that Rollway starts by itself has no resident end | `Way::of`, `command.rs` `part_of` | `a_process_of_its_own`, `each_command_has_its_part` |
| A command waits for the service's next resident | `rules/src/reach.rs` | `the_service_starts_the_next_one`, `the_service_starts_none` |
| A service that starts the older version again is named | `keeps_the_ask`, `was_asked` | `a_service_that_was_not_updated`, `an_ask_that_says_nothing` |
| The first command that changes something starts the resident | `starts`, `resident/start.rs` `comes_up` | `the_first_that_changes_something`, `two_commands_at_once`, `one_that_does_not_come_up`, `a_first_yes_starts_the_resident` |
| A command starts no resident where a service keeps it | `lock::last_kept_by` | `none_beside_a_service` |
| An older command starts no resident | Weir's `reach` | `an_older_command_with_none_running` |
| The service manager starts the resident that a command wakes | `resident/start.rs` | `by_launchd`, `by_systemd`, `the_job_of_launchd`, `the_path`, `no_variable_of_the_command` |
| A service manager that refuses leaves the command to itself | `Starter::start` | `a_refusal`, `a_service_manager_that_refuses` |
| A resident of another folder or with no service manager is the command's own | `chosen`, `background::begin_host` | `what_starts_it`, and the session of the resident in two end-to-end tests |
| What a command says of the resident is no part of its answer | `Reaching::says` | `an_older_command_with_none_running`, `the_services_resident_takes_the_place_of_a_commands` |

### resident

| Requirement | Where | Tests |
|---|---|---|
| One resident runs for each user on a computer | `resident/lock.rs`, `host --managed` | `a_second_resident`, `host_alone_is_managed`, `a_plan_that_is_done` |
| The resident ends for a newer version | `resident/ending.rs`, `resident/asks.rs` | the tests with `give_way` in their names |
| A hand-over ends the resident as a stop does | `Host::until`, by Weir's `Run::stop` | `give_way_while_flume_and_timber_say_nothing`, `a_newer_command_takes_over` |
| The service's resident takes the place of a command's | `lock::take`, `Holder` | the tests of `resident/lock.rs`, `the_services_resident_takes_the_place_of_a_commands` |
| A resident that no service keeps ends for being idle | `resident/idle.rs`, `rules/src/rest.rs` | the tests of `resident/idle.rs`, `the_time_and_each_thing_that_is_no_rest` |

### drive-store

**A command of another build borrows the store**: `opened_by_its_ledger` in `store/drive_store.rs` goes the way to the resident first, and then borrows as before. The tests `of_another_build` hold it.

The scenario **A hand-over beside a yes's run** has no test of its own. A yes's run is in a session of its own and is no child of the resident, `a_closed_window_ends_no_run` holds the first, and `an_agent_at_work_for_an_hour` has a resident start none beside a run that holds the lock. A test of the whole is a suggestion.

## The rules

- `an-older-client-never-ends-a-newer-resident@6fc174497d27`: Weir judges the versions at both ends. For an hour after a service brought an older version back, that one serves newer commands. Section 9 of the design names this departure, with why.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`: a hand-over goes through the one stop of 10 seconds, with a silent Flume and a silent Timber in a test.
- `a-resident-writes-why-it-ends@9ad81850ea26`: each end has Weir's line.
- `a-resident-that-the-service-manager-runs-belongs-to-the-host@8988bb02fd47`: launchd and systemd get the program, `host`, the made `PATH` and the log alone.
- `a-tool-reads-its-version-from-the-package-that-installed-it@aaa7de0c898b`: both ends give the installer's version, and one of none ends nothing.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: point 7 of `rollway-has-a-resident-rollway-host@809eca224870` is with the unit `a-yes-starts-no-process-of-its-own`, which stands in the plan. The silence of a read is named nowhere.
- `the-service-manager-starts-each-resident@976f5b94d4e5`: met but for the demand above.

No gate starts a resident by the real launchd or systemd. The design names that risk.

## Artifacts

The brief names no artifact that shows what the work builds, so none was opened.

## Final assessment

One critical issue found, the demand above. Fix it before archiving.
