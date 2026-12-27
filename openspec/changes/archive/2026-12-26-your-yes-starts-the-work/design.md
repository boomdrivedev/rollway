# Design

## Context

See proposal.md for the motivation. What stands today, and shapes the approach:

- `commands/follow.rs` makes passes and says each `Change` on a `Screen`. A `Change` holds all that its text needs, so its JSON gives the text back. Its loop ends at once where nothing of the plan is left. At each look it reads flume's store and never Rollway's.
- `commands/run.rs`'s `pass` makes one pass. Nothing keeps two processes from making passes at once.
- `commands/answer.rs` counts the units whose turn a yes brings (`rollway_rules::turns`), and names `rollway run --follow`.
- `Host` holds each thing that a command reads or starts as a seam. The tests' `World` is a flume that goes by steps, on tokio's paused clock.
- weir-resident's child call ends each child with its owner. weir looks for a drive's store at `stores/rollway_<drive>/` of the state folder too, and takes a folder there for the store.
- `std::fs::File::try_lock` is stable in the pinned Rust, and std's `setsid` is not.

Claims that this design relies on: `a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended@3929a8664e8f`, `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@03342f41c69d`, `the-service-manager-starts-each-resident@ee06cbb8fdaa`, `a-rollway-command-opens-its-store-only-to-read-or-write-it`, `a-reader-keeps-its-own-position`, `each-wait-names-whom-or-what-it-waits-on`, `each-drive-has-one-broker-that-hands-its-work-to-its-machines`, `a-recorded-time-is-rfc-3339-in-a-field-named-at`, `logic-is-tested-as-units-and-few-tests-run-the-binary` and `a-test-reads-no-file-of-its-hosts-home`.

Three claims need a word:

- `each-process-a-tool-starts-goes-through-weir-residents-child-call` and `nothing-detached` do not bind Rollway. Rollway takes the first for each program that it runs for an answer, and still does. The background run departs from both on purpose, since it has to outlive the command. It is started as the claim on residents has the first command that changes something start a resident on a bare install.
- `a-tool-holds-no-store-or-connection-while-it-waits-on-a-person`: a run keeps the drive's lock while a piece waits for an answer. The lock keeps out only another maker of passes, whose work the run does meanwhile. No read, answer or yes takes it, and an approval starts the run after its key has signed.
- `a-unit-starts-in-the-plan-before-its-launch-is-asked-for`: a unit's start is still written after its launch, as today. Its own piece changes that.

The design makes no rule that guides other work, so it proposes no claim. The two pieces that build on it, `rollway start` and the service, use the one call of decision 1 and the command as it stands.

## Goals / Non-Goals

**Goals:**

- One loop makes passes, whoever starts it: a yes, a person or the service manager.
- A run keeps nothing that a later run needs. The file of its lines is for windows alone, and a run without it would do the same work.

**Non-Goals:**

- The service in boomdrive's modules, and `rollway start`.
- A window that takes over from a run that died: it ends and gives the command.
- A run that starts itself again as a newer version.

## Decisions

### 1. The run is `rollway run --follow` in a session of its own

`Host` gains `begin: Box<dyn Fn(i64) -> Result<(), String>>`. The real one, in `src/background.rs`, starts this process's own executable as `rollway --drive <drive> run --follow --for-yes <number>`, with no input and no output, the drive's folder of decision 2 as its working folder, and the command's own variables but `WEIR_RESIDENT_OWNER`, which names an owner that the run outlives. `--for-yes` is hidden from the help. With it the command first calls `rustix::process::setsid`, so that no hangup and no Ctrl-C of the terminal reaches it, and prints nothing. `rustix` is in the build already, and its call is safe. std's `process_group(0)` was the other choice: it keeps Ctrl-C away, and leaves the run in the terminal's session.

An approval calls it once its event is written, on a drive with no cloud, where the proposal is approved and the plan that it leaves holds a queued or started unit or an open bolt. `approve --bolt` calls it always. The number is that of the newest yes in the store's log, read after the write.

A `rollway run --follow` that a person or the service manager starts makes the passes in its own process where the lock is free. A command that starts the background run and ends would look to launchd and systemd like a service that ended.

What runs is the image that was started, so a newer Rollway on the host changes nothing for it.

### 2. One lock and one file for each drive

Both lie in `runs/rollway_<drive>/` of Rollway's state folder, made at need: `lock` and `lines.jsonl`. They do not lie under `stores/`, where weir would take the folder for a store.

- `lock` is taken with `File::try_lock` and never deleted. It holds no words. The system frees it at the end of the process in whatever way, so nothing reads a process's number to judge whether it lives. std opens it so that no program that the run starts keeps it.
- Whoever only asks whether a run is at work takes a shared lock for a moment. So whoever takes the lock tries for one second, every 100 ms, before it counts it as held.
- `rollway run` and `rollway run --follow` read first whether the drive has the cloud, and then take the lock. `run` with the lock held answers with the empty lists of a pass and `"at_work": true`, and `next`. It exits 0, as the run does what was asked.

### 3. The file holds the lines of `--json`, and two kinds that no window prints

The run appends each record as its `Change`'s JSON, and at its end its last value: the answer's JSON, or `{"error": ...}` in the one form. `Screen` gains the file beside `say`, so a run in a terminal writes the same lines. Two more kinds of line are for the windows:

- `{"read": {"count": 14, "yes": 9, "at": "..."}}`, before the run's first pass, and before each pass that it makes because Rollway's store moved.
- `{"doing": [{"piece", "stage", "began_at", "waits", "since_at", "description"}]}`, where what the agents do changed. A window's last line is made of it, by the function that makes a follow's.

