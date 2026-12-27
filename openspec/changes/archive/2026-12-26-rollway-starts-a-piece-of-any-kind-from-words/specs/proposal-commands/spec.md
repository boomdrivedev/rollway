# Spec Delta

## MODIFIED Requirements

### Requirement: An agent proposes from a draft

`rollway propose` SHALL read a draft, JSON, from the file that it names, else from standard input. It SHALL write one `v1.ProposalMade` that the draft gives, and its `v5.ProposalPartsSet` at change 0 with one part of no owner that holds every unit and each bolt that holds a unit, in one write, judged by Rollway's rules at the head of the host's copy. It SHALL answer the proposal's id and its sheet.

#### Scenario: A draft across two repositories

- **WHEN** an agent proposes a draft with a new bolt and its two units in `boomdrivedev/rollway` and a piece with no bolt in `boomdrivedev/flume`, on standard input
- **THEN** the store holds one `v1.ProposalMade` that covers both repositories, with the bolt new, its two units in it and the last piece in no bolt, each added, then one `v5.ProposalPartsSet` at change 0 whose one part of no owner names no intent, the bolt and the three pieces, and the answer names the proposal's id

### Requirement: A draft names bolts and units by name, and Rollway gives each its id

Rollway SHALL give each new bolt and unit an id of 32 lowercase hexadecimal digits, made at random. A unit's bolt SHALL name a bolt of the draft, else an open bolt of the plan in its repository; null puts it in no bolt. A wait SHALL name a unit of the draft in its repository, else a queued or started unit of the plan there. The proposal SHALL cover each repository of its bolts and units.

#### Scenario: A unit for an open bolt

- **WHEN** a draft gives a unit whose bolt names an open bolt of its repository, which the draft does not give
- **THEN** the proposal names the open bolt as not new, with its goal from the plan, and the unit is added in it

#### Scenario: A wait by name

- **WHEN** a draft gives the units A and B of one repository, B waiting for A by A's name, and a unit C that waits for a queued unit of the plan by its name
- **THEN** B waits for A's new id, and C for the queued unit's id

### Requirement: The sheet shows each repository's bolts and their units

`rollway show` SHALL draw the proposal as its changes leave it: its id, state, counts of repositories, bolts, units and points, reasons, place and point, then a section for each repository, with each bolt by name and goal, new or open, its units under it, and the repository's pieces with no bolt. Each unit SHALL show what the proposal does to it, its name, kind, points, words, claims by version and waits by name. The sheet SHALL list the proposal's changes in order.

#### Scenario: The sheet of a proposal across two repositories

- **WHEN** a proposal that makes a bolt with two units in one repository, one unit waiting for the other, and adds a piece with no bolt in another repository, is shown
- **THEN** the sheet gives a section for each repository, the bolt marked new with both units under it, the waiting unit naming the other, and the last piece under its repository's pieces with no bolt

### Requirement: The sheet gives each claim's statement

The sheet that `rollway show`, `ask` and the commands of a member's answer give SHALL hold, beside each claim that a unit names, the statement that `boom show` gives for its version. Where Boom gives none, the sheet SHALL say so and why, and SHALL give the rest. The form that a member signs SHALL not change by it.

#### Scenario: A sheet with its statements

- **WHEN** a proposal with a bolt of two units of one claim and a piece with no bolt is shown
- **THEN** the sheet gives the bolt's goal, each unit's words and waits, and the claim's statement under each unit, and `boom` is asked for the claim once

### Requirement: A moved unit shows the bolt that it came from

Where the proposal, as its changes leave it, puts a queued unit of the plan in another bolt, or in no bolt, the sheet SHALL show the unit under its new bolt or among the pieces with no bolt, with the name of the bolt that it is in now.

#### Scenario: A unit moved by a change

- **WHEN** a waiting proposal's change moves a queued unit of the open bolt A to a new bolt B, and the proposal is shown
- **THEN** the unit stands under B, marked moved, naming A as the bolt that it came from
