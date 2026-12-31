# Design

## Context

See `proposal.md` for the reason. Paths are those of `crates/rollway-command/src` unless they name another folder. What stands on the bolt at 8964d3bd:

- `commands/watch.rs`: `Written::begun` calls `Host::begin`, which is `background::begin`. That starts `rollway run --follow --for-yes <n>` in a session of its own, whose code is `follow::follow_for`. `Written` is made by `answer.rs`, `approval.rs`, `start.rs` and `back.rs` (`goes_on`, for a retry and a drop). `Written::goes_on` then watches the run, or waits until a run has read the yes.
- `commands/follow.rs`: `follow` takes the drive's lock and makes the passes itself, or watches by `watch::beside`. `follow_for_host` is the resident's child, `run --follow --recipient <drive> --for-host`. Both go through `run_under` and `passes`.
- `resident/drive.rs`: `looks_each` looks at an event of the store, at Flume's news and each minute (`EVERY`), and `Hosting::run` awaits the child. `found_in` says what is due, by `rollway_rules::for_a_run`.
- `store/reach.rs`: a command goes its `Way` to the resident once, before its first read. `resident/start.rs` has `comes_up`, which starts one resident at a time and only while `host.lock` is free.
- `newest_yes` counts an approval of a part, of a bolt, a retry and a drop of work, so each of them is a yes to a window and to the resident.

```mermaid
flowchart LR
  member["a member's yes,<br/>retry or drop"] -->|"one event"| store[("Rollway's store")]
  store -->|"news of the event"| host["rollway host"]
  host -->|"starts as its child"| run["the drive's one run"]
  run -->|"launches"| flume
  run -->|"writes"| lines["lines.jsonl"]
  lines -->|"reads"| window["the window of the yes,<br/>rollway run --follow"]
```

Two arrows are gone: from the yes to a run of its own, and from `rollway run --follow` to flume.

## Goals / Non-Goals

**Goals:** one thing starts the run of a drive; a yes is taken up as fast as before in each order of events; a window can end nothing; no answer waits for a run that will not come.

**Non-Goals:** `rollway run`, which stays one pass under the lock. The process `rollway give-head`, which hands a store's head to Timber after a write: it runs no work. A window that goes on over the end of a run: it ends with the run that it shows, as today. The definition of a computer's service.

## Decisions

### 1. An answer writes, looks for the resident, and starts no run

`Host::begin` goes. In its place `Host` has `wakes`, a call with no argument that gives, once it is awaited, whether a resident answers. `command.rs` gives it `DriveStore::wakes` (decision 2), and a test gives its own (`each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`).

`Written::begun` becomes the one place for each answer on a drive with no cloud. After the write it does this:

1. It reads whether anything is due, by the same function as the resident: `Reading::for_a_run(new_work)`, which `found_in` then uses too, so the two never differ. It reads the newest yes with it.
2. With nothing due it waits for nothing and starts nothing. The answer ends with `See it: rollway run --follow`.
3. With something due it awaits `wakes`. Where a resident answers, the answer holds the yes, and `goes_on` watches or waits as today. Where none does, the answer says `Nothing started: no rollway host runs.` and ends with `Start it: rollway host`. The JSON has `starts` 0, `from_before` empty, `not_begun` `no rollway host runs` and `next` `["rollway host"]`.

A store that does not read after the write counts as one with something due: the yes stands, and the answer then says that no run has said yet that it read it.

`has_work` in `answer.rs` no longer decides whether to wait, since it holds for a unit that waits for a person too, for which no run comes. The answer of a drop of the last part goes the same way, so `STARTS_BY_ITSELF` and `Start it and watch:` go.

`rollway host` is a constant beside `FOLLOW` and never goes through `next_command`, as it takes no `--drive`.

Not taken: to have the answer ask the resident on the socket to start the run. The event is that ask, and one that is lost with a killed resident would be a yes that stands still, while the event stays (`news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`).

### 2. The look for the resident after the write

