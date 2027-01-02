# Design

## Context

See proposal.md for why. Paths with no crate lie in `crates/rollway-command/src`.

- `commands/plan.rs` asks Flume where each started unit stands (`units_stand`) and where each ended bolt's merge stands (`bolts::merges`), on a drive with no cloud. Both give a `Stands` (`commands/bolts.rs`) by the work's id. `commands/plan/glance.rs` draws the text from them, and `as_json` the JSON.
- `commands/status.rs` asks Flume for the ended bolts alone (`bolts::waiting`), and prints each started unit as `runs`.
- `commands/unit.rs` (`rollway show <unit>`) asks for the one unit, and `mark` gives every other started unit the mark of work.
- `flume::Line::goes_on` takes `waiting for room` for work. `place_stands` then returns an empty `Stands`, which `glance.rs` draws as `at work`.

What the other tools give already, read on 2 January 2027:

| Fact | Where it is |
|---|---|
| A unit waits for a seat, why, and since when | `flume status <place> --json`, `.status.host.queue[]`: `place` (the folder), `stage`, `since` (seconds), `wants.room` and its fields. It holds the whole host's line, in the order in which Flume would start the stages, also in the answer for one place |
| What a place waits for from a caller | the same answer, `.status.places[0].waiting_on` with `since`, which `flume::Waiting` reads |
| A submission waits or is tested | the same answer, `.submission.read.found.submission.state`: `"waiting"`, `"under_test"`, or an object for a failure |
| When it was submitted | `sluice status <branch> --json`, `.submissions[]`: `id`, `submitted` (RFC 3339) |
| A submission awaits an approval | the same answer, `.awaiting_approval[]`: `submission`, `artifact`, `approvers`, `approvals`, `approved_by`. It is absent where there is none. This is from sluice's source, and no branch here is manual, so no live answer was seen |
| Who set a bolt's policy, and when | the store's table `bolts`, `policy_by` and `policy_at` |
| When a unit came into the plan, and was tried again | `units.entered`, `unit_tries.retried`, `bolt_tries.retried` |
| When a launch ended | the log's `v1.UnitMerged` and `v1.WorkAttemptFinished`, each with `at` |
| When a merge was asked for | the log's `v1.BoltMergeRequested`, `at` |

An example of Flume's line, and of sluice's answer:

```json
{"place": "/places/change--tidy", "stage": "main.propose#1/1", "stream": "rollway",
 "label": null, "priority": 0, "since": 1798867213, "wants": {"room": "host", "bound": 2}}
```

```json
{"branch": "main",
 "submissions": [{"id": 268, "state": "waiting", "submitted": "2027-01-02T05:06:21Z"}],
 "awaiting_approval": [{"submission": 268, "artifact": "4e1f…", "approvers": ["@release"], "approvals": 1, "approved_by": []}]}
```

## Goals / Non-Goals

**Goals:**

- One reading of how the work stands, which `plan`, `status` and `show` share, so that they never differ.
- Each fact from the tool that owns it. Rollway reads no other tool's store or files.

**Non-Goals:**

- The policy that an approved plan names (proposal.md, "Left out of this change"). `rollway-speaks-the-new-forms` holds it.
- Who may set a bolt to wait. `only-a-member-sets-a-bolt-to-wait` holds it. Until that unit lands, an agent's setting counts as it does now, and this change says that an agent made it. Once it lands, such a setting holds no bolt, and the words for it are drawn no more.
- Waiting proposals. They are no work yet, and the plan gives them already.
- What a follow or a resident says.

## Decisions

### 1. The rules crate decides which waits are long

A new module `crates/rules/src/long_waits.rs` holds the types and the decisions, and calls nothing (`decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`):

```rust
pub const LONG: time::Duration = time::Duration::minutes(10);

pub struct Waits { pub on: WaitsOn, pub since: Since }
pub enum Since { At(OffsetDateTime), Unread(String) }

pub enum WaitsOn {
    Person { act: For, command: Option<String>, made_by: Option<MadeBy> },
    Agent { role: String, act: For },
    Work { work: Vec<Named> },
    MergeQueue, Room { room: String, place_in_line: usize, in_line: usize, until: Option<OffsetDateTime> },
    Hold { by: Option<String> },
    Planning, Boom, Join, Run,
}
pub enum For { Answer, Move, Approval }
pub enum MadeBy {
    Member { member: String, set_at: OffsetDateTime },
    Agent { place: String, set_at: OffsetDateTime },
    Branch { branch: String, approvers: Vec<String> },
}

/// Those of `waits` that began more than LONG before `now`, the longest first.
pub fn long<T>(waits: Vec<(T, Waits)>, now: OffsetDateTime) -> Vec<(T, Waits)>;
```

