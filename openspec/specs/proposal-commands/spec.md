# proposal-commands Specification

## Purpose
How an agent proposes a change to a drive's plan with Rollway's commands, from a draft that names bolts and units by name, and how a member or an agent reads the proposals that wait and the sheet of one proposal.

## Requirements

### Requirement: An agent proposes from a draft

`rollway propose` SHALL read a draft, JSON, from the file that it names, else from standard input. It SHALL write one `v1.ProposalMade` that the draft gives, and its `v5.ProposalPartsSet` at change 0 with one part of no owner that holds every unit and each bolt that holds a unit, in one write, judged by Rollway's rules at the head of the host's copy. It SHALL answer the proposal's id and its sheet.

#### Scenario: A draft across two repositories

- **WHEN** an agent proposes a draft with a new bolt and its two units in `boomdrivedev/rollway` and a unit with no bolt in `boomdrivedev/flume`, on standard input
- **THEN** the store holds one `v1.ProposalMade` that covers both repositories, with the bolt new, its two units in it and the last unit in no bolt, each added, then one `v5.ProposalPartsSet` at change 0 whose one part of no owner names no intent, the bolt and the three units, and the answer names the proposal's id

### Requirement: A draft names bolts and units by name, and Rollway gives each its id

Rollway SHALL give each new bolt and unit an id of 32 lowercase hexadecimal digits. A unit's bolt SHALL name a bolt of the draft, else an open bolt of the plan in its repository; null puts it in no bolt. A wait SHALL name a unit of the draft in its repository, else a queued or started unit of the plan there. The proposal SHALL cover each repository of its bolts and units.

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

### Requirement: The sheet's first line asks the person

The first line of a waiting proposal's sheet SHALL be a question that promises nothing: `Build these <n> units?`, or `Build this unit?`, of the units that it adds; `Change your plan like this?` where it adds none; and both where it does both. Where a member answers one of several parts, the question SHALL be of that part, and the second line SHALL say whose part it is, with its units. The first line of an answered proposal's sheet SHALL say how it was answered.

#### Scenario: Three units wait

- **WHEN** a waiting proposal that adds three units in two repositories is shown
- **THEN** the first line is `Build these 3 units?`

#### Scenario: A plan that adds, changes and drops

- **WHEN** a waiting proposal that adds two units, changes one and drops one is shown
- **THEN** the first line is `Build these 2 units, and change your plan like this?`

### Requirement: A sheet says first that the drive's ledger does not read

Where the drive's ledger does not read, or not to its end, a line above the first line of the sheet SHALL say that no answer, or no new answer, counts on the drive now, and why. The JSON's `unread_ledger` SHALL give the same words, and SHALL be absent where the ledger reads.

#### Scenario: A ledger whose head was refused

- **WHEN** `rollway show` prints the sheet of a proposal on a drive whose ledger does not read since its head was refused
- **THEN** the first line begins `! No answer counts on this drive now`, names the refused head, and the line that asks the person comes after it

### Requirement: A sheet says from when the ledger is where it was not read just now

Where the cloud gave no head of the drive's ledger just now, a line above the first line of the sheet SHALL say from when the ledger is, and that a key revoked since then still counts here. The JSON's `ledger_as_last_read` SHALL give that time as `since`, null where this host kept none, and SHALL be absent where the ledger was read just now.

#### Scenario: A ledger as last read

- **WHEN** `rollway show` prints the sheet of a proposal on a host that last took a head of the ledger at a known time, and the cloud gives none now
- **THEN** the first line names that time, and the line that asks the person comes after it

### Requirement: The sheet shows each repository's bolts and their units

The sheet of `rollway show`, `ask`, `propose` and a member's answer SHALL give a section for each repository in the proposal's order, with its units with no bolt, and each bolt by its goal with its units. A unit SHALL have a mark of what the proposal does to it, its title, its kind and points, its words, the units that it comes after, and its claims' names. The proposal's id SHALL end the sheet.

#### Scenario: The sheet of a proposal across two repositories

- **WHEN** a proposal that makes a bolt with two units in one repository, one unit waiting for the other, and adds a unit with no bolt in another repository, is shown
- **THEN** the sheet gives a section for each repository, both units under the bolt's goal, the waiting unit after the other, and the last unit under its repository

### Requirement: A unit's title is the first line of its words

The title of a unit on a sheet SHALL be the first line of its words, where that line has 72 characters at most and an empty line follows it, and the unit's words SHALL then stand without it. Else it SHALL be the unit's name in plain words.

#### Scenario: Words that open with a title

- **WHEN** a proposal is shown with a unit whose words open with a line of 25 characters and an empty line, and one whose first line has 73
- **THEN** the first unit stands under that line, and the second under its name in plain words

### Requirement: A sheet says what the plan holds already

A sheet SHALL say beside a unit that the proposal changes, moves or drops `changed`, `moved` or `dropped`. It SHALL say of each bolt that it is new or open already. Where the proposal gives a reason, one line SHALL say in plain words why the plan is asked for.

#### Scenario: A proposal on an open bolt

- **WHEN** a proposal is shown that changes, moves and drops a unit of an open bolt whose policy is `auto`
- **THEN** each unit stands with its word, and the bolt as open already and going to main by itself

### Requirement: The sheet's JSON says what the proposal changes

The sheet's JSON SHALL give as `bolt_changes` and `unit_changes` what the rules' one reading of the proposal says that it changes of the plan, before its answer and after, and the sheet's text SHALL say what a unit was from that reading alone. Where Boom says that a rule of the proposal replaces another, the entry of a dropped unit of the other SHALL name both.

