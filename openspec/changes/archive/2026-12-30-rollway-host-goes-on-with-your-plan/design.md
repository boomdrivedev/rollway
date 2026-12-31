# Design

## Context

See `proposal.md` for the reason. Paths are those of `crates/rollway-command/src` unless they name another folder. What stands already at main 8e0ac593a4, and stays:

- `background.rs`: one lock for each drive (`Folder::take`, `is_held`), which the system frees with its process, the file of the run's lines (`Lines`, `Reader`), and `run_for`, which makes the command of a run apart from its starter.
- `commands/run.rs`: a pass that starts nothing twice wherever it was stopped (`stopped_at_each_point_and_started_again`).
- `commands/idle.rs`: since when nothing runs, from the time of the lock's file.

The pattern is Millpond's resident on Weir's crate `weir-resident`. Read it with `git -C /Users/chuck/Code/boomdrive/boomdrivedev/millpond show 8ec798d9:crates/millpond/src/resident/mod.rs`, and `drive.rs` and `log.rs` beside it. Weir's source at Rollway's pin is `~/.cargo/git/checkouts/weir-*/0b7ebf9/crates/weir-resident/src`.

```mermaid
flowchart LR
  service["the computer's service"] -->|starts| host["rollway host"]
  toml["host.toml files"] -->|"each minute"| host
  store[("Rollway's store<br/>of a drive")] -->|"a look, where it changed"| host
  host -->|"child, where due"| run["rollway run --follow"]
  yes["a yes"] -->|"starts, as today"| run
  run -->|"one lock a drive"| lines["the file of its lines"]
  run --> tools["flume, boom, sluice"]
```

## Goals / Non-Goals

**Goals:** approved work goes on after a restart, a crash or a sign-out; the resident and a run call the same things due; the resident costs next to nothing at rest and stops in time.

**Non-Goals:** what `proposal.md` lists under "What this leaves out". No pass changes. Nothing changes on a drive with the cloud.

## Decisions

### 1. The module `resident`

`resident/mod.rs` holds the process, `resident/drive.rs` one drive, `resident/lock.rs` the one lock, `resident/note.rs` what the commands read of the resident, and `resident/log.rs` its log.

`rollway host` is answered in `command.rs`'s `run` before a drive is taken, as `Command::Planning` is. A `--drive` is refused there as `Refused::InvalidInput`; `ROLLWAY_DRIVE` is not read. It runs on `weir_resident::tasks::runtime(512)`, whose watchdog ends a process whose runtime stands still for 60 seconds. In this order it:

1. makes Rollway's state folder with the mode 0700, and waits for SIGTERM, SIGINT and SIGHUP;
2. takes `host.lock` in the state folder and writes its process ID into it. It tries for one second, as `Folder::take` does, since a command that only looks shares the lock for a moment;
3. calls `Run::start` with the name `rollway host` and the version that `version::installed` gives, as text, or empty where there is none, and with its standard error as the log;
4. calls `Children::own` on the state folder. Weir's sweep there kills each run that a killed resident left, so its lock is free;
5. keeps the drives.

The outside services come in as fields of one struct, `Hosting`: the configuration folder, a maker of a `DriveStore` for a drive, `Arc<dyn weir_resident::children::Run>`, the program, the clock, the tasks and the log (`each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`). A test gives each.

A task reads `weir_attach::read_host_drives` each minute through `Tasks::core_caught`, and keeps one task for each drive. It hands the drives' tasks the files that do not read (`HostDrives::unread`), or the error of the whole reading. Not taken: `Accounts::naming` for this, which passes over a file that does not read, so that a drive of the cloud looks like one with none.

### 2. The run is a child

The child is this same program, by `std::env::current_exe`: `rollway --drive <id> run --follow --recipient <id> --for-host`. It is made by the code of `run_for`, so it leaves out the variables of a window and the owner variable, and works in the drive's run folder, which the resident makes first. It goes through the seam `Run`, inside `core_caught`, so it holds one thread of the blocking pool and a stop's halt ends it with its group.

`--for-host` is hidden, needs `--follow` and excludes `--for-yes`. Such a run tries the lock for one second and, where another holds it, ends with exit 0. It never watches. It prints nothing on its standard output. A refusal goes to its standard error as one line, from which the resident takes the reason.

The call's limit is 7 days, since Weir's call wants one. A run that is ended there is started again at the next look.

Not taken: a loop in the resident. A pass waits for `flume` on its runtime's thread, and the watchdog would end the resident.

### 3. What is due, and what the store can't say

A new function of `rollway-rules`, `for_a_run(standing, places) -> ForARun` in `due.rs`, counts the units whose turn has come, the started units, the bolts whose place is due, the bolts whose merge is due or asked for, and the launches that a member took back. `ForARun::is_any` is the answer. `Idle` takes its three counts from it, and the resident takes `is_any`, so they never differ.

