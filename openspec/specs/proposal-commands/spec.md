# proposal-commands Specification

## Purpose
How an agent proposes a change to a drive's plan with Rollway's commands, from a draft that names bolts and units by name, and how a member or an agent reads the proposals that wait and the sheet of one proposal.

## Requirements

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

### Requirement: A draft that holds a secret is refused by its place

Before it reads the draft as one, `rollway propose` SHALL refuse a draft that holds in any text or key what looks like a key or a password, by the look of the rules' module, with nothing written. The refusal SHALL be the one that the command line gives of any such words, with the JSON Pointer in the draft as its field.

#### Scenario: A secret in each kind of field

- **WHEN** an agent proposes a draft with a made-up token in a unit's words, in a bolt's goal, in a reason, as a unit's name, as a kind, or as the name of a field that no draft has
- **THEN** each is refused naming its field and its line, no eight letters of the token stand in the text or the JSON, and the store holds no event

### Requirement: A draft names a new bolt in five words at most

Rollway SHALL refuse a draft that makes a new bolt under a name of more than five words, the words that its hyphens part, naming the bolt, its repository and the count, with nothing written. A bolt that the plan or the waiting proposal holds SHALL be found by its name, however long.

#### Scenario: A new bolt with a name of six words

- **WHEN** a draft gives a new bolt whose name has six words, for a new proposal and for one that waits
- **THEN** each is refused with the count, and nothing is written

#### Scenario: A bolt that waits under a longer name

- **WHEN** a draft gives a unit for a bolt of the waiting proposal whose name has six words
- **THEN** the unit joins in that bolt

### Requirement: A proposal whose unit names a kind that lands nothing is refused

