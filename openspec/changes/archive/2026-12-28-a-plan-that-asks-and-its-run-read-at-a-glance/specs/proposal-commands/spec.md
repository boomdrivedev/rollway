# Spec Delta

## ADDED Requirements

### Requirement: The sheet's end says what the person can do

The sheet of a waiting proposal SHALL end with its answers, each by its verb (`a-decision-reads-as-a-question@f71624c61f1f`): for the one about to be signed, that a touch of the key gives it and that Ctrl-C leaves and changes nothing (`a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677`); else `rollway approve`. Below SHALL stand the command for every word, where some are cut, and the other answers'. A command SHALL name the proposal, by the start of its id, only where several wait.

#### Scenario: A yes about to be signed

- **WHEN** a member approves the one proposal that waits
- **THEN** the words told before the signature end with `Touch your key to approve.`, that Ctrl-C leaves and changes nothing, `rollway show --full`, and `rollway send-back` and `rollway drop`

#### Scenario: A sheet that is only shown

- **WHEN** `rollway show` prints the one proposal that waits, and `rollway ask` prints its own once it stands
- **THEN** each ends with `rollway approve` in place of the touch of the key

#### Scenario: An answered proposal

- **WHEN** an answered proposal is shown
- **THEN** its sheet gives no command that answers it

#### Scenario: Two proposals wait

- **WHEN** one of two waiting proposals is shown
- **THEN** each command of the sheet's end names it by the start of its id

### Requirement: A unit on a sheet names what it waits for by number

A sheet SHALL say under a unit which units it comes after (`a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@ed1aa7241d3d`, `each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`), each by its number on the sheet, and by its title where it is not on the sheet.

#### Scenario: A wait for a unit that the plan holds

- **WHEN** a proposal is shown whose second unit waits for its first and for a unit of the plan titled `Mend the gate`
- **THEN** the second unit says `after 1 and Mend the gate`

### Requirement: A sheet names no id and no stage

Without `--full`, the text of a sheet SHALL give no id of the proposal, of a bolt or of a unit, but the start of the proposal's id in a command that needs it, no version of a claim and no name of a stage. It SHALL call a unit `unit`, and head a repository by its name without its owner, but where two of the sheet share the name.

#### Scenario: A made-up plan

- **WHEN** a waiting proposal of six units in two repositories is printed in color and plain, at 80 and at 120 columns
- **THEN** each is its snapshot, and none holds an id, a version of a claim or an owner of a repository

#### Scenario: Two repositories of one name

- **WHEN** a proposal is shown with units in `example/kit` and `sample/kit`
- **THEN** each heading gives the owner too

## MODIFIED Requirements

### Requirement: The sheet's first line asks the person

The first line of a waiting proposal's sheet SHALL be a question (`a-decision-reads-as-a-question@f71624c61f1f`): `Build these <n> units?`, or `Build this unit?`, of the units that it adds, with their points and why at the right edge; `Change your plan like this?` where it adds none; and both where it does both. Where a member answers one of several parts, the question SHALL be of it, and the second line SHALL say whose it is, with its units. An answered proposal's sheet SHALL first say how.

#### Scenario: Three units wait

- **WHEN** a waiting proposal that the person asked for and that adds three units of 2, 3 and 1 points in two repositories is shown
- **THEN** the first line is `Build these 3 units?`, with `6 points, because you asked` at the right edge

#### Scenario: A plan that adds, changes and drops

- **WHEN** a waiting proposal that adds two units, changes one and drops one is shown
- **THEN** the first line is `Build these 2 units, and change your plan like this?`

### Requirement: The sheet shows each repository's bolts and their units

The sheet of `rollway show`, `ask`, `propose` and a member's answer SHALL give a section for each repository in the proposal's order, with its units with no bolt, and each bolt by its goal with its units (`a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@ed1aa7241d3d`). A unit SHALL have a number, counted from 1 through the sheet, its title, at the right edge its kind and points, and under them its words and its claims' names.

#### Scenario: The sheet of a proposal across two repositories

- **WHEN** a proposal that makes a bolt with two units in one repository, one unit waiting for the other, and adds a unit with no bolt in another repository, is shown
- **THEN** the sheet gives a section for each repository, both units under the bolt's goal, the waiting unit with `after 1`, and the last unit under its repository, the three numbered 1, 2 and 3

