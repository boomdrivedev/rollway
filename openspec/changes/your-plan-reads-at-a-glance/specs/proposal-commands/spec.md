# Spec Delta

## MODIFIED Requirements

### Requirement: The sheet shows each repository's bolts and their units

The sheet of `rollway show`, `ask`, `propose` and a member's answer SHALL give a section for each repository in the proposal's order, with its units with no bolt, and each bolt by its goal with its units. A unit SHALL have a number, counted from 1 through the sheet, its title, at the right edge its kind and points, and under them its words, the units that it comes after, and its claims' names. The proposal's id SHALL end the sheet.

#### Scenario: The sheet of a proposal across two repositories

- **WHEN** a proposal that makes a bolt with two units in one repository, one unit waiting for the other, and adds a unit with no bolt in another repository, is shown
- **THEN** the sheet gives a section for each repository, both units under the bolt's goal, the waiting unit after the other, and the last unit under its repository, the three numbered 1, 2 and 3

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

### Requirement: What is missing stands above its unit

Where a unit's words open with lines that begin `Missing: `, a sheet SHALL give each above the unit with the look's mark of what waits for the person, as `missing:` with its words, whole, and the unit's other words below. The two lines that a sheet gives of a unit's words SHALL count none of them. The sheet's JSON SHALL give them as the unit's `missing`.

#### Scenario: A unit that lacks something

- **WHEN** a proposal is shown that adds a unit whose words open with `Missing: Which tax a price shows.`
- **THEN** the sheet gives `missing: Which tax a price shows.` with that mark on the line above the unit's title, and the unit's `missing` in the JSON holds that sentence

### Requirement: What a started unit lacks stands under the question

Where a proposal's reason has a link that begins `Missing for `, a sheet SHALL give it on a line of its own above the repositories, with the look's mark of what waits for the person, as `missing for` with the unit's title and the sentence, and not among the words of why the plan is asked for.

#### Scenario: A kept proposal after its run is gone

- **WHEN** a proposal whose reasons and whose units' words say what is missing is shown, with `--full` and without it, and the run that made it has no files left
- **THEN** both sheets give each missing thing, and the JSON holds it
