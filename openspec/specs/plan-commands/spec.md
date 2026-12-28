# plan-commands Specification

## Purpose
Rollway's command line as each of its commands shares it: the drive that a command reads and writes, its answer as text or as JSON, how it refuses, and the plan of a drive as it stands.

## Requirements

### Requirement: A command takes its drive from --drive, else ROLLWAY_DRIVE, else local

Each command SHALL read and write the store of the drive that `--drive` names, else that `ROLLWAY_DRIVE` names, else the drive `local`, an empty value passed over. A drive that is not a drive's id SHALL refuse the command, naming the drive, before it reads or writes a store.

#### Scenario: The drive from the variable

- **WHEN** a command is given no `--drive`, with `ROLLWAY_DRIVE` set to `d1`, and then with `--drive` empty and `ROLLWAY_DRIVE` unset
- **THEN** the first reaches the drive `d1`, and the second the drive `local`

#### Scenario: A drive of no drive's form

- **WHEN** a command is given `--drive a/b`
- **THEN** it is refused naming `a/b`, and no store is opened

### Requirement: A command answers as text, or as JSON with --json

Each command SHALL print its answer to standard output as text for a person, or, given `--json`, as one JSON value; `rollway run --follow` prints one on each line. It SHALL exit 0 where it did what it was asked. The text of a waiting proposal's sheet and of a member's answer SHALL end with the command to run next, where one is.

#### Scenario: The plan as JSON

- **WHEN** `rollway --json plan` is run on a drive whose plan holds one open bolt
- **THEN** it exits 0, and standard output holds one JSON value, which names the bolt

### Requirement: A refusal writes nothing and exits 1

A command that is refused SHALL write no event, SHALL give why on standard error, or as the JSON `{"error": ...}` on standard output with `--json`, and SHALL exit 1. A refusal by Rollway's rules SHALL give the rule, its words and each change that it offers.

#### Scenario: A proposal that the rules refuse

- **WHEN** an agent proposes work for `boomdrivedev/rollway` with `--json`, while a proposal that covers `boomdrivedev/rollway` waits
- **THEN** it exits 1, standard output holds an `error` of kind `refused` with the rule `repository-waits` and a `message` that names the waiting proposal, and the store holds the events that it held before

### Requirement: The plan gives each repository's line of open bolts

`rollway plan` SHALL give, for each repository of the plan, its open bolts in the order of its line, each with its name, its goal, whether it is held, its policy, and each of its units with its name, its kind, its points, its state and the units that it waits for, by name. A policy SHALL be `auto`, `manual`, or the branch's where none is set, with its newest approval's artifact and each approver of it. It SHALL give each unit of the repository with no bolt that is queued or started.

#### Scenario: Two open bolts and a chore

- **WHEN** a repository's line holds the open bolts A and B in that order, B held, and a unit of the repository with no bolt is queued
- **THEN** the plan gives A, then B marked held, each with its units, and the unit with no bolt under the repository's units with no bolt

#### Scenario: A manual bolt approved at its head

- **WHEN** the open bolt A is manual and approved at one head by `member-7f3a`, then at the same head by `member-91c2`, the open bolt B has no policy, and `rollway plan` is run, then `rollway --json plan`
- **THEN** the text gives A manual, approved at the head's short id by `member-7f3a` and `member-91c2`, and B under its branch's policy; the JSON gives A's `policy` `manual` and `approved` with the full artifact and both approvers, and B's `policy` and `approved` null

### Requirement: The plan stands in the order in which it was made

`rollway plan` SHALL give a bolt's units, and a repository's units with no bolt, in the order of their ids, which sort in the order in which Rollway made them. It SHALL give the repositories in the order in which the approved proposals name them, then by name.

#### Scenario: An approved draft in the plan

- **WHEN** a draft that names `boomdrivedev/rollway` before `boomdrivedev/flume`, and the unit `zinc` before the unit `iron` of one bolt, is proposed and approved, and `rollway plan` is run
- **THEN** the plan gives `boomdrivedev/rollway` first, and `zinc` before `iron`

### Requirement: The plan gives where a bolt's merge stands

