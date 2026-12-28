# Proposal

## Why

A person says yes to a plan from its sheet and then watches its run, and both
still print in the old way: a sheet names what a unit waits for by title and ends
with an id, and a run names stages and ids of the tools. A unit that whoever
plans holds back stands among what waits for the person, as a question that
nobody asked.

## What Changes

- **A hold is no question.** A unit that is held back reads
  `on hold, by <who>, until <what>`, with the reason that the hold gives, in
  `rollway plan`, in `rollway show` and in a run. It does not count among what
  waits for the person.
- **A question to a role is not the person's.** Where an agent asks the planner,
  design or another role, the unit reads `asks <role>`, and does not count among
  what waits for the person.
- **A sheet that reads at a glance**, in `rollway show`, `rollway approve` and
  the answer of `rollway ask`: the question with the count of units and points;
  each unit with its number, title, kind, at most two lines of its words, its
  rules by name, and the numbers of the units that it waits for; and an end that
  says what the person can do. `--full` gives every word that the agents get.
  What a unit's words say is missing, the intents that the plan serves and what
  goes to main by itself are never cut.
- **A run that reads at a glance.** In a terminal, `rollway run --follow` gives
  each unit by its title, with the time, what its agent does, each commit, each
  check that failed with its reason, and one line that lives below. A fact that
  Flume or Sluice does not give is left out.
- **Plain with no terminal.** Each record is one part, wrapped at the look's
  width, and starts with the first word that it has today. `--json` keeps its
  form, one record on each line.
- **BREAKING** for a program that reads the text of a sheet or of a run: the
  words after the first are new.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `plan-commands`: a unit on hold is no question, and neither it nor a question to
  a role waits for the person.
- `proposal-commands`: the sheet's question, its units, what it waits for by
  number, its shorter account of a change, and its end.
- `unit-runs`: the run's heading, its units by title, the words for its agents,
  its failed checks, its holds and its live line.
- `background-runs`: what a run's file holds for a window that watches, and that
  window's live line.
- `planning-asks`: how an ask that waits reads in a terminal.
- `terminal-output`: a run's records keep their first word in the plain look.

## Impact

- `crates/rollway-command`: `sheet.rs`, `flume.rs`, `sluice.rs`, and the commands
  `show`, `answer`, `ask`, `propose`, `plan`, `unit`, `bolts`, `follow`,
  `watch` and `places`, with their tests and snapshots.
- `README.md` and `plugins/claude-code/skills/using-rollway/SKILL.md`, which say
  what each read gives.
- No event, no schema, no signature, no dependency and no JSON form changes.
