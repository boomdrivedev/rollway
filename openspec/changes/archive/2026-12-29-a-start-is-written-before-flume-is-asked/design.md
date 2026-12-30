# Design

## Context

See proposal.md for why. What stands today:

- `crates/rollway-command/src/commands/run.rs` makes a pass. `Plan::launch` asks flume for each due unit, and `Plan::take` turns flume's launch records into `v1.UnitStarted` by `records::launched_unit`, which compares name, kind, branch and time.
- The published schema holds `v1.WorkAttemptStarted` (`work`, `launch`, `attempt`, `branch`, `at`), generated in `crates/rules/src/events/v1.rs`. Rollway reads it as no act.
- `rollway_rules::launch_id(drive, work, id, attempt)` makes the id, and the end of a launch, `v1.WorkAttemptFinished`, names it already.
- `flume launch --id <id>` starts a launch once for its id. Asked again, it answers `already_launched` with the place and starts nothing. A refusal before flume made anything leaves the id free. `flume launches --json` gives `launch_id` in each launch and end that has one.
- `v1.UnitStarted` stays an act. The broker of a drive with the cloud can write it, and a plan can hold one from before this change.

## Goals / Non-Goals

**Goals:**

- Rollway's store alone orders a unit's start against each change of the plan.
- A run that stops at any point goes on with nothing lost and nothing made twice.

**Non-Goals:**

- A bolt's start. It is left out, with what both claims ask of bolts: `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4` and `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`. The unit `a-bolts-start-is-written-before-flume-is-asked` holds it. `commands/bolts.rs` keeps its way: the place found by name, kind and repository, and the `flume launch` by hand after a drop. Nothing is added there that the later unit would take out.
- A change of the schema, and any act on a drive with the cloud.

## Decisions

### 1. The start is an act of its own, judged by the rules

`crates/rules/src/act.rs` gains `Act::StartTry(StartTry { work, launch, attempt, branch })`, read from `v1::WorkAttemptStarted::NAME`. `tries::start` judges it:

| Of a unit | Refused under |
|---|---|
| It is not queued | `UnitNotQueued` |
| Its turn has not come (`judge::turn_has_come`) | as today |
| `attempt` is not `tries(unit).len() + 1`, or a try holds `launch` already | `LaunchNotLast` |
| In a bolt, `branch` is not `records::base`; with no bolt, `branch` begins with `bolt/` | `WorkChangedSince` |

The branch is judged since a unit can be moved between the pass's read and its write, and the start would then name the old bolt's branch. A start of a bolt is taken and changes nothing: it changes nothing today, and passing it over would put a row in `passed_over` for an event that the broker may write.

`Act::StartUnit` stays for `v1.UnitStarted`, and `turns` goes on asking the judge by it. Both share the function that sets the unit started.

The standing gains no field, so the JSON that the WebAssembly module speaks keeps its form.

- Not taken: the launch kept on `Unit`. Each reader of the standing would get a new field, and no rule needs it: an end that names a launch of an ended try is refused already.

### 2. The tables hold the launch

`units` gains the nullable column `launch`. A taken `v1.WorkAttemptStarted` of a unit sets `launch` and `branch` and clears `place`. A `v1.UnitStarted` sets `place` and `branch` and clears `launch`. `unit_tries` holds `launch` already; `place` is null for a try whose start named none.

`records::Started` becomes `{ launch: Option<String>, place: Option<String>, branch: String }`, with one of the first two given. `Reading::runs` fills `started` from `units`, and `earlier` from `unit_tries`: by the launch where the try has no place. `Runs::retried` goes where nothing reads it any more.

The tables of another build are built again from the log (`every-copy-of-a-stores-tables-names-the-build-that-filled-them@ccab99c92dd4`). A start that the rules refuse is a row of `passed_over` that names its work (`no-event-stops-a-stores-tables@f83c9deecc3f`).

### 3. A record of flume's is a unit's by the launch's id

`records::Launched` gains `launch_id: Option<String>`, left out by an older record, and `Fact::Unread` gains the same where the record gives it. `Places` answers which launches it holds and the place of each. `ended_unit` and `unread_unit` find a unit by the place of the launch that its start names, or by the place that its `v1.UnitStarted` names. `launched_unit`, `Plan::never_ran` and `Plan::launched` go. `is_kind`, `is_before` and `newest` stay for bolts.

A launch record writes no event. So `Plan::take` turns ends alone into events.

A pass reads flume's store once from its start where the plan has a started unit, one that came back or is tried again, an open bolt or an answered proposal, because an end is matched through its launch's record, which can be older than the position. No start carries a number, so the position moves with the ends alone.

### 4. The order of a pass

```mermaid
sequenceDiagram
    participant S as Rollway's store
    participant P as the pass
    participant F as flume
    P->>F: launches and ends past the position
    P->>S: each end of a unit
    Note over P,F: each started unit whose launch flume does not hold
    P->>F: launch --id <the start's launch>
    Note over P,F: then each unit that is due
    P->>F: the folder, and the default branch for a unit with no bolt
    P->>S: read the plan again
    P->>S: v1.WorkAttemptStarted
    P->>S: read the plan again
    P->>F: launch --id <the start's launch>
    P->>S: the end, where flume refused
    P->>F: launches and ends since the first read
```

1. The bolts' part of the pass stays where it is. The asks for started units come right before the due units.
2. For a due unit, what other programs give comes first (folder, default branch, intents, kept head), then the plan is read again and `passed_over` judges it, then the start is written by `DriveStore::write`, which judges it at the head.
3. The launch is composed after the write, from the plan read once more. A started unit cannot be changed, so the brief holds the words that the plan keeps. The base is the start's branch, for each unit.
4. A start that is asked for again takes the same steps from 3 on: the id and the branch of the start, and the brief, the rules and the head to take up from the plan as it stands.
5. The store is shut during each call to flume (`a-rollway-command-opens-its-store-only-to-read-or-write-it@87276305dbab`).