### Requirement: The sheet gives two lines of a unit's words

A sheet SHALL give two lines at most of the words of a unit. Where a unit has more, the second line SHALL end with `...`. Where the sheet leaves out words of a unit, or gives a unit's rules by their names alone, its end SHALL give the command that prints every word that the agents get, `rollway show --full`. What a unit's words say is missing, the intents that the work serves and what goes to main by itself SHALL never be cut.

#### Scenario: Words longer than two lines

- **WHEN** a proposal is shown whose unit's words take three lines, then one whose unit's words take four
- **THEN** each sheet gives two, the second ending with `...`, and names `rollway show --full`, and the full sheet gives them all

#### Scenario: Short words with a rule

- **WHEN** a proposal is shown whose unit's words take one line and that names a claim
- **THEN** the sheet names `rollway show --full`

#### Scenario: What is missing takes four lines

- **WHEN** a proposal is shown whose unit's words name a missing thing in four lines, and that serves an intent of three lines
- **THEN** the sheet gives both whole

### Requirement: A sheet says what the plan holds already

A sheet SHALL say at the right edge of a unit that the proposal changes, moves or drops `changed`, with its points now and before where they differ, `moved here from` its old bolt, or `dropped`, and nothing there of a unit that it adds. It SHALL say of each bolt its name, and that it is new or open already (`a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@ed1aa7241d3d`). Why the plan is due SHALL stand beside its question, or on its own line where it adds no unit.

#### Scenario: A proposal on an open bolt

- **WHEN** a proposal is shown that changes the points of a unit from 3 to 5, moves one and drops one, all in an open bolt whose policy is `auto`
- **THEN** the units say `changed: 5 points, was 3`, `moved here from` with the other bolt's goal, and `dropped`, and the bolt is named, is open already and goes to main by itself

### Requirement: A sheet says what goes to main by itself

A sheet SHALL say of a bolt whose policy is `manual` that it waits for the person's send. Of each other bolt that is not held it SHALL say that the bolt goes to main by itself when each of its units has passed its checks, and of each unit with no bolt that the proposal does not drop, that it goes to main by itself when it has passed its checks.

#### Scenario: A new bolt and a unit with no bolt

- **WHEN** a proposal is shown that makes a bolt of six units, which no policy names, and adds a unit with no bolt
- **THEN** the sheet says under the bolt that it goes to main by itself when all six have passed their checks, and under the unit that it does when it has passed its checks

#### Scenario: A manual bolt

- **WHEN** a proposal is shown that adds a unit to an open bolt whose policy is `manual`
- **THEN** the sheet says under the bolt that it waits for the person's send, and not that it goes to main by itself

### Requirement: A sheet shows what changed in a unit's words

Where a waiting proposal gives a unit of the plan another title or other words, the sheet SHALL give the unit's new title and two lines at most of its new words, and SHALL say that its words are new too and that `rollway show --full` shows both. The full sheet SHALL give the whole of the title and the words, as they were and as they are now, and the sheet's JSON the name and the words that the plan holds.

#### Scenario: Three units changed

- **WHEN** a waiting proposal is shown that changes one unit in its title, one in its second sentence and one in its third
- **THEN** the sheet gives each unit's title and words as they are now, and says of each that `rollway show --full` shows both; and `--full` gives the whole of each before and after

#### Scenario: A change of what is missing alone

- **WHEN** a waiting proposal changes a unit only in a line of its words that begins `Missing: `
- **THEN** the sheet gives two lines of the unit's words and says under them what changed of what is missing, and `--full` gives the words with each such line, before and after

### Requirement: A sheet names the intents that the work serves

A sheet SHALL give, above the repositories, each intent that the proposal's units serve, once, by its words, whole, and with `--full` by its version. A unit's intents SHALL be those that `boom show` gives for its claims, else those that the proposal's parts name for it, by their versions alone. Where the units do not all serve the same intents, each SHALL name its own. The JSON SHALL give each intent with its words and its state, and each unit's intents by version.

#### Scenario: A plan for one intent

- **WHEN** a proposal is shown whose units' claims name one intent in Boom
- **THEN** the sheet gives the intent's words once, above the repositories, and with `--full` its version too

#### Scenario: A Boom that does not answer

- **WHEN** a proposal whose parts name an intent is shown, and `boom` does not run
- **THEN** the sheet names the intent by its version
