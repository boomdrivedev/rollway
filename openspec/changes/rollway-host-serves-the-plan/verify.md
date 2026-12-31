# Verify: rollway-host-serves-the-plan

Verified on `change/rollway-host-serves-the-plan` at `b53b0502`, 2026-12-31, against `bolt/your-plan-outlives-a-restart` at `5d3fd5ff`. The checks pass and OpenSpec finds the change valid. The change is not archived: two demands have no task, and the branch does not hold what the bolt landed since it was cut at `58bfddc5`.

## What is missing

### 1. No task carries a delta of `background-runs`

The change adds the last number of Flume's store that the run had read to a run's settled end (`Settled::flume`, `crates/rollway-command/src/background.rs`, task 4.5). A later launch or end of the plan's work in Flume now ends what a run settled.

The standing requirement `A run's end says whether the store alone takes the plan further` of `openspec/specs/background-runs/spec.md` says that the file gives how far the run had read Rollway's store, and nothing of Flume's. `proposal.md` names `resident` and `drive-store` as the only modified capabilities. `CLAUDE.md` asks that a change alters the specs so that they reconcile.

The delta has to start from the bolt's text of that requirement, which `5d3fd5ff` changed: the file also says whether new work was held back.

### 2. The deltas and the code leave out what the bolt landed

`nothing-new-starts-while-a-drive-joins-a-cloud` landed on the bolt as `5d3fd5ff`. The brief's unit lists it among what merged before this one. This branch does not hold it.

**The delta, which no task mends.** The `resident` delta modifies `A resident at rest starts no process` from its older text. The bolt's text has the words "and whether new work may start there is as it was" and the scenario `Ten looks while a drive joins a cloud`. The delta has neither, so applied over the bolt's spec it would take both out. `proposal.md` also still lists that unit as a part to come.

**The code, for the apply stage.** `git merge-tree` and sluice both name conflicts in six files:

- `crates/rollway-command/src/background.rs`
- `crates/rollway-command/src/commands/follow.rs`
- `crates/rollway-command/src/commands/watch.rs`
- `crates/rollway-command/src/resident/drive.rs`
- `crates/rollway-command/src/resident/mod.rs`
- `crates/rules/tests/rules/due.rs`

The conflict in `resident/drive.rs` is one of behavior. On the bolt, a look asks whether new work may start, and reads again where that answer changed. Here `found_in` keeps the last look's answer while the log's last number and the ledger's name are the same (`Stood`). Merged with this check alone, the end of a join, which writes no event, would start no run. The merged code needs:

- the answer on new work in what a look compares, and in the standing by which it judges
- `Settled` with both `held` and `flume`, and an end that counts only while both allow it
- the bolt's `joining_…` tests passing over the store that the resident holds

## The gate

`sluice exec bolt/your-plan-outlives-a-restart` ran once, with no command after it, and exited 0: "passed: 16 tasks", "recorded 16 results under their keys for b53b050". It ran on this head as it stands, without the bolt's newer commits, and said that the branch would conflict.

The gate of a bolt runs no test of the crates, and this stage ran none. A test named below was read or found by its name. That it passes rests on the ticked tasks of the apply stage.

## OpenSpec

- `openspec instructions apply --change rollway-host-serves-the-plan --json`: `all_done`, 23 of 23 tasks.
- `openspec validate rollway-host-serves-the-plan --strict`: "Change 'rollway-host-serves-the-plan' is valid".
- `openspec archive` was not run.

## Requirements

Measured at this head, without the bolt's newer commits. Files are under `crates/rollway-command/src` where no other folder is named.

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
| Flume's later news ends what a run had settled | `resident/drive.rs`: `a_settled_plan_and_what_flume_gains` | yes |
| A run beside the resident hears of news at once | `commands/follow.rs`: the module `hears_news` | yes |
| The resident asks another tool only by its socket | `resident/drive.rs`: `a_restart_where_no_timber_answers` | yes |
| A tool that does not answer holds up nothing else | `resident/mod.rs`: `a_silent_timber_beside_another_drive`, `a_silent_flume_while_a_client_reads_and_writes`; `resident/news.rs`: `a_look_beside_a_silent_flume`, `a_stop_ends_the_news`; the end-to-end test | yes |
| A store is opened again as its attachment changes | `resident/lead.rs`: `an_attachment_that_comes_and_goes`, `a_file_that_does_not_read`, `a_drive_that_goes_and_a_store_that_is_lent` | yes |
| A yes still starts its own run | `resident/drive.rs`: `a_yes_beside_the_resident_makes_one_launch` | yes |
| The resident starts the run of a drive that has something due | `resident/drive.rs`: `a_run_that_was_killed`, `a_yes_at_the_moment_of_a_look`, `a_run_at_work_at_each_look` | yes |
| Work that waits for the person starts no run | `resident/drive.rs`: `ten_looks_at_what_waits_for_the_person`, `an_approval_of_an_older_head` | yes |
| A resident at rest starts no process | the same ten looks, `a_drive_with_no_store` | at this head; not the bolt's text of it |
| Removed: The resident hears of news at its looks alone | the resident serves `host.sock` and looks at news; `README.md` no longer says otherwise | yes |

## The rules

Read against the work, and kept at this head: the three claims of the brief, `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`, `a-reader-keeps-its-own-position@a8917cf2f18c` and `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`.

- `a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b` has one departure, which `design.md` names with its reason: a command of another build borrows the store and opens it by itself.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: `rollway show` lists `rollway-host-gives-way-to-a-newer-one` and `a-yes-starts-no-process-of-its-own` as units to come of this bolt.

The brief names no artifact to open.
