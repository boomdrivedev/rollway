# Proposal

## Why

A plan needs a judgment over all the work that is due and all the work that is planned. New work can belong in a bolt that waits, in one in progress or in a new one, and only a reader of the whole plan can tell. The plan holds bolts and short pieces. What a builder needs to know stays in Boom, where the builder reads it.

## What Changes

- The planning kind gets a version 3, `rollway/plan@3`, beside the others. Code finds what is due and writes it whole with the whole plan. One session says which pieces of work make it hold. A second session says what the plan should be now. Code checks each file and writes the proposal.
- A run where only planned work changed goes to the small model's packets. A run where nothing is due and nothing changed starts no model.
- A piece holds its name, one outcome of 400 characters or fewer, its kind, its rules by version, its points and its waits.
- `rollway ask` asks flume first which kinds can run in the repository, and plans with those alone.
- The sheet that `rollway ask` prints says where each piece goes and why, what changes in each bolt that was there, each rule that needs no work, and what Boom doesn't say yet.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `planning-kind`: the package `rollway/plan@3` and its stages.
- `planning-runs`: what version 3's commands find, check and write.
- `planning-asks`: the kinds that can run, and the sheet with its reasons.

## Impact

- `plugins/boomdrive/kinds/plan@3/`, new, and the plugin's test.
- `crates/rollway-command/src/planning/`: `given.rs`, `find.rs`, `pieces.rs` and `change.rs`, new; `acts.rs` takes a piece that changes.
- `crates/rollway-command/src/commands/{ask,planning}.rs`, `boom.rs`, `flume.rs`, `command.rs`.
- The skill `using-rollway`.
- No event and no change of a store.