#### Scenario: A proposal shown before its yes and after

- **WHEN** a proposal that adds, changes and drops units of an open bolt is shown, is then approved, and is shown again
- **THEN** both give the same `bolt_changes` and `unit_changes`, and the text gives the changed unit's words as they were

### Requirement: A sheet says what goes to main by itself

A sheet SHALL say of a bolt whose policy is `manual` that it waits for the person's send. Of each other bolt that is not held, and of each unit with no bolt that the proposal does not drop, it SHALL say that it goes to main by itself once its checks pass.

#### Scenario: A new bolt and a unit with no bolt

- **WHEN** a proposal is shown that makes a bolt, which no policy names, and adds a unit with no bolt
- **THEN** the sheet says under each that it goes to main by itself once its checks pass

#### Scenario: A manual bolt

- **WHEN** a proposal is shown that adds a unit to an open bolt whose policy is `manual`
- **THEN** the sheet says under the bolt that it waits for the person's send, and not that it goes to main by itself

### Requirement: A sheet shows what changed in a unit's words

Where a proposal, waiting or answered, gives a unit another title, or other words in its first two sentences, the sheet SHALL give what changed of these, as it was and as it is now, in place of the unit's words. Where its words change past these alone, the sheet SHALL say so. The full sheet SHALL give the whole of the title and the words, as they were and as they are now, and the sheet's JSON the name and the words before the proposal.

#### Scenario: Three units changed

- **WHEN** a waiting proposal is shown that changes one unit in its title, one in its second sentence and one in its third
- **THEN** the sheet gives the first's two titles, the second's first two sentences before and after, and of the third that the change is further on; and `--full` gives the whole of each before and after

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

A sheet SHALL give two lines at most of the words of a unit in which it shows no change. Where a unit has more, the second line SHALL end with `...`. Where the sheet leaves out words of a unit, or gives a unit's rules by their names alone, its end SHALL say that the agents get more words than are shown, with the command that prints them all, `rollway show <id> --full`.

#### Scenario: Words longer than two lines

- **WHEN** a proposal is shown whose unit's words take three lines, then one whose unit's words take four
- **THEN** each sheet gives two, the second ending with `...`, and names `rollway show <id> --full`, and the full sheet gives them all

#### Scenario: Short words with a rule

- **WHEN** a proposal is shown whose unit's words take one line and that names a claim
- **THEN** the sheet names `rollway show <id> --full`

### Requirement: A sheet names the intents that the work serves

A sheet SHALL give, above the repositories, each intent that the proposal's units serve, once, by its words and its version. A unit's intents SHALL be those that `boom show` gives for its claims, else those that the proposal's parts name for it, by their versions alone. Where the units do not all serve the same intents, each unit SHALL name its own. The sheet's JSON SHALL give each intent with its words and its state, and each unit's intents by version.

#### Scenario: A plan for one intent

- **WHEN** a proposal is shown whose units' claims name one intent in Boom
- **THEN** the sheet gives the intent's words and its version once, above the repositories

#### Scenario: A Boom that does not answer

- **WHEN** a proposal whose parts name an intent is shown, and `boom` does not run
- **THEN** the sheet names the intent by its version

### Requirement: What is missing stands above its unit

Where a unit's words open with lines that begin `Missing: `, a sheet SHALL give each above the unit as `! missing:` with its words, whole, and the unit's other words below. The two lines that a sheet gives of a unit's words SHALL count none of them. The sheet's JSON SHALL give them as the unit's `missing`.

#### Scenario: A unit that lacks something

- **WHEN** a proposal is shown that adds a unit whose words open with `Missing: Which tax a price shows.`
- **THEN** the sheet gives `! missing: Which tax a price shows.` on the line above the unit's title, and the unit's `missing` in the JSON holds that sentence

### Requirement: What a started unit lacks stands under the question

Where a proposal's reason has a link that begins `Missing for `, a sheet SHALL give it on a line of its own above the repositories, as `! missing for` with the unit's title and the sentence, and not among the words of why the plan is asked for.

#### Scenario: A kept proposal after its run is gone

- **WHEN** a proposal whose reasons and whose units' words say what is missing is shown, with `--full` and without it, and the run that made it has no files left
- **THEN** both sheets give each missing thing, and the JSON holds it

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

A sheet SHALL break its text between two words where a line would pass the terminal's width, or 100 columns where no terminal shows it. Each unit SHALL stand under the start of the first.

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

`rollway proposals` SHALL give, after the proposals that it lists, each act on a proposal that the store passed over, its making, a change, a whole answer, a parts set or a part's answer, in its older or its newer event, whose proposal waits or is one that the store never took, in the store's order. Given `--all`, it SHALL give each act on a proposal that the store passed over.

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

- **WHEN** the store passed over a `v5.PartAnswered` of member A's part of a waiting proposal, taken on another host, and the proposal is shown
- **THEN** the sheet gives A's part waiting with no answer, and that answer among its acts passed over, with its rule and the client id of the copy that took it

### Requirement: A proposal that the store never took is shown by its acts passed over

`rollway show` SHALL take the id, or a prefix of it, of a proposal that an act passed over names and the store does not hold. It SHALL answer the proposal marked passed over, with each act passed over that names it, and SHALL exit 0.

#### Scenario: The proposal of two that the store never took

- **WHEN** the store's order holds two `v1.ProposalMade` for `boomdrivedev/rollway`, each made on its own host, and the second is shown by a prefix of its id
- **THEN** it exits 0, and gives the second proposal marked passed over, with its making under `repository-waits`, its place and the client id of the copy that took it
