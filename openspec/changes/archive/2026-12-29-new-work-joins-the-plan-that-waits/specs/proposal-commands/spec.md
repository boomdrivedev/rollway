# Spec Delta

## MODIFIED Requirements

### Requirement: An agent proposes from a draft

`rollway propose` SHALL read a draft, JSON, from the file that it names, else from standard input. For the repositories that no waiting proposal covers it SHALL write one `v1.ProposalMade` that the draft gives, and its `v1.ProposalPartsSet` at change 0 with one part of no owner that holds every unit and each bolt that holds a unit, in one write, judged by Rollway's rules at the head of the host's copy. It SHALL answer the proposal's id and its sheet.

#### Scenario: A draft across two repositories

- **WHEN** an agent proposes a draft with a new bolt and its two units in `boomdrivedev/rollway` and a unit with no bolt in `boomdrivedev/flume`, on standard input
- **THEN** the store holds one `v1.ProposalMade` that covers both repositories, with the bolt new, its two units in it and the last unit in no bolt, each added, then one `v1.ProposalPartsSet` at change 0 whose one part of no owner names no intent, the bolt and the three units, and the answer names the proposal's id

### Requirement: A draft names bolts and units by name, and Rollway gives each its id

Rollway SHALL give each new bolt and unit an id of 32 lowercase hexadecimal digits. A unit's bolt SHALL name a bolt of the draft, else one that the proposal waiting for its repository makes, else an open bolt of the plan there; null puts it in no bolt. A wait SHALL name a unit of the draft in its repository, else one that the waiting proposal adds, else a queued or started unit of the plan there. A new proposal SHALL cover each repository of its bolts and units.

#### Scenario: A unit for an open bolt

- **WHEN** a draft gives a unit whose bolt names an open bolt of its repository, which the draft does not give
- **THEN** the proposal names the open bolt as not new, with its goal from the plan, and the unit is added in it

#### Scenario: A wait by name

- **WHEN** a draft gives the units A and B of one repository, B waiting for A by A's name, and a unit C that waits for a queued unit of the plan by its name
- **THEN** B waits for A's new id, and C for the queued unit's id

### Requirement: A proposal whose unit names a kind that lands nothing is refused