`long` keeps the given order between two that began at one moment. One with no known beginning is not in its answer. The module also holds what a queued unit waits for, by the standing: its bolt that came back, the units that it waits for, planning, Boom, the join, else a run, the first that holds. `status.rs` and `glance.rs` each work that out by themselves today, and both take it from there. The names are a proposal, and the kinds of the JSON are fixed by the spec.

`MadeBy` is the room for the third source: the approved plan becomes one more variant, with a `source` of its own in the JSON. Nothing stands for it until the schema holds it.

*Not taken:* to decide in `rollway-command`. The claim asks for the rules crate, and the module adds no dependency. It is not exported to WebAssembly, since no page asks for it yet.

### 2. One gathering for the three commands

A new module `commands/standing_now.rs` gathers what `plan.rs` does now: `bolts::merges`, `units_stand` and `Unanswered`, with each `Stands`'s wait. `plan`, `status` and `show` call it. So `rollway --json plan` and `rollway --json status` give equal `long_waits`. `status` no longer calls `bolts::waiting` by itself: it takes the same records from the gathering, and asks Flume for each place once.

`Stands` gains `wait: Option<Waits>` and `not_known: Option<String>`. `place_stands` and `merge_stands` fill them.

### 3. A seat is read from Flume's whole status of the one place

`flume::Line` gains `is_for_room`, for the state `waiting for room`. `goes_on` stays as it is, since a follow reads it. In `place_stands` a line that waits for room is no longer taken for work: the whole status of that place is asked for, `flume::status` also reads `.status.host.queue`, and the entry whose `place` is the place's folder gives the reason, the moment and the place in line. `in_line` is the length of the host's line.

`host`, `stream`, `kept-free`, `pool` and `turn` read `a free seat`, a `pool`'s with the time of its `until`. Any other word of `wants.room` reads `room`, and the JSON gives the word as it is. Where the line says that the place waits for room and the whole status does not come or holds no entry of it, the unit still says that it waits for a free seat, with no place in line and with `since_unread`.

*Not taken:* `flume list`, which gives `waiting for room` and neither the reason nor the moment. *Not taken:* one `flume status` of every place, which reads each other repository's places too.

### 4. Sluice is asked once for each branch, and only where something waits in its queue

`flume::Queued` gains `Waiting` for the state `waiting`. Where a place's submission has it, `sluice::queue(run, folder, branch)` asks `sluice status <branch> --json`, once for a branch in one command, within `TRY_FOR`. A submission whose number is in `awaiting_approval` waits for an approval by the branch's policy. Any other waits for the queue, since its `submitted`. A bolt that waits by its branch's policy has waited since the `at` of its newest `v1.BoltMergeRequested`, which Rollway's store holds, else since `submitted`.

An answer that lacks a field, or has one that Rollway does not know, is read as far as it goes. Where sluice gives none, the wait is for the merge queue, with sluice's words as `since_unread`.

The plan gives no `sluice approve` for such a bolt: the sluice installed here has no such command, and each command that the plan prints runs as it stands. It gives `rollway show` of the first unit.

### 5. Since when

| Work | Since |
|---|---|
| a queued unit | the later of `units.entered` and its last `unit_tries.retried` |
| a unit or a bolt that came back | the `at` of the newest end of its launch |
| a question, a move, a hold | Flume's `since` |
| a seat | `since` of the entry in Flume's line |
| the merge queue | sluice's `submitted` |
| an approval, by a setting | the latest of `policy_at`, the end of the bolt's last unit and its last approval |
| an approval, by the branch | the newest ask for the merge |
| a bolt whose merge nobody asked for | the end of its last unit |

A queued unit counts from when it came to stand queued, and not from when its present reason began. The person asks how long work has stood still, and the store does not hold when planning or Boom became the reason. *Not taken:* `since_unread` for these two, which would leave out of the list just the work that nobody looks at.

The end of a unit is the `at` of its `v1.UnitMerged`, or of its `v1.WorkAttemptFinished` where its work was there already. `Reading` gains `waited_since()`, which reads these columns and events, those alone that the rules took. No table changes, so no copy is built again.

### 6. Not known

Where Flume is slow, refuses or does not run, and no run recorded a wait, `not_known` holds the words. Such a unit is drawn with the mark `next` and `not known`, sorted after what is at work. Today's `flume does not say where it is` becomes `not known`, and `on its way to main` too. What a run last recorded of a wait still stands, with `known since`.

