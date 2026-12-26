# Proposal

## Why

A person who knows what they want still writes a draft, proposes it, reads its sheet, approves it and runs Rollway: four commands for one piece of work. One command and one touch of their key are enough.

## What Changes

- A new command, `rollway start <kind> <repository> "<words>"`, with `--bolt <bolt>` or no bolt, starts a piece of any Flume kind. One touch of the person's key signs it, the piece starts at once, and the command follows it. The plan holds the piece with its signed approval, as every other.
- Rollway keeps no list of kinds for it: the kind goes to Flume as typed, and Flume refuses what it does not know.
- In a session with a place, an agent's, the command only proposes, and the words wait for a person.
- Rollway's words, screens, README and skill call a piece with no bolt just that, and no longer a chore. `chore` stays the name of Flume's kind.
- **BREAKING**: `rollway plan --json` and `rollway show --json` give a repository's pieces with no bolt as `no_bolt`, in place of `chores`. No event changes.

## Capabilities

### New Capabilities

- `piece-starts`: how a person starts one piece of any kind from words, with one signed yes, and what the same command does in an agent's session.

### Modified Capabilities

Each of these changes its word for a piece with no bolt, and no behaviour but the JSON name above:

- `drive-store`: what the store keeps.
- `plan-commands`: the plan's pieces with no bolt.
- `plan-rules`: the start of a unit.
- `proposal-commands`: the draft and the sheet.
- `proposal-rules`: the move of a unit out of a bolt.
- `unit-runs`: the order and the base of a launch.

## Impact

- **Code:** `crates/rollway-command` gains `src/commands/start.rs`, and `propose.rs` and `answer.rs` there share their making of a proposal and of a yes with it. `crates/rules` changes words alone.
- **Texts:** `README.md`, and the skill and the manifest of `plugins/claude-code`.
- **Stores, dependencies, Flume:** none changes.