`rollway plan` SHALL give, for each repository, the five bolts that merged last, each with its commit and its branch. On a drive with no cloud it SHALL ask flume for the place of each open bolt whose units have ended, and SHALL give under that bolt that its merge is under test, or was sent back with the merge queue's words, and the command that answers it where flume waits for the person.

#### Scenario: A merged bolt

- **WHEN** a bolt's close is recorded, and `rollway plan` is run
- **THEN** the bolt is in no line of open bolts, and is given as merged with its commit

#### Scenario: A bolt sent back

- **WHEN** the merge queue failed a bolt's merge, and flume waits on the person to ask again
- **THEN** the plan gives, under the open bolt, the merge queue's words and the `flume retry` that answers

### Requirement: The plan gives each unit that its bolt landed without

`rollway plan` SHALL give each merged bolt that still holds a queued unit, however many bolts merged after it. Under that bolt it SHALL give each such unit, and say that its bolt has landed without it, so that a new plan moves it to another bolt or drops it.

#### Scenario: A merged bolt that landed without a unit

- **WHEN** a bolt's close is recorded while a unit of it is queued, and `rollway plan` is run, then `rollway --json plan`
- **THEN** each gives the unit under the merged bolt, with the words that its bolt has landed without it

### Requirement: The plan gives what a unit's agent asks

On a drive with no cloud, `rollway plan` SHALL ask flume for the place of each started unit, and SHALL give under the unit's bolt, or under the units with no bolt, what its agent waits for from a person, with the command that answers it. It SHALL give the same of each live fix of a bolt whose units have ended. The JSON SHALL give a unit's as `asks`. Where flume gives no answer for one in time, the plan SHALL say so of that unit, and SHALL ask flume for no other unit.

#### Scenario: A question of an agent

- **WHEN** the agent of a started unit asks which color to take, and `rollway plan` is run
- **THEN** the plan gives the question with the `flume retry` that answers it, and the unit's `asks` holds the same

#### Scenario: A slow flume

- **WHEN** flume gives no answer in time for the first of two started units
- **THEN** the plan says so of the first, and flume is not asked for the second

### Requirement: A hold is no question