`places` comes from Rollway's store: `store/drive_store.rs` gains `Runs::places(&standing)`. A bolt has a place where its start's launch is in `Runs::branches`. Its stage is `MergeRequested` where its newest ask is not canceled, else `BranchCreated`. The store does not hold the head of the branch, so a manual bolt's head is taken to be the commit of its newest approval.

That guess can be wrong, as for an approval of a head that the branch has left. Two more things only a run can judge: whether flume made a place for a launch that a member took back, and whether planning has answered a unit whose rule was replaced. So a run says at its end whether anything is left that can go on with no new event of Rollway's store. The last value in the drive's file then has beside it `"shown": {"settled": {"count": <events>, "store": "<first event>"}}`:

- It is written where the run ends as done, and where each thing left is a unit or a bolt that came back, a manual bolt that waits for an approval, a unit that waits for planning, or a unit that waits for one of these.
- It is not written where an end was not recorded, flume holds no launch of a started unit, flume or Boom did not answer, a bolt's head is not known, or a place was not dropped.

At a look, due is `is_any`, and not a `settled` with the store's own first event and the same count. A window strips `shown` from the last value, as it does from a record.

### 4. A look

One drive's look, each step only where the one before lets it go on:

1. A file that does not read: start nothing, and write the note of decision 6.
2. `Accounts::naming` attaches the drive's store of Rollway: start nothing.
3. The lock is held (`Folder::is_held`): start nothing.
4. The store is not there (`DriveStore::is_there`): start nothing and make nothing.
5. The inode, the size and the time of `eventlog.db` in the store's folder are those of the last look that read the store: use what that look found. Else keep the new ones, taken before the opening, and open the store. A look whose opening failed keeps none.
6. Due, and no wait of decision 5 stands: start the child, and wait for its end.

Measured on 2026-12-30 on a copy of a store, at the installed Rollway: three `rollway proposals` changed neither the bytes nor the time of `eventlog.db`, only the tables beside it. So a read by any command wakes no look, and a write always does. The time is taken before the opening, so an event written right after the read is seen at the next look.

The opening runs in `Tasks::core_caught` on a runtime of one thread made for it, as a command's does. Weir's watchdog does not watch such a runtime. An opening asks Timber for the ledger, through Timber's socket and else by its command. For that call the maker of the `DriveStore` gives `timber::OnHost` a `Run` that hands on the core call's `Halt` in place of the call's own, over `Programs`. It is not Weir's `Children` there, whose synchronous call panics inside a runtime. The store is opened with `waiting` of 5 seconds for a holder, so a busy store fails that look and the next one tries again.

This is the one wait of the resident on another tool. It asks neither flume nor Boom, so it does not know whether a rule of a queued unit was replaced. The run judges that, and `settled` keeps it from being asked again.

### 5. The wait before the next start

`next_start` in the new file `crates/rules/src/pace.rs` is a pure function: from the runs that ended soon one after the other it gives the wait: 1, 2, 4, 8 and then 10 minutes, from the last end. A run ended soon where it ended within 10 minutes of its start and left something due. A run that found the lock held does not count. The count is 0 again after a run that stood for 10 minutes, after a run that settled, and where the store's newest yes (`Reading::newest_yes`, with `Reading::first`) is another than at the last start. The count lives in the resident's memory, so a restart tries at once.

Waits are by tokio's clock. Moments that a person reads are by the system's clock, since Weir's `Clock` stands still while the computer sleeps.

### 6. What the commands read of the resident

`resident::lock::is_running(state)` looks at `host.lock` as `Folder::is_held` does at a drive's. Where it holds:

- `Idle` gives no words, and its `next` is empty.
- Each place that gives `rollway run --follow` to start or go on with work gives other words. One function in `commands/mod.rs` makes them: `Rollway goes on with it by itself` or `Rollway starts it by itself within a minute.`, with the command after `See it:`. The places are the uses of `next_command(host, FOLLOW)` in `answer.rs` (2), `back.rs` (2), `bolts.rs` (2), `follow.rs` (`silent`, `headless`, `over`), `watch.rs` (`Written`, `dead`), `idle.rs` and `plan/glance.rs`. `stopped`, `run`'s answer beside a run and `follow_for`'s keep theirs, since there the command only shows the work.

A drive that a command takes is one that a `host.toml` lists, so the resident keeps it.

While runs end soon, or a file does not read, the resident keeps `runs/rollway_<drive>/host.json`, written whole and renamed into place: `since_at`, `why` and `next_at`, each moment in RFC 3339 in UTC. It removes the file once the count is 0 again. The plan reads it only while the resident runs and no run is at work. A line of the plan stands after the counts, with no command, and is not among what waits.