The event, for the first try of a unit of `the-bolt`:

```json
{"work": {"type": "unit", "id": "554bbe2532433dc4b4c79ab0d4fa6780"}, "launch": "lch-7034704878bf24b504bbad616e392bb4", "attempt": 1, "branch": "bolt/the-bolt", "at": "2026-12-24T09:02:00Z"}
```

- Not taken: one write for the starts of all due units. One stop would then leave several starts, and a refusal of one would refuse them all.

### 5. What flume's answer does

| flume | The unit | The answer |
|---|---|---|
| Takes the launch, or says `already_launched` | started | `started` |
| Refuses it | came back, by `v1.WorkAttemptFinished` with flume's words and a null `seq` | `came_back` |
| Refuses it as no lock records the kind | stays started | `not_started`, with the command that locks it |
| Did not run, gave no answer, or answers what does not read | stays started | `not_started`, with why |

An item of `started` keeps `number`: the number of the launch's record, taken from the read after the launches, or null where that read gave none. `Pass::launched` and the follow's `is_watched` go on as today.

`Pass::unread` goes, since a start is in the plan before the read. Where the read after the launches fails, the pass keeps one record of `flume's store` as `not_read` with flume's words, in `bolts` as the planning runs' places have theirs. `is_slow_pass` then finds a slow one as before.

`Plan::overtaken` goes, and so do `already_asked` and `AlreadyAsked` of `commands/back.rs`: no queued unit has a launch.

### 6. The id is never left out for a unit

`flume::launch` today asks again with no id where flume takes none. That stays for a bolt's place alone: the fallback moves out of `flume::launch` to its caller in `Bolts::start`, so the later unit removes it there. A unit's launch without its id could never be told from another.

### 7. flume names the default branch

`v1.WorkAttemptStarted` needs a branch, and a unit with no bolt has none of its own. `flume status --binding --json --repository <folder>` gives it as `status.repositories[0].binding.read.branch`. A new `flume::default_branch(run, folder)` reads that, by the call that `flume::kinds` makes. The launch then names it as `--base`.

- Not taken: `origin/HEAD` read with git. flume owns the answer (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).
- Not taken: the branch of flume's launch record. It comes after the start.

### 8. A follow

`running` looks at a started unit once flume holds its launch, with the place's id from `Places`, or once this pass launched it, with no id where the read after it failed. A started unit whose launch flume does not hold and did not take is no place to look at. `over` names it as left, with why, beside the queued ones, so a follow never ends as done with it.

### 9. The priority of a launch

`Reading::starts` gives a unit's last start by its launch or its place, from the row of `units`. `prioritized` in `commands/plan.rs` reads flume's launches from the store's start, and finds each unit's by that.

### 10. The proof

A `Run` for tests wraps the follow tests' `World` and panics before or after its call number n. Rollway's store is written only between two calls of other programs, so a stop before and after each call is a stop at each point. The run is a task of its own, whose panic the test reads, and later runs go on over the same store and the same `World`. The test counts the calls of a run that is not stopped and takes each n and both sides, once with a flume that takes each launch and once with one that refuses the first (`a-rule-over-every-input-is-one-property-test@e907c4f925b9`, `code-behaves-correctly-under-load@7802bfe8bd6c`).

`World` must do as flume does: keep `launch_id` in each launch's record, and answer `already_launched` for an id that it holds. The shell stand-ins of `tests/end_to_end` give the id in their records too, and answer `status --binding` where a unit has no bolt.

## The other rules that bind this work

| Rule | What it asks here |
|---|---|
| `the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131` | The unit's state changes in the rules alone; the pass holds no mark of its own that a launch was asked for |
| `rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order@ad3a4a950847` | The materializer judges the start by `judging`, as it does each act |
| `a-stores-materializers-write-what-a-view-reads@1ae076e20c17` | The launch is a column, written once for the event |
| `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f` | Judging and matching stay in `crates/rules` |
| `a-reader-keeps-its-own-position@a8917cf2f18c` | The position moves with the ends, in the commit that writes them |
| `a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071` | Each event is named by its generated type |
| `each-wait-names-whom-or-what-it-waits-on@0976537a1238` | A started unit with no launch is named with why |
| `a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec` | `at` is `moment(clock)` |
| `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b` | The new tests run in the process, on fakes |
| `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889` | Each test works in the kit's own folders |
| `every-build-and-test-of-an-agent-counts-in-its-hosts-room@c56ecbfe9ef5` | Each check runs through `sluice exec` |
| `a-code-comment-says-its-point-or-names-a-claim@78105795d12c` | A comment names a claim or says its point |
| `public-design-names-no-client@9af78a449ba8` | The repository is public: no person, computer or private repository is named |

No rule is departed from, but for the bolt's part that is left out.

## Risks / Trade-offs

- [A unit reads as started while flume takes nothing, as with a flume that does not run] → each pass asks again and names it with why. A member cannot drop it until flume answers; a refusal brings it back.
- [A launch that the Rollway before this change asked for and did not record has no id] → its unit is still queued. Rollway starts it, flume refuses since that place stands, and the unit comes back with flume's words, which name the place.
- [Each pass that begins anew reads flume's store from its start while a unit runs] → it does so today for each started unit and open bolt.
- [The brief of a second ask can differ, as when Boom answers now and did not before] → flume compares and starts nothing, so the first brief stands.

## Migration Plan

None by hand. The tables are built again from the log at the first opening. A unit that runs when the new build begins has its place by its `v1.UnitStarted`, and ends as before.