A key can wait longer than the 10 minutes after which a resident of a bare install ends for being idle, and `Way` is gone once, before the touch. So `DriveStore::wakes`:

1. connects to the socket and reads the hello. A resident that answers is there, whatever its version, and is asked nothing (`an-older-client-never-ends-a-newer-resident@6fc174497d27`). The connection is dropped.
2. Else, where the store has a `Way` with a `Reaching`, it goes a new way of the same `Reaching` with no `Tells`, so no line is said twice, and gives whether a resident answers after it. `Part::Changes` starts one there, a service's is not started, and a version that is too old starts none.
3. Else gives no.

It judges by the answer on the socket and never by `lock::is_running`, since a resident that ends holds its lock for up to 12 seconds after it let its socket go. `comes_up` already waits for that lock, within `COMES_UP_WITHIN`.

An error of the connection, such as a socket that takes the connection and is silent, counts as the lock says.

Not taken: to keep the connection open over the touch, so that the resident is not idle (`a-tool-holds-no-store-or-connection-while-it-waits-on-a-person@3af6b5408f44`).

### 3. A window's words

- `UNREAD` stays, and a window says it too. `watch` with `Since::Yes` whose yes no run has read within `BEGINS_WITHIN` of the start of the window, whatever holds the lock meanwhile, gives a result of its own and not `dead`. An answer with no window counts the same. `Written` answers it by its `unread` pages, exit 0, for an approval and for a start.
- Where the resident has a `Note` for the drive, the answer adds `Idle::held_back`, which says since when and why, or which file does not read.
- `returned` gives `See it: rollway run --follow` where a run is at work or a resident answers, and else `Start it: rollway host`.
- `dead`, for a run that began and died, gives `go on with: rollway host` where no resident runs, and stays as it is where one does.
- `goes_on` in `commands/mod.rs`, for the last words of a run and a refused drop or bolt, gives `rollway host` where none runs. Its callers' `Follow it again: ` becomes `Go on with it: `.
- `Idle::words` with `tell`, `Idle::json` and the plan's glance (`commands/plan/glance.rs`) give `rollway host`. `tell_that_it_goes_on` goes. The plan's command for it gets no `--drive`.

### 4. `rollway run --follow` is a read

`watch::follow` takes the place of `follow::follow` for a person. `part_of` gives `Part::Reads` for `run --follow` without `--for-host`, and `only_reads` holds it, so it starts no resident (`the-service-manager-starts-each-resident@976f5b94d4e5`). It has no call of flume and no write.

What it does next is `next` in the new module `crates/rules/src/shows.rs`, pure and with no clock (`decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`). It looks in this order:

| Fact | Step |
|---|---|
| the lock is held, and the file ends amid a run | `Show`: `watch` from the last yes on |
| the lock is held | `Wait`: a single pass, or a run that keeps its first lines |
| the store stands where the last run settled, with new work held back as then | `LastWords`: the last value of the file, by `outcome_of` |
| nothing is left in work | `Done`, exit 0 |
| nothing is due, and the drive joins a cloud, or that is not known | `Joins`: `new_work::held`, exit 1 |
| nothing is due | `WaitsForThePerson`: `rollway plan`, exit 1 |
| no resident answers | `NoneRuns`: `Idle::words` and `Start it: rollway host`, exit 1 |
| the resident has a note for the drive | `HeldBack`: `Idle::held_back`, exit 1 |
| nothing has held the lock for 30 seconds | `NotBegun`, exit 1, with `See it: rollway run --follow` |
| else | `Wait` |

It reads the store at its start and again each time the lock came free, and not at each look, which is each second (`LOOKS_EVERY`). It holds no store between (`a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b`). A `Wait` shows the live line of `waiting`, and Ctrl-C ends it by `stopped`.

`--recipient` and `--priority` with it are said once as a record `not_given`, and then it goes on. Not taken: to refuse them, since scripts give them today and the work is shown all the same.

Not taken: a follow that starts the resident. Point 6 of `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7b248f387bd7` says that it shows the work, and a read starts none.

