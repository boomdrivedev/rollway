# Proposal

## Why

After a person's touch nothing happens: `rollway approve` names `rollway run --follow`, and the plan stands still until the person types it. That command then has to keep its window, since the work's next step ends with it.

## What Changes

- An answer that gives something its turn starts the work by itself, in the background, in a session of its own with no window. What runs is the `rollway run --follow` that is built. It ends by itself once nothing of the plan is left to run.
- In a terminal, `rollway approve` says "Yes, signed at 3:51 PM. 3 pieces start now." and goes on with the lines of the follow. With `--json`, or with no terminal, it answers and returns.
- A window only watches. Ctrl-C, or closing it, ends the watching and nothing else, and its last line says so. `rollway run --follow` shows the work again, from the last yes on.
- One run of a drive makes passes at a time. A second `rollway run --follow` watches it, and a second `rollway run` says that a run is at work and does nothing.
- The run sees a second yes within one look, and starts what it gives its turn.
- `rollway plan` says at its top where pieces have their turn and nothing runs them, with the command that does.
- A drive with the cloud starts nothing on the host.

The answers of this tree that give work its turn are `rollway approve` of a proposal and `rollway approve --bolt`. The command `rollway start` is not built yet: the bolt `rollway-starts-any-piece-from-words` makes it, and it starts the work by the same one call. The service that starts `rollway run --follow` at sign-in and after a crash is a piece of boomdrive's modules, after this one. A launch that Flume took and Rollway did not write down before it died is found by its name at the next pass, as today.

## Capabilities

### New Capabilities

- `background-runs`: how a plan's work goes on after a yes with no window: what starts it, the one run of a drive, what a window that watches shows, and what a second yes, a closed window, a death and a computer's sleep do.

### Modified Capabilities

- `unit-runs`: a follow looks at Rollway's own store too, and makes a pass where it moved.
- `member-answers`: the answer says when it was signed and how many pieces start now.
- `plan-commands`: the plan says at its top that pieces have their turn and nothing runs them.

## Impact

- `crates/rollway-command/src/background.rs`, new: the drive's lock, the file of the run's lines, and the start of the run in a session of its own.
- `crates/rollway-command/src/commands/watch.rs`, new: a window that watches a run.
- `commands/follow.rs`, `commands/run.rs`, `commands/answer.rs`, `commands/approval.rs`, `commands/plan.rs`, `commands/mod.rs`, `command.rs` and `store/drive_store.rs`: the loop, the answers, the plan's first line, and how far the store has moved.
- Dependencies: `rustix`, which the build holds already, for a session of its own, and the feature `local-offset` of `time`, for the time of day.
- `README.md` and the skill `using-rollway`.
- No event and no change of a store.
