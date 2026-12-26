# Proposal

## Why

A Flume that hangs stops `rollway run` for good, because the launch and the
submit have no time limit. Rollway also stands on a Weir that Flume and Sluice
have left, decides two things in two places, and reads its position and its
runs from the log each time.

## What Changes

- **Weir's present main.** Every weir crate is at one revision,
  `6d8c5e7f017cd5167790ee6d8650c460fc05cb69`, and `livestore-schema` at the one
  that it names, `edeedc8a6522c08229500c429f71e0ccf4d11b4f`. What Rollway then
  has twice goes: its check of an event's form before a commit, its writing of
  values into SQL, its paging of the log and its software keys for tests. This
  is one commit of its own, the first.
- **A time limit on each call that makes Flume act.** A launch, of a unit, of a
  bolt's place or of a planning run, ends at one hour, and a submit at five
  minutes.
- **"Does this bolt need a yes" is decided once**, in the rules.
- **Which record of Flume's belongs to which piece is decided once**, in the
  rules.
- **The position and the runs are read from the store's tables.**

Rollway behaves as before, and no test is new. Two things that a person can see
come with Weir itself:

- A commit whose words hold a secret or a path of the computer is refused, with
  the field's name. Today the store takes it.
- A commit of an event that the cloud does not speak is refused by its name,
  and the words no longer give its version.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `unit-runs`: the time limit of a launch and of a submit, and the position,
  which the tables hold.
- `planning-asks`: the time limit of an ask's launch.
- `drive-store`: the words that refuse an event that the cloud does not speak,
  and the position and each unit's entry into the plan in the tables.

## Impact

- `Cargo.toml`, `Cargo.lock`, `nix/packages/git-crates.nix` and the generated
  `crates/rules/src/events/`.
- `crates/rules`: `due.rs`, and a new module for Flume's records.
- `crates/rollway-command`: `programs.rs`, `flume.rs`, `boom.rs`, `sign.rs`,
  the store, and the commands `run`, `follow`, `ask` and `bolts`. Not
  `sheet.rs`.
- No event, schema, signature or JSON form changes. A host fills its tables
  again from the log at the first opening, as at each new build.
