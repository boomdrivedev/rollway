# Design

## Context

See proposal.md for why. The change `a-start-is-written-before-flume-is-asked` (archived 2026-12-29) did this for units, and this one does the same for bolts by the same parts. What stands today:

- `crates/rollway-command/src/commands/bolts.rs` holds the bolts' places. `Bolts::start` asks flume for a place with an id, `bolt_launch(drive, bolt, n)`, whose number it counts from flume's records (`next_launch`), and asks again with no id where flume takes none. `Bolts::known` gives each open bolt's `BoltPlace` to the rules' `due`.
- `crates/rules/src/records.rs` finds a bolt's place: `Places::newest`, `closes`, `live`, `attempts` and `base` match by repository, name and any source's kind `bolt`, and tell an earlier bolt of the same name by time.
- `crates/rules/src/tries.rs` takes a bolt's `v1.WorkAttemptStarted` and changes nothing. It takes the end of a bolt's launch, `v1.WorkAttemptFinished`, a member's retry and a removal already: `finish_bolt`, `retry_bolt` and `remove` stand, and so do the tables `bolts.came_back` and `bolt_tries`.
- `commands/run.rs` makes a pass. On a drive with no cloud no pass writes the end of a bolt's launch. A dropped place is shown by `Bolts::known` with a `flume launch` to run by hand.
- `back::bolts` words a bolt that came back, for `rollway status` alone. The answer of a pass and the end of a follow give `back::units` only.
- `flume launch --id <id>` starts a launch once for its id. Asked again, it answers with the place. It refuses a launch whose branch stands, unless `--take-up <head>` names the branch's head now.
- The schema says of the start's `branch`: for a bolt, its base.

## Goals / Non-Goals

**Goals:**

- Rollway's store alone says that a bolt started, in which try and by which launch.
- A run that stops at any point goes on with no bolt lost and none started twice.
- One way for units and bolts wherever the two do the same.
- Rollway's store holds that a bolt's branch was made, by the launch that made its place.

**Non-Goals:**

- Ending the place of a bolt that leaves the plan. The unit `a-yes-that-drops-a-bolt-with-a-place-ends-the-place` holds it. A removal of a bolt that has started is taken as today, while none of its units runs, and the answer of `rollway drop --bolt` goes on giving the `flume drop`.
- A landing of a bolt's place after the same place was dropped. The first end of a place counts for a bolt, as today.
- A change of the schema, and any act on a drive with the cloud.

## Decisions

### 1. The rules hold that a bolt has started

`Bolt` in `crates/rules/src/plan.rs` gains `started: bool`, with the serde attributes of `came_back`: absent reads as false, and false is left out. So each standing written before reads and writes as it did.

`tries::start` judges a bolt's start:

| Of a bolt | Refused under |
|---|---|
| No bolt of the plan, or not open | `BoltNotOpen` |
| It came back and waits for its answer | `LaunchNotLast`, with words that name its last launch and that a member's retry comes first |
| It has started | `LaunchNotLast`, with words that its try has started already |
| `attempt` is not `bolt_tries(bolt).len() + 1`, or a try holds `launch` already | `LaunchNotLast` |
| `branch` begins with `bolt/` | `WorkChangedSince` |

A taken start sets `started`. An end that merged nothing clears it and sets `came_back`. An end `landed` or `done` leaves it, so that no second start is taken before the close. `close` and `drop_bolt` clear it, as they clear `came_back`. `started` is in no hash of `rollway-work/1`: where the work stands is not in it.

No new `Rule` is made, since the module's callers read the list. `remove` goes on taking a bolt's removal whichever launch it names: logs hold removals that count launches the old way, and one passed over would bring its bolt back into the plan. Its comment says that reason now, since a host does write the ends.

- Not taken: the launch in the standing. No rule needs it, as with a unit.
- Not taken: judging by the number alone, with no field. The same start would then be taken twice.

### 2. A bolt with no place is due while it has work

`due` gives `StartBolt` for an open bolt that did not come back, of which the caller gives no place, where any unit of it was not dropped. Today it asks for a queued unit, or for an earlier try. `StartBolt` means that the bolt's place is to be made: whoever does it writes the start where the plan holds none, and then asks.

So one line of `due` serves four cases: a new bolt, a bolt tried again, a start whose launch flume does not hold, and a bolt from before this change (decision 8).