A unit that a run said goes on, and of which Flume now gives no answer at all, reads `not known`. Where Flume gives the line of a stage that was cut off, and the run has it started again, it still reads `at work`: that is an answer.

`Flume is slow to answer; the work goes on` stays once below the counts. It says that a slow Flume ends no work.

On a drive with the cloud no other tool is asked, and a started unit stands as it does today.

### 7. The words

`rollway plan` at 80 columns, and `rollway status`, each plain:

```text
 Your plan               1 done, 1 at work, 2 waiting, 1 not known, 2 to come

 waits for you  2 wait on you
   Send this to main? A chain holds in a storm  rollway approve --bolt a-chain
   An agent asks a question        rollway show an-oil

 Waits for over ten minutes
   waits for you  The lamp burns one kind of oil
                                   since 11:20 AM, for your answer
   next           A shade turns the light down
                                   since 1:05 PM, for A hook holds the lamp
   waits for you  A chain holds in a storm
                  since 3:51 PM, for approval: member-7f3a set it to wait at 2:10 PM
   next           A bell rings in fog
                                   since 4:02 PM, for a free seat, 2 of 3 in line

 lantern                                                                 1 done
   waits for you  The lamp burns one kind of oil                       asks you
   at work        A lens throws the light twice as far                  at work
   next           A bell rings in fog     waits for a free seat, 2 of 3 in line
   next           A rope stays dry                                    not known
```

```text
waited    an-oil  since 11:20 AM, for your answer: rollway show an-oil
waited    a-shade  since 1:05 PM, for a-hook
waited    bolt/a-chain  since 3:51 PM, for approval: member-7f3a set it to wait at 2:10 PM
waited    a-bell  since 4:02 PM, for a free seat, 2 of 3 in line
runs      a-lens
waits     a-bell  for a free seat, 2 of 3 in line
not known a-rope  flume host answers on no socket
queued    a-shade  waits for a-hook
```

The layout of a long note is weir's, as of a hold's line. Rollway adds no width and no color of its own. The time of day is `idle::when`'s, which gives the day where that is not today. Other sources read `for approval: an agent set it to wait at …` and `for approval, by the policy of main`.

### 8. The JSON

```json
{"long_waits": [
  {"work": "bolt", "id": "…", "repository": "example/kit", "name": "a-chain", "title": "A chain holds in a storm",
   "since_at": "2027-01-02T15:51:00Z",
   "waits_on": {"kind": "person", "for": "approval", "command": "rollway approve --bolt a-chain",
     "made_by": {"source": "member", "member": "member-7f3a", "set_at": "2027-01-02T14:10:00Z"}}},
  {"work": "unit", "id": "…", "repository": "example/kit", "name": "a-bell", "title": "A bell rings in fog",
   "since_at": "2027-01-02T16:02:00Z",
   "waits_on": {"kind": "room", "room": "host", "place_in_line": 2, "in_line": 3}}]}
```

The time at which a pool has room again is `until_at`. A unit's `wait` is the same with `waits_on`, `since_at` and, where that is null, `since_unread`. It is `wait` and not `waits`, since `waits` is there already as the units that it waits for. No field that stands today changes.

## Claims that this rests on

Those of proposal.md's table, and:

- `agents-read-work-through-the-tools@9eae7b9d5b05`: Rollway asks Flume's and sluice's commands, and no forge.
- `names-use-the-domains-terms@16a574f08fa9`: `approvers`, `policy` and `source` are the gate's and Rollway's words already.
- `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`: each test runs a function or a whole command on fakes, and none the program.
- `a-rule-over-every-input-is-one-property-test@e907c4f925b9`: the choice and the order of the long waits are one property.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: the odd answers of Flume's line and of sluice's are a table each.

The change departs from none, but for the part that proposal.md names as left out. It makes no rule that guides other work, so it proposes no claim.

## Risks / Trade-offs

- [`rollway status` asks Flume once or twice for each started unit, about 0.2 seconds each here] → It asks a place for its one line first, and after the first line with no answer it asks for no other.
- [Sluice's `awaiting_approval` was read from its source, not from a live answer] → Where the field is absent, the bolt reads as waiting for the merge queue, which is so too.
- [The bolt `flumes-holds-are-gone` takes holds out of the same files] → `Hold` is one variant and one arm of each match. Whoever merges second takes it out, with its row in the specs.
- [`rollway-speaks-the-new-forms` and `only-a-member-sets-a-bolt-to-wait` work on `policy_by` too] → This change only reads the two columns.
- [A head that moved after an approval makes a bolt wait anew, and the store does not hold when] → The wait counts from the approval, which is the latest act that is known.
