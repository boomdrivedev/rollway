# Design

## Context

See `proposal.md` for the reason. Paths are those of `crates/rollway-command/src` unless they name another folder. What stands on the bolt at 0d5dd16f:

- `resident/mod.rs`: `Host::until_a_signal` takes the lock, makes Weir's `Run`, serves, and ends on a signal through `Run::stop` within `STOP_WITHIN`, 10 seconds. `Run::start` already refuses a version older than the newest that has run and keeps that record in `resident/newest`.
- `resident/lock.rs`: `host.lock` in the state folder, with the process ID. A start tries for 1 second.
- `store/led.rs`: the asks `read`, `settle`, `news` and `lend`, answered by `resident/asks.rs` through Weir's `Asks`. An `Ask` names a store.
- `store/drive_store.rs`: `opened_by_its_ledger` tries the socket and then the store itself, in turns, for up to 30 seconds. `asked` reads the hello and borrows the store where the build is another.
- `store/through.rs`: `Connection`, a command's end of the socket.
- `command.rs`: `only_reads` names the four commands that only read. `background.rs`: `apart` leaves out the variables of a window.

Weir at the pin 0b7ebf94 is at `~/.cargo/git/checkouts/weir-*/0b7ebf9/crates/weir-resident/src`. `version.rs` has `reach(state, own, answered)`, which gives `Use`, `TakeOver`, `Start` or `StartNone(why)`. `run.rs` has `Run::answer(&Ask)`, with `Ask::TakeOver { version }` and `Ask::End { version, pid }`, and the lines of each `Why`. Weir's serving leaves how a client finds, starts or waits for a resident to the tool.

The pattern is Timber's. Read it with `git -C /Users/chuck/Code/boomdrive/boomdrivedev/timber show origin/main:crates/timber-command/src/profiles/drive_store/drive/reach.rs`, and `commands/serve/lock.rs` and `commands/serve/resident.rs` beside it, with their tests. No tool of the family starts a resident through a service manager yet.

Measured on macOS 27.3 on 2026-12-31 with a job of a scratch label: `launchctl bootstrap gui/<uid> <plist>` exits 0, and exits 5 while the label is loaded, also once its process has ended. `launchctl bootout gui/<uid>/<label>` exits 0 for a loaded label and 3 for one that is not. The job is a child of launchd, and has `HOME`, `USER`, `SHELL`, `TMPDIR` and the `PATH` that the plist gives, and nothing of the caller.

```mermaid
flowchart TD
  open["a command opens the store the first time"] --> ans{"does a resident answer?"}
  ans -->|"yes, not older"| use["go on through it"]
  ans -->|"yes, older"| ask["ask it to give way, once"]
  ask -->|"a service keeps it"| wait["wait for the service's next, 30 s"]
  ask -->|"no service"| start
  ans -->|no| kind{"what is the command?"}
  kind -->|"Rollway started it"| alone["open the store by itself"]
  kind -->|"any other"| last{"who kept the last one?"}
  last -->|"a service"| says["say that none answers"] --> alone
  last -->|"nobody"| may{"may this version start one?"}
  may -->|"no"| old["say that none runs, and why it starts none"] --> alone
  may -->|"yes, and it only reads"| none["say that none runs"] --> alone
  may -->|"yes, and it can change something"| start["start one, wait 5 s"]
  wait -->|"it answers"| use
  wait -->|"none"| alone
  start -->|"it answers"| use
  start -->|"refused, too old or silent"| alone
```

## Goals / Non-Goals

**Goals:** Rollway compares no versions by itself; each choice of a command is one function over plain facts; no command fails because of the resident; no test reaches the computer's own launchd or systemd.

**Non-Goals:** point 7 of `rollway-has-a-resident-rollway-host@809eca224870`, which `a-yes-starts-no-process-of-its-own` builds. The definition of a computer's service. A restart in place by exec. A starter for the family: it is Rollway's own until another tool needs one.

## Decisions

### 1. The resident ends, and the next one is another process

The resident answers the ask and then ends through `Run::stop`, the one stop that stands, so a hand-over has the bound, the line and the end of the children of any stop.

Not taken: a restart in place by exec, which the claims allow too. It would keep the runs, but those are of the older version, and the next look starts them again with nothing lost: a start is in the plan before Flume is asked, by the launch's ID. Timber and Boom end too.

### 2. The ask to give way

`store/led.rs` gains, for a command and for `--managed` alike:

| Ask | Answer |
|---|---|
| `{"ask":"give_way","version":"0.9.0","managed":false}` | `{"gives_way":{"managed":true}}`, then the end of the connection, or `{"refused":…}` |

