# Spec Delta

## MODIFIED Requirements

### Requirement: The end of a window ends the watching alone

A window that watches SHALL end nothing but itself, on Ctrl-C or in any other way. In a terminal with color its live line SHALL say what the agent at work longest does now, where one works, with the note `Ctrl-C stops watching, the work goes on` at the right edge, which the look leaves out where it does not fit. After Ctrl-C it SHALL say that the work goes on, give `rollway run --follow`, and exit 0.

#### Scenario: Ctrl-C

- **WHEN** a person presses Ctrl-C in a window that watches while an agent works
- **THEN** the window says that the work goes on, gives `rollway run --follow` and exits 0, and the run holds the lock and goes on until the unit lands

#### Scenario: The last line

- **WHEN** an agent has been at work at `code` for 2 minutes and 10 seconds in a window that watches, in a terminal
- **THEN** the live line's words are `code greeting: at work for 2 min`, and its note is `Ctrl-C stops watching, the work goes on`
