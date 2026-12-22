# Proposal

## Why

Rollway holds which units wait for which, and nothing asks flume to run
one. On a drive with no cloud, that is Rollway's own work: it asks flume
to run each unit whose turn has come, reads each end from flume's store,
and writes each unit's start, merge and drop
(`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7616574a9089`,
item 6). Version 2 of Rollway's schema carries the number of the flume
record that each run was read from, and `flume launches` gives a reader
each launch and end past a number, so both sides of the read stand.

## What Changes

- `rollway run`: one pass over a drive with no cloud. It records what
  flume's store holds of the plan's units, asks flume to run each unit
  whose turn has come, and records each start.
- A unit's turn comes once each unit that it waits for has merged, while
  its bolt is open and not held. A chore needs no bolt.
- Rollway names the branch that a bolt's unit starts from, the bolt's
  branch `bolt/<name>`. It gives flume no field that names a bolt
  (`flume-never-names-a-bolt@a9ad73ec942e`).
- Rollway writes `v2.UnitStarted`, `v2.UnitMerged` and `v2.UnitDropped`
  from flume's store alone, each with the number of the flume record that
  it was read from. It reads past the greatest number that its own store
  holds, so it takes no end twice.
- A unit that flume does not start is named with flume's words, and the
  pass goes on with the others.
- `rollway run` is refused on a drive that has the cloud, where the
  broker writes the runs.
- The skill `using-rollway` says what `rollway run` does, and that a
  planning run never runs it.

## Capabilities

### New Capabilities

- `unit-runs`: how Rollway runs a drive's units through flume where the
  drive has no cloud: whose turn has come, what flume is asked, how a
  launch and an end in flume's store become a unit's start, merge and
  drop, and where the next read begins.

### Modified Capabilities

None.

## Out of scope

- The making of a new bolt's branch. A unit whose bolt's branch does not
  stand is not started, and flume's words say so.
- What runs `rollway run` again. One call is one pass.
- A planning run's launch, and the link from a merged unit to its change
  record. Each is another unit's work.
- The runs of a drive with the cloud, which the broker writes.

## Impact

- New: `crates/rollway/src/flume.rs`, `crates/rollway/src/programs.rs` and
  `crates/rollway/src/commands/run.rs`.
- `crates/rules/src/plan.rs` and `tests/properties.rs`: the units whose
  turn has come.
- `crates/rollway/src/store/drive_store.rs`: the read of the position and
  of each unit's run.
- `crates/rollway/src/main.rs`, `commands/mod.rs`, `commands/support.rs`
  and `tests/binary.rs`.
- `plugins/claude-code/skills/using-rollway/SKILL.md` and `README.md`.
- The host needs a flume that answers `flume launches` and `flume clone`.
  No crate and no schema version is added.