### 3. The tables hold a bolt's launch

`bolts` gains `started` (boolean, from the standing), and `launch` and `base` (nullable text, from the event), which only a taken start of a bolt sets. `branch` stays the branch of the close.

`Runs` in `store/drive_store.rs` gains `bolts: BTreeMap<String, Started>`: for each open bolt that has started, its launch, no place and its base. A started bolt whose row lacks one of the two is refused as a started unit's is. The tables of another build are built again from the log (`every-copy-of-a-stores-tables-names-the-build-that-filled-them@ccab99c92dd4`). The end of a bolt's launch goes on moving no position.

### 4. A record of flume's is a bolt's by the launch's id

`Places` answers for a launch's id where its place stands, from `launches` and the place's first end:

```rust
/// Where the launch of a bolt's start stands in flume's store.
pub enum OfLaunch<'a> {
    /// flume's store holds no such launch.
    NotHeld,
    /// Its place, by its id in flume's store.
    Live(&'a str),
    /// It landed at this commit, by this end.
    Landed { commit: &'a str, end: &'a End },
    /// It ended with nothing merged, by the record of this number.
    CameBack { outcome: TryEnd, number: i64, end: &'a End },
    /// It ended in a way that the plan cannot hold, and why.
    Other { number: i64, why: String },
}
```

A launch whose own record does not read still has a place by its id. The close takes its branch from the start, so it needs no launch record. `newest`, `closes`, `live`, `attempts`, `base`, `Newest`, `is_of`, `is_before` and `Runs::entered` go wherever nothing reads them any more. `head`, `live_of` and `all_of` stay.

flume's status is asked by the place's name, as today. A status that names another `launch_id` than the start's is not the bolt's place.

### 5. The order of a pass

```mermaid
sequenceDiagram
    participant S as Rollway's store
    participant P as the pass
    participant F as flume
    P->>F: launches and ends
    P->>S: each end of a unit
    P->>S: v1.BoltBranchCreated of each bolt whose place flume holds
    P->>S: each end of a bolt that merged nothing
    P->>S: v1.BoltClosed of each bolt that landed
    Note over P,F: each bolt whose place is due
    P->>F: the folder, and the default branch where the plan holds no start
    P->>S: read the plan again
    P->>S: v1.WorkAttemptStarted, where the plan holds no start
    P->>S: read the plan again
    P->>F: launch --id <the start's launch> --base <the start's branch>
    P->>S: the end, where flume refused
    Note over P,F: the units, then the merges, as today
    P->>F: launches and ends since the first read
    P->>S: each end of a unit
    P->>S: v1.BoltBranchCreated, then each end of a bolt
```

1. What other programs give comes first, then the plan is read again and `due` judges the bolt once more, then the start is written by `DriveStore::write`, which judges it at the head.
2. After the write the plan is read once more. A bolt that is no longer open, or has no start, is asked for nothing and named as not started.
3. Where flume's records hold the start's launch already, flume is asked for nothing, and the bolt's stage is read as that of any bolt whose place stands.
4. A bolt that has started and whose place is still due takes the steps from the second read of the plan on, with the start's launch and branch. No mark is kept in memory that flume was asked.
5. Each end of a bolt is written by itself, as `Plan::refused` writes a unit's, so that one which the store does not take loses no other. Such a bolt is named as not recorded, with the words of a unit, and has the stage `Dropped`, so nothing of it is due.
6. The store is shut during each call to flume (`a-rollway-command-opens-its-store-only-to-read-or-write-it@87276305dbab`).

The arguments of the start, for the first try of a bolt:

```json
{"work": {"type": "bolt", "id": "b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1"}, "launch": "lch-7034704878bf24b504bbad616e392bb4", "attempt": 1, "branch": "main", "at": "2026-12-30T09:02:00Z"}
```

The set of the places that this pass made, `Bolts::made`, stays, by the launch's id, for the time until a read gives the launch.

What flume's answer does is a unit's table: it takes the launch, and the bolt is `started`; it refuses, for whatever reason, and the bolt came back; it did not run, gave no answer or one that does not read, and the bolt stays started and is named as not started, with why.

- Not taken: the bolt's end written with the units' in the one commit of a read. The position does not depend on a bolt's end, and a refusal of one would then lose the others.