`version` is the installer's, empty for none. The `managed` of the answer says whether a service keeps the resident that ends. Like `lend`, the ask and its answer never change with `PROTOCOL`, which stays 1. The ask names no store, so `Ask::store` gives an option, and `Asked::answer` takes this ask before it looks for a lead. The refusal has a code of Weir's that an unknown ask does not share, or the words of Weir's `Refused`: the command treats each refusal alike.

`Host` holds its `Run` in an `Arc<Mutex<Option<Run>>>` with an `Ending`: the reason, set once, the count of asks in progress and the moment of the last. `Asked` gets both. For `managed: false` it asks `Run::answer` with `TakeOver`, and for `managed: true` with `End` and the caller's process ID, after it has refused where the resident is managed itself. It writes the answer first and then sets the reason, on which `until_a_signal` waits beside the signals and the drives' task. An ask that begins once a reason is set gets no answer and the connection's end, which each command takes as `unserved` already.

A resident of the bolt before this change knows no such ask and refuses it as unread. The command goes on beside it, and its words give the process ID to end.

### 3. Who keeps the resident

`Command::Host` gets `--managed`. Its help says that it is for a service that starts `rollway host` again each time it ends, and names no product. `host.lock` gets a second line, `service` or `command`, written with the process ID. The file stays after the end, so it says who kept the last resident, for a command that finds none. `runs_already` reads the first line alone. A file with one line reads as `command`.

This is how a service "can say" so (`the-service-manager-starts-each-resident@976f5b94d4e5`) also to a command that never spoke with the resident. It goes one step past that decision, by which such a command may start one that the service's then replaces: the brief asks that no command starts one beside a service. A service that was removed for good is left by one `rollway host` by hand, which the words give.

### 4. The service's start takes its place

`lock::take` gets the version and `managed`. Without `managed` it stays as it is. With it, it tries for 30 seconds, and looks at the holder through the socket meanwhile. A holder is asked once: the connection is kept open, and while it is open it is the same holder. It is not asked where its version is newer or where this program has no version, and one that a service keeps refuses. After an ask that was taken, the 30 seconds begin again. At the end of the time it refuses as today.

### 5. What a command does: one function

`crates/rules/src/reach.rs` has `next(&Facts) -> Step`, pure and with no clock:

- `Facts`: whether a resident answers, and is one that Weir's `reach` would have give way; whether that pair of versions was asked in the last hour; the command's part, `Reads`, `Changes` or `Own` (a process that Rollway started by itself); who kept the last resident; whether Weir lets this version start one; whether this command had one end, and who kept that; whether it started one; and whether the time of its wait is over.
- `Step`: `Use`, `AskToGiveWay`, `Wait`, `Start`, or `Alone` with a reason: nothing to say, none runs, no service's resident answers, the service started none, too old, or it did not come up.

With no resident and none that the command had end, `next` looks in this order: `Own` goes alone with nothing to say; a last resident of a service gives that none of the service answers; a version that may not start gives too old; `Reads` gives that none runs; `Changes` starts one. So nothing to say is the reason of `Own` alone, which has no person to tell, and each read says that none runs (`the-service-manager-starts-each-resident@976f5b94d4e5`).

`store/reach.rs` gathers the facts and takes the steps. It holds the state folder, the socket, the version, the part, the starter of decision 6 and the words' `Tells`, and takes the place of `DriveStore`'s field `socket`. `opened_by_its_ledger` goes through it before the first turn of its loop. The outcome is kept in a cell that each clone of the store shares, so a command asks, starts and says each thing once, and its later openings only connect. The resident's own stores and the tests that open a store by itself have none, as they have no socket today.

- The part comes from the command line: `only_reads` gives `Reads`; `run --for-host`, `run --for-yes` and `give-head` are `Own`; `planning walk` and `find` are `Reads`; each other command is `Changes`, `ask` and `rollway run` among them.
- The version is `version::installed` of the program.
- After the answer `gives_way`, the command waits for the end of the connection and then for the lock to be free, before it starts one. All of this has 30 seconds from the ask (`HANDS_OVER_WITHIN`). A start has 5 seconds (`COMES_UP_WITHIN`). Looks are 100 ms apart, as `LOOKS_EVERY`.
- After a start or a wait, a resident that answers may not hold the drive's store yet. Where the store's folder is there, the command asks again for up to 5 seconds while the answer is `unserved`, and then opens it by itself. A drive with no store here gets it from the command, as today.
- No connection and no lock is held while a key is asked for: all of this ends before the first read (`a-tool-holds-no-store-or-connection-while-it-waits-on-a-person@3af6b5408f44`).

