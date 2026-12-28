# Proposal

## Why

`rollway plan` prints each bolt with its goal, its policy, its owner and a table
of names, so a person looks for what waits for them and for what runs. The
person, on 27 December: "I notice that Rollway is still printing the old way."
They said yes to the new look on 26 December, and Weir now holds it as the
crate `weir-terminal`.

## What Changes

- **Weir of today.** Every weir crate is at one revision of Weir's main,
  `959b478c4697c192c0923b3e5150c2c28c5e950e` or newer, and `weir-terminal` is
  one of them.
- **One look for all that Rollway prints as text.** Each text goes out through
  `weir-terminal`. Rollway's own yellow, its own width, its own last line and
  the marks `+ ~ > -` of a proposal's sheet go.
- **`rollway plan` reads at a glance.** First how many units are done, at work
  and to come. Then what waits for the person, each with the one command that
  answers it. Then each repository with its units by title, one line for each,
  with a mark and at the right where the unit stands or what it waits for.
- **`rollway plan --done`** lists the done units, which the plan counts.
- **`rollway show <name>`** gives one unit whole: what the plan no longer
  prints of its bolt, what its agent asks, and where its bolt's merge stands. It
  takes a unit's title too, since the plan names units by title.
- **BREAKING** for a program that reads the text of `rollway plan`: the lines
  are new. `--json` keeps its form.

The text of `rollway run --follow` and of a proposal's sheet keeps its words
and its order. Only its colors, marks and width become Weir's. The drawing's
own screens for these two are not part of this change.

## Capabilities

### New Capabilities

- `terminal-output`: how Rollway prints text: one look, its width, its plain
  form, and the live line.

### Modified Capabilities

- `plan-commands`: what the plan's text gives and in which order, `--done`, a
  unit's read, the acts passed over, and the line that says that nothing runs.
- `proposal-commands`: a unit on a sheet has a number and a word in place of a
  mark, and the sheet's width is the look's.
- `unit-runs`: the last line of a follow is the look's live line.
- `background-runs`: the same of a window that watches.

## Impact

- `Cargo.toml`, `Cargo.lock`, `nix/packages/git-crates.nix`, and
  `crates/rules/src/events/` where Weir's generator now writes them otherwise.
- `crates/rollway-command`: the commands' answers, `command.rs`, `sheet.rs`,
  `passed.rs`, and the commands `plan`, `unit`, `show`, `idle`, `follow` and
  `watch`.
- `plugins/claude-code/skills/using-rollway/SKILL.md`, which says what each
  read gives.
- No event, no schema, no signature and no JSON form changes.
