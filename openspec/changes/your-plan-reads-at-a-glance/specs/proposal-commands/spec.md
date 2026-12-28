# Spec Delta

## MODIFIED Requirements

### Requirement: The sheet shows each repository's bolts and their units

The sheet of `rollway show`, `ask`, `propose` and a member's answer SHALL give a section for each repository in the proposal's order, with its pieces with no bolt, and each bolt by its goal with its units. A unit SHALL have a number, counted from 1 through the sheet, its title, at the right edge its kind and points, and under them its words, the units that it comes after, and its claims' names. The proposal's id SHALL end the sheet.

#### Scenario: The sheet of a proposal across two repositories

- **WHEN** a proposal that makes a bolt with two units in one repository, one unit waiting for the other, and adds a piece with no bolt in another repository, is shown
- **THEN** the sheet gives a section for each repository, both units under the bolt's goal, the waiting unit after the other, and the last piece under its repository, the three numbered 1, 2 and 3

### Requirement: A sheet says what the plan holds already

A sheet SHALL say of a unit that the proposal changes, moves or drops `changed`, `moved` or `dropped`, before its kind and points at the right edge, and SHALL say nothing there of a unit that it adds. It SHALL say of each bolt that it is new or open already. Where the proposal gives a reason, one line SHALL say in plain words why the plan is asked for.

#### Scenario: A proposal on an open bolt

- **WHEN** a proposal is shown that changes, moves and drops a unit of an open bolt whose policy is `auto`
- **THEN** each unit stands with its word, and the bolt as open already and going to main by itself

### Requirement: The sheet's words fit the terminal

A sheet SHALL break its text between two words where a line would pass the width of the look, the terminal's and at most 96 columns, and 96 where no terminal shows it. Each line of a text SHALL stand under the start of its first.

#### Scenario: A narrow terminal

- **WHEN** a proposal whose unit's words are longer than a line is shown in a terminal of 60 columns
- **THEN** each line of the unit's words is of 60 columns at most, each under the start of the first
