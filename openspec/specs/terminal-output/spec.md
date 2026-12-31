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

Where the standard output is no terminal, `NO_COLOR` is set and not empty, or `TERM` is `dumb`, a text SHALL hold no code of the terminal, and each mark SHALL be its state's word, `done`, `at work`, `waits for you`, `failed` or `next`, as the first words of its line. The words and their order SHALL be those of the text with color, but for the records of a run, each of which starts with its own first word.

#### Scenario: A plan into a pipe

- **WHEN** a made-up plan with a unit in each state is printed plain at 80 and at 120 columns
- **THEN** each is its snapshot, with no code and no mark in it, and each unit's line starts with its state's word

### Requirement: A record keeps its first word

Each record that `rollway run --follow`, `rollway start`, `rollway ask` or a window that watches prints in the plain look SHALL wrap at the width and start with its first word: `started`, the stage, `goes on`, `merging`, `taken back`, `checks`, `sent back`, `landed`, `dropped`, `came back`, `waits`, `held`, `not started`, `not recorded`, `not read`, `not ended` or `not given`. The unit's title and what happened SHALL follow. In both looks a slow flume's SHALL start `Flume`, a pause's `Nothing`.

#### Scenario: A landing in two looks

- **WHEN** the record that the unit titled `Greet a friend` landed on its bolt is printed plain, and then with color
- **THEN** the first starts with `landed` and the title, and the second gives the time, the mark of what is done and `landed on the bolt`, with the same commit in both

#### Scenario: A record longer than the width

- **WHEN** the record of a hold whose reason takes it past 96 columns is printed into a pipe
- **THEN** its first line starts with `held` and the title, no line is longer than 96 columns, the lines after the first go on with the reason, and with `--json` the record is one line

#### Scenario: Work that goes on after a restart

- **WHEN** the record that a unit goes on after a restart of the computer is printed plain, and then with color
- **THEN** the first starts with `goes on` and the title, and the second gives the mark of what is at work and `goes on: the computer was restarted while its agent worked`

#### Scenario: The line after a pause in two looks

- **WHEN** the record of a pause since 3:51 PM, with 2 units left, is printed plain, and then with color
- **THEN** each reads `Nothing ran on this drive since 3:51 PM. Rollway went on with 2 units by itself.`

### Requirement: JSON takes no part of the look

With `--json`, what a command prints SHALL be its JSON alone, neither broken at a width nor colored, whatever the terminal is.

#### Scenario: A long value

- **WHEN** a plan whose bolt's goal has 300 characters is printed with `--json`
- **THEN** standard output is one JSON value that holds the goal whole
