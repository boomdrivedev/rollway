# Spec Delta

## MODIFIED Requirements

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
