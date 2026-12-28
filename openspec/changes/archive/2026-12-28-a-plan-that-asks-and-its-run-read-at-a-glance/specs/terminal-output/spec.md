# Spec Delta

## MODIFIED Requirements

### Requirement: A record keeps its first word

Each record that `rollway run --follow`, `rollway start`, `rollway ask` or a window that watches prints in the plain look SHALL wrap at the width and start with its first word: `started`, the stage, `merging`, `taken back`, `checks`, `sent back`, `landed`, `dropped`, `waits`, `not started`, `not recorded`, `not read`, `not ended` or `not given`. The unit's title and what happened SHALL follow. The record that flume is slow, of no unit, SHALL start with `Flume` in both looks.

#### Scenario: A landing in two looks

- **WHEN** the record that the unit titled `Greet a friend` landed on its bolt is printed plain, and then with color
- **THEN** the first starts with `landed` and the title, and the second gives the time, the mark of what is done and `landed on the bolt`, with the same commit in both

#### Scenario: A record longer than the width

- **WHEN** the record of a hold whose reason takes it past 96 columns is printed into a pipe
- **THEN** its first line starts with `waits` and the title, no line is longer than 96 columns, the lines after the first go on with the reason, and with `--json` the record is one line

### Requirement: The text is plain with no terminal

Where the standard output is no terminal, `NO_COLOR` is set and not empty, or `TERM` is `dumb`, a text SHALL hold no code of the terminal, and each mark SHALL be its state's word, `done`, `at work`, `waits for you`, `failed` or `next`, as the first words of its line. The words and their order SHALL be those of the text with color, but for the records of a run, each of which starts with its own first word.

#### Scenario: A plan into a pipe

- **WHEN** a made-up plan with a unit in each state is printed plain at 80 and at 120 columns
- **THEN** each is its snapshot, with no code and no mark in it, and each unit's line starts with its state's word