Before it writes, `rollway propose` SHALL ask flume which kinds land in each repository for which the draft makes a proposal's units, or adds or rewords a unit of a waiting one, once for each repository. Where flume says that such a unit's kind lands nothing there, Rollway SHALL refuse the draft as `invalid_input` with nothing written, naming each such unit, its kind and its repository (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged`).

#### Scenario: A kind that lands nothing

- **WHEN** a draft gives a unit of a kind that flume says lands nothing in the unit's repository
- **THEN** it is refused naming the unit, the kind and the repository, and the store holds the events that it held before

#### Scenario: A unit that joins a waiting proposal

- **WHEN** a draft for a repository whose proposal waits gives a new unit of a kind that lands nothing there, or gives such a kind to a unit that the same proposer put in
- **THEN** it is refused naming the unit, the kind and the repository, and the store holds the events that it held before

## ADDED Requirements

### Requirement: A draft joins the proposal that waits for its repository

For each repository of a draft that a waiting proposal covers, `rollway propose` SHALL write the draft's new bolts and units to that proposal, each as one `v1.ProposalChanged` that names the draft's place, or none, and carries no signature, and then the proposal's parts set. A unit that joins SHALL be in the part of no owner, and each other unit SHALL keep its parts. Every event of one draft SHALL be in one write, taken whole or not at all.

#### Scenario: New units for a repository whose proposal waits

- **WHEN** an agent proposes a new bolt with two units, the first waiting for the second, for a repository whose waiting proposal holds one change of a member's
- **THEN** it exits 0, no proposal is made, the waiting proposal holds the member's change and then the bolt and each unit as changes 2, 3 and 4, and its parts set is at change 4 with the new units in the part of no owner

#### Scenario: A draft across a waiting proposal and a free repository

- **WHEN** a draft gives a unit for a repository that a waiting proposal covers, and one for a repository that none covers
- **THEN** one write adds the first to the waiting proposal and makes one new proposal that covers the second repository alone, and the answer gives both proposals

#### Scenario: One unit that the rules refuse

- **WHEN** a draft gives two units for a waiting proposal's repository, the second under the name of a queued unit of the plan
- **THEN** it is refused under `name-taken`, and the store holds the events that it held before

### Requirement: A joining draft finds bolts and units of the waiting proposal by name

A name SHALL find a unit or a bolt of the waiting proposal by its name now, else by the name under which it was put in. A bolt of the draft that the waiting proposal makes already SHALL be that bolt where it has the same goal, and SHALL refuse the draft otherwise, naming the bolt.

#### Scenario: A unit for a bolt that still waits

- **WHEN** a draft gives a unit whose bolt and whose wait are a new bolt and a unit of the waiting proposal, by the names under which they were put in, and a member has renamed that bolt
- **THEN** the unit joins in that bolt, waiting for that unit, and no second bolt is made

#### Scenario: Another goal for a bolt that waits

- **WHEN** a draft gives a bolt of the waiting proposal with another goal
- **THEN** it is refused naming the bolt, and nothing is written

### Requirement: A proposer rewords their own unit by giving it again

A unit of a draft that has the name of a unit that the waiting proposal adds SHALL replace it, with the same id, where the same proposer put it in last and no member changed it. The same proposer SHALL be the same place, or none for both. A unit given as it stands SHALL change nothing. A unit that another proposer put in last SHALL refuse the draft, naming the unit.

#### Scenario: New words for a unit that another waits for

- **WHEN** a place proposes two units, the second waiting for the first, and then a draft that gives the first with other words, claims and points
- **THEN** the proposal holds the first unit under its id with what the second draft gives, and the second unit as it was, still waiting for the first

#### Scenario: The same draft twice

- **WHEN** a draft is proposed, and proposed again while its proposal waits
- **THEN** the second exits 0, says that nothing changed, and the store holds the events that it held before

#### Scenario: A unit of another proposer

- **WHEN** a draft with one place gives other words for a unit that a draft with another place, or with none, put in
- **THEN** it is refused naming the unit, and nothing is written

### Requirement: A proposer takes out their own unit by name

A draft MAY hold `take_out`, a list of units, each by its repository and its name. Each SHALL leave the waiting proposal of its repository where the same proposer put it in last and no member changed it. A draft SHALL be refused, with nothing written, where such a name is no unit that a waiting proposal adds, is a unit of another proposer, or is among the draft's own units too.

#### Scenario: One unit of two taken out

- **WHEN** a place proposes two units, and then a draft whose `take_out` names the first and which gives no bolt and no unit
- **THEN** the proposal adds the second unit alone, and a yes to it puts that unit alone in the plan

#### Scenario: A unit that another waits for

- **WHEN** a draft takes out a unit that a unit which stays waits for
- **THEN** it is refused under `unit-waited-for`, and nothing is written

#### Scenario: Each name that cannot be taken out

- **WHEN** `take_out` names no unit of the waiting proposal, a unit of a repository with no waiting proposal, a unit of another place, or a unit that the draft gives too
- **THEN** each is refused naming the unit, and nothing is written

### Requirement: What a member changed stays, and the draft is told

A unit that a signed change names, by which a member added, moved, renamed or dropped it, or gave it another kind, other points or other waits, SHALL stay as the member left it, whatever a draft gives or takes out. The rest of the draft SHALL be taken, and the answer SHALL name each unit left so. A wait of the draft on a unit that a member dropped SHALL refuse the draft, naming both.

#### Scenario: A draft that rewords what a member changed

- **WHEN** a member sets one unit's points, renames a second and drops a third, and the same proposer's draft then gives all three under their first names with other words, and a new fourth
- **THEN** the fourth joins, the first two stay as the member left them, the third stays out, and the answer names the three as left as a member made them, with `--json` in `left`

#### Scenario: A wait on a unit that a member dropped

- **WHEN** a member drops a unit of the waiting proposal, and a draft gives a new unit that waits for it
- **THEN** it is refused naming both units, and nothing is written

### Requirement: A draft never takes out the last unit of a waiting proposal

Where a draft would take out units and leave a waiting proposal with none, Rollway SHALL refuse it before anything is written, as `invalid_input`. The words SHALL say that the plan has nothing else in it, and that the unit can be changed, or that a member turns the plan down with `rollway drop` and the proposal's id, on the command's drive.

#### Scenario: The only unit taken out

- **WHEN** a draft takes out the one unit of a waiting proposal
- **THEN** it exits 1 with an `error` of kind `invalid_input` whose `message` holds `rollway drop <id>` with that proposal's id, the store holds the events that it held before, and the proposal waits

### Requirement: The answer to a draft names each proposal that it made or joined

The answer of `rollway propose` SHALL say of each proposal whether it was made or joined, and how many units were added, changed and taken out of a joined one, and SHALL give its sheet. With `--json`, `proposals` SHALL hold each by its id with whether it is new, those numbers and its sheet, `proposal` and `sheet` SHALL give the first, and `left` SHALL hold each unit left as a member made it.

#### Scenario: A draft that adds, changes and takes out

- **WHEN** a draft adds two units to a waiting proposal, rewords one and takes one out
- **THEN** the answer says that it joined that proposal with 2 added, 1 changed and 1 taken out, and gives the sheet as the changes leave it

### Requirement: The sheet marks what came in since the proposal was made

A waiting proposal's sheet SHALL say under a unit's title `Added to this plan later.` where agents' changes added it, and `Changed in this plan later.` where they left it other than it was. Under its repository it SHALL name each unit that they took out, as `Taken out of this plan later`. A member's change SHALL give no mark and take none away. With `--json` each unit SHALL have `since_made`, `added`, `changed` or null, and `taken_out` SHALL hold each unit taken out.

#### Scenario: A proposal that a draft and a member changed

- **WHEN** a proposal of four units is shown after a member set the points of the first, and a draft reworded the second, took out the third and added a fifth
- **THEN** the first and the fourth have no mark, the second is marked as changed and the fifth as added, and the third is named as taken out

#### Scenario: Work that a planning run joined

- **WHEN** a proposal is shown after a planning run's change added a unit to it
- **THEN** the unit is marked as added

#### Scenario: A unit that a planning run adds again under a new id

- **WHEN** a planning run drops a unit that the proposal added and adds it again under its name and a new id, with one more claim, and the proposal is shown
- **THEN** the unit is marked as changed, and no unit is named as taken out

#### Scenario: A wait taken off and put back

- **WHEN** a draft rewords a unit that another unit waits for, and the proposal is shown
- **THEN** the reworded unit is marked as changed, and the one that waits for it has no mark

### Requirement: A sheet draws no new bolt that a taken-out unit left empty

A sheet of a waiting proposal SHALL leave out a new bolt whose units were all taken out, since a yes makes no such bolt.

#### Scenario: The one unit of a new bolt taken out

- **WHEN** a draft takes out the one unit of a new bolt of a waiting proposal that adds another unit with no bolt, and the proposal is shown, approved, and the plan is read
- **THEN** the sheet names the unit as taken out and does not draw the bolt, and the plan holds no such bolt
