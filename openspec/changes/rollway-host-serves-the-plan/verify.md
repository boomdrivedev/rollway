# Verify: rollway-host-serves-the-plan

Verified on `change/rollway-host-serves-the-plan` at `12f8706a`, 2026-12-31, against `bolt/your-plan-outlives-a-restart` at `5d3fd5ff`, which the branch holds. The checks pass and OpenSpec finds the change valid. The change is not archived: the code does not meet one requirement.

## What falls short

### A waiting run does not hear of each change that Flume tells

The requirement `A run beside the resident hears of news at once` says that a run that waits "SHALL look again at an event of Rollway's store or a change that Flume tells". Decision 3 of `design.md` and the comment on `Ask::News` in `store/led.rs` say it too: a `news` line at "each change that Flume tells". Tasks 2.4 and 4.6 are ticked, and no test of theirs holds this part.

The code tells a run of a new launch or end alone:

- `resident/news.rs`, `round`: `lead.hears_of(records)` runs only where Flume's answer to `launches` has a new record.
- `resident/lead.rs`: beside an opening and the end of the store, `hears_of` is the only caller of `Lead::tells`, which the ask `news` follows.
- `an_end_and_documents_with_nothing_new` in `resident/news.rs` holds that a document with no new record moves nothing on `Lead::news`, the channel that the ask `news` follows.

Flume's subscription sends a document at each change of its status, and a stage that comes to wait on an answer is one with no launch and no end (`crates/flume/src/served.rs` of Flume). A run then waits out its up to 10 seconds, as without a resident.

What the code needs: each round that a document brings tells the runs that hear news of a drive with no cloud. The resident's own look stays as it is, at a new launch or end alone, since the scenario `News that comes twice` asks for no look otherwise. So the two need to be told apart, as `Heard` follows one channel for both now. A test has to hold both halves: a document with no new record gives a `news` line and no look of the resident.

## The last report's findings

Both are mended. The delta of `background-runs` stands and starts from the bolt's text. The branch holds `5d3fd5ff`, and the deltas compared with the standing specs take out no words or scenario of the join. A look compares and judges by whether new work may start (`found_in`, `Known::hears`), and `Settled` holds both `held` and `flume`.

## The gate

`sluice exec bolt/your-plan-outlives-a-restart` ran once, with no command after it, and exited 0: "passed: 16 tasks (9 replayed)", "recorded 7 results under their keys for 12f8706".

The gate of a bolt runs no test of the crates, and this stage ran none. A test named below was read or found by its name. That it passes rests on the ticked tasks of the apply stage.

## OpenSpec

- `openspec instructions apply --change rollway-host-serves-the-plan --json`: `all_done`, 35 of 35 tasks.
- `openspec validate rollway-host-serves-the-plan --strict`: "Change 'rollway-host-serves-the-plan' is valid".
- `openspec archive` was not run.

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
| timber answers on its socket, else by its command | `timber.rs`: the tests `socket_alone_…` | yes |
| A command holds the store only while it reads or writes it | `store/drive_store.rs`: `two_writes_at_once`, `a_store_held_past_the_wait` | yes |
| The resident holds and serves each drive's store | `resident/lead.rs`: `a_drive_with_a_cloud_beside_one_without`, `a_store_that_comes_later`; `resident/asks.rs`: `a_path_that_holds_a_file` | yes |
| A caller reads, follows and commits a store's events | `resident/asks.rs`: `the_three_calls` | yes |
| The resident looks at once at a new event of Rollway's store | `resident/drive.rs`: `a_retry_starts_a_run_at_once`, `three_events_during_a_look` | yes |
| The resident looks at once at news of Flume | `resident/news.rs`: `an_end_and_documents_with_nothing_new`, `a_flume_that_does_not_answer`. The asks have the form that Flume's `served.rs` gives | yes |
| Flume's later news ends what a run had settled | `resident/drive.rs`: `a_settled_plan_and_what_flume_gains`, `a_settled_plan_during_a_join_and_what_flume_gains` | yes |
| A run's end says whether the store alone takes the plan further | the same two tests; `background.rs`: `a_settled_value_of_an_earlier_rollway`; `resident/drive.rs`: `joining_that_is_given_up_after_a_run_ended_during_it` | yes |
| A run beside the resident hears of news at once | `commands/follow.rs`: the module `hears_news` holds the end of a unit, a yes, news all the time and a resident that goes | **no**: see above |
| The resident asks another tool only by its socket | `resident/drive.rs`: `a_restart_where_no_timber_answers` | yes |
| A tool that does not answer holds up nothing else | `resident/mod.rs`: `a_silent_timber_beside_another_drive`, `a_silent_flume_while_a_client_reads_and_writes`; `resident/news.rs`: `a_look_beside_a_silent_flume`, `a_stop_ends_the_news`; the end-to-end test | yes |
| A store is opened again as its attachment changes | `resident/lead.rs`: `an_attachment_that_comes_and_goes`, `a_file_that_does_not_read`, `a_drive_that_goes_and_a_store_that_is_lent` | yes |
| A yes still starts its own run | `resident/drive.rs`: `a_yes_beside_the_resident_makes_one_launch` | yes |
| The resident starts the run of a drive that has something due | `resident/drive.rs`: `a_run_that_was_killed`, `a_yes_at_the_moment_of_a_look`, `a_run_at_work_at_each_look` | yes |
| Work that waits for the person starts no run | `resident/drive.rs`: `ten_looks_at_what_waits_for_the_person`, `an_approval_of_an_older_head` | yes |
| A resident at rest starts no process | `resident/drive.rs`: `ten_looks_at_what_waits_for_the_person`, `a_drive_with_no_store`, `joining_starts_no_run_for_what_never_started` | yes |
| Removed: The resident hears of news at its looks alone | the resident serves `host.sock` and looks at news; `README.md` no longer says otherwise | yes |

## The rules

Read against the work, and kept: `rollway-has-a-resident-rollway-host@809eca224870` in its points 2 and 4, `each-resident-serves-its-stores-to-a-caller-on-the-host@826b5d406c94`, `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`, `a-reader-keeps-its-own-position@a8917cf2f18c`, `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f` and `a-call-that-can-wait-never-holds-a-queue@86cf773b3995`. No demand was found that no task carried.

- `a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b` has one departure, which `design.md` names with its reason: a command of another build borrows the store and opens it by itself.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: the plan of the drive `local` holds `rollway-host-gives-way-to-a-newer-one` and `a-yes-starts-no-process-of-its-own`. It does not hold `rollway-asks-weir-whether-a-drive-is-joining` by that name. The proposal `01a2ca9e61786f6959ef3f892735fb10` holds that part as one unit of this bolt and still waits for a yes, so the plan holds it only once that yes is given.

The brief names no artifact to open.