Before it writes, `rollway propose` SHALL ask flume which kinds land in each repository for which the draft makes a proposal's units, or adds or rewords a unit of a waiting one, once for each repository. Where flume says that such a unit's kind lands nothing there, Rollway SHALL refuse the draft as `invalid_input` with nothing written, naming each such unit, its kind and its repository (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged`).

#### Scenario: A kind that lands nothing

- **WHEN** a draft gives a unit of a kind that flume says lands nothing in the unit's repository
- **THEN** it is refused naming the unit, the kind and the repository, and the store holds the events that it held before

#### Scenario: A unit that joins a waiting proposal

- **WHEN** a draft for a repository whose proposal waits gives a new unit of a kind that lands nothing there, or gives such a kind to a unit that the same proposer put in
- **THEN** it is refused naming the unit, the kind and the repository, and the store holds the events that it held before

### Requirement: A kind is read at its newest version

`rollway propose` SHALL ask flume for each kind at its newest version, and for one with no source as the repository's own, else as flume's.

#### Scenario: A kind with no source

- **WHEN** a draft gives a unit of a kind with no source, which the repository does not hold and flume does
- **THEN** whether it lands is read from flume's kind of that name, at its newest version

### Requirement: A proposal is made where flume does not say whether a kind lands

Where flume does not say whether a unit's kind lands, as where the host holds no clone of the repository, `rollway propose` SHALL write the proposal, and SHALL name the kind, the repository and why: in a warning, and with `--json` in the answer's `kinds_not_read`.

#### Scenario: A kind that flume does not know

- **WHEN** a draft gives a unit of a kind that flume does not hold for the repository
- **THEN** the proposal is made, and the answer names the kind and why it is not known whether it lands

### Requirement: The proposals that wait are listed

`rollway proposals` SHALL list each proposal that waits, each with its id, the repositories that it covers, how many units it adds, changes, moves and drops, why it is due, and each of its parts with its owner and its state. Given `--all`, it SHALL list every proposal, each answered one with its answer.

#### Scenario: A proposal answered and one that waits

- **WHEN** the store holds an approved proposal and a waiting one, and the proposals are listed, then listed with `--all`
- **THEN** the first list gives the waiting proposal alone, and the second gives both, the approved one marked approved

#### Scenario: A proposal of two parts

- **WHEN** a waiting proposal has member B's part, sent back, and member A's part, approved after it, and `rollway proposals` is run, then `rollway --json proposals`
- **THEN** the text gives the proposal's parts as A approved and B sent back, and the JSON gives its `parts` as A with the state `approved` and B with the state `sent-back`

### Requirement: A command names a proposal by its id or a prefix of it

A command that names a proposal SHALL take its id, or a prefix of the id that names one proposal of the drive. For `rollway show`, the proposals of the drive SHALL include each proposal that an act passed over names and the store does not hold. A command SHALL refuse a prefix that names no proposal, or several, naming the prefix and each proposal that it names, before it asks for a key or writes anything.

#### Scenario: A prefix of two proposals

- **WHEN** a proposal is named by a prefix that two proposals' ids share
- **THEN** the command is refused naming the prefix and both ids

#### Scenario: A prefix of a proposal held and one never taken

- **WHEN** `rollway show` is given a prefix that a waiting proposal's id and the id of a proposal that the store never took share
- **THEN** it is refused naming the prefix and both ids

### Requirement: A command with no id takes the one proposal that waits

`rollway show`, `approve`, `send-back` and `drop` given no proposal SHALL take the one that waits. Where none waits, or several do, the command SHALL be refused naming each that waits, and SHALL ask no key and write nothing.

#### Scenario: One waits, none, and two

- **WHEN** a member approves with no id while one proposal waits, while none does, and while two do
- **THEN** the first is approved, and the others are refused, the last naming both ids

### Requirement: A proposal stands in its draft's order

A draft's order of its repositories, as it first names them, of its new bolts, of its units and of each unit's waits SHALL stand in the proposal, in its sheet, and in the plan once the proposal is approved. Each id that Rollway gives SHALL hold the moment and random digits, and SHALL sort after each id that the command gave before it.

#### Scenario: The draft's order stands

- **WHEN** a draft whose repositories, bolts, units and waits stand in no order of their names is proposed, shown and approved, and the plan is read
- **THEN** the sheet, its JSON and the plan give each in the draft's order

### Requirement: A unit that the plan holds stands before a proposal's new units

In a sheet, its JSON and the plan, the units of a bolt, and a repository's units with no bolt, SHALL stand in the order of their ids. So a proposal's new units SHALL stand there in the draft's order, and a unit that the plan held when the proposal was made, which the proposal moves there, changes or drops, SHALL stand before them, since its id is older. The numbers of the sheet's units SHALL follow that order.

#### Scenario: A unit moves from the plan into a new bolt

- **WHEN** a draft makes a bolt with the units A and B in that order, a change of the waiting proposal moves a queued unit C of the plan to that bolt, and the proposal is shown and approved, and the plan is read
- **THEN** the sheet gives C, A and B under the bolt, numbered 1, 2 and 3, and its JSON and the plan give them in that order

### Requirement: The sheet's first line asks the person

The first line of a waiting proposal's sheet SHALL be a question (`a-decision-reads-as-a-question@f71624c61f1f`): `Build these <n> units?`, or `Build this unit?`, of the units that it adds, with their points and why at the right edge; `Change your plan like this?` where it adds none; and both where it does both. Where a member answers one of several parts, the question SHALL be of it, and the second line SHALL say whose it is, with its units. An answered proposal's sheet SHALL first say how.

#### Scenario: Three units wait

- **WHEN** a waiting proposal that the person asked for and that adds three units of 2, 3 and 1 points in two repositories is shown
- **THEN** the first line is `Build these 3 units?`, with `6 points, because you asked` at the right edge

#### Scenario: A plan that adds, changes and drops

- **WHEN** a waiting proposal that adds two units, changes one and drops one is shown
- **THEN** the first line is `Build these 2 units, and change your plan like this?`

### Requirement: A sheet says first that the drive's ledger does not read

Where the drive's ledger does not read, or not to its end, a line above the first line of the sheet SHALL say that no answer, or no new answer, counts on the drive now, and why. The JSON's `unread_ledger` SHALL give the same words, and SHALL be absent where the ledger reads.

#### Scenario: A ledger whose head was refused

- **WHEN** `rollway show` prints the sheet of a proposal on a drive whose ledger does not read since its head was refused
- **THEN** the first line has the mark of what waits for the person and `No answer counts on this drive now`, names the refused head, and the line that asks the person comes after it

### Requirement: A sheet says from when the ledger is where it was not read just now

Where the cloud gave no head of the drive's ledger just now, a line above the first line of the sheet SHALL say from when the ledger is, and that a key revoked since then still counts here. The JSON's `ledger_as_last_read` SHALL give that time as `since`, null where this host kept none, and SHALL be absent where the ledger was read just now.

#### Scenario: A ledger as last read

- **WHEN** `rollway show` prints the sheet of a proposal on a host that last took a head of the ledger at a known time, and the cloud gives none now
- **THEN** the first line names that time, and the line that asks the person comes after it

### Requirement: The sheet shows each repository's bolts and their units

The sheet of `rollway show`, `ask`, `propose` and a member's answer SHALL give a section for each repository in the proposal's order, with its units with no bolt, and each bolt by its goal's title with its units (`a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@ed1aa7241d3d`). A unit SHALL have a number, counted from 1 through the sheet, its title, at the right edge its kind and points, and under them its words and its claims' names.

#### Scenario: The sheet of a proposal across two repositories

- **WHEN** a proposal that makes a bolt with two units in one repository, one unit waiting for the other, and adds a unit with no bolt in another repository, is shown
- **THEN** the sheet gives a section for each repository, both units under the bolt's goal, the waiting unit with `after 1`, and the last unit under its repository, the three numbered 1, 2 and 3

### Requirement: A unit's title is the first line of its words

The title of a unit on a sheet SHALL be the first line of its words, where that line has 72 characters at most and an empty line follows it, and the unit's words SHALL then stand without it. Else it SHALL be the unit's name in plain words.

#### Scenario: Words that open with a title

- **WHEN** a proposal is shown with a unit whose words open with a line of 25 characters and an empty line, and one whose first line has 73
- **THEN** the first unit stands under that line, and the second under its name in plain words

### Requirement: A goal's title is its first line

The title of a bolt's goal SHALL be the goal's first line, where that line has 72 characters at most and an empty line follows it, and else the whole goal, each with no full stop at its end. A sheet SHALL give the goal's other words under its title, two lines of them at most but with `--full`. The text of the plan and of a follow SHALL name a bolt by the title alone. The text of `rollway show` given a unit, and each JSON, SHALL give the goal whole.

#### Scenario: A goal that opens with a title

- **WHEN** a proposal is shown with a new bolt whose goal is `Friends are greeted`, an empty line and `Each mail says hello.`
- **THEN** the bolt stands under `Friends are greeted`, with `Each mail says hello.` on the line under it

### Requirement: A sheet says what the plan holds already

A sheet SHALL say at the right edge of a unit that the proposal changes, moves or drops `changed`, with its points now and before where they differ, `moved here from` its old bolt, or `dropped`, and nothing there of a unit that it adds. It SHALL say of each bolt its name, and that it is new or open already (`a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@ed1aa7241d3d`). Why the plan is due SHALL stand beside its question, or on its own line where it adds no unit.

#### Scenario: A proposal on an open bolt

- **WHEN** a proposal is shown that changes the points of a unit from 3 to 5, moves one and drops one, all in an open bolt whose policy is `auto`
- **THEN** the units say `changed: 5 points, was 3`, `moved here from` with the other bolt's goal, and `dropped`, and the bolt is named, is open already and goes to main by itself

### Requirement: The sheet's JSON says what the proposal changes

The sheet's JSON SHALL give as `bolt_changes` and `unit_changes` what the rules' one reading of the proposal says that it changes of the plan, before its answer and after, and the sheet's text SHALL say what a unit was from that reading alone. Where Boom says that a rule of the proposal replaces another, the entry of a dropped unit of the other SHALL name both.

#### Scenario: A proposal shown before its yes and after

- **WHEN** a proposal that adds, changes and drops units of an open bolt is shown, is then approved, and is shown again
- **THEN** both give the same `bolt_changes` and `unit_changes`, and the text with `--full` gives the changed unit's words as they were

### Requirement: A sheet says what goes to main by itself

A sheet SHALL say of a bolt whose policy is `manual` that it needs approval. Of each other bolt it SHALL say that the bolt goes to main by itself when each of its units has passed its checks, and of each unit with no bolt that the proposal does not drop, that it goes to main by itself when it has passed its checks.

#### Scenario: A new bolt and a unit with no bolt

- **WHEN** a proposal is shown that makes a bolt of six units, which no policy names, and adds a unit with no bolt
- **THEN** the sheet says under the bolt that it goes to main by itself when all six have passed their checks, and under the unit that it does when it has passed its checks

#### Scenario: A manual bolt

- **WHEN** a proposal is shown that adds a unit to an open bolt whose policy is `manual`
- **THEN** the sheet says under the bolt that it needs approval, and not that it goes to main by itself

### Requirement: A sheet names each bolt that the answer closes

A sheet SHALL name each open bolt that the person's yes closes, since the yes drops or moves its last unit out and nothing of it merged, and SHALL say under it `Your yes closes this bolt: nothing of it is left.` in place of what goes to main. A bolt whose last unit moves out SHALL stand on the sheet for that line.

#### Scenario: The only unit of an open bolt goes

- **WHEN** a proposal drops the one unit of an open bolt, or moves it to another bolt, and a member approves it
- **THEN** the sheet names the bolt with that line before the key signs, and `closes` in its JSON holds the bolt

#### Scenario: A bolt that keeps a unit

- **WHEN** a proposal drops or moves a unit out of an open bolt that holds another unit, queued or merged
- **THEN** no line of the sheet says that the bolt closes, and `closes` is empty

### Requirement: A sheet says of a bolt with merged work alone that it stays open

Where the person's answer takes the last unit in work out of an open bolt that holds merged work, and nothing that waits in the proposal goes into it, the bolt SHALL stay open. The sheet SHALL name it, also where the unit moves out, and SHALL say under it `This bolt stays open: work that merged into it is not on main yet.` and then how it goes to main.

#### Scenario: The last queued unit beside a merged one goes

- **WHEN** a proposal drops the one queued unit of an open bolt that holds a merged unit, or moves it to another bolt, and a member approves it
- **THEN** the sheet names the bolt with that line before the key signs, and the bolt stays open

### Requirement: The sheet's JSON gives the bolts that the answer closes

The sheet's JSON SHALL give the bolts that the answer closes as `closes`, each by its id, its repository and its name, in the form that `closed_bolts` of a drop has. The function of the rules that closes the bolts at the yes SHALL say which they are.

#### Scenario: A plan that moves the only unit of an open bolt

- **WHEN** `rollway show --json` gives a waiting proposal that moves the one unit of an open bolt to another bolt
- **THEN** `closes` holds the bolt that the unit leaves, by its id, its repository and its name, and not the other

### Requirement: A sheet says of the answered part what it closes

Where a member answers one part of several, or some bolts, the sheet SHALL name the open bolts that this answer closes: those that a bolt which becomes work with it takes the last unit out of, where nothing that waits in the proposal goes into them. An answer that makes no work closes none.

#### Scenario: One of two parts takes a bolt's last unit

- **WHEN** a proposal has two parts, of which one drops the only unit of an open bolt, and a member approves that part first
- **THEN** its sheet says that the yes closes the bolt

#### Scenario: A bolt that another waiting bolt fills

- **WHEN** a proposal moves the only unit of open bolt X to bolt Y and adds a unit to X, and a member approves Y alone
- **THEN** its sheet does not say that the yes closes X

### Requirement: A sheet says nothing false of a bolt that another answer closes

A sheet SHALL NOT say that a bolt goes to main where the answers to the other parts close it. The sheet of a drop that ends the proposal approved SHALL say of each bolt that it closes `Your drop closes this bolt: nothing of it is left.`

#### Scenario: The part beside the one that takes a bolt's last unit

- **WHEN** a proposal has two parts, of which one drops the only unit of an open bolt, and a member approves the other part first
- **THEN** its sheet says neither that the yes closes the bolt nor that the bolt goes to main

### Requirement: A sheet shows what changed in a unit's words

Where a proposal, waiting or answered, gives a unit another title or other words, the sheet SHALL give the unit's new title and two lines at most of its new words, and SHALL say that its words are new too and that `rollway show --full` shows both. The full sheet SHALL give the whole of the title and the words, as they were and as they are now, and the sheet's JSON the name and the words before the proposal.

#### Scenario: Three units changed

- **WHEN** a waiting proposal is shown that changes one unit in its title, one in its second sentence and one in its third
- **THEN** the sheet gives each unit's title and words as they are now, and says of each that `rollway show --full` shows both; and `--full` gives the whole of each before and after

#### Scenario: A change of what is missing alone

- **WHEN** a waiting proposal changes a unit only in a line of its words that begins `Missing: `
- **THEN** the sheet gives two lines of the unit's words and says under them what changed of what is missing, and `--full` gives the words with each such line, before and after

### Requirement: A sheet gives each owner's part

Where a proposal has several parts, a sheet SHALL give each with its owner, its state, its units, and its newest answer's notes, and SHALL say where that answer no longer stands. A sheet of one part SHALL give the notes of its answer, and an answer that no longer stands.

#### Scenario: The second of two owners

- **WHEN** member A approves their part of a proposal of two parts with notes, and member B then answers theirs
- **THEN** the words told to B before the signature give A's part approved with its notes, and B's waiting

### Requirement: A sheet says who wanted the plan

A sheet drawn with what Boom says SHALL give under its question `wanted by: ` with the id of the member whose key, by the drive's ledger, signed the yes that put the plan's intents in progress in Boom's log. Where the proposal has several parts, each part SHALL give its own. Where that is not one known member, the sheet SHALL give no such line. Rollway SHALL write that member in no event, and SHALL refuse no answer by it.

#### Scenario: A plan that another member's computer made

- **WHEN** a proposal whose part of no member names an intent that member A accepted in Boom with their key is shown
- **THEN** the sheet gives `wanted by: ` with A's id, and its JSON gives A as `owner`

#### Scenario: A yes whose key the ledger does not hold

- **WHEN** the key that signed the accept is held for no member
- **THEN** the sheet gives no `wanted by: ` line, and its JSON gives `owner` as null

### Requirement: The sheet's JSON gives who wanted each part

The sheet's JSON SHALL give the member who wanted the plan as `owner`, the one who wanted each part as its `wanted_by`, and each intent of a part with its owner under the part's `wanted`, each null where it is not one known member. Where Boom gave no log, `unowned` SHALL say why.

#### Scenario: A part for each of two members' intents

- **WHEN** a proposal is shown that has a part for an intent of member A and a part for an intent of member B
- **THEN** the JSON gives A and B each as the `wanted_by` of their part, and `owner` as null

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

### Requirement: A sheet names the intents that the work serves

A sheet SHALL give, above the repositories, each intent that the proposal's units serve, once, by its words, whole, and with `--full` by its version. A unit's intents SHALL be those that `boom show` gives for its claims, else those that the proposal's parts name for it, by their versions alone. Where the units do not all serve the same intents, each SHALL name its own. The JSON SHALL give each intent with its words and its state, and each unit's intents by version.

#### Scenario: A plan for one intent

- **WHEN** a proposal is shown whose units' claims name one intent in Boom
- **THEN** the sheet gives the intent's words once, above the repositories, and with `--full` its version too

#### Scenario: A Boom that does not answer

- **WHEN** a proposal whose parts name an intent is shown, and `boom` does not run
- **THEN** the sheet names the intent by its version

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

### Requirement: What a person answered stands on the sheet

Where a proposal's reason has a link that begins `Answered: `, a sheet SHALL give it on a line of its own above the repositories, as `answered:` with the question, the answer, and its rule or why it needs none, and not among the words of why the plan is asked for. The list of proposals SHALL leave it out.

#### Scenario: A proposal of a run that asked

- **WHEN** a proposal whose reasons hold two answers is shown, with `--full` and without it
- **THEN** both sheets give both lines, and neither says that a signal came in

### Requirement: A changed unit says what changes

For a unit that a proposal changes, a sheet SHALL say what differs from the unit as the plan holds it: the rules that it keeps more, no more or at a new version, its words, what is missing, its kind, its points and what it comes after. The sheet's JSON SHALL give the same as the unit's `changed`.

#### Scenario: One rule more

- **WHEN** a proposal names one more rule on a queued unit and changes nothing else of it
- **THEN** the sheet says under the unit that one rule more is kept by it, with the rule's name

### Requirement: The full sheet gives every word, version and id

Given `--full`, `rollway show`, `approve`, `send-back` and `drop` SHALL draw the same sheet with every word of each unit, each claim by its version, the name and id of each bolt and unit, each bolt's owner, the proposal's place, point, parts and answers, the numbers of the log, each key's fingerprint, and its changes in order. What the member signs SHALL not change by it.

#### Scenario: A yes that reads every word and version

- **WHEN** a member approves a proposal with `--full`, and another member the same proposal in another store without it
- **THEN** the first is told each claim by its version and the second by its name, and the arguments that the two sign differ in the store's head alone

### Requirement: A sheet leaves out what says nothing

A sheet's text SHALL give no line for a place where no place made the proposal and it follows no event, for an owner that the standing does not hold, for changes, notes or intents where there are none, or for the one part of a proposal where it has no owner and no answer. The sheet's JSON SHALL give each field, with `--full` and without it.

#### Scenario: A proposal made from a draft in an empty store

- **WHEN** a draft is proposed with no place in an empty store, and the proposal is shown with `--full`, then with `--json`
- **THEN** the text gives no place, point, owner, parts or changes, and the JSON gives each

### Requirement: The sheet's words fit the terminal

A sheet SHALL break its text between two words where a line would pass the width of the look, the terminal's and at most 96 columns, and 96 where no terminal shows it. Each line of a text SHALL stand under the start of its first.

#### Scenario: A narrow terminal

- **WHEN** a proposal whose unit's words are longer than a line is shown in a terminal of 60 columns
- **THEN** each line of the unit's words is of 60 columns at most, each under the start of the first

### Requirement: The full sheet gives each claim's statement

The sheet that a command gives with `--full` SHALL hold, beside each claim that a unit names, the statement that `boom show` gives for its version, on the command's drive, or on the drive that Boom reads by default where the command's is `local`. Where Boom gives none, the sheet SHALL say so and why, and SHALL give the rest. The form that a member signs SHALL not change by it.

#### Scenario: A sheet with its statements

- **WHEN** a proposal with a bolt of two units of one claim and a unit with no bolt is shown with `--full`
- **THEN** the sheet gives the bolt's goal, each unit's words and waits, and the claim's statement under each unit, and `boom` is asked for the claim once

### Requirement: A sheet hides no words from the person who signs

The text of a sheet SHALL hold no control character but the end of a line and the tab, and no mark that turns the direction of the text, whatever words it draws, with `--full` and without it. The rest of the words that it draws SHALL stand. The same SHALL hold for each text that a command prints, an error's too, and for the words told before a key signs.

#### Scenario: Words that hold an escape

- **WHEN** a proposal is shown whose unit's words hold an escape sequence that erases a line, a carriage return and a mark that turns the text
- **THEN** the sheet gives the words without those characters

### Requirement: A moved unit shows the bolt that it came from

Where the proposal, as its changes leave it, puts a queued unit of the plan in another bolt, or in no bolt, the sheet SHALL show the unit under its new bolt or among the units with no bolt, with the name in plain words of the bolt that it was in before the proposal. Where the sheet draws that bolt too, one line under it SHALL say how many of its units move to which bolt.

#### Scenario: A unit moved by a change

- **WHEN** a waiting proposal's change moves a queued unit of the open bolt A to a new bolt B, and the proposal is shown
- **THEN** the unit stands under B, marked moved, naming A as the bolt that it came from

### Requirement: The full sheet gives each bolt's owner

`rollway show --full` SHALL give each bolt that the sheet draws, new or open, with its owner as the standing holds it: the member, or no owner, with where the owner came from and its intent.

#### Scenario: A new bolt and an open bolt

- **WHEN** a proposal that makes a bolt owned by member A from `drive`, and that adds a unit to an open bolt with no owner recorded, is shown with `--full`
- **THEN** the sheet gives the new bolt with A as its owner, from the drive's member for its repository, and the open bolt with no line of an owner

### Requirement: The full sheet gives each part of the proposal

`rollway show --full` SHALL give each part of the proposal at its last change, or at the change that its last answer read once it is answered: its owner, its intents, its bolts and units by name, its state, and its newest answer with whether it stands. A proposal that a whole answer answered SHALL draw no part.

#### Scenario: A proposal of two parts and a bolt in both

- **WHEN** a waiting proposal whose one new bolt holds a unit of member A's part and a unit of member B's part, A's part approved, is shown with `--full`
- **THEN** the sheet gives A's part, approved, and B's part, waiting, each with its intents, the bolt and its own unit by name

#### Scenario: An answer that no longer stands

- **WHEN** a waiting proposal whose member A's part was approved at change 0, and whose change 1 then set the points of A's unit, is shown with `--full`
- **THEN** the sheet gives A's part waiting, with its yes at change 0 marked as no longer standing

### Requirement: The list of proposals gives the acts passed over on proposals

`rollway proposals` SHALL give, after the proposals that it lists, each act on a proposal that the store passed over, its making, a change, a whole answer, a parts set or a part's answer, whose proposal waits or is one that the store never took, in the store's order. Given `--all`, it SHALL give each act on a proposal that the store passed over.

#### Scenario: A proposal made on two hosts

- **WHEN** the store's order holds two `v1.ProposalMade` for `boomdrivedev/rollway`, the second made by a place on another host, and the proposals are listed
- **THEN** the list gives the first proposal, waiting, and gives the second's making among its acts passed over, with its place, the other copy's client id, `repository-waits` and its words

#### Scenario: An answer passed over on an answered proposal

- **WHEN** the store passed over a second `v1.ProposalAnswered` of an approved proposal, and the proposals are listed, then listed with `--all`
- **THEN** the first list gives no act passed over, and the second gives that answer under `proposal-not-waiting`

### Requirement: The sheet gives the acts passed over on its proposal

`rollway show` SHALL give, after a proposal's changes, each act that the store passed over that names the proposal, in the store's order.

#### Scenario: Two changes numbered 1

- **WHEN** a waiting proposal's two `v1.ProposalChanged` numbered 1 are in the store's order, each from its own host, and the proposal is shown
- **THEN** the sheet gives the first among its changes, and the second among its acts passed over under `change-out-of-order`, with the client id of the copy that took it

#### Scenario: A part's answer passed over

- **WHEN** the store passed over a `v1.ProposalPartAnswered` of member A's part of a waiting proposal, taken on another host, and the proposal is shown
- **THEN** the sheet gives A's part waiting with no answer, and that answer among its acts passed over, with its rule and the client id of the copy that took it

### Requirement: A proposal that the store never took is shown by its acts passed over

`rollway show` SHALL take the id, or a prefix of it, of a proposal that an act passed over names and the store does not hold. It SHALL answer the proposal marked passed over, with each act passed over that names it, and SHALL exit 0.

#### Scenario: The proposal of two that the store never took

- **WHEN** the store's order holds two `v1.ProposalMade` for `boomdrivedev/rollway`, each made on its own host, and the second is shown by a prefix of its id
- **THEN** it exits 0, and gives the second proposal marked passed over, with its making under `repository-waits`, its place and the client id of the copy that took it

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

### Requirement: New words keep what a draft cannot say

A draft names a unit that it waits for by its name alone, and names no milestone. So where a draft gives a unit of the waiting proposal anew, a wait that this unit has for a unit that the draft names SHALL stay whole, with the channel or the installation that it asks for. Each place that the proposal offers a claim in an open milestone SHALL stay while a unit of the proposal names that claim.

#### Scenario: New words for a unit that waits for where work runs

- **WHEN** a unit of the waiting proposal waits for another unit's work to run on a channel, and its proposer's draft gives it other words and names that other unit in `waits`
- **THEN** the unit has the new words, and still waits for the work to run on that channel

#### Scenario: New words for a unit whose claim has a place

- **WHEN** the proposal offers a unit's claim a place in an open milestone, and its proposer's draft gives that unit other words and the same claim
- **THEN** the proposal still offers the claim that place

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

### Requirement: A draft waits for no unit that it takes out

A wait of a draft on a unit that the draft takes out SHALL refuse the draft, naming both units. A unit that was renamed SHALL be found so by its name now and by the name that its proposer gave it.

#### Scenario: A wait for a unit taken out by its other name

- **WHEN** a unit of the waiting proposal was renamed, and its proposer's draft takes it out by one of its two names and gives a new unit that waits for it by the other
- **THEN** it is refused naming both units, and nothing is written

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

### Requirement: The sheet lists the bolts that wait by name

The sheet of `rollway show` of a waiting proposal SHALL give, under its question and for each repository, how many bolts wait, as `shop: 4 bolts wait`, and a row for each: its name, how many units of it the proposal adds, changes or moves, `after` with the name of each waiting bolt that a unit of it waits for, and each owner whose part it is in, by their id. In several parts it SHALL give the units of each, as `1 + 1`.

#### Scenario: Four bolts of two owners

- **WHEN** a proposal waits with a bolt of three units, one of two units that waits for the first, one of four units of member A, and one with a unit of member A and a unit of member B
- **THEN** the list says that 4 bolts wait, with `3 units`, then `2 units` and `after` the first's name, then `4 units` and A, then `1 + 1` and both owners

#### Scenario: Two repositories

- **WHEN** a proposal over two repositories is shown
- **THEN** the list counts the bolts of each repository by itself

### Requirement: The list says what a yes for one bolt cannot take

The list SHALL say of a bolt with no unit that a yes names, and of a repository's units with no bolt, which it counts, that a yes to the whole takes them. Of a bolt that has the yes of one of its parts, it SHALL say whose yes it still waits for.

#### Scenario: A bolt with one yes of two

- **WHEN** a bolt is in the parts of members A and B, A's part has a yes, and the proposal is shown
- **THEN** the bolt's row says that it waits for B's yes

#### Scenario: Units with no bolt

- **WHEN** a proposal of one bolt and two units with no bolt is shown
- **THEN** a row says that 2 units have no bolt and that a yes to the whole takes them

### Requirement: A bolt's name stands whole beside its title

A sheet SHALL give under the title of each bolt its name, whole and on one line at any width, as `--only` takes it. Where two bolts or more wait, the end of a sheet that is only shown SHALL give `rollway approve --only <bolt>` beside `rollway approve`.

#### Scenario: A name to copy

- **WHEN** a proposal of two bolts is shown in a terminal of 60 columns, and the name under the first title is given to `rollway approve --only`
- **THEN** the command takes that bolt

### Requirement: A sheet of a proposal in part approved gives what still waits

Where some bolts of a waiting proposal are work, its sheet, its JSON and `rollway proposals` SHALL give only the bolts and units that still wait, and the sheet SHALL say how many bolts are work already. Once the proposal ended, its sheet SHALL give all that it held, each bolt and unit as its own answer found it.

#### Scenario: After one yes of three bolts

- **WHEN** a member approved one of three bolts and the proposal is shown, then approves the others and it is shown again
- **THEN** the first sheet gives two bolts, numbers their units from 1 and says that 1 bolt is work already, and the second gives the three, approved

### Requirement: The sheet's JSON gives the bolts that wait

The JSON of a sheet SHALL hold `bolts_waiting`, a list with the `bolt`, `repository`, `name` and number of `units` of each, the names that it comes `after`, its `owners`, each with their units and whether they approved, and `takes_only`, whether `--only` takes it. It SHALL hold `no_bolt_waiting`, how many units with no bolt wait, and `bolts_work`, each bolt of the proposal that is work.

#### Scenario: A program that reads the list

- **WHEN** `rollway show --json` gives the proposal of four bolts of two owners
- **THEN** `bolts_waiting` has four entries in the order of the text, and `bolts_work` is empty