Where flume gives a hold on the move that a unit's place waits for, Rollway SHALL say that the unit is held, by whom, since when and until what, with the hold's words, in `rollway plan`, `rollway show` and a run (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`). It SHALL give no command as its answer, and SHALL count it nowhere among what waits for a person. What the place waited for before SHALL stand under it. The same SHALL hold for a bolt's merge and its fix.

#### Scenario: One held beside one that asks

- **WHEN** a role placed a hold on a started unit whose agent had asked a question, and the agent of another unit asks one
- **THEN** the plan gives the first as held by that role, with the hold's words and the question under them, and no command; its `asks` is empty; and the second as a question with the `flume retry` that answers it

#### Scenario: A hold with no name

- **WHEN** flume gives a hold on a unit's submission and not who placed it
- **THEN** the plan says that flume does not say by whom, and gives the hold's words

#### Scenario: A hold on a later move

- **WHEN** a unit's submission is held, and its agent asks a question that no hold is on
- **THEN** the plan gives the question with the `flume retry` that answers it

### Requirement: A unit's read gives what its place waits for

On a drive with no cloud, `rollway show` given a started unit SHALL give what its place waits for from a person, with the command that answers it, as `asks` in the JSON, or its hold, as `hold`. Of a hold it SHALL name the command that lets it go, and say that this starts the work.

#### Scenario: A held unit, read alone

- **WHEN** `rollway show` is given a started unit that is held
- **THEN** the answer gives the hold, and the command that lets it go, said to start the work

### Requirement: The plan gives each bolt's owner, and each unit its bolt's owner

`rollway plan` SHALL give each open bolt with its owner as the standing holds it: the member, or no owner, with where the owner came from and its intent. Where the standing holds no owner of the bolt, it SHALL say that Rollway recorded none. Each unit of a bolt SHALL give its bolt's owner as its own. Each unit with no bolt SHALL give that Rollway records no owner for it.

#### Scenario: A bolt that a member owns

- **WHEN** `rollway --json plan` is run, and an open bolt's owner is member A from `intent`, naming an intent
- **THEN** the bolt gives A, `intent` and the intent as its owner, and each of its units gives the same owner

#### Scenario: A bolt with no owner and a bolt with none recorded

- **WHEN** `rollway plan` is run, and one open bolt has no owner from `drive` while the standing holds no owner of another
- **THEN** the first bolt gives no owner, from the drive's member for its repository, and the second gives that Rollway recorded no owner for it

#### Scenario: A bolt whose owner left

- **WHEN** `rollway plan` is run, then `rollway --json plan`, and an open bolt has no owner from `left`
- **THEN** the text gives the bolt no owner, as its owner left the account, and the JSON gives its owner's `member` null and `from` `left`

### Requirement: A read gives each act passed over with who took it, on which host, its rule and its words

Where a read gives an act that the store passed over, it SHALL give, in the store's order, the event's number and name, the proposal, bolt and unit that it is on, who took it, the client id of the copy that took it and whether that copy is this host's own, the rule and its words, as text and as `passed_over` of its JSON. Who took it SHALL be the place, the member, or the SHA-256 fingerprint of the key that the signature carries, as the event gives them.

#### Scenario: A hold passed over that another host took

- **WHEN** `rollway plan` is run, and then `rollway --json plan`, on a store whose order holds two `v1.BoltHeld` of one open bolt, the second by the member `m2`, committed by another host's copy
- **THEN** the text gives the second hold's number, `v1.BoltHeld`, the bolt by its name, the member `m2`, the other copy's client id, `bolt-held` and its words, and the JSON's `passed_over` gives the same, marked as no act of this host

#### Scenario: A signed act passed over names its key

- **WHEN** `rollway --json show` is run for a waiting proposal whose second `v1.ProposalChanged` numbered 1, a change of the old form, the store passed over under `act-not-counted`, signed by a member's key on this host
- **THEN** its `passed_over` gives that change with the SHA-256 fingerprint of the key that its signature carries, no place and no member, marked as an act of this host

### Requirement: An answer says in one line which act cannot be judged

Where the store holds an act that cannot be judged, the text that a command answers SHALL begin with one line that names the act by what it is on and its key, how many more there are, and why, in the ledger's own words. The JSON SHALL have `not_judged`, with `why` and each act in `acts`.

#### Scenario: The plan with a yes that cannot be judged

- **WHEN** `rollway plan` is run on a store whose ledger does not read and that holds a member's signed yes
- **THEN** its first line names the yes's proposal and the ledger's reason, and the plan after it is as the yes left it

### Requirement: The plan gives the acts passed over on bolts and units

`rollway plan` SHALL give, after the repositories, each act that the store passed over that is on no proposal: each event but a proposal's making, change, answer, parts set and part's answer, in the store's order. It SHALL name each bolt and unit by its name where the plan holds it, else by its id. Where the store passed over no such act, it SHALL give none, and its JSON's `passed_over` SHALL be empty.

#### Scenario: A hold and a proposal passed over

- **WHEN** the store passed over a `v1.BoltHeld` of an open bolt and a `v1.ProposalMade`, and the plan is read
- **THEN** the plan gives the hold among its acts passed over, naming the bolt by its name, and gives nothing of the proposal

#### Scenario: No act passed over

- **WHEN** the plan is read, with `--json`, from a store that passed over no event
- **THEN** the text gives no act passed over, and the JSON's `passed_over` is empty

### Requirement: A unit's read gives what the unit is part of

`rollway show` given a unit SHALL give, as text and as JSON, the unit's words, its claims by version, its kind, points and state, the units that it waits for, its repository, and its bolt with its name, goal and state. The text SHALL leave out a part that holds nothing.

#### Scenario: A started unit of a bolt

- **WHEN** `rollway show` is given a started unit whose bolt holds a merged unit that it waited for and a queued unit that waits for it
- **THEN** the answer gives its words, its claims, and its bolt's name and goal

### Requirement: A unit's read names the intents that it serves

`rollway show` given a unit SHALL give each intent that the unit serves by its words, its version and its state, with the command that gives it whole, `boom intent show <name>`, on the command's drive. The intents SHALL be those that `boom show` gives for the unit's claims. Where Boom does not give them, they SHALL be those that the unit's part of its proposal names, by their versions, and the text SHALL say so.

#### Scenario: A unit whose claim names an intent

- **WHEN** `rollway show` is given a unit whose one claim names an intent in progress
- **THEN** the answer gives the intent's words, its version, that it is in progress, and `boom intent show` with its name

### Requirement: A unit's read gives the units about it

`rollway show` given a unit SHALL give each other unit of its bolt with its state, or, for a unit with no bolt, each other unit with no bolt of its repository in work. It SHALL give each unit of its bolt, and each unit that it waited for, that merged before it, with the commit that it merged as. It SHALL give each unit that waits for it.

#### Scenario: The units about a started unit

- **WHEN** `rollway show` is given a started unit whose bolt holds a merged unit that it waited for and a queued unit that waits for it
- **THEN** the answer gives both units beside it with their state, the merged unit with its commit, and the queued unit as one that waits for it, and nothing of another bolt

#### Scenario: A unit that merged first

- **WHEN** `rollway --json show` is given a merged unit, and another unit of its bolt merged after it
- **THEN** `merged_before` is empty, and `beside` gives the other unit

#### Scenario: A unit with no bolt

- **WHEN** `rollway --json show` is given a unit with no bolt whose repository's one other such unit merged
- **THEN** `bolt` is null, and `beside` is empty

### Requirement: A unit's read gives the acts passed over on it

`rollway show` given a unit SHALL give each act that the store passed over on the unit, or on its bolt and no unit.

#### Scenario: Acts on the unit, its bolt and another unit

- **WHEN** the store passed over an act on a unit, one on its bolt alone and one on another unit of the bolt, and `rollway show` is given the unit
- **THEN** the answer gives the first two and not the third

### Requirement: A unit is shown by its id, its name or a prefix of its id

`rollway show` SHALL take what it is given as a proposal first, and as a unit where it names no proposal. It SHALL take a unit by its id, else by its name, a unit in work before one that merged or was dropped, else by a prefix of its id. Where several units match, it SHALL refuse the command naming each by its id and its repository. Where neither a proposal nor a unit matches, it SHALL refuse the command saying so.

#### Scenario: A name that a merged unit and a queued unit share

- **WHEN** `rollway show` is given a name that a merged unit and a queued unit have
- **THEN** it gives the queued unit

#### Scenario: A prefix of several units

- **WHEN** `rollway show` is given a prefix that the ids of several units share, and that names no proposal
- **THEN** it is refused naming each of those units by its id

#### Scenario: A word that names nothing

- **WHEN** `rollway show` is given a word that names no proposal and no unit
- **THEN** it is refused, and the words say that it names no proposal and no unit

### Requirement: With --json an error is one object named error

With `--json`, a command that gives no answer SHALL print one JSON object on standard output, whose `error` holds `kind`, a word in snake case, `message`, the reason for a person, and `next`, a list of commands, empty where none helps. It SHALL print nothing on standard error. An error of kind `refused` SHALL also hold `rule` and `offer`, the changes that the rules offer, and an error of another kind SHALL hold neither.

#### Scenario: A refusal of the rules

- **WHEN** the rules refuse a move under `wait-across-bolts` and offer one change, and the outcome is printed with `--json`
- **THEN** `error` holds the kind `refused`, the rules' words as `message`, `next`, the rule `wait-across-bolts` and the one change in `offer`

#### Scenario: An error that is not the rules'

- **WHEN** a command fails because the drive's store does not open, and the outcome is printed with `--json`
- **THEN** `error` holds the kind `failed`, the reason as `message` and an empty `next`, and no other member

### Requirement: The kind of an error says what went wrong

The `kind` of an error SHALL be `refused` where Rollway's rules refuse the act, `invalid_input` where something that the command was given does not read or is not of its form, `not_found` where nothing has the name or the id that it was given, `ambiguous` where several have it or a choice between several is missing, `conflict` where a planning run's answers clash, and `failed` for any other error.

#### Scenario: Something given that does not read

- **WHEN** a command is given, with `--json`, a draft that is not JSON, the drive `a/b`, a place of no id's form, an artifact that is no full commit id, or a brief that does not read
- **THEN** each error is of kind `invalid_input`

#### Scenario: A name that nothing has

- **WHEN** a command is given, with `--json`, an id of no proposal, a name of no bolt, or an owner of no part of the proposal
- **THEN** each error is of kind `not_found`

#### Scenario: A name that several have

- **WHEN** a command is given, with `--json`, a prefix of two proposals' ids, a name that open bolts of two repositories have, or no part of a proposal of two parts
- **THEN** each error is of kind `ambiguous`

#### Scenario: A program that does not answer

- **WHEN** `flume` refuses the first read of `rollway run`
- **THEN** the error is of kind `failed`, and its `message` holds flume's words

### Requirement: An error names the commands that help on its drive

An error that names a proposal, a bolt, a unit or a part that is not there, that several match, or whose state the rules refuse SHALL give in `next` the command that shows the proposals, the plan or the proposal's sheet. Where the command was given `--drive`, each command of Rollway's in `next` SHALL name that drive. Each entry SHALL be a whole command line with no placeholder. The text without `--json` SHALL NOT show `next`.

#### Scenario: No such proposal on a named drive

- **WHEN** `rollway --json --drive d1 show ffff` is run, and no proposal's id begins so
- **THEN** `next` is `rollway proposals --all --drive d1` alone

#### Scenario: No such bolt

- **WHEN** a bolt is named that the plan does not hold, with `--json` and no `--drive`
- **THEN** `next` is `rollway plan` alone

#### Scenario: A rule about a waiting proposal

- **WHEN** the rules refuse a proposal under `repository-waits`
- **THEN** `next` is `rollway proposals` alone, and the text without `--json` is the text that names the rule and its words, with no command after it

### Requirement: A command line that does not read prints its usage as text

A command line that Rollway does not understand SHALL print why and its usage as text on standard error, SHALL print nothing on standard output, and SHALL exit 2, with `--json` too.

#### Scenario: An option that Rollway does not have

- **WHEN** `rollway --json plan --no-such-option` is run
- **THEN** it exits 2, standard error holds the usage as text, and standard output is empty

### Requirement: A command that reads the drive says first where nothing runs its work

On a drive with no cloud, where no run is at work and approved work waits for one, `rollway plan`, `rollway proposals`, `rollway approve` and `rollway run --follow` SHALL say so first, in one line. It SHALL give when a run was last at work, with the day where that is not today, how many units and bolts wait, and `rollway run --follow`, which itself SHALL say that it goes on with the work. With `--json` no command SHALL print the line, and the plan and the proposals SHALL give the same as `run`.

#### Scenario: Two units and a run that died

- **WHEN** a run was last at work at 3:51 PM, one unit has started, another has its turn, and `rollway plan` is run
- **THEN** its first line is `Nothing runs on this drive since 3:51 PM, and 2 units wait for it. Start it: rollway run --follow`

#### Scenario: Three units and no run ever

- **WHEN** three queued units have their turn, no run was ever at work, and `rollway --json plan` is run
- **THEN** its `run` gives `at_work` false, `since_at` null, `with_turn` 3, `started` 0, `merges` 0 and the command in `next`

#### Scenario: A yes beside work that nothing runs

- **WHEN** a member approves a second proposal while nothing runs the first one's unit
- **THEN** the line comes before the sheet that the key is to sign

#### Scenario: A follow after a run that died

- **WHEN** a run died while a unit's agent worked, and `rollway run --follow` is started
- **THEN** its first line says since when nothing runs and ends with `This goes on with it.`, and the unit lands

#### Scenario: A run at work, and a plan with nothing to do

- **WHEN** `rollway plan` is run while a run is at work, and again once the plan holds no work and no run
- **THEN** neither gives such a line, and the JSON's `run` gives `at_work` true and then false, each with an empty `next`

#### Scenario: A drive with the cloud

- **WHEN** `rollway plan` is run on a drive that an account's `host.toml` attaches, with a queued unit whose turn has come
- **THEN** it gives no such line, and the JSON's `run` is null

#### Scenario: Work that a run would not start

- **WHEN** no run is at work, and the plan holds one queued unit, in a held bolt, and the store passed over another unit's yes
- **THEN** the plan gives no such line, and `with_turn` is 0

### Requirement: Work waits for a run where a run would take it further

A queued unit whose turn has come SHALL count as a unit that waits for a run, and so SHALL a started unit. A bolt that is not held SHALL count where its units have ended and its merge lacks no approval.

#### Scenario: A bolt whose units have landed

- **WHEN** the one unit of a bolt with the policy `auto` has landed, no run is at work, and `rollway plan` is run
- **THEN** its first line says that 1 bolt waits for a run

### Requirement: The line that nothing runs is yellow in a terminal

The line that says that nothing runs the drive's work SHALL be yellow in a terminal that shows colors, and plain where `NO_COLOR` is set or the output is no terminal.

#### Scenario: A plan into a pipe

- **WHEN** `rollway plan` prints to a pipe on a drive whose work nothing runs
- **THEN** its first line holds no code of a color

### Requirement: rollway status gives first what waits for a person

`rollway status` SHALL give first each unit that came back, with how its launch ended, the words of that end, and the two commands that answer it, `rollway retry` and `rollway drop --unit`. On a drive with no cloud it SHALL then give each bolt whose place was dropped or whose merge failed, with the command that tries it again and `rollway drop --bolt`. It SHALL then give each unit that runs, and each that is queued with what it waits for.

#### Scenario: A unit that came back

- **WHEN** a unit's place was dropped, a second unit waits for it, and `rollway status` is run
- **THEN** its first line names the unit, that its place was dropped, and both commands, and the second unit stands after it as queued

### Requirement: rollway status gives each bolt that came back

After the units that came back, `rollway status` SHALL give each bolt that the store holds as back, with how its launch ended, the words of that end, `rollway retry --bolt` and `rollway drop --bolt`. Each queued unit of such a bolt SHALL wait for the bolt first.

#### Scenario: A bolt that came back

- **WHEN** the store holds the refused end of a bolt's launch, and `rollway status` is run
- **THEN** it names the bolt with the words of the refusal and both commands, and each queued unit of the bolt as waiting for the bolt

### Requirement: rollway retry tries a unit again

`rollway retry` SHALL ask for a unit that came back to be tried again, with the words of `--words` for its next try. It SHALL need no signature, and SHALL name who asks: the member for whom the drive's ledger holds the key in Rollway's settings, or an agent's place. A key of no member and an agent with no place's id SHALL be refused. On a drive with no cloud it SHALL start the drive's run in the background, as an approval does.

#### Scenario: An agent tries a unit again

- **WHEN** an agent with a place runs `rollway retry` on a unit that came back
- **THEN** the store gains `v5.WorkRetryRequested` with that place and no member, and the unit is queued

#### Scenario: A key of no member

- **WHEN** a person runs `rollway retry`, and the drive's ledger holds the key in Rollway's settings for no member
- **THEN** the retry is refused, naming the key's fingerprint and `--place`, and the unit stays as it came back

### Requirement: rollway retry tries a bolt again

`rollway retry --bolt` SHALL ask for a bolt that came back to be tried again, as a member alone.

#### Scenario: An agent asks for a bolt

- **WHEN** an agent with a place runs `rollway retry --bolt` on a bolt that came back
- **THEN** the retry is refused, since only a member tries a bolt again, and the store gains no event

### Requirement: rollway drop takes work out of the plan

`rollway drop --unit` and `rollway drop --bolt` SHALL drop work of the plan that is queued or came back, signed by the member's security key. Before the key signs, the command SHALL name each unit that goes with the work, and the bolt that the drop ends. The rules SHALL judge the drop before the key is asked. On a drive with no cloud it SHALL start the drive's run in the background, as an approval does.

#### Scenario: A drop with a unit that waits

- **WHEN** a member drops a unit that came back, and a queued unit waits for it
- **THEN** the words before the signature name the queued unit, and the store gains one `v5.WorkRemoved` that names it

### Requirement: A dropped bolt's place is given up by its command

Where the merge of the bolt is asked for, the drop SHALL first take the ask back, as the spec `unit-runs` says. Where a dropped bolt's place still stands, the answer of the drop SHALL give the `flume drop` that gives it up. On a drive with the cloud, `rollway drop --bolt` of a bolt that did not come back SHALL be refused, as the broker launches its bolts.

#### Scenario: A bolt with a place

- **WHEN** a member drops a bolt whose place flume still holds
- **THEN** the answer names the units that went with it and the `flume drop` of its place
