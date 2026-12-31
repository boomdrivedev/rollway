# Design

## Context

See `proposal.md` for why. Paths are under `crates/rollway-command/src` unless they say otherwise. What stands today:

- A follow (`passes`, `commands/follow.rs`) holds the drive's lock. Its `look` calls `read` for each place that runs: a started unit's, that of a bolt whose merge was asked for, and each live fix that such a bolt names. No single pass, no planning run and no window calls `read`.
- `read` takes the place from `Reads::look` (`commands/places.rs`), which reads in a task of its own. It reads the whole status where the one line changed, and at most every 30 seconds (`AGAIN`) where the place can wait for a person. `Reads::forget` drops what was read of a place that Rollway changed.
- `changed`, then `changes`, make the records. `waits` turns `Place::waiting_on` into the record `waits`, through `asks` and `moves`. `ask.rs` calls `changed` too, for a planning run.
- `Endings` (`commands/places.rs`) is the pattern for an ask that can wait: a task with a `Halt`, whose answer a later look takes, and which ends with the follow.
- `rollway plan`, `show` and `status` read places through `place_stands` and `merge_stands` (`commands/bolts.rs`). Where Flume is slow, `Known` (`commands/known.rs`) gives the last record of the drive's run, from the run's file.

**What Flume gives.** Read in Flume's own change that adds `cut_off_by`, at its commit `ef76eb2454`:

```json
"waiting_on": {
  "act": "retry", "stage": "main.apply#1/1", "why": "lost", "since": 1798648953,
  "words": "The computer restarted while the agent was at work.",
  "cut_off_by": "computer_stopped"
}
```

- `cut_off_by` is `computer_stopped` or `user_signed_out`, and is left out for every other reason. It also comes with `why` `never_begun` and `failed`, for an agent that had not begun and for a command.
- **`waiting_on` gives neither the key nor the id of its question.** `flume store --json`, which Rollway reads already, gives both, under the place's id:

```json
{"stores": [{"drive": "local", "places": [{"id": "<store_id>", "questions": [{
  "key": "wait/lost/main.apply#1/1/1798648953", "id": "<uuid>",
  "stage": "main.apply#1/1", "asked_at": "2026-12-30T16:42:33Z", "answer": null
}]}]}]}
```

- `flume retry <place> --answers <key> --json --repository <folder>` starts the stage of that question and needs no `--stage` and no `--words`. A second one is refused with `the question <key> of the place <place> was answered and takes no more moves: ...`, and starts nothing. While one is under way, another is refused too. Each refusal has the form that `flume.rs` reads already.

## Goals / Non-Goals

**Goals:** each stop gives one retry, with nothing to type, and no state of Rollway's own to keep.

**Non-Goals:**

- `rollway host`, which the unit `rollway-host-goes-on-with-your-plan` builds. It does what a follow does, so it gets this with the follow's code.
- Judging whether a stage was cut off, or whether it had delivered. That is Flume's.
- `flume::submit`, the ask for a bolt's merge: it names no stage and no question, and stays as it is.
- A bolt whose merge is not asked for yet. No look reads its place today, and this change adds none.

## Decisions

**1. `crates/rules` decides, in `src/cut_off.rs`** (`decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`). Plain values and two functions, exported as their neighbours are, and not to the WebAssembly module:

```rust
#[derive(Deserialize, ...)] #[serde(rename_all = "snake_case")]
pub enum CutOff { ComputerStopped, UserSignedOut }

/// What a place waits on, as far as this decision needs it.
pub struct Wait<'a> { pub act: &'a str, pub stage: Option<&'a str>, pub cut_off_by: Option<CutOff>, pub is_held: bool }
/// Whether Rollway's run answers it: a retry of a stage that a stop cut off and that nobody holds.
pub fn is_the_runs(wait: &Wait<'_>) -> bool

/// The asks for one question so far.
pub struct Asked { pub refused_in_a_row: u32, pub for_: Duration }
/// Whether it is left to the person: refused twice in a row, or 30 minutes after the first ask.
pub fn is_the_persons(asked: &Asked) -> bool
```

- Neither function takes `why`, `since` or a commit, so none can decide.
- One refusal tells nothing yet. After an ask that got no answer, Flume can still be at work on it, and refuses a second one for that moment.

**2. `flume.rs` reads and asks.**
- `Waiting` gains `cut_off_by: Option<CutOff>`, read with `or_none`, so that a value that Rollway does not know is as none and waits for the person as today.
- `Place::cut_off()` gives the stage, the `since` and the `CutOff` where `is_the_runs` holds, with `is_held` from `Place::hold()`.
- `question(run, halt, drive, store_id, stage, since)` reads `flume store --json` at `TRY_FOR` and gives the key of the question of that place, stage and moment (`asked_at` as the same second as `since`).
- `retry(run, halt, folder, place, key)` asks as shown above at a new `RETRY_FOR`, five minutes, and gives `Result<(), Unlaunched>` through `answered`, which already tells a refusal from no answer. A retry opens a terminal and an agent, which takes as long as a submit at most, and an ask past its limit is made again by the same key.
- The key comes from Flume's store and is never put together here (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). Not taken: `wait/<why>/<stage>/<since>` from the three fields, which would be a second copy of Flume's rule. The match by moment keeps the ask on the very question that had `cut_off_by`: one asked since has another moment.

