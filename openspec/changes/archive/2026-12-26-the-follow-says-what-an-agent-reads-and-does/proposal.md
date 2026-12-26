# Proposal

## Why

While a piece runs, `rollway run --follow` says "a Claude works" and nothing more until the piece lands. In the first run by hand, on 26 December, the person asked whether an agent had run at all. In Rollway's first run of its own, a busy computer made it say "not recorded" of a run that went on and lost nothing.

## What Changes

- At an agent's start, the follow says what the agent was given: the piece's words and the rules that the piece makes hold. At a planning run it says the rules that the agent plans for.
- It says each new commit on the piece's branch, by its subject.
- It says how many of a piece's tasks are done, at each change of the number.
- At an agent's end, it says how many commits the agent made and how long it took.
- In a terminal, the last line counts how long the agent has been at work, or says that the agent waits for something it started, and since when. A file or a pipe gets no such line.
- Where flume is slow to answer, one line says so and when flume is asked again. The follow says that something is not recorded for want of an answer only where flume was silent for so long that the follow itself stops, and then it says what to do.
- `rollway ask` says the same of its planning run while it waits.
- `--json` gives the same facts as fields. The fields and the first two columns of today's lines stay.

A fact that flume does not give is left out. The change asks flume for no new command, reads nothing of what an agent says, and leaves the page, the sheet and Weir's version as they are.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `unit-runs`: a follow says what each agent was given, its commits, its tasks and its end, counts in a terminal, and asks a slow flume again.
- `planning-asks`: an ask that waits says the same of its planning run's agent, and asks a slow flume again.

## Impact

- `crates/rollway-command/src/commands/follow.rs`: the records, what was told of a piece, the last line and the loop.
- `crates/rollway-command/src/flume.rs`: more fields of flume's status, and which words say that flume gave no answer in time.
- `crates/rollway-command/src/commits.rs`, new: the subjects of a branch's new commits, read with `git` from the host's clone.
- `crates/rollway-command/src/commands/ask.rs`, `commands/run.rs`, `commands/bolts.rs` and `command.rs`: where a planning run is followed, where a pass meets a slow flume, where a piece is made, and where the terminal is.
- No new dependency, no event and no change of a store.
