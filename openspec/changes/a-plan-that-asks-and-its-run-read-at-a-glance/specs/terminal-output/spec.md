# Spec Delta

## MODIFIED Requirements

### Requirement: A record keeps its first word

Each record that `rollway run --follow`, `rollway start`, `rollway ask` or a window that watches prints in the plain look SHALL be one line that starts with its first word: `started`, the stage, `merging`, `taken back`, `checks`, `sent back`, `landed`, `dropped`, `waits`, `not started`, `not recorded`, `not read`, `not ended` or `not given`. Then SHALL come the unit's title and what happened. The record that flume is slow, which is of no unit, SHALL start with `Flume` in both looks.

#### Scenario: A landing in two looks

- **WHEN** the record that the unit titled `Greet a friend` landed on its bolt is printed plain, and then with color
- **THEN** the first is one line that starts with `landed` and the title, and the second gives the time, the mark of what is done and `landed on the bolt`, with the same commit in both

### Requirement: The text is plain with no terminal

Where the standard output is no terminal, `NO_COLOR` is set and not empty, or `TERM` is `dumb`, a text SHALL hold no code of the terminal, and each mark SHALL be its state's word, `done`, `at work`, `waits for you`, `failed` or `next`, as the first words of its line. The words and their order SHALL be those of the text with color, but for the records of a run, each of which is one line with its own first word.

#### Scenario: A plan into a pipe

- **WHEN** a made-up plan with a unit in each state is printed plain at 80 and at 120 columns
- **THEN** each is its snapshot, with no code and no mark in it, and each unit's line starts with its state's word
