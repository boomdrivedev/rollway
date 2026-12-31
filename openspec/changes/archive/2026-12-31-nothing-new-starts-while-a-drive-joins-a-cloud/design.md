# Design

## Context

See `proposal.md` for the reason. Paths are those of `crates/rollway-command/src` unless they name another folder. What stands at 58bfddc5:

- `rollway-rules` decides what starts: `turns(standing)` gives the units whose turn has come, `due(standing, places)` what a pass does next, and `for_a_run(standing, places)` what a run would take further. Every reader and every starter uses these three.
- `Standing` holds facts that no event gives and that a host fills before it asks: `amended`, `newest`, `stands_for`.
- `commands/run.rs` reads the plan at the beginning of a pass and again right before each start (`read_again`). `commands/amendments.rs`'s `known` gives each command that reads the plan its `Standing`.
- `resident/drive.rs` keeps what it last read of a store (`Found`) for as long as the log's file is the same, and rests where the last run's file says `settled` for the same store.

The answer to this unit's question, a ruling of the design role that the planner gave on 2026-12-30, says:

- Weir marks the drive in the computer's own `host.toml`. Its change `a-computer-knows-that-a-drive-is-joining-a-cloud` builds that, and answers each tool one question: may new work start in this drive, and since when not.
- An act alone ends the mark, and no clock does. The plan shows since when the drive joins.
- Rollway builds its half against that question, with a stand-in in the tests, and does not wait for Weir. Until Weir's answer is pinned, new work may start.

Why no claim is proposed for it (`each-answer-given-to-a-unit-becomes-a-claim-or-a-line-that-says-why-not@303e1904a833`): the mark and its question are Weir's, for every tool, so a claim on them belongs to the work on Weir and to the design role that ruled. What is Rollway's own here follows from `rollway-has-a-resident-rollway-host@809eca224870`.

```mermaid
flowchart LR
  weir["Weir's answer<br/>(pinned later)"] -.->|"one line"| ask["new_work.rs<br/>may new work start?"]
  ask --> pass["a pass, a follow"]
  ask --> look["the resident's look"]
  ask --> read["plan, status, show, a yes"]
  ask --> hand["start, ask: refused"]
  pass --> rules["rollway-rules<br/>turns, due, for_a_run"]
  look --> rules
  read --> rules
```

## Goals / Non-Goals

**Goals:** one rule decides what the join holds back, for the resident and for a run by hand. Work that has started always reaches its landing. A join that ends needs nothing of Rollway.

**Non-Goals:** the mark, the command that begins or gives up a join, and Weir's pin with the seam's suite. The unit `a-drives-owner-begins-its-join-to-a-cloud-and-can-give-it-up` of `boomdrivedev/boomdrive` holds the command, and `rollway-asks-weir-whether-a-drive-is-joining` the pin and the suite. A drive with the cloud: its broker starts its work, and nothing here is asked there.

## Decisions

### 1. The answer is a value of the rules

`crates/rules/src/plan.rs` gains:

```rust
/// Whether new work may start in a drive, as the host knows it.
pub enum NewWork {
    /// It may (the default).
    Starts,
    /// The drive is joining a cloud since then.
    Joining { since: OffsetDateTime },
    /// Nobody knows, for this reason, so nothing new starts.
    Unknown { why: String },
}
```

`Standing` gains `new_work: NewWork` with `#[serde(skip)]`. The WebAssembly module's texts so stay byte for byte what they are, and no cloud can give it. No act sets it. The judge does not read it: a start that was written stays taken, whatever the drive does since.

Not taken: a third argument of `turns`, `due` and `for_a_run`. Each of their callers would pass it on, and one that forgot would count work as startable.

Not taken: an error that refuses the whole pass where the answer does not come. A run at work goes on today while a `host.toml` does not read, and a refusal would end the follow of the started units.

### 2. What the rules hold back

Unless `new_work` is `Starts`:

| Of the plan | Today | While held |
|---|---|---|
| a queued unit whose turn has come | `StartUnit` | nothing: `turns` is empty |
| a bolt with no place, not `started`, no unit started or merged | `StartBolt` | nothing |
| a bolt with no place that is `started`, or with a unit started or merged | `StartBolt` | `StartBolt`: its work is under way |
| a bolt whose units have ended | `RequestMerge` | `RequestMerge` |
| a bolt whose merge is asked for, with a queued unit | `CancelMerge` | nothing: the merge goes on |

`for_a_run` needs no change of its own, since it counts by `turns` and `due`. A new function, `held_back(standing) -> Vec<&Unit>`, gives the units that `turns` would give with `Starts`, and none where new work may start. It is the one answer to "does this unit wait for the join", so a unit that waits for another unit, for planning or for its bolt says that.