`why` is the last line of the child's standard error, else how it ended, such as `it was ended by signal 9`, on one line of at most 300 characters. Where `weir_words::holds` finds a secret in it, the words are `its reason holds a secret`.

### 7. The lines of a run for the resident

The run of `--for-host` reads the time of the lock's file before it takes the lock, and the plan after it. Where work was left and the store's newest yes is not newer than the last that the file names, its first line is a record: a new `What::WentOn`, of no unit, with the field `since_at`, which other records leave out, and the whole sentence as its words. `record.rs` and `watch.rs` draw it as they draw `What::Slow`'s words, in both looks. A Rollway of an earlier version passes over it as a change that it does not know.

`Lines` gets a mode that keeps its lines in memory. It writes them all, in order, at the first of these: what the places do is written (`Lines::now`), a read with a newer yes or another store, 30 seconds, or a last value that differs from the file's last one. Where the last value is the same, it writes nothing. So a run that ends at once with the same words leaves the file alone, and one that was killed before that leaves nothing. A window that opens meanwhile waits, as it does beside a single pass today, and a yes that is written meanwhile is read as a newer yes, or its run takes the lock.

Not taken: to cut the file back at the end. A window keeps its place in the file, and would read on from the middle of a line.

### 8. The stop

At a signal the resident calls `Run::stop` with `Why::Signal` and 10 seconds. The line of the end comes first, then each child gets SIGTERM, and SIGKILL after Weir's grace, within 7 seconds in all. The halt ends a wait on Timber's command, and its socket answers or fails within 5 seconds. Weir's runtime gives its threads one second more. So 12 seconds hold, under the 20 that launchd gives. Unlike Millpond, the stop waits for no child to end by itself, since a run can take days and loses nothing.

### 9. Work that a restart cut off

The bolt has a follow ask flume for the retry of a stage that a restart cut off (`crates/rules/src/cut_off.rs`, and the spec `unit-runs`). The run of `--for-host` is a follow, so it does the same with no code of its own, and the resident asks flume for nothing. Its unit is started, so it is due by decision 3. A cut-off stage waits for flume and not for the person, so a run that ends beside one writes no `settled`. In the lines, the pause's record comes first, and then the unit's `goes on`.

### 10. The rules that the code keeps

- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`: decisions 2, 4 and 8.
- `rollway-has-a-resident-rollway-host@809eca224870`, `the-service-manager-starts-each-resident@976f5b94d4e5`, `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7b248f387bd7`: decisions 1, 2 and 4.
- `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`: decision 1.
- `each-wait-of-a-place-on-its-caller-is-one-question@288cbc33acd4`: decision 9.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: the Non-Goals, each a unit of the proposal that `proposal.md` names.
- `each-process-a-tool-starts-goes-through-weir-residents-child-call@b238a3f99eb0`, `a-memory-kill-ends-only-the-work-it-kills-in@ef0d2cd86a8d`: decision 2.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: decisions 3 and 5.
- `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`: a changed file only has a look read the store.
- `an-older-client-never-ends-a-newer-resident@6fc174497d27`, `a-resident-writes-why-it-ends@9ad81850ea26`: decision 1, step 3, and decision 8.
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238`, `a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec`, `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`: decision 6.
- `code-behaves-correctly-under-load@7802bfe8bd6c`: the tests force the order of a yes and a look, and wait for no length of time to show it.
- `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`, `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`: the tests run on Weir's kit with a made-up child. Two start the program, for the signals and the kill, which no made-up child shows.

`residents-ask-each-other-by-socket@1c25d836b9e1` binds Boomdrive, Flume and Sluice. The resident departs from its words in one case: where Timber's socket does not answer, the opening asks Timber's command, as each Rollway command does.

## Risks / Trade-offs

- [A yes is heard of only at the next look] → a yes starts its own run as before.
- [A change that only flume or Boom holds, with nothing due by the store, wakes nothing] → while a unit has started, a run is at work and reads flume. A unit that waits for Boom is left unsettled, so it is tried at most every 10 minutes.
- [A killed resident leaves its run at work until the next start] → the run holds the lock and works on, and the next start's sweep ends it before the first look.
- [An `eventlog.db` that a later LiveStore writes at a read] → each look then opens the store and asks Timber, which costs more and breaks nothing. The test of ten looks fails then.
- [Two builds of Rollway, the resident's and a newer command's, make the tables again in turn] → each does so from the log, as today, and the service starts the new build at its next start.

## Migration Plan

Nothing is migrated. A computer whose service does not start `rollway host` works as today. The service is another repository's, which takes from `README.md`: the command `rollway host`, started at sign-in and again whenever it ends; the `PATH` of Flume's service (`flume-hosts-service-path-ends-with-the-users-local-bin@f6dd9aae30fd`), since a run finds `flume`, `boom`, `sluice`, `timber` and `git` by name; and 20 seconds to stop. To go back, the service stops starting it.