**One time.** Each command asks once. Where the service then brings the same older version, each later command would end the plan's runs again. So the command that sees this writes `host.asked` in the state folder: `{"by":"0.9.0","of":"0.8.0","asked_at":"<RFC 3339>"}`. For an hour a command with the same two versions uses the resident and says that the service is to be updated. Not taken: to raise Weir's record from the command, since Weir would then refuse the service's resident and nothing would run the plan. A file that does not read counts as none.

### 6. The starter

`resident/start.rs` has the seam `Starts`, `fn start(&self) -> Result<(), Refused>`, and one function that chooses:

| Where | What starts it |
|---|---|
| a folder of Rollway's or of Flume's is not that of the user's own home, or there is no launchd and no `/run/systemd/system` | the command, by `setsid` in the child, as a run of a yes begins |
| macOS | launchd |
| Linux with `/run/systemd/system` | systemd of the user |

The user's own home is that of the system's list of users, by `nix`'s `User::from_uid`, and never `HOME`, which a run can set. So a resident in a scratch home belongs to what made that home, and no test can reach launchd. A person whose own shell sets an `XDG_*_HOME` elsewhere gets the first row too.

- **launchd.** The plist is `host.plist` in the state folder, never in `~/Library/LaunchAgents`, so nothing loads it at a sign-in. It has the label `dev.boomdrive.rollway.host-by-command`, the program and `host`, `RunAtLoad`, the `PATH`, `ExitTimeOut` 20, and `host.log` for both outputs, each text escaped. It has no `KeepAlive`. The command runs `launchctl bootout` of the label, whose failure counts for nothing, and then `bootstrap`, in `gui/<uid>` and, where that fails, in `user/<uid>`.
- **systemd.** `systemd-run --user --collect --quiet --unit=rollway-host-by-command --setenv=PATH=<path> --property=TimeoutStopSec=20 --property=StandardOutput=append:<log> --property=StandardError=append:<log> <program> host`.
- **Refused.** Where the last call fails, the refusal is the tail of its errors through `log::told`, which holds no secret. Nothing else is tried.

A `bootout` ends a job that runs. So a start holds `host.start.lock`, an advisory lock, from before its look at `host.lock` until the resident answers or its 5 seconds are over. Under it, it first asks the socket again, and goes on only while `host.lock` is free. So the second of two commands finds the first one's resident, and no `bootout` meets a resident that runs. The wait for `host.start.lock` counts in the command's time.

The `PATH` holds, each where it exists: the folder of the program; `.local/bin`, `.nix-profile/bin` and `.cargo/bin` of the user's home; `/etc/profiles/per-user/<user>/bin`, `/run/current-system/sw/bin`, `/nix/var/nix/profiles/default/bin`, `/opt/homebrew/bin`, `/usr/local/bin`, `/usr/bin`, `/bin`, `/usr/sbin` and `/sbin`. For each of `flume`, `boom`, `sluice`, `timber` and `git` that none of these has, it adds the real folder in which the command's own `PATH` finds it. That is a folder of a program and not the caller's variable, so `a-resident-that-the-service-manager-runs-belongs-to-the-host@8988bb02fd47` holds.

`launchctl` and `systemd-run` go through `Programs`, with a limit of 10 seconds, off the runtime's threads. `host.log` over 1 MiB is renamed to `host.log.1` before a start.

### 7. The end for being idle

`resident/idle.rs` looks each minute, unless `managed`. The judgement is `may_rest(&[Drive], since_last) -> bool` in `crates/rules/src/rest.rs`: 10 minutes since the last ask, event or end of a run, and each drive at rest. A drive's task writes its part after each look: at rest only where `for_a_run` finds nothing at all, also nothing that a run had settled, new work may start, no run is at work and no start waits. A lead gives how many events wait for the cloud, for each drive, attached or not. A `host.toml` that does not read is no rest.

So the resident goes only where a new event of Rollway's store alone takes a plan further, and a command that writes one starts the next. `Ending` sets the reason under the lock in which it counts asks, so no ask is cut off. `news` counts as an ask for as long as it is open.

This departs in nothing from `the-service-manager-starts-each-resident@976f5b94d4e5`, which says that only a service's resident does not end for being idle.

### 8. The words

They go to standard error through `DriveStore`'s `Tells`, which is none with `--json`, once for each command. The wait's line comes after 2 seconds, by `telling_of`.