The last row has a price. A unit that joined the bolt after the ask is left behind when the bolt lands, and reads `its bolt landed without it`, as it does today where the merge is faster than the cancel. A cancel would leave the bolt open with a unit that can't start, and the join would find no end.

A started bolt that holds queued units does not land during the join, since its units have not ended. Its started units land on its branch, the plan names what waits, and the member drops or moves the rest, or the work goes on in the cloud. Rollway decides nothing there.

### 3. The seam

The new module `new_work.rs` holds the seam and the one line that connects Weir:

```rust
/// Says whether new work may start in a drive.
pub type AskNewWork = Arc<dyn Fn(&DriveId) -> NewWork + Send + Sync>;

/// The answer of this computer, whose `host.toml` files lie in `folder`.
pub fn of_computer(folder: PathBuf) -> AskNewWork {
    Arc::new(move |drive| answer(&folder, drive))
}

fn answer(_folder: &Path, _drive: &DriveId) -> NewWork {
    NewWork::Starts // The line that Weir's answer replaces.
}
```

`Host` (`commands/mod.rs`), `Hosting` (`resident/drive.rs`), `resident::Host` and `Asking` (`commands/ask.rs`) each gain it as a field. `command.rs` fills each from `new_work::of_computer(host_folder()?)`. A method `Host::new_work()` gives `Starts` with no question where `store.syncing()` is some, and else asks. Nothing else in the crate calls the field.

The module also holds the words, each once: the refusal, the line of the drive, the wait of a unit, and those of an answer that is not known. The `why` goes through `resident::log::told`, so that it repeats no secret (`no-tool-repeats-a-secret-or-a-private-name`).

In the tests, the stand-in is a closure that gives a value which the test can change while the code runs. It holds no logic, so it has no suite and no test of its own (`a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`).

### 4. A pass and a follow

`Plan` in `commands/run.rs` keeps the answer beside `in_force`, and `amended()` puts it into the standing, which is where the other facts of the host go in. The pass asks at its beginning, and `read_again` asks again right before each start, so a join that begins during a pass stops the next start.

A pass adds each unit of `held_back` to `not_started` with its words, as it does for a unit that waits for planning. `Plan::why_waits` and `Known::why_waits` give the same words after those of planning and Boom. `amendments::known` fills the standing for the readers.

In `commands/follow.rs`:

- `has_waiting` holds too where the standing holds work back, so a follow with something at work makes a pass each minute (`AGAIN`) and sees the end of a join.
- `waits_for_the_store` does not take a held unit for one that was refused, so the run's end is settled.
- `over` says for held units alone: `this drive is joining a cloud since <time>, so this waits:`, the units, and that Rollway goes on by itself once the join is given up, or the command that starts a run where no resident runs. Where something else is left too, today's words stand, and the held units are among what is left.

### 5. The resident

Each look asks the question inside the `core_caught` call that looks at the store, so no thread of the runtime waits for it and the stop's halt bounds the look. Two memories of the resident turn on the answer, and each would keep the work standing still after a join that is given up, since a join writes nothing to Rollway's store:

- `Found` keeps the answer that it was read with. Another answer reads the store again.
- `Settled` gains `held: bool`, false where the file lacks it and left out of the text where false. The resident compares it with whether new work is held now.

Neither changes for a drive that never joins, so a file that an older Rollway wrote reads as before.

### 6. What a person reads

`rollway start` in a person's session and `rollway ask` refuse as their first act, as `Refused::Words`: the kind `failed`, exit 1. `rollway ask` does so before the store, Boom or Flume is asked.

A yes stays possible, since it starts nothing by itself. `Starts` (`commands/starts.rs`) gains the line `Nothing new starts yet: this drive is joining a cloud since <time>.`, for the words before the signature and for the answer, where `held_back` holds a unit after the yes.

The time is drawn by `idle.rs`'s `when`, the time of day with its day where that is not today.

## Risks / Trade-offs

- [The seam says yes until Weir is connected, so a join that somebody made by hand would hold nothing back] → The cloud takes no join today, and the unit `rollway-asks-weir-whether-a-drive-is-joining` connects Weir (`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`).
- [Weir's answer can come in another form than `NewWork`] → `answer` alone translates it. Weir's branch has one answer that `NewWork` lacks: a drive that joins since a time that does not read. That unit adds it.
- [A computer with no `rollway host`: after a join is given up, nothing looks] → The plan then says that nothing runs, with the command that starts it, as after any end of a run there.
- [A mark that nobody takes out holds the drive for good] → The ruling: an act alone ends it. The status and the plan say since when, on each read.