A slow flume is one record in the file, whatever the run's own terminal shows. A window in a terminal draws it as its last line, counting down to `asks_again_at`.

A run whose first `read` has a newer yes than the file's last one writes a new file and renames it into place. Else it appends, so that a run which is started again after a death goes on in the same file. The file so holds the runs since one yes, and does not grow for good. A line that does not write stops no pass.

A window passes over, as text, a line that does not read or whose `change` it does not know, so a window and a run of two versions work together. A field that is missing reads as none.

The run's standard output sent to the file was the other choice. The run that a service manager starts would then have no file.

### 4. A window reads the file

`commands/watch.rs` holds the window. It reads the file each second to its last whole line, and prints through the same `Screen`. It opens no store and asks flume nothing.

- **Where it begins.** After a yes: at the first `read` whose `yes` is at least the window's own. `rollway run --follow`: at the first `read` whose `yes` is the file's last one.
- **Where it ends.** A last value ends it only where it is the file's last line and the lock is free. Else a next run goes on, and so does the window. A window that has read a file to its end, and finds another in its place, goes on with that one from its start.
- **A run that died.** The lock is free, the file's last line is no last value, and the same holds a second later. The window then says `the run ended before its work was done; go on with: rollway run --follow`.
- **A run that never began.** After a yes, where the lock is free and no `read` of the yes came within 30 seconds, the window says the same.
- **Its last line.** What the longest at work does, then `. Ctrl-C stops watching, the work goes on`; the last sentence alone where none works. The terminal cuts a long line, so a window cuts the description of an agent's own task at 30 characters.
- **Its exit.** `rollway run --follow` gives the run's last words and exits 0 or 1 by them. An approval did what it was asked, so it exits 0 and prints the words as text.

`rollway approve` watches where its output is text and standard output is a terminal. `TERM=dumb` watches with no last line. `Host::begin` that fails starts no window.

### 5. The run looks at Rollway's store by its count

The follow opens the store at the end of each wait, and reads the count of its log (`Reading::count`) and the number of its newest yes: the last answer that approves, of a proposal or of a part, or approval of a bolt. A pass gives how many events it wrote. Where the count is more than the count at the read before the pass and what the pass wrote, something else wrote, and the follow writes a `read` line and makes a pass. So its own writes bring no pass, and a write between the read and the pass brings one pass too many, which does nothing. A store that does not open or read is said once, as an unread flume is, and the next look reads it again.

A wait after a slow flume is 30 seconds and ends in the same look, so a yes then waits that long at most.

The modification time of the store's file was the other choice. It costs less at each look, and rests on how LiveStore writes its files.

### 6. How no yes is lost

The background run tries the lock until it holds it, once a second, and then follows. It ends without the lock once the file's last `read` has a `yes` of at least its own number, since the run at work has it. This covers each order of events with no word between the processes:

- The run at work reads the yes at its next look: the new process ends.
- The run at work ends without having read it: the lock is free, and the new process takes it.
- `rollway run` holds the lock for its pass: it writes no `read`, so the new process waits it out and takes over.
- Two yeses with no run at work: one process takes the lock, and its first `read` holds the newest yes.

A run that dies between its `read` and its pass has read the yes and not done it. That is a death as at any other point: the plan's first line says it, and the next run does it.

### 7. The words

The text of an approval of a proposal is `Yes, signed at 3:51 PM. 3 pieces start now.`, with `1 piece starts now.` and `No piece starts yet.`. A part whose proposal still waits gives `Yes, signed at 3:51 PM. The proposal waits on the part of <member>.` and `rollway show`. With the cloud it is `The cloud starts 3 pieces.` An approval of a bolt gives `Yes, signed at 3:51 PM. The bolt <name> can land at <short id>.` Where the command returns on a drive with no cloud, the next line is `See it: rollway run --follow`. The key's fingerprint, the hashes and the changes read stay in the JSON, which gains `starts`, the number of units, and keeps `next`. The texts of `send-back` and `drop` stay.

The time is the event's own `at` on the host's clock, so the line and the plan name one moment. `Host` gains `offset`, read once at the program's start, before any thread runs, since `time` gives no local offset beside other threads. Where the host gives none, the time is UTC and says so.

### 8. The plan's first line

`rollway plan` reads the lock and the store. `with_turn` counts `turns` less the units whose approval does not verify, over all repositories. The second line of the spec stands where that is 0 and a unit is started, or an open bolt that is not held has no unit in work and one merged, and is not manual or has an approval that verifies. The JSON's `run` is `{"at_work", "with_turn", "next"}`, or null with the cloud.

### 9. Sleep

Nothing is built for it. tokio's clock stands still while the computer sleeps, on macOS and on Linux, so flume's 30 minutes of silence count waking time alone. A length that is said, as `at work for`, counts the time of day.

## Risks / Trade-offs

- [The run dies and nobody looks] → `rollway plan` says so, and the next yes starts it. The service of boomdrive's modules closes it.
- [A service manager starts `rollway run --follow` while a background run is at work] → It watches, and exits 1 where that run dies. The service's piece sets which exits start it again.
- [A `rollway run --follow` that makes the passes itself, in a terminal, ends with its window] → Its last line has no "the work goes on", and Ctrl-C in it gives the words of today.
- [Each look opens the store] → An opening holds it for a moment, and another command's opening tries again for 30 seconds.
- [A run of an older Rollway goes on for hours after an update] → That is meant. The next run after it is the new one.
- [Two hosts of one drive without the cloud] → A drive with no cloud is one host.
- [A test that leaves a run behind] → Each test that starts the program ends the process that it started, also where it fails.
- [A person's touch in the playground is no test's to make] → The tests prove the three proofs with the built program and a stand-in flume. The same proof with a real touch and the real flume is the person's.