| Case | Words |
|---|---|
| waits | `Waiting for the new version of rollway host.` |
| older service | `The computer's service still starts rollway 0.8.0, which is older than 0.9.0. Update the service.` |
| service started none | `The computer's service started no new rollway host in 30 seconds. Look at the service.` |
| none beside a service | `The computer's service starts rollway host, and none answers now. Start it by hand: rollway host` |
| a read, and none runs | `No rollway host runs. The next command that changes something starts one.` |
| too old | `No rollway host runs, and this rollway starts none: ` and Weir's words, which name the version and the file |
| refused | `No rollway host runs, and launchd did not start one: <why>. Start it: rollway host` |
| did not come up | `rollway host was started and did not answer in 5 seconds. Its log: <path>` |
| knows no such ask | `An older rollway host runs as process 123, and it cannot be asked to end. End it to have this version run your plan.` |

A read says its line before it opens the store, so before its answer, and with no wait. Where approved work waits too, `rollway proposals` then says on standard error, and `rollway plan` in its answer, that nothing runs on this drive, as today. The two lines say two things: that one is of a drive's work and gives `rollway run --follow`, and this one is of the computer's resident. Not taken: to put the read's line into the answer or to leave it out beside the other, since each command would then need words of its own for it.

With `--json` no line is said, a read's among them, since standard error stays empty for a program. The plan, the status and the proposals of a drive with no cloud give the same as `run.resident`, which is null. `rollway --json show` and a drive with a cloud give no such field. This departs from the decision's "the client says that no resident runs" for a program alone: `show` answers for one thing of the plan, and a program that wants to know asks `rollway --json status` of a drive with no cloud.

### 9. The rules that the code keeps

- `rollway-has-a-resident-rollway-host@809eca224870`, `the-service-manager-starts-each-resident@976f5b94d4e5`: decisions 1 to 8. Decision 8 names the one departure from the second, a read with `--json`.
- `an-older-client-never-ends-a-newer-resident@6fc174497d27`, `a-tool-reads-its-version-from-the-package-that-installed-it@aaa7de0c898b`: decisions 2, 4 and 5. The hour of decision 5 departs from the first in one case: a service that goes on starting the older version keeps it serving beside newer commands. To end it at each command would end the plan's runs each time and bring the same version back.
- `a-resident-that-the-service-manager-runs-belongs-to-the-host@8988bb02fd47`: decision 6.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`, `a-resident-writes-why-it-ends@9ad81850ea26`: decisions 1, 2 and 7. The stop takes no new wait.
- `a-call-that-can-wait-never-holds-a-queue@86cf773b3995`: the ask is answered in its caller's own task, and no drive's turn is taken for it.
- `a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b`: each `Alone` ends in the opening of today.
- `every-copy-of-a-stores-tables-names-the-build-that-filled-them@ccab99c92dd4`: `asked` still borrows from a resident of another build.
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`, `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`: decision 1.
- `an-agent-ends-only-the-processes-it-started@0512a79835ee`: no command signals a resident. `bootout` forgets a job of Rollway's own label whose process is gone.
- `each-process-a-tool-starts-goes-through-weir-residents-child-call@b238a3f99eb0`: decision 6. The resident of the first row outlives the command, so it starts apart from that call, as the run of a yes does.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: `next` and `may_rest`.
- `each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`: the starter, the version, the folder and the socket are fields that a test gives.
- `a-hosts-own-bookkeeping-stays-apart-from-every-drive@b134ed8b4a89`, `a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec`: `host.asked`, `host.plist` and `host.log` lie in the state folder, in no drive's.
- `residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`: decision 2.
- `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`: the refusal of a service manager goes through `log::told`.
- `a-tools-dependencies-leave-its-license-free@2803a3e46579`: `nix` 0.31.4 is under MIT.

## Risks / Trade-offs

- [No gate starts a resident by the real launchd or systemd, and systemd's part was not tried on a computer] → the calls are held to the letter by tests, launchd's were tried as the context says, and a refusal leaves the command as it is today.
- [A service that runs `rollway host` without `--managed` counts as none: commands start one of their own beside it, and its own then exits 1 until that one ends] → `README.md` gives the service's command.
- [A command that has a resident end waits up to 30 seconds, where launchd holds a job that ended soon back for 10] → it says so after 2 seconds, and goes on by itself at the end.
- [A caller that follows a store by Weir's `subscribe` alone is not seen as an ask, so an idle resident ends beside it] → its connection ends, and it opens the store as with no resident. Only a resident of a bare install ends so.
- [On a bare install, each read after the resident was idle says that none runs, though nothing is wrong] → the line says what starts the next one, and asks nothing of the person.
- [A person's window that made the resident by hand closes, or it is idle] → the next command that changes something starts one.

## Migration Plan

The service of a computer is changed to `rollway host --managed`. The first command of the new version has the resident of the version before end. One that was built before this change knows no such ask: the service's restart at the update ends it, or the person does by the process ID. To go back, remove `resident/newest` in Rollway's state folder, as Weir's words say, and start the older version.