### 6. A second try takes up the bolt's branch

A dropped place leaves its branch, since units landed on it, and flume refuses a launch over a branch that stands with no head named. So a bolt's launch gives `take_up` where a launch of one of the bolt's earlier tries has a place in flume's records that was not refused: the head that `commits::head` gives of `bolt/<name>` in the clone, else the head that the last try's end holds. The clone comes first, unlike with a unit, since units of the bolt can land on its branch after its place was dropped.

Where no try made a place, no head is named. flume then refuses a branch that anything else made, and names it and its head (`one-live-place-for-each-repository-kind-and-name@9fadf89634de`).

### 7. One line for a bolt that came back

`back::bolts` is the one place that words it, and gives the command that locks the kind first, as `back::units` does. It is read by:

- the answer of a pass, in `came_back` after the units;
- a follow, once for each try, by the launch in `Told::back`, as for a unit;
- `over`, first in what is left, after the units, and a queued unit of the bolt is then left as `its bolt came back`, unless it waits for planning or for Boom, which is said first, since a retry of the bolt does not start it;
- `rollway status`, as today.

```text
came back bolt/the-bolt  its place was dropped; try it again: rollway retry --bolt the-bolt --repository example/shop, or drop it: rollway drop --bolt the-bolt --repository example/shop
```

`bolts::waiting` gives only the merges that failed or ask. The `Newest::Dropped` arm of `Bolts::known` goes with its `flume launch`.

### 8. A bolt that is under way when this version first runs

Rollway launched each bolt's place with the id of a try, for most the first. The plan holds no start of it. By decision 2 its place is due, so the pass writes the start of its first try, finds that flume's store holds that id, asks for nothing, and goes on with the place. No code is written for it alone.

| flume's store holds | What happens |
|---|---|
| the place by the id of the first try, live | the bolt goes on |
| that place, landed | the start is written, and the next pass closes the bolt |
| that place, dropped | the bolt comes back at the next pass |
| a live place by the id of a later try | flume refuses the first, the bolt comes back, and one retry finds the place |
| a place launched by hand | flume refuses, and the bolt comes back with flume's words, which name the place |

A command can meet such a bolt before a pass does. `take_ask_back` then knows no launch. Where the plan holds an ask for the merge that was not taken back and no start, it is refused with the `rollway run` that writes the start, and nothing is dropped.

- Not taken: finding such a place by its name once more. It is what the claim forbids, and it would have to be taken out later.

### 9. The launch without an id goes

`Bolts::start` asks once, by the id, and `flume::takes_no_id` goes where nothing reads it. `Bolts::launches` goes too, since the start names the launch: `Numbered::of` takes it as given, and gives none only where flume knows no `flume merge`. In `stage` the count of submissions of a launch with no id goes. `of_ask` names the start's launch.

### 10. The proof

`commands::run::stopped` stops a run before and after each of its calls. Its check that each ask has its start holds each launch, a bolt's too. It counts the bolt's starts, launches and records of its branch at the end, and gains a third way beside its two: a flume that refuses the bolt's launch. It is one test that takes every point (`a-rule-over-every-input-is-one-property-test@e907c4f925b9`, `code-behaves-correctly-under-load@7802bfe8bd6c`).

The tests' flumes give launch ids and the default branch already: `World` in `commands/follow.rs`, the scripts of `commands/run.rs` and the stand-ins of `tests/end_to_end`.

### 11. The record that a bolt's branch was made

A pass writes `v1.BoltBranchCreated` of a bolt once flume's records hold the launch that its start names, and that launch was not refused, since a refused one made no place. It is written once for each launch: the place of a second try takes up the branch, and its units start by that place.

```json
{"bolt": "b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1", "launch": "lch-7034704878bf24b504bbad616e392bb4", "branch": "bolt/the-bolt", "seq": 103, "at": "2026-12-30T09:02:03Z"}
```

`branch` is `records::branch` of the bolt's name, `seq` the number of the launch's own record in flume's store, never an end's, and `at` its `launched_at`. `Places` keeps the number with the launch, and gives both:

```rust
/// The number and the time of the record of the launch `launch`, which made a
/// place; none where flume's store holds no such launch or refused it, or why
/// the record does not say.
pub fn made(&self, launch: &str) -> Result<Option<(i64, &str)>, String>
```