**3. `Reads` keeps the retries**, as a map `retries` beside `places`, by the same name, so that no function gains an argument. A `Retry` holds its question (stage and `since`), the moment of its first ask, `refused_in_a_row`, Flume's last refusal, when it can be asked again, and the task under way with its `Halt`. In `read`, in this order:

1. Take the answer of the place's task where it has one, without waiting for it. Then `Reads::forget` the place, so that the look below reads it anew (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`).
2. Look at the place as today.
3. Where `Place::cut_off()` gives a question: begin a task for it, unless one is under way or the last ask ended less than `AGAIN` ago. The task calls `flume::question` and then `flume::retry`. Another question than the one kept replaces it, with a count of its own.
4. Where it gives none, forget the retry.

| The ask came to | Then |
|---|---|
| taken | the count of refusals is 0, and the next look finds the stage at work |
| no answer: a limit, a Flume that did not run, a host that gave none (`is_refusal` false) | the count is 0, and the same key is asked after `AGAIN` |
| refused, `was answered` among them, or the store holds no such question | the count goes up, with Flume's words, and the same key is asked after `AGAIN` |

- No word of a refusal is read. One that was answered needs no case of its own: the next look finds the place gone on.
- `look` never waits for the task, not even for `GRACE`: many places can be cut off at once, and a wait for each would add up (`a-call-that-can-wait-never-holds-a-queue@86cf773b3995`).
- `Reads::keep` drops the retries of places that no longer run. The end of the follow halts the tasks, as it does the reads. Flume's host can finish a retry whose caller ended, and the next follow finds that out by the place, or by the key.
- Nothing is written to Rollway's store or to its files. All that a new follow needs is in Flume's answer.

**4. The record.** `What` gains `GoesOn` (`goes_on` in JSON), with the stage, no command, and as words `the computer was restarted while its agent worked` or `you signed out while its agent worked`.
- `Told` keeps the last question said so, and says each once. The line is the same for an agent that had not begun and for a command, since Rollway judges by `cut_off_by` alone.
- `record.rs`: the first word is `goes on`; in color it is `State::AtWork` with `goes on: <words>`, through `behind`.
- While the question is the run's, `read` gives `changed` a place whose `waiting_on` is none, as `as_told` does for a withdrawn bolt. So no `waits` record comes, `Now` counts nothing, and the start that follows reads `a Claude goes on` as today. `waits` and `changes` stay as they are, since `ask.rs` uses them for planning runs. `bolts.saw` and `bolts.looked` still get the place as Flume gave it.
- Once `is_the_persons` holds, the place goes to `changed` with its `waiting_on`, whose words gain ` Flume did not start it again: <Flume's words>`, or ` Flume gave no answer to the retry for 30 minutes` where no ask was refused. Those words are kept as they were when that first held, so the record is said once. The command is that of `moves`, as today. The asks go on, and a retry that is then taken says itself by the agent's start.

**5. The reads of the plan.** `Unanswered` (`commands/bolts.rs`) gains `goes_on(unit, place)`, true where all of these hold:
- `Place::cut_off()` gives a question.
- A follow is at work: `Folder::is_held` and `Folder::is_amid_a_run`. A single `rollway run` holds the lock and retries nothing, so the lock alone does not count.
- The run's last record of the place is no `waits` from the question's `since` on. That record says that the run left the question to the person. An older one is of an earlier question.

`place_stands` and `merge_stands` then take the place with no `waiting_on`, and the unit reads `at work`, and the bolt of a fix `came back, and an agent mends it`. Else all is as today, with the `flume retry --stage` of `moves`.
- `Known`: a `GoesOn` record ends the wait before it, and is itself remembered until a later record of the place, or an agent at work there, ends it. Where Flume gives only the line in time, `place_stands` counts the place as at work while a follow is at work and that is remembered, since the line has no `cut_off_by`.

**6. The made-up Flume** (`World`, `commands/follow.rs`) answers in the forms above. A new `Step::CutOff { stage, since, by }` stands until a retry names its key. `store` gives the questions of such steps, with Flume's own form of key, and `retry` with `--answers` takes a key once, refuses it after that as answered, and refuses an unknown key. Three knobs force the orders of events that the tests need: retries that are taken and whose answer never comes, looks that still show the question after a retry was taken, and refusals in given words. How late a retry's answer comes is a thread's own setting, as `answers_after` is for a read. `retry` without `--answers` stays the ask for a merge. The made-up Flume gets no test of its own (`a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`).

## Risks / Trade-offs

- [Flume's change has not landed, and its form could still move] → Every part is read in one place, `flume.rs`. Without `cut_off_by` all is as today. Without a matching question in the store, the work is left to the person after two tries, with why.
- [A cut-off stage fails again at once, for a reason of the restart] → Flume then asks a new question. It has no `cut_off_by`, so it waits for the person, and nothing loops.
- [The person types the `flume retry` at the same moment] → Flume takes one retry of a question. The other is refused and starts nothing.
- [Many units go on at once after a restart] → Flume's own room bounds how many agents start.
- [The unit `rollway-host-goes-on-with-your-plan` changes `follow.rs` in the same bolt] → The state is in `places.rs`, and `follow.rs` gains little beside the call in `read`.

## Migration Plan

No step. A host with a Flume up to 0.73.0 sees no change until its Flume gives `cut_off_by`.