### 5. The follow that makes passes is the resident's

`follow_for_host` stays as it is, and `run --follow --recipient <drive> --for-host` stays the form of its command line: a resident of an earlier version starts the program that an update put in its place, by that line. `follow_for`, `Folder::is_reading`, `background::begin`, `run_for`, `watch::beside`, `BEGINS`, the option `--for-yes` and `examples/begins.rs` go. `leaves_the_terminal` stays for `host --apart`. The note `STOPS` goes with the live line of `passes`, since nobody sees that screen, and `Screen::last` stays for a window and an ask.

About 30 tests make passes by `follow(&mut host, None, &mut screen)`. They move, by the name alone, to `world::follows` in the tests' module of `follow.rs`: it takes the lock and calls `run_under` with `Lines::of`, as `follow` did. No behaviour is tested by a new way there.

### 6. The resident takes up a yes that its run did not read

Today `Hosting::run` looks after the child ended, which marks the store's news as heard, and `looks_each` then sleeps up to a minute, also where that look found a yes that came after the run's last read. The yes's own run covered this.

`Hosting::run` compares the newest yes of that look with `known.yes`, the one at the start. Where it is newer and something is due, it forgets the runs that ended soon (`Known::is_well`) and has `looks_each` look again with no wait. This comes before the arm for a run that ended well within `SOON`. Each turn takes a newer yes, so it ends. With the same yes, nothing changes.

### 7. The resident waits for a lock that another holds

A look that finds `Look::Held` sleeps up to a minute today, and the end of a single `rollway run` writes no event. So `looks_each` gets one more branch after such a look: it tests `Folder::is_held` each 2 seconds, off the runtime's threads, and looks again once the lock is free. It opens no store for this. The branch is in the drive's own task and ends at `quit`, so it holds back no other drive and no stop (`no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`).

It covers a run that a yes started under the version before this one, too.

### 8. The proof of a race forces its order

Each race of decisions 2, 6 and 7 is a test on the kit's paused clock with a made-up child or a held lock, which fails before the code of its decision and passes after (`code-behaves-correctly-under-load@7802bfe8bd6c`). Three tests run the program: a first yes, a window that is killed, and a resident that is killed (`logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`).

### 9. The other rules that the code keeps

- `rollway-has-a-resident-rollway-host@809eca224870`: decisions 1, 4 and 5 build its point 7.
- `a-resident-that-the-service-manager-runs-belongs-to-the-host@8988bb02fd47`: decision 2 starts the resident by the starter of `resident/start.rs` alone.
- `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`, `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`: the passes do not change, so a start is in the plan before Flume is asked.
- `a-figure-a-tool-cannot-measure-is-absent-with-its-reason@dcc7ca47e4d6`: `starts_unknown` stays for a yes that no run has read, and `starts` is 0 only where no resident answers.
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238`, `a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677`: decisions 3 and 4.
- `an-agent-ends-only-the-processes-it-started@0512a79835ee`: a window signals nothing. A test ends each process by the ID that it was given.

No claim is departed from, and none is proposed: point 7 and point 6 hold what this builds.

## Risks / Trade-offs

- [`rollway host` typed by hand stays in its terminal, and closing that ends it with its run] → it is given only where no resident could be started, and the next command that changes something starts one outside the window.
- [A run ends with the resident at an update or a stop, where the run of a yes went on] → the next resident goes on with the plan, and Flume holds one launch of each.
- [A script that ran a plan by `rollway run --follow` does so no more] → it is said as breaking in the proposal, and the command says `Start it: rollway host`.
- [Inside a sandbox that refuses launchd, an approval starts nothing where it did before] → the answer says so and gives the command. The yes stands, and any later command outside starts the resident.
- [`LastWords` can be of a run from before Flume's newest event, as a person's follow does not ask Flume] → the resident hears that event and starts a run, which the next follow shows.

## Migration Plan

A run that a yes started under the version before this one goes on to its end under the lock, and the resident waits for it by decision 7. To go back, start the older version: the store holds nothing new.
