# Proposal

## Why

New work needs a judgment over all the rules that are due and all the work that is planned. It can belong in a bolt that waits, in one in progress or in a new one, and only a reader of the whole plan can tell. A change to a rule that planned work covers is a smaller question, with a short answer for each piece, and a small model answers it.

## What Changes

- The planning kind gets a version 3, `rollway/plan@3`, beside the others. Code finds what is due and writes it whole with the whole plan. One session on the larger model says which pieces of work make the new rules hold and which bolt each goes into, in one file. Code checks the file and writes the proposal.
- Changed work goes to the small model's packets, also where new work is due in the same run. The larger model takes the answers that clash and a change that crosses a context's edge.
- A run where nothing is due and nothing changed starts no model.
- `rollway ask` asks flume first which kinds can run in the repository, and plans with those alone.
- The sheet that `rollway ask` prints says where each piece goes and why, each rule that needs no work, what a member decides, and what Boom doesn't say yet.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `planning-kind`: the package `rollway/plan@3` and its stages.
- `planning-runs`: what version 3's commands find, check and write.
- `planning-asks`: the kinds that can run, and the sheet with its reasons.

## Impact

- `plugins/boomdrive/kinds/plan@3/`, new, and the plugin's test.
- `crates/rollway-command/src/planning/`: `given.rs`, `find.rs`, `open.rs`, `paths.rs`, `change.rs` and `reasons.rs`, new; `acts.rs` and `answers.rs` take a piece that a new rule is named on.
- `crates/rollway-command/src/commands/{ask,planning}.rs`, `boom.rs`, `flume.rs`, `command.rs`.
- The skill `using-rollway`.
- No event and no change of a store.
