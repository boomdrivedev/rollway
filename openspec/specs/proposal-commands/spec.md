# proposal-commands Specification

## Purpose
How an agent proposes a change to a drive's plan with Rollway's commands, from a draft that names bolts and units by name, and how a member or an agent reads the proposals that wait and the sheet of one proposal.

## Requirements

### Requirement: An agent proposes from a draft

`rollway propose` SHALL read a draft, JSON, from the file that it names, else from standard input. It SHALL write one `v1.ProposalMade` that the draft gives, and its `v5.ProposalPartsSet` at change 0 with one part of no owner that holds every unit and each bolt that holds a unit, in one write, judged by Rollway's rules at the head of the host's copy. It SHALL answer the proposal's id and its sheet.

#### Scenario: A draft across two repositories

- **WHEN** an agent proposes a draft with a new bolt and its two units in `boomdrivedev/rollway` and a chore in `boomdrivedev/flume`, on standard input
- **THEN** the store holds one `v1.ProposalMade` that covers both repositories, with the bolt new, its two units in it and the chore in no bolt, each added, then one `v5.ProposalPartsSet` at change 0 whose one part of no owner names no intent, the bolt and the three units, and the answer names the proposal's id

### Requirement: A draft names bolts and units by name, and Rollway gives each its id

Rollway SHALL give each new bolt and unit an id of 32 lowercase hexadecimal digits, made at random. A unit's bolt SHALL name a bolt of the draft, else an open bolt of the plan in its repository; null makes a chore. A wait SHALL name a unit of the draft in its repository, else a queued or started unit of the plan there. The proposal SHALL cover each repository of its bolts and units.

#### Scenario: A unit for an open bolt

- **WHEN** a draft gives a unit whose bolt names an open bolt of its repository, which the draft does not give
- **THEN** the proposal names the open bolt as not new, with its goal from the plan, and the unit is added in it

#### Scenario: A wait by name

- **WHEN** a draft gives the units A and B of one repository, B waiting for A by A's name, and a unit C that waits for a queued unit of the plan by its name
- **THEN** B waits for A's new id, and C for the queued unit's id

### Requirement: A proposal names its place, its point and its reasons

The proposal SHALL name the place that `--place` gives, 32 lowercase hexadecimal digits, else none. Its point SHALL be how many events the store's log held when its draft was read. Its reasons SHALL be those of the draft, none where it gives none, and its time the moment of its making in UTC.

#### Scenario: A place and a point

- **WHEN** an agent proposes with `--place` naming a place's id, to a store whose log holds three events
- **THEN** the proposal's `place` is that id, and its `point` is 3

### Requirement: A draft that does not resolve is refused before anything is written

Rollway SHALL refuse, with words that say why and with nothing written, a draft that is not JSON, holds a field that a draft does not hold or lacks one that it needs, names no repository, gives two bolts or two units of one repository one name, or gives a bolt or a wait that names nothing. It SHALL refuse a place that is not 32 lowercase hexadecimal digits.

#### Scenario: A bolt that names nothing

- **WHEN** a draft gives a unit whose bolt names no bolt of the draft and no open bolt of its repository
- **THEN** it is refused naming the unit, the bolt's name and the repository, and the store holds the events that it held before

#### Scenario: Each kind of refusal

- **WHEN** each case of the draft's table of cases, a standing and a draft, is read
- **THEN** each answer, the proposal that it makes or the refusal's words, equals its snapshot

### Requirement: The proposals that wait are listed

`rollway proposals` SHALL list each proposal that waits, each with its id, the repositories that it covers, how many units it adds, changes, moves and drops, why it is due, and each of its parts with its owner and its state. Given `--all`, it SHALL list every proposal, each answered one with its answer.

#### Scenario: A proposal answered and one that waits

- **WHEN** the store holds an approved proposal and a waiting one, and the proposals are listed, then listed with `--all`
- **THEN** the first list gives the waiting proposal alone, and the second gives both, the approved one marked approved

#### Scenario: A proposal of two parts

- **WHEN** a waiting proposal has member A's part, approved, and member B's part, sent back, and `rollway proposals` is run, then `rollway --json proposals`
- **THEN** the text gives the proposal's parts as A approved and B sent back, and the JSON gives its `parts` as A with the state `approved` and B with the state `sent-back`

### Requirement: A command names a proposal by its id or a prefix of it

A command that names a proposal SHALL take its id, or a prefix of the id that names one proposal of the drive. It SHALL refuse a prefix that names no proposal, or several, naming the prefix and each proposal that it names, before it asks for a key or writes anything.

#### Scenario: A prefix of two proposals

- **WHEN** a proposal is named by a prefix that two proposals' ids share
- **THEN** the command is refused naming the prefix and both ids

### Requirement: The sheet shows each repository's bolts and their units

`rollway show` SHALL draw the proposal as its changes leave it: its id, state, reasons, place and point, then a section for each repository, with each bolt by name, new or open, its units under it and the repository's chores. Each unit SHALL show what the proposal does to it, its name, kind, points, claims by version and waits by name. The sheet SHALL list the proposal's changes in order.

#### Scenario: The sheet of a proposal across two repositories

- **WHEN** a proposal that makes a bolt with two units in one repository, one unit waiting for the other, and adds a chore in another repository, is shown
- **THEN** the sheet gives a section for each repository, the bolt marked new with both units under it, the waiting unit naming the other, and the chore under its repository's chores

### Requirement: A moved unit shows the bolt that it came from

Where the proposal, as its changes leave it, puts a queued unit of the plan in another bolt, or makes it a chore, the sheet SHALL show the unit under its new bolt or among the chores, with the name of the bolt that it is in now.

#### Scenario: A unit moved by a change

- **WHEN** a waiting proposal's change moves a queued unit of the open bolt A to a new bolt B, and the proposal is shown
- **THEN** the unit stands under B, marked moved, naming A as the bolt that it came from

### Requirement: The sheet gives each bolt's owner

`rollway show` SHALL give each bolt that the sheet draws, new or open, with its owner as the standing holds it: the member, or no owner, with where the owner came from and its intent. Where the standing holds no owner of the bolt, the sheet SHALL say that Rollway recorded none.

#### Scenario: A new bolt and an open bolt

- **WHEN** a proposal that makes a bolt owned by member A from `drive`, and that adds a unit to an open bolt with no owner recorded, is shown
- **THEN** the sheet gives the new bolt with A as its owner, from the drive's member for its repository, and the open bolt with no owner recorded

### Requirement: The sheet gives each part of the proposal

`rollway show` SHALL give each part of the proposal at its last change, or at the change that its last answer read once it is answered: its owner, its intents, its bolts and units by name, its state, and its newest answer with whether it stands. A proposal that a whole answer answered SHALL draw no part.

#### Scenario: A proposal of two parts and a bolt in both

- **WHEN** a waiting proposal whose one new bolt holds a unit of member A's part and a unit of member B's part, A's part approved, is shown
- **THEN** the sheet gives A's part, approved, and B's part, waiting, each with its intents, the bolt and its own unit by name

#### Scenario: An answer that no longer stands

- **WHEN** a waiting proposal whose member A's part was approved at change 0, and whose change 1 then set the points of A's unit, is shown
- **THEN** the sheet gives A's part waiting, with its yes at change 0 marked as no longer standing
