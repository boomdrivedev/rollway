# Spec Delta

## MODIFIED Requirements

### Requirement: A window prints the run's lines

A run SHALL write each of its records, and its last value, as one JSON object on a line into a file of the drive in Rollway's state folder: the JSON of `--json`, and in one field, `shown`, what its text gives besides. A window that watches SHALL print them from there: as text the lines of a follow, and with `--json` the objects without `shown`. It SHALL pass over as text a line that it does not know. `rollway run --follow` SHALL end as the run ends, with its last words and its exit.

#### Scenario: The same lines

- **WHEN** a unit runs to its landing under a run, with a window that watches as text and one with `--json`
- **THEN** the first prints the text and the second the objects that a follow of the same steps prints, and both exit 0

#### Scenario: A run that leaves work

- **WHEN** the run that a `rollway run --follow` watches ends with a manual bolt that waits for its approval
- **THEN** the window gives the run's last words, which name the bolt and its command, and exits 1

#### Scenario: A line of another version

- **WHEN** the file holds a record whose `change` this Rollway does not know, and then a landing with no `shown`
- **THEN** the window as text prints the landing alone, by the unit's name, and with `--json` both

### Requirement: The end of a window ends the watching alone

A window that watches SHALL end nothing but itself, on Ctrl-C or in any other way. In a terminal with color its live line SHALL say what that of a follow says, where an agent works, with the note `Ctrl-C stops watching, the work goes on` at the right edge, which the look leaves out where it does not fit. After Ctrl-C it SHALL say that the work goes on, give `rollway run --follow`, and exit 0.

#### Scenario: Ctrl-C

- **WHEN** a person presses Ctrl-C in a window that watches while an agent works
- **THEN** the window says that the work goes on, gives `rollway run --follow` and exits 0, and the run holds the lock and goes on until the unit lands

#### Scenario: The last line

- **WHEN** one agent has been at work at `code` for 2 minutes and 10 seconds in a window that watches, in a terminal
- **THEN** the live line's words are `1 at work for 2 min`, and its note is `Ctrl-C stops watching, the work goes on`
