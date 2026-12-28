# terminal-output Specification

## Purpose

How Rollway prints text for a person and for a script: one look for every command, which is the family's, with its width, its marks, its plain form and its live line.

## Requirements

### Requirement: Every text is in the family's one look

Each text that a command prints SHALL be in the look that weir gives every tool: its five marks, its four weights of words and its width. Rollway SHALL add no color, no mark and no width of its own. The width SHALL be the terminal's, at most 96 columns, and 96 where the standard output is no terminal.

#### Scenario: Colors of a plan

- **WHEN** a made-up plan with a unit in each state is printed with color at 80 and at 120 columns
- **THEN** each is, letter for letter, its snapshot, the second laid out for 96 columns, and each code in it is one of weir's look

### Requirement: The text is plain with no terminal

Where the standard output is no terminal, `NO_COLOR` is set and not empty, or `TERM` is `dumb`, a text SHALL hold no code of the terminal, and each mark SHALL be its state's word, `done`, `at work`, `waits for you`, `failed` or `next`, as the first words of its line. The words and their order SHALL be those of the text with color.

#### Scenario: A plan into a pipe

- **WHEN** a made-up plan with a unit in each state is printed plain at 80 and at 120 columns
- **THEN** each is its snapshot, with no code and no mark in it, and each unit's line starts with its state's word

### Requirement: A record keeps its first word

Each record that `rollway run --follow`, `rollway start`, `rollway ask` or a window that watches prints as text SHALL start with the same first word with a terminal and without one: `started`, the stage, `merging`, `taken back`, `checks`, `sent back`, `landed`, `dropped`, `waits`, `not started`, `not recorded`, `not read`, `not ended` or `not given`. The record that flume is slow, which is of no unit, SHALL start with `Flume` in both.

#### Scenario: A landing in two looks

- **WHEN** the record that the unit `greeting` landed is printed with color, and then plain
- **THEN** the first word of each is `landed`, and the words after it are the same

### Requirement: JSON takes no part of the look

With `--json`, what a command prints SHALL be its JSON alone, neither broken at a width nor colored, whatever the terminal is.

#### Scenario: A long value

- **WHEN** a plan whose bolt's goal has 300 characters is printed with `--json`
- **THEN** standard output is one JSON value that holds the goal whole