- **Where.** `Plan::end_bolts` writes it for each bolt before it looks at the bolt's end, so after the first read and after the last. `start_bolts` writes it where flume's records hold the launch already, as of a bolt from before this change (decision 8). An end or a close takes the bolt out of `Runs::bolts`, so the record comes first.
- **Once.** The event is no act: it joins `NO_ACTS` in `store/drive_store.rs`, changes nothing of the plan, and moves no position. `Runs` gains `branches: BTreeSet<String>`, the launches that the log's `v1.BoltBranchCreated` name, as `merge_asks` is read from the log. A pass writes none for a launch that stands there, and adds each that it wrote. One run at a time holds the drive's lock, so no two write the same.
- **A write that fails.** The bolt is named as not recorded, with why and that the next pass tries again. Neither its end nor its close is written in that pass, so the record is not lost. A live place goes on: its units and its merge wait for flume's word alone.
- **A launch whose own record does not read.** It gives no time, so nothing is written in its place (`a-figure-a-tool-cannot-measure-is-absent-with-its-reason`). The bolt goes on, with its end and its close, and each command names it once as not recorded, with why: `Bolts` keeps the launches that it said this of.
- **What reads it.** Whether a bolt's units have their turn is still judged by the place in flume's store, which the record only repeats. A bolt that left the plan gains no record.

Not taken: a column of `bolts`. No view shows the record, and a pass asks the log for it as it does for the asks.

## The other rules that bind this work

| Rule | What it asks here |
|---|---|
| `the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131` | A bolt's start and end change the bolt in the rules alone |
| `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f` | Judging, `due` and the matching of records stay in `crates/rules` |
| `rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order@ad3a4a950847` | The materializer judges the start by `judging`, as today |
| `a-stores-materializers-write-what-a-view-reads@1ae076e20c17` | The launch and the base are columns, written once for the event |
| `no-event-stops-a-stores-tables@f83c9deecc3f` | A start that the rules refuse is a row of `passed_over` |
| `a-reader-keeps-its-own-position@a8917cf2f18c` | A bolt's start, its end and the record of its branch move no position |
| `a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended@e2c300ed6c28` | The branch is recorded as made once flume's store shows the bolt's place (decision 11) |
| `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` | The one part left out is held by a queued unit, which the Non-Goals name |
| `a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071` | Each event is named by its generated type |
| `each-wait-names-whom-or-what-it-waits-on@0976537a1238` | A bolt that is not started, or came back, and its units, are named with why |
| `a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec` | `at` is `moment(clock)`, or the time of flume's end |
| `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b` | flume's words for a bolt's end go through `flume::recorded` |
| `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b` | The new tests run in the process, on fakes |
| `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889` | Each test works in the kit's own folders |
| `every-build-and-test-of-an-agent-counts-in-its-hosts-room@c56ecbfe9ef5` | Each check runs through `sluice exec` |
| `a-code-comment-says-its-point-or-names-a-claim@78105795d12c` | A comment names a claim or says its point |
| `public-design-names-no-client@9af78a449ba8` | No file names a person, a computer or a private repository |

No rule is departed from. The design makes no rule that guides other work, so it proposes no claim to Boom.

## Risks / Trade-offs

- [A bolt whose place was launched by hand, as an older answer of Rollway's told a person to, comes back] → its one line gives flume's words, which name the place. Such a bolt is best landed before this version runs. After it, `flume drop` of that place leaves a branch that no try of the bolt made, and flume refuses it: the bolt is then dropped, and its work planned again.
- [A bolt whose kind no lock records needs a member's retry after the lock, where a pass took it up by itself before] → the line gives the lock first and then the retry, as for a unit.
- [The rules refuse starts of bolts that they took before, in a log that a drive's broker wrote] → such an event is passed over, and the bolt keeps the start before it.
- [The place of a bolt with merged units is due by the module's `due` where a caller leaves its place out] → the module's text says already that a bolt which no record names has no place yet.
- [Each pass over a bolt that waits for flume asks for its default branch] → only where the plan holds no start.

## Migration Plan

None by hand. The tables are built again from the log at the first opening, and decision 8 takes up what is under way. An older Rollway that opens the store afterwards reads the starts, which change nothing for it.
