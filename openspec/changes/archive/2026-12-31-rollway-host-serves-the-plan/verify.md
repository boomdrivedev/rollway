# Verify: rollway-host-serves-the-plan

Verified on `change/rollway-host-serves-the-plan` at `fc4eab18`, 2026-12-31, against `bolt/your-plan-outlives-a-restart` at `5d3fd5ff`, which the branch holds. The checks pass, every task is done, OpenSpec finds the change valid, and the work meets each requirement and scenario. No demand of the rules or the brief lacks a task.

## A silent Timber

The requirement `A tool that does not answer holds up nothing else` holds for Timber as for Flume. `OnHost` in `timber.rs` tells a process that takes the connection and says nothing from a socket on which nothing listens. `Lead::read` in `resident/lead.rs` logs the first once for all drives, and an answer or an empty socket ends that. The resident asks again at the next opening, and not while the store stays open. Task 10.1 carries it.

An opening after a command handed a ledger over goes by that ledger and asks Timber nothing, also where the command's own ask failed. Decision 4 of `design.md` says so, and the requirement `The resident asks another tool only by its socket` allows it.

## The gate

`sluice exec bolt/your-plan-outlives-a-restart` ran once, with no command after it, and exited 0: "passed: 16 tasks (11 replayed)", "recorded 5 results under their keys for fc4eab1".

The gate of a bolt runs no test of the crates, and this stage ran none. A test named below was read or found by its name. That it passes rests on the ticked tasks of the apply stage.

## OpenSpec

Run with the pinned 1.14.3, by `devenv shell`:

- `openspec instructions apply --change rollway-host-serves-the-plan --json`: `all_done`, 38 of 38 tasks.
- `openspec validate rollway-host-serves-the-plan --strict`: "Change 'rollway-host-serves-the-plan' is valid".
- `openspec archive rollway-host-serves-the-plan --yes` made the archive that holds this report.

## Requirements

Files are under `crates/rollway-command/src` where no other folder is named.

| Requirement | Proof | Met |
|---|---|---|
| A command reads and writes through the resident | `commands/both_ways.rs`: `each_command_says_same_both_ways`; `tests/end_to_end/resident.rs`: `a_resident_that_serves_the_store` | yes |
| One read gives the store at one moment | `store/held.rs`: `a_commit_between_the_two_reads` | yes |
| An act is judged again where another write came first | `store/through.rs`: `two_answers_written_through`, `others_come_first_as_one_is_written_through` | yes |
| A commit with no answer is looked for and not repeated | `store/through.rs`: `an_answer_lost_as_one_is_written_through` | yes |
| A command opens the store where the resident does not serve it | `store/through.rs`: `a_read_not_through_the_resident`, `a_read_through_the_resident_that_starts_meanwhile` | yes |
| The store counts by the ledger that the command read | `store/through.rs`: `a_revoked_key_through_the_resident`; `ledger.rs`: the tests `a_handed_answer_…` | yes |
| A command of another build borrows the store | `store/through.rs`: `a_read_and_a_write_of_another_build`, `a_protocol_of_another_build`; `resident/asks.rs`: `a_store_that_is_lent` | yes |
| timber answers on its socket, else by its command | `timber.rs`: `the_socket_then_the_command` and the tests `socket_alone_…`; `tests/end_to_end/resident.rs`: `a_resident_starts_no_timber` | yes |
| A command holds the store only while it reads or writes it | `store/drive_store.rs`: `two_writes_at_once`, `a_store_held_past_the_wait` | yes |
| The resident holds and serves each drive's store | `resident/lead.rs`: `a_drive_with_a_cloud_beside_one_without`, `a_store_that_comes_later`; `resident/asks.rs`: `a_path_that_holds_a_file` | yes |
| A caller reads, follows and commits a store's events | `resident/asks.rs`: `the_three_calls` | yes |
| The resident looks at once at a new event of Rollway's store | `resident/drive.rs`: `a_retry_starts_a_run_at_once`, `three_events_during_a_look` | yes |
| The resident looks at once at news of Flume | `resident/news.rs`: `an_end_and_documents_with_nothing_new`, `a_flume_that_does_not_answer`. The asks have the form that Flume's `served.rs` gives | yes |
| Flume's later news ends what a run had settled | `resident/drive.rs`: `a_settled_plan_and_what_flume_gains`, `a_settled_plan_during_a_join_and_what_flume_gains` | yes |
| A run's end says whether the store alone takes the plan further | the same two tests; `background.rs`: `a_settled_value_of_an_earlier_rollway`; `resident/drive.rs`: `joining_that_is_given_up_after_a_run_ended_during_it` | yes |
| A run beside the resident hears of news at once | `commands/follow.rs`: the module `hears_news`; `resident/news.rs`: `a_document_with_nothing_new_tells_the_runs_alone` | yes |
| The resident asks another tool only by its socket | `tests/end_to_end/resident.rs`: `a_resident_starts_no_timber`; `resident/drive.rs`: `a_restart_where_no_timber_answers` | yes |
| A tool that does not answer holds up nothing else | `resident/mod.rs`: `a_silent_timber_beside_another_drive`, `a_silent_flume_while_a_client_reads_and_writes`; `resident/news.rs`: `a_look_beside_a_silent_flume`, `a_flume_that_does_not_answer`, `a_stop_ends_the_news`; `resident/lead.rs`: `a_silent_timber_at_two_openings`; the end-to-end test | yes |
| A store is opened again as its attachment changes | `resident/lead.rs`: `an_attachment_that_comes_and_goes`, `a_file_that_does_not_read`, `a_drive_that_goes_and_a_store_that_is_lent` | yes |
| A yes still starts its own run | `resident/drive.rs`: `a_yes_beside_the_resident_makes_one_launch` | yes |
| The resident starts the run of a drive that has something due | `resident/drive.rs`: `a_run_that_was_killed`, `a_yes_at_the_moment_of_a_look`, `a_run_at_work_at_each_look` | yes |
| Work that waits for the person starts no run | `resident/drive.rs`: `ten_looks_at_what_waits_for_the_person`, `an_approval_of_an_older_head` | yes |
| A resident at rest starts no process | `resident/drive.rs`: `ten_looks_at_what_waits_for_the_person`, `a_drive_with_no_store`, `joining_starts_no_run_for_what_never_started` | yes |
| Removed: The resident hears of news at its looks alone | the resident serves `host.sock` and looks at news; `README.md` no longer says otherwise | yes |

## The rules

Read against the work, and kept: `rollway-has-a-resident-rollway-host@809eca224870` in its points 2 and 4, `residents-ask-each-other-by-socket@1c25d836b9e1`, `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`, `each-resident-serves-its-stores-to-a-caller-on-the-host@826b5d406c94`, `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`, `a-reader-keeps-its-own-position@a8917cf2f18c` and `a-call-that-can-wait-never-holds-a-queue@86cf773b3995`.

- `a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b` has one departure, which `design.md` names with its reason: a command of another build borrows the store and opens it by itself.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: the plan of the drive `local` holds `rollway-host-gives-way-to-a-newer-one` and `a-yes-starts-no-process-of-its-own`. It does not hold `rollway-asks-weir-whether-a-drive-is-joining` by that name. The proposal `01a2ca9e61786f6959ef3f892735fb10` holds that part as one unit of this bolt and still waits for a yes, so the plan holds it only once that yes is given.

The brief names no artifact to open.
