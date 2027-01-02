# plan-commands Specification

## Purpose
Rollway's command line as each of its commands shares it: the drive that a command reads and writes, its answer as text or as JSON, how it refuses, and the plan of a drive as it stands.

## Requirements

### Requirement: A command takes the named drive, else its repository's, else the default

Each command SHALL read and write the store of the drive that `--drive` names, else that `ROLLWAY_DRIVE` names, each by its id or its name, else the drive that keeps the repository of the folder that the command runs in, else the computer's default drive, an empty value passed over. A drive that is neither a drive's id nor a listed drive's name SHALL refuse the command, naming the drive, before it reads or writes a store.

#### Scenario: The drive from the variable

- **WHEN** a command is given no `--drive`, with `ROLLWAY_DRIVE` set to `d1`, and then with `--drive` empty and `ROLLWAY_DRIVE` unset, in a folder of no repository on a computer whose default drive is `d2`
- **THEN** the first reaches the drive `d1`, and the second the drive `d2`

#### Scenario: A drive of no drive's form

- **WHEN** a command is given `--drive a/b`
- **THEN** it is refused naming `a/b`, and no store is opened

#### Scenario: A folder of a drive's repository

- **WHEN** a command that names no drive runs in a clone of a repository that the drive `d1` keeps, on a computer whose default drive is `d2`
- **THEN** it reaches the drive `d1`

#### Scenario: A repository that no drive keeps

- **WHEN** a command that names no drive runs in a clone of a repository that no listed drive keeps, on a computer whose default drive is `d2`
- **THEN** it reaches the drive `d2`

#### Scenario: A drive by its name

- **WHEN** a command is given `--drive work`, and the one listed drive of that name has the id `d1`
- **THEN** it reaches the drive `d1`

### Requirement: A command answers as text, or as JSON with --json

Each command SHALL print its answer to standard output as text for a person, or, given `--json`, as one JSON value; `rollway run --follow` prints one on each line. It SHALL exit 0 where it did what it was asked. The text of a waiting proposal's sheet and of a member's answer SHALL end with the command to run next, where one is.

#### Scenario: The plan as JSON

- **WHEN** `rollway --json plan` is run on a drive whose plan holds one open bolt
- **THEN** it exits 0, and standard output holds one JSON value, which names the bolt

### Requirement: A refusal writes nothing and exits 1

A command that is refused SHALL write no event, SHALL give why on standard error, or as the JSON `{"error": ...}` on standard output with `--json`, and SHALL exit 1. A refusal by Rollway's rules SHALL give the rule, its words and each change that it offers.

#### Scenario: A proposal that the rules refuse

- **WHEN** an agent proposes a unit for `boomdrivedev/rollway` with `--json`, under the name of a queued unit of that repository
- **THEN** it exits 1, standard output holds an `error` of kind `refused` with the rule `name-taken` and a `message` that names the queued unit, and the store holds the events that it held before

### Requirement: The plan gives each repository's line of open bolts

`rollway --json plan` SHALL give, for each repository of the plan, its open bolts in the order of its line, each with its name, its goal, its policy, and each of its units with its name, its kind, its points, its state and the units that it waits for. A policy SHALL be `auto`, `manual`, or null where none is set, with its newest approval's artifact and each approver of it. It SHALL give each unit of the repository with no bolt that is queued or started.

#### Scenario: Two open bolts and a chore

- **WHEN** a repository's line holds the open bolts A and B in that order, and a unit of the repository with no bolt is queued
- **THEN** the JSON gives A, then B, each with its units, and the unit with no bolt under the repository's `no_bolt`; and the text gives each unit by its title

#### Scenario: A manual bolt approved at its head

- **WHEN** the open bolt A is manual and approved at one head by `member-7f3a`, then at the same head by `member-91c2`, the open bolt B has no policy, and `rollway --json plan` is run
- **THEN** the JSON gives A's `policy` `manual` and `approved` with the full artifact and both approvers, and B's `policy` and `approved` null

### Requirement: The plan stands in the order in which it was made

`rollway plan` SHALL give a bolt's units, and a repository's units with no bolt, in the order of their ids, which sort in the order in which Rollway made them. Its text SHALL keep that order among the units that need the same. It SHALL give first the repository whose open work was approved first, those of one yes in the order in which its proposal names them, and those with no open work last.

#### Scenario: An approved draft in the plan

- **WHEN** a draft that names `boomdrivedev/rollway` before `boomdrivedev/flume`, and the unit `zinc` before the unit `iron` of one bolt, is proposed and approved, and `rollway plan` is run
- **THEN** the plan gives `boomdrivedev/rollway` first, and `zinc` before `iron`

#### Scenario: The repository approved first

- **WHEN** a unit of `boomdrivedev/rollway` was approved before one of `boomdrivedev/flume` that was drafted earlier, and `rollway plan` and `rollway status` are run
- **THEN** the plan gives `boomdrivedev/rollway` first, and the status its queued unit first

### Requirement: The plan gives where a bolt's merge stands

`rollway --json plan` SHALL give, for each repository, the five bolts that merged last, each with its commit and its branch. On a drive with no cloud `rollway plan` SHALL ask flume for the place of each open bolt whose units have ended. The JSON SHALL give under that bolt that its merge is under test, or was sent back with the merge queue's words, and the command that answers it where flume waits for the person, and the text the bolt's line.

#### Scenario: A merged bolt

- **WHEN** a bolt's close is recorded, and `rollway --json plan` is run
- **THEN** the bolt is in no line of open bolts, and is given as merged with its commit

#### Scenario: A bolt sent back

- **WHEN** the merge queue failed a bolt's merge, and flume waits on the person to ask again
- **THEN** the JSON gives, under the open bolt, the merge queue's words and the `flume retry` that answers, and the text says that it came back and gives `rollway show` with the name of its first unit

### Requirement: The plan gives each unit that its bolt landed without

`rollway plan` SHALL give each queued unit of a merged bolt, however many bolts merged after it, and say that its bolt has landed without it, so that a new plan moves it to another bolt or drops it. The JSON SHALL give it under the merged bolt. The text SHALL give it under its repository with the mark of a failure, and among what waits for the person with `rollway show` and its name.

#### Scenario: A merged bolt that landed without a unit

- **WHEN** a bolt's close is recorded while a unit of it is queued, and `rollway plan` is run, then `rollway --json plan`
- **THEN** the text gives the unit by its title with the words that its bolt landed without it, and the JSON gives it under the merged bolt with the same reason

### Requirement: The plan gives what a unit's agent asks

On a drive with no cloud, `rollway plan` SHALL ask flume for the place of each started unit, and of each live fix of a bolt whose units have ended. Its text SHALL say which agent waits for the person, and its JSON SHALL give what the agent waits for, with the command that answers it, a unit's as `asks`, and its hold as `hold`. A unit on hold SHALL have an empty `asks`, and one that is not a null `hold`.

#### Scenario: A question of an agent

- **WHEN** the agent of a started unit asks which color to take, and `rollway plan` is run
- **THEN** the text says that an agent asks a question, with `rollway show` and the unit's name, and the unit's `asks` holds the question and the `flume retry` that answers it

#### Scenario: A hold as JSON

- **WHEN** `rollway plan` is run with `--json` while a unit is on hold
- **THEN** the unit has each field that it has with no hold, its `asks` is empty, and its `hold` gives the hold's record

### Requirement: A slow flume makes nothing of the plan read as lost

`rollway plan` SHALL ask for a unit's place by its one line first, and for its whole status only where the place can wait for a person. Where flume gives no answer in time, the text SHALL say once, below its first line, `Flume is slow to answer; the work goes on`, and the JSON SHALL give this as `slow`. The plan SHALL give nothing of it as not recorded. Where a one line got no answer, it SHALL ask flume for no other unit.

#### Scenario: A slow flume

- **WHEN** flume gives no answer in time for the first of two started units
- **THEN** the plan says once that flume is slow, gives both as at work where no run recorded a wait of either, and neither as not recorded, and flume is not asked for the second

#### Scenario: A question whose words come late

- **WHEN** flume gives the line of a unit that waits on an answer, and not its whole status in time
- **THEN** the plan says once that flume is slow, its text says that an agent asks a question, with `rollway show` and the unit's name, and the unit's `asks` holds the `flume status` that shows the question

### Requirement: A slow flume leaves what was last known

Where flume does not say in time how a place stands, `rollway plan` and `rollway show` SHALL give the wait or the hold that the drive's run last recorded of it, with `known since` and the time and day (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`), also of a bolt's merge and its fixes. Its JSON SHALL give that time as `known_since_at`, and a `flume status` or null as its `command`, never one that answers it. With no such record it SHALL be at work.

#### Scenario: A question that a run found before

- **WHEN** a run recorded at 9:41 PM that a unit's agent asks the person, and flume gives no answer in time for the unit
- **THEN** the plan counts the question among what waits for the person, and the unit reads `asks you, known since 9:41 PM UTC` with the day

#### Scenario: Work that went on since

- **WHEN** the run recorded after the question that the agent works again
- **THEN** the unit reads `at work`

### Requirement: A place that stopped never reads as at work

Where flume gives the one line of a place and not its whole status in time, and the line says that the place waits, `rollway plan` SHALL count it among what waits for the person, unless the last record says that a role is to answer, that it is held, or, while a run is at work, that it goes on. A state that is no question, as `stopped` or `stalled`, SHALL stand as the unit's state where no record does. A state that Rollway does not know SHALL count as one that waits.

#### Scenario: An agent that stalled

- **WHEN** flume gives the line of a unit whose state is `stalled`, no whole status in time, and no run recorded a wait of it
- **THEN** the unit reads `stalled`, and the plan says that an agent does not go on, with `rollway show` and the unit's name

#### Scenario: A cut-off agent whose status comes late

- **WHEN** the run at work said last that a unit goes on, and flume gives the unit's line with the state `lost` and no whole status in time
- **THEN** the plan counts nothing of the unit among what waits for the person

### Requirement: Only a question reads as a question

`rollway plan` SHALL say that an agent asks a question only of a unit whose agent asks one, also where a slow flume leaves what was last known. A unit that waits for the person after the merge queue sent it back SHALL read `came back`. One that stopped for another reason SHALL read by flume's word for it, or else `does not go on`, and the plan SHALL say that an agent does not go on (`a-decision-reads-as-a-question@f71624c61f1f`).

#### Scenario: A stopped unit and a merge that came back

- **WHEN** a run recorded that a unit's agent was stopped and that another unit's merge came back, and flume gives no answer in time for either
- **THEN** the first reads `does not go on` and the second `came back`, each with since when it is known, and the plan says of neither that an agent asks a question

### Requirement: The plan gives the priority that a unit was launched with

The JSON of `rollway plan` SHALL give each unit as `priority` the number that its launch gave flume, as flume's record of the launch holds it. It SHALL be null for a unit whose launch gave none, for one that is not launched, and on a drive with the cloud. Where flume's store does not read, a launched unit SHALL give why as `priority_unread`.

#### Scenario: A unit launched with a number

- **WHEN** a pass with `--priority 5` launched a unit, and `rollway plan --json` is run
- **THEN** the unit's `priority` is 5, and that of a unit that waits for it is null

### Requirement: A unit's read gives what its place waits for

On a drive with no cloud, `rollway show` given a started unit SHALL give what its place waits for from a person, with the command that answers it, as `asks` in the JSON, or its hold, as `hold`. Of a hold it SHALL name the command that lets it go, and say that this starts the work.

#### Scenario: A held unit, read alone

- **WHEN** `rollway show` is given a started unit that is held
- **THEN** the answer gives the hold, and the command that lets it go, said to start the work

### Requirement: The plan gives each bolt's owner, and each unit its bolt's owner

`rollway --json plan` SHALL give each open bolt with its owner as the standing holds it: the member, or no owner, with where the owner came from and its intent. Where the standing holds no owner of the bolt, its `owner` SHALL be null. Each unit of a bolt SHALL give its bolt's owner as its own. Each unit with no bolt SHALL give null. The plan's text SHALL give no owner, and a unit's read SHALL give it in words.

#### Scenario: A bolt that a member owns

- **WHEN** `rollway --json plan` is run, and an open bolt's owner is member A from `intent`, naming an intent
- **THEN** the bolt gives A, `intent` and the intent as its owner, and each of its units gives the same owner

#### Scenario: A bolt with no owner and a bolt with none recorded

- **WHEN** `rollway show` is given a unit of a bolt that has no owner from `drive`, and then a unit of a bolt of which the standing holds no owner
- **THEN** the first text gives no owner, from the drive's choice for its repository, and the second gives that Rollway recorded no owner for it

#### Scenario: A bolt whose owner left

- **WHEN** `rollway show` is given a unit of a bolt that has no owner from `left`, and `rollway --json plan` is run
- **THEN** the text gives the bolt no owner, as its owner left the account, and the JSON gives its owner's `member` null and `from` `left`

### Requirement: A read gives each act passed over with who took it, on which host, its rule and its words

Where a read gives an act that the store passed over, it SHALL give, in the store's order, the event's number and name, the proposal, bolt and unit that it is on, who took it, the client id of the copy that took it and whether that copy is this host's own, the rule and its words, as `passed_over` of its JSON, and as text in every read but the plan's. Who took it SHALL be the place, the member, or the SHA-256 fingerprint of the key that the signature carries, as the event gives them.

#### Scenario: A policy passed over that another host took

- **WHEN** `rollway show` is given a unit, and then `rollway --json plan` is run, on a store whose order holds two `v1.BoltPolicySet` of `manual` of the unit's bolt, the second by the member `m2`, committed by another host's copy
- **THEN** the text gives the second policy's number, `v1.BoltPolicySet`, the bolt by its name, the member `m2`, the other copy's client id, `bolt-manual` and its words, and the JSON's `passed_over` gives the same, marked as no act of this host

#### Scenario: A signed act passed over names its key

- **WHEN** `rollway --json show` is run for a waiting proposal whose second `v1.ProposalChanged` numbered 1, a change of the old form, the store passed over under `act-not-counted`, signed by a member's key on this host
- **THEN** its `passed_over` gives that change with the SHA-256 fingerprint of the key that its signature carries, no place and no member, marked as an act of this host

### Requirement: An answer says in one line which act cannot be judged

Where the store holds an act that cannot be judged, the text that a command answers SHALL begin with one line that names the act by what it is on and its key, how many more there are, and why, in the ledger's own words. The JSON SHALL have `not_judged`, with `why` and each act in `acts`.

#### Scenario: The plan with a yes that cannot be judged

- **WHEN** `rollway plan` is run on a store whose ledger does not read and that holds a member's signed yes
- **THEN** its first line names the yes's proposal and the ledger's reason, and the plan after it is as the yes left it

### Requirement: The plan gives the acts passed over on bolts and units

`rollway plan` SHALL give, after the repositories, each act that the store passed over that is on no proposal, in the store's order: each event but a proposal's making, change, answer, parts set and part's answer. Its text SHALL give each in one line, the unit's title or the bolt's goal with the rule's words, and then `rollway --json plan`, which gives who took it and where. Where the store passed over no such act, it SHALL give none, and its JSON's `passed_over` SHALL be empty.

#### Scenario: A policy and a proposal passed over

- **WHEN** the store passed over a `v1.BoltPolicySet` of an open bolt and a `v1.ProposalMade`, and the plan is read
- **THEN** the plan gives the policy among its acts passed over, naming the bolt by its goal, and gives nothing of the proposal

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

The `kind` of an error SHALL be `refused` where Rollway's rules refuse the act, `invalid_input` where something that the command was given does not read, is not of its form or holds a secret, `not_found` where nothing has the name or the id that it was given, `ambiguous` where several have it or a choice between several is missing, `conflict` where a planning run's answers clash, and `failed` for any other error.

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

An error that names a proposal, a bolt, a unit or a part that is not there, that several match, or whose state the rules refuse SHALL give in `next` the command that shows the proposals, the plan or the proposal's sheet, or for the refused start of a unit that waits for planning the one that the unit's line gives. Each entry SHALL be a whole command line with no placeholder, and one of Rollway's SHALL name by its id the drive that `--drive` gave. The text without `--json` SHALL NOT show `next`.

#### Scenario: No such proposal on a named drive

- **WHEN** `rollway --json --drive d1 show ffff` is run, and no proposal's id begins so
- **THEN** `next` is `rollway proposals --all --drive d1` alone

#### Scenario: No such bolt

- **WHEN** a bolt is named that the plan does not hold, with `--json`, no `--drive` and no `ROLLWAY_DRIVE`
- **THEN** `next` is `rollway plan` alone

#### Scenario: A rule about a waiting proposal

- **WHEN** the rules refuse a proposal under `repository-waits`
- **THEN** `next` is `rollway proposals` alone, and the text without `--json` is the text that names the rule and its words, with no command after it

#### Scenario: A drive named by a name of two words

- **WHEN** `rollway --json --drive "My work" show ffff` is run, the drive of that name has the id `d1`, and no proposal's id begins so
- **THEN** `next` is `rollway proposals --all --drive d1` alone

#### Scenario: The start of a unit that waits for planning

- **WHEN** the rules refuse the start of a unit under `unit-waits-for-planning`, with `--json` and no `--drive`
- **THEN** `next` is the whole `rollway ask` of the rules that the unit waits for alone, the unit's `rollway drop --unit` alone where no rule stands in the place of one, or `rollway proposals` alone where a proposal waits in the unit's repository

#### Scenario: The start of a unit that waits for planning on a named drive

- **WHEN** the rules refuse the start of a unit under `unit-waits-for-planning` with a `rollway ask` of its own, with `--json --drive d1`
- **THEN** `next` is that `rollway ask` alone, ending in one `--drive d1`, also where a follow prints the refusal of the run that it shows

### Requirement: A command line that does not read prints its usage as text

A command line that Rollway does not understand SHALL print why and its usage as text on standard error, SHALL print nothing on standard output, and SHALL exit 2, with `--json` too.

#### Scenario: An option that Rollway does not have

- **WHEN** `rollway --json plan --no-such-option` is run
- **THEN** it exits 2, standard error holds the usage as text, and standard output is empty

### Requirement: A command that reads the drive says first where nothing runs its work

On a drive with no cloud, where approved work waits, no run is at work and no resident runs, `rollway proposals`, `rollway approve` and `rollway run --follow` SHALL say so first, and `rollway plan` first of what waits for the person. Each SHALL give since when, with the day where that is not today, how many units and bolts wait, and `rollway host`, which starts the work. With `--json` none SHALL print it, and the plan and the proposals SHALL give it as `run`.

#### Scenario: Two units and a run that died

- **WHEN** a run was last at work at 3:51 PM, one unit has started, another has its turn, and `rollway plan` is run
- **THEN** the first of what waits is `Nothing runs on this drive since 3:51 PM, and 2 units wait for it` with the command `rollway host`

#### Scenario: Three units and no run ever

- **WHEN** three queued units have their turn, no run was ever at work, and `rollway --json plan` is run
- **THEN** its `run` gives `at_work` false, `since_at` null, `with_turn` 3, `started` 0, `merges` 0 and the command in `next`

#### Scenario: A yes beside work that nothing runs

- **WHEN** a member approves a second proposal while nothing runs the first one's unit
- **THEN** the line comes before the sheet that the key is to sign

#### Scenario: A follow after a run that died

- **WHEN** a run died while a unit's agent worked, no resident runs, and `rollway run --follow` is started, and then `rollway host`
- **THEN** the first says since when nothing runs and ends with `Start it: rollway host`, and the second takes the unit to its landing

#### Scenario: A run at work, and a plan with nothing to do

- **WHEN** `rollway plan` is run while a run is at work, and again once the plan holds no work and no run
- **THEN** neither gives such a line, and the JSON's `run` gives `at_work` true and then false, each with an empty `next`

#### Scenario: A drive with the cloud

- **WHEN** `rollway plan` is run on a drive that an account's `host.toml` attaches, with a queued unit whose turn has come
- **THEN** it gives no such line, and the JSON's `run` is null

#### Scenario: Work that a run would not start

- **WHEN** no run is at work, and the store passed over the yes of the one unit that is proposed
- **THEN** the plan gives no such line, and `with_turn` is 0

#### Scenario: The resident runs

- **WHEN** a run died a moment ago with a unit in work, `rollway host` runs, and `rollway plan`, `rollway status`, `rollway proposals` and `rollway --json plan` are run
- **THEN** none says that nothing runs or gives `rollway host` to start it, and the JSON's `run` gives an empty `next`

### Requirement: Work waits for a run where a run would take it further

A queued unit whose turn has come SHALL count as a unit that waits for a run, and so SHALL a started unit. A bolt SHALL count where its units have ended and its merge lacks no approval.

#### Scenario: A bolt whose units have landed

- **WHEN** the one unit of a bolt with the policy `auto` has landed, no run is at work, and `rollway plan` is run
- **THEN** the first of what waits for the person says that 1 bolt waits for a run

### Requirement: The plan says first how much is done, at work and to come

The text of `rollway plan` SHALL begin with `Your plan` and, at the right edge, how many units are done, at work, to come and came back, each number of 0 left out. A merged unit is done, a started one at work, and a queued one to come. A dropped unit SHALL count nowhere. Where no unit is at work, came back or is to come, no bolt whose units have merged is still to land, and nothing waits for the person, the plan SHALL say that nothing is left to do.

#### Scenario: The counts

- **WHEN** a plan with four merged units, two started, six queued and one dropped is printed
- **THEN** its first line is `Your plan` with `4 done, 2 at work, 6 to come` at the right edge

#### Scenario: A plan with no work left

- **WHEN** a plan whose units have all merged, with no proposal that waits, is printed
- **THEN** its first line gives how many are done and no other number, and it says that nothing is left to do

### Requirement: The plan gives next what waits for the person

After its counts, the plan's text SHALL give how many things wait for the person, and each on one line in the person's words with the one command that answers it: that nothing runs the work, each waiting proposal, each manual bolt that lacks its approval, each question of an agent, each merge that came back and that no agent mends, each unit and each bolt that came back, and each unit that its bolt landed without, in this order. Where nothing waits, it SHALL give none.

#### Scenario: A question and a merge that came back

- **WHEN** the agent of a started unit asks a question, the merge of another bolt came back, and the plan is printed
- **THEN** the lines after the counts say that 2 wait, and give each with one command, before the first repository

#### Scenario: Nothing waits

- **WHEN** a plan with one started unit whose agent asks nothing is printed while a run is at work
- **THEN** the first repository follows the counts

### Requirement: What waits is answered by the command beside it

The command of what waits SHALL be `rollway approve` for a proposal, with the start of its id only where several wait, `rollway approve --bolt <name>` for a manual bolt, `rollway host` where nothing runs, `rollway status` for a unit or a bolt that came back, and else `rollway show <name>` of the unit, or of the bolt's first unit, which gives the words whole with the command that answers them. Each but `rollway host` SHALL name the drive that `--drive` gave, and each SHALL run as it stands.

#### Scenario: One proposal, then two

- **WHEN** the plan is printed while one proposal waits, and again while two do
- **THEN** the first gives `rollway approve`, and the second gives each proposal with a start of its id that names it alone

#### Scenario: A name that two repositories have

- **WHEN** the agents of two started units with one name in two repositories each ask a question
- **THEN** the command of each names its own unit, and neither is refused as a name of several

### Requirement: The plan gives each repository's units by title, one line for each

After what waits, the plan's text SHALL give each repository with a unit that is not dropped, by its name with no owner, or with its owner where two repositories share the name, and at the right edge how many of its units are done. Under it, each started and queued unit SHALL have one line: its state's mark, its title, and at the right edge where it stands. The title is that of a proposal's sheet. Under 70 columns the right part stands below the title.

#### Scenario: A repository with a unit in each state

- **WHEN** a repository with one unit that asks, one at work, two queued and two merged is printed at 80 columns
- **THEN** its line gives `2 done`, and under it are four lines, each with its mark, its title and where it stands, and none names a unit by its name

#### Scenario: Two repositories with one name

- **WHEN** a plan holds units of `example/kit` and of `sample/kit`
- **THEN** each is headed with its owner, and a third repository of another name without

### Requirement: A unit's line says where it stands or what it waits for

A started unit's line SHALL say `held`, by whom, since when and until what, where somebody holds it, `asks you`, or `asks` and the role, where its agent asks, `checks run` where the merge queue tests it, and else `at work`. A queued unit's SHALL say `after its bolt` where its bolt came back, `after` and the title of the first unmerged unit that it waits for, with how many more, `next` where its turn has come, and else `later` (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`).

#### Scenario: Queued units

- **WHEN** a plan holds a queued unit whose turn has come, one that waits for it, one that waits for both, and one in a bolt that came back
- **THEN** they say `next`, `after` with the first's title, `after` with the first's title and `and 1 more`, and `after its bolt`

### Requirement: A unit that waits for planning reads so wherever the plan is shown

A queued unit SHALL say `waits for planning: a rule of it changed`, where it waits for planning, tried before or not. `rollway plan`, `rollway status`, `rollway show`, `rollway retry`, `rollway run` and a follow SHALL each say so. No command SHALL count the unit among what waits for a run or among what a yes starts, nor name a command that tries it again.

#### Scenario: A unit that waits for planning

- **WHEN** a unit whose ended try had an amendment is tried again, and planning has not answered
- **THEN** `rollway plan` gives its line as `waits for planning: a rule of it changed`, `rollway status` and `rollway show` say so too, and none says that a run would start it

#### Scenario: A unit that never started

- **WHEN** a newer version of a queued unit's rule is accepted, and planning has not answered
- **THEN** `rollway plan`, `rollway status` and `rollway show` give the unit so, and no count of what waits for a run holds it

### Requirement: A unit that waits for planning gives the command that lets it go on

Where a unit waits for planning, each place that says so SHALL give the whole `rollway ask` of the rules that it waits for, or the command that reads the proposal which waits in its repository first. On a drive with the cloud, where a run starts by itself for a rule of an intent in progress, the words SHALL say that the ask is for a rule with none.

#### Scenario: A drive with no cloud

- **WHEN** `rollway plan` gives a unit that waits for planning, and no proposal waits in its repository
- **THEN** `rollway ask <repository> <rule>` stands under the unit's line, with the name of the rule that changed

### Requirement: The command of a unit that waits for planning is one that is taken

The ask of a unit that waits for planning SHALL name the rules in force, and none whose place another took. Where Boom gives no rule that stands for the repository in the place of one of them, the line SHALL say so and give the `rollway drop --unit` of the unit instead. Where Boom does not say which rules stand there, the line SHALL give the ask.

#### Scenario: A rule that another superseded

- **WHEN** another rule superseded the one that the unit's ended try was amended to
- **THEN** the ask names the superseding rule alone, and is taken

#### Scenario: A rule that no longer stands for the repository

- **WHEN** no rule stands for the unit's repository in the place of the one that changed
- **THEN** the line says so and gives `rollway drop --unit <name>`, which is taken, and no ask

### Requirement: The JSON of a unit says whether it waits for planning

The JSON of a unit in `rollway plan`, in `rollway show` and among the queued ones of `rollway status` SHALL give it as `waits_for_planning`, true or false.

#### Scenario: A queued unit that has its turn

- **WHEN** `rollway --json plan` gives a queued unit that no try ended
- **THEN** the unit has `waits_for_planning` as false

### Requirement: A unit that failed has the mark of a failure

A started unit that the merge queue sent back, and whose place waits for the person, SHALL have the mark of a failure and say `came back`. So SHALL a unit whose launch ended without its work, which the counts SHALL give as come back.

#### Scenario: Two units that failed

- **WHEN** a plan holds a started unit that the merge queue sent back and that flume waits on the person for, and a unit whose place was dropped
- **THEN** each has the mark of a failure and says `came back`, and the first waits with `rollway show` and the second with `rollway status`

### Requirement: A bolt whose units have merged has a line until it lands

An open bolt that holds a merged unit and no queued or started one SHALL have a line under its repository by its goal, with the mark of its state. It SHALL say `needs approval` where it lacks an approval that its policy needs, `came back` where the merge queue sent it back or its launch ended without its work, `checks run` where its merge is under test, and else `goes to main next`. The counts of units SHALL not count it.

#### Scenario: Three bolts that have ended

- **WHEN** three bolts whose units have merged are printed, one manual with no approval, one under test and one that came back
- **THEN** each has one line by its goal, with `needs approval`, `checks run` and `came back`

### Requirement: A bolt of which flume is slow says that it is on its way

Where flume gives no answer in time on the merge of a bolt whose units have merged, nothing in Rollway's store says that the bolt waits for the person, and no run recorded a wait of it, its line SHALL say `on its way to main` with the mark of work.

#### Scenario: A slow flume and an ended bolt

- **WHEN** flume gives no answer in time for the place of a bolt whose units have merged and that needs no approval, and `rollway plan` is run
- **THEN** the bolt's line says `on its way to main`, and nothing of it waits for the person

### Requirement: A bolt that an agent mends says so

Where a fix of an ended bolt is at work, the bolt's line SHALL say `came back, and an agent mends it` with the mark of work, and the plan SHALL not give the merge among what waits for the person. Where the fix's agent asks the person a question, the line SHALL say `asks you` instead, and the question waits.

#### Scenario: A merge that an agent mends

- **WHEN** the merge queue sent a bolt back, a fix of it is at work, and the plan is printed before and after the fix's agent asks a question
- **THEN** the bolt's line says first `came back, and an agent mends it`, and nothing of it waits for the person, and then `asks you`, and its question waits

### Requirement: A fix that stopped asks no question

Where a fix's agent waits for the person and asks no question, the bolt's line SHALL read by flume's word for it, or else `does not go on`, and the plan SHALL say that an agent does not go on, also by what was last known. `rollway show` SHALL say of such an agent, a unit's or a fix's, that it does not go on (`a-decision-reads-as-a-question@f71624c61f1f`).

#### Scenario: A fix whose agent was stopped

- **WHEN** a run recorded that the agent of a bolt's fix was stopped, flume gives no answer in time, and `rollway plan` and `rollway show` of the bolt's unit are run
- **THEN** the bolt's line says `does not go on` with since when it is known, `rollway show` says that the agent of a fix does not go on, and neither says that an agent asks

### Requirement: The units under a repository stand by what they need

Under a repository, the lines SHALL stand in this order: what waits for the person or failed, what is at work, what has its turn, and what comes later. Within each, the bolts stand in the order of the repository's line, then the units with no bolt.

#### Scenario: A question in the second bolt

- **WHEN** the first bolt of a line holds a started unit, and the second one whose agent asks a question
- **THEN** the second bolt's unit stands above the first's

### Requirement: The done units are listed with --done

`rollway plan --done` SHALL give the plan's first line, then each repository that has a done unit with each one by its title, in the order in which they merged, with `on` and the branch where its bolt has landed, `in its bolt` where its bolt is open, and `landed` where it has no bolt. The plan without `--done` SHALL end with that command where a unit is done, beside `rollway show <name>` where a unit is left. With `--json`, `--done` SHALL change nothing.

#### Scenario: Done units

- **WHEN** a plan with a merged unit of a bolt that landed on `main`, one of an open bolt, one with no bolt and a queued unit is printed with `--done`
- **THEN** the three have a line each, with `on main`, `in its bolt` and `landed`, and the queued unit has none

#### Scenario: The same JSON

- **WHEN** `rollway --json plan` and `rollway --json plan --done` are run on one plan
- **THEN** both print the same value

### Requirement: The plan's text names no id and no stage

The plan's text SHALL hold no id, no commit, no event's name and no name of a kind's stage, but for the start of an id or a commit in a command that cannot run without it. It SHALL say `unit` and never `piece`, and SHALL hold the words `for you` only in the plain word of the state that waits.

#### Scenario: A unit at a stage

- **WHEN** a plan is printed whose started unit works at the stage `propose` and has an id, a name and a claim
- **THEN** the text gives its title and `at work`, and neither the stage, the id nor the claim

### Requirement: A unit is shown by its title too

Where the word that `rollway show` is given names no proposal and no unit by its id, its name or a start of its id, it SHALL take the unit whose title it is, else the one whose title starts with it, whatever the letters' case, a unit in work before one that ended. Where several match, it SHALL refuse the command naming each by its name and its repository.

#### Scenario: A title from the plan

- **WHEN** `rollway show` is given the title of a queued unit in small letters, and then its first two words, which no other title starts with
- **THEN** both give the unit

### Requirement: A unit's text gives its bolt whole

The text of `rollway show` given a unit SHALL give of its bolt its policy, its newest approval with each approver, and its owner with where the owner came from, or that Rollway recorded none. Of a unit with no bolt it SHALL say that Rollway records no owner. The JSON SHALL keep its form.

#### Scenario: A unit of a manual bolt

- **WHEN** `rollway show` is given a unit of a manual bolt that `member-7f3a` approved and that member A owns by an intent
- **THEN** the text gives `manual`, the approval's short commit with `member-7f3a`, and A as the owner of that intent

### Requirement: A unit's text gives what waits for the person on it

On a drive with no cloud, the text of `rollway show` given a unit SHALL ask flume where the unit stands, or where its bolt's merge stands once its units have ended. It SHALL give the question of its agent or of a fix's agent, or the merge queue's words, whole, with the whole command that answers them. Where flume gives no answer in time, it SHALL say once `Flume is slow to answer; the work goes on`.

#### Scenario: A question whole

- **WHEN** the agent of a started unit asks which color to take, and `rollway show` is given the unit
- **THEN** the text gives the question and the `flume retry` that answers it, which reads as one command when its lines are joined

#### Scenario: A merge that came back

- **WHEN** the merge queue failed the merge of a bolt, and `rollway show` is given a unit of it
- **THEN** the text gives the merge queue's words and the `flume retry` that asks again

### Requirement: The line that nothing runs has no color of its own

The line that says that nothing runs the drive's work SHALL be in the look's bold, with its command as the look gives a command. It SHALL begin with `Nothing runs on this drive` with a terminal and without one.

#### Scenario: The proposals into a pipe

- **WHEN** `rollway proposals` prints to a pipe on a drive whose work nothing runs
- **THEN** its first word is `Nothing`, and it holds no code of a color

### Requirement: A hold is no question

Where flume gives a hold on the move that a unit's place, a bolt's merge or its fix waits for, `rollway plan`, `rollway show` and a run SHALL say `held, by <who>, since <when>, until <what>`, with its reason (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`). None SHALL count it among what waits for the person, or give a command as its answer. Where flume does not give by whom, they SHALL say so, and leave out what else it does not give.

#### Scenario: One on hold beside one that asks

- **WHEN** a plan holds one started unit whose stage the role `example/planner` holds back with a reason, and one whose agent asks a question, and the plan is printed
- **THEN** one thing waits for the person, and not two; the first unit reads `held, by example/planner`, with since when and `until it is started`, and the reason under it; and the second reads `asks you`

#### Scenario: A question that is held

- **WHEN** a unit's agent asked a question, and the role `example/planner` put a hold with a reason on it
- **THEN** the unit reads `held, by example/planner`, with since when and `until its question is answered`, and is not counted among what waits for the person

#### Scenario: A hold on a later move

- **WHEN** a unit's submission is on hold, and its agent asks a question that no hold covers
- **THEN** the unit reads `asks you`, and is counted among what waits for the person

#### Scenario: A hold with no name and no reason

- **WHEN** flume gives of a hold on a submission neither who put it, nor since when, nor why
- **THEN** the unit reads `held, flume does not say by whom, until it is sent to the merge queue`

#### Scenario: One unit on hold, whole

- **WHEN** `rollway show` is given a unit whose hold has a reason of five lines and covers a question
- **THEN** the text gives the hold, the whole reason, the question as what it waited for before the hold, and no command that answers it

### Requirement: A question to an agent does not wait for the person

Where flume says that an agent addressed its question to a role, Rollway SHALL say of the unit `asks <role>`, in `rollway plan`, `rollway show` and a run, with the mark of what comes next, and SHALL NOT count it among what waits for the person (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`). `rollway show` SHALL still give the question and the command that answers it, as SHALL the JSON of each. A question that names nobody SHALL wait for the person.

#### Scenario: One question to a role beside one to nobody

- **WHEN** the agent of one started unit asks the role `design` a question, the agent of another asks one that names nobody, and the plan is printed
- **THEN** one thing waits for the person, and not two; the first unit reads `asks design`, and the second `asks you`

#### Scenario: The question whole

- **WHEN** `rollway show` is given the first of these units
- **THEN** the text says that its agent asks design, and gives the question and the `flume retry` that answers it

### Requirement: rollway status gives first what waits for a person

`rollway status` SHALL give first each unit that came back, with how its launch ended, the words of that end, and the two commands that answer it, `rollway retry` and `rollway drop --unit`. On a drive with no cloud it SHALL give, after each bolt that came back, each bolt whose merge failed, with the command that tries it again and `rollway drop --bolt`. It SHALL then give each unit that runs, and each that is queued with what it waits for, in the order in which they start.

#### Scenario: A unit that came back

- **WHEN** a unit's place was dropped, a second unit waits for it, and `rollway status` is run
- **THEN** its first line names the unit, that its place was dropped, and both commands, and the second unit stands after it as queued

### Requirement: The line of a unit that came back names the amendment of its ended try

Where an ended try of a unit that came back had an amendment that planning has not answered for, the unit's line in `rollway status` SHALL name it, with the versions that it put the work on, and say that a new try waits for planning.

#### Scenario: A unit that came back from a try with an amendment

- **WHEN** a unit came back whose try had an amendment, and nobody has tried it again
- **THEN** its line names the amendment beside `rollway retry` and `rollway drop --unit`

### Requirement: rollway status names work as its commands do

`rollway status` SHALL give each unit by its name, and each bolt as `bolt/` and its name, where it came back and where other work waits for it.

#### Scenario: A bolt that came back and its units

- **WHEN** the bolt `the-bolt` came back with two queued units, and `rollway status` is run
- **THEN** its first line names `bolt/the-bolt`, and each unit's line says that it waits for `bolt/the-bolt`

### Requirement: rollway status gives each bolt that came back

After the units that came back, `rollway status` SHALL give each bolt that the store holds as back, on a drive with the cloud and with none, with how its launch ended, the words of that end, `rollway retry --bolt` and `rollway drop --bolt`, and where no lock records the bolt's kind the command that locks it first. Each queued unit of such a bolt SHALL wait for the bolt first.

#### Scenario: A bolt that came back

- **WHEN** the store holds the refused end of a bolt's launch, and `rollway status` is run
- **THEN** it names the bolt with the words of the refusal and both commands, and each queued unit of the bolt as waiting for the bolt

#### Scenario: A bolt whose place was dropped on a drive with no cloud

- **WHEN** a pass recorded that a bolt's place was dropped, and `rollway status` is run while flume does not run
- **THEN** it gives the bolt in one line, that its place was dropped, and both commands

### Requirement: Words that hold a secret are refused by their place

Each command that takes words to keep, the notes of an answer, the words of `rollway start` and those of `rollway retry`, SHALL refuse words that hold what looks like a key or a password, by the look of the rules' module, before anything else, with no key asked and nothing written.

#### Scenario: A retry whose words hold a secret

- **WHEN** an agent with a place runs `rollway retry` on a unit that came back, with `--words` that hold a made-up token
- **THEN** it is refused naming `/words` and line 1, and the store holds the events that it held before

### Requirement: The refusal for a secret names its place and no part of it

The refusal of words or a draft that hold a secret SHALL say "This looks like a key or a password, so it isn't kept. Take it out and send again.", and in text the field, the line and the form too. With `--json` its error SHALL be of kind `invalid_input` and have `secret` as the module's `made_act` gives it. No part of the value SHALL stand in either (`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: Notes that hold a token

- **WHEN** notes with a made-up token on their first line are refused, once in text and once with `--json`
- **THEN** the text names `/notes`, line 1 and the form, and the JSON's `secret` holds `field`, `line`, `from`, `to` and `form`

### Requirement: rollway retry tries a unit again

`rollway retry` SHALL ask for a unit that came back to be tried again, with the words of `--words` for its next try. It SHALL need no signature, and SHALL name who asks: the member for whom the drive's ledger holds the key that timber names, or an agent's place. A key of no member and an agent with no place's id SHALL be refused. It SHALL start no run: on a drive with no cloud the resident does, and the answer SHALL say what an approval's does.

#### Scenario: An agent tries a unit again

- **WHEN** an agent with a place runs `rollway retry` on a unit that came back
- **THEN** the store gains `v1.WorkRetryRequested` with that place and no member, and the unit is queued

#### Scenario: A key of no member

- **WHEN** a person runs `rollway retry`, and the drive's ledger holds the key that timber names for no member
- **THEN** the retry is refused, naming the key's fingerprint and `--place`, and the unit stays as it came back

### Requirement: rollway retry tries a bolt again

`rollway retry --bolt` SHALL ask for a bolt that came back to be tried again, as a member alone.

#### Scenario: An agent asks for a bolt

- **WHEN** an agent with a place runs `rollway retry --bolt` on a bolt that came back
- **THEN** the retry is refused, since only a member tries a bolt again, and the store gains no event

### Requirement: rollway drop takes work out of the plan

`rollway drop --unit` and `rollway drop --bolt` SHALL drop work of the plan that is queued or came back, and a unit whose launch flume never confirmed, signed by the member's own key. Before the key signs, the command SHALL name each unit that goes with the work, and each bolt that the drop ends. The rules SHALL judge the drop before the key is asked. It SHALL start no run: on a drive with no cloud the resident does, and the answer SHALL say what an approval's does.

#### Scenario: A drop with a unit that waits

- **WHEN** a member drops a unit that came back, and a queued unit waits for it
- **THEN** the words before the signature name the queued unit, and the store gains one `v1.WorkRemoved` that names it

### Requirement: The answer of a drop names each bolt that closed with it

The answer of `rollway drop --unit` and `rollway drop --bolt` SHALL name each bolt that closed with the work, since the drop left nothing of it. Its JSON SHALL hold them as `closed_bolts`, each with its id, repository and name.

#### Scenario: A drop that leaves nothing of another bolt

- **WHEN** a member drops a bolt, and the one unit of another bolt goes with it
- **THEN** the words before the signature and the answer say `Your drop closes bolt <name> of <repository>: nothing of it is left.` of the other bolt

### Requirement: A dropped bolt's place is given up by its command

Where the merge of the bolt is asked for, the drop SHALL first take the ask back, as the spec `unit-runs` says. Where the dropped bolt, or one that closed with the drop, had started and the place that its launch made still stands, the answer of the drop SHALL give the `flume drop` that gives it up. On a drive with the cloud, `rollway drop --bolt` of a bolt that did not come back SHALL be refused, as the broker launches its bolts.

#### Scenario: A bolt with a place

- **WHEN** a member drops a bolt whose place flume still holds
- **THEN** the answer names the units that went with it and the `flume drop` of its place

### Requirement: A drop names only the place of the bolt's own launch

The answer of `rollway drop --bolt` SHALL name no place that another launch than the bolt's made. Where flume does not say whether the bolt's place stands, the answer SHALL give the `flume drop` with flume's words.

#### Scenario: A place of the bolt's name that is not the bolt's

- **WHEN** a member drops a bolt that has not started, and flume holds a place of the bolt's name that another launch made
- **THEN** the answer names no `flume drop`

### Requirement: rollway status names each amendment that is not taken

On a drive with no cloud, `rollway status` SHALL give, after what is queued, each amendment that no place took, judged as a pass judges it, and SHALL hand none over. Its JSON SHALL hold them as `amendments`, each with its unit's repository and name, its launch, its id, `answer` as `due`, `waits` or `refused`, its `reason` and its words. The `reason` of a refusal SHALL be the published one: `landed`, `ended`, `follows`, `claims` or `made_by`; else null.

#### Scenario: One refused for each reason

- **WHEN** the store holds an amendment that fails each of the five checks and one that Flume holds, and `rollway status --json` is run
- **THEN** `amendments` holds the five, each `reason` is its word of the published answer, and the one that Flume holds is not named

#### Scenario: One that the next pass hands over

- **WHEN** a good amendment and one whose accept is not read stand for two units, and `rollway status --json` is run
- **THEN** the first is `due` and the second `waits`, each `reason` is null, and Flume is asked to keep nothing

#### Scenario: A place that Flume removed

- **WHEN** an amendment came to work that had landed, Flume then removed the place, and `rollway status --json` is run
- **THEN** the amendment is `refused` with `landed`

### Requirement: rollway status asks Flume to keep nothing

`rollway status` SHALL NOT ask Flume to keep an amendment. So it SHALL give one that Flume would not keep as `due`, since Flume says so only when it is asked to keep it.

#### Scenario: One that Flume would not keep

- **WHEN** a pass had the answer `not_kept` for an amendment, and `rollway status --json` is run
- **THEN** the amendment is `due`, and Flume is asked to keep nothing

### Requirement: rollway status judges no amendment where the cloud does

On a drive with the cloud, whose broker answers each amendment, `rollway status` SHALL give `amendments` as null and SHALL ask Boom and Flume for nothing of one. On a drive whose store holds no amendment it SHALL give an empty list, and SHALL ask Boom and Flume for nothing of one either.

#### Scenario: A drive with the cloud and one with no amendment

- **WHEN** `rollway status --json` runs on an attached drive that holds an amendment, and on a drive with no cloud that holds none
- **THEN** the first gives `amendments` as null and the second as an empty list, and neither reads Boom's log

### Requirement: A computer's drives are those that its host.toml files list

A command SHALL take its drive from the drives that the computer's own `host.toml` and each account's list: `flume/host.toml` and `flume/accounts/<account id>/host.toml` under `$XDG_CONFIG_HOME`, else under `~/.config`. A drive that none of them lists SHALL refuse the command, naming the drive and each drive that they list, before a store is opened. The same SHALL hold for the drive that a planning run's brief names.

#### Scenario: A drive that no file lists

- **WHEN** a command is given `--drive wrok`, and the files list the drive `d1` named `work` and the drive `d2`
- **THEN** it is refused with an error of kind `not_found` that names `wrok`, `work (d1)` and `d2`, and no store is made

#### Scenario: The drive local on a computer that does not list it

- **WHEN** a command runs with `ROLLWAY_DRIVE` set to `local`, and the files list the drive `d1` alone
- **THEN** it is refused naming `local` and `ROLLWAY_DRIVE`, and no store is opened

#### Scenario: A brief of a drive that no file lists

- **WHEN** a planning run's step is given a brief of the drive `d9`, which no file lists
- **THEN** it is refused naming `d9`, and no store is made

### Requirement: The repository of a folder is the one that its origin names

The repository of a command's folder SHALL be the path of the address of git's remote `origin` there, `<owner>/<name>`, without `.git`, in any case of its letters. A folder of no git repository, with no `origin`, or whose `origin` names no host or has a path of other than two parts, SHALL be of no repository. Where git doesn't run or fails in another way, the command SHALL be refused with git's words, saying to name the drive. A command that names a drive SHALL ask git nothing.

#### Scenario: Three forms of an address

- **WHEN** the `origin` of a folder is `git@github.com:Example/Crew.git`, `https://github.com/example/crew` or `ssh://git@github.com/example/crew.git`, and the drive `d1` keeps `example/crew`
- **THEN** a command that names no drive reaches `d1` in each

#### Scenario: An address that names no repository of a host

- **WHEN** the `origin` of a folder is `/srv/git/example/crew.git` or `https://git.example.org/group/example/crew.git`, the drive `d1` keeps `example/crew`, and the default drive is `d2`
- **THEN** a command that names no drive reaches `d2` in each

#### Scenario: A folder that git will not read

- **WHEN** a command that names no drive runs in a folder where git fails because another user owns it
- **THEN** it is refused with git's words and `--drive`, and no store is opened

### Requirement: A refusal for want of a drive says what to write

Where no file lists the named drive, or no drive is named and no default stands, the refusal SHALL name the computer's own `host.toml` by its path and give the lines to write there, whole and with no placeholder. Once they are written there, the same command SHALL take a drive. Where no file lists a drive and none was named, the lines SHALL list the drive `local`, with the folder's repository where there is one, and make it the default.

#### Scenario: A computer with no list

- **WHEN** a command that names no drive runs in a clone of `example/crew` on a computer with no `host.toml`
- **THEN** the refusal names the path of `flume/host.toml` and gives its format, `default_drive = "local"`, and a drive `local` that keeps `example/crew`

#### Scenario: Drives listed, and no default

- **WHEN** a command that names no drive runs in a folder of no repository, and an account's file lists the drives `d1` and `d2` with no `host.toml` of the computer's own
- **THEN** the refusal names both drives, and gives the file's format and `default_drive = "d1"`, saying that any of them can stand there

#### Scenario: The lines written as the refusal gives them

- **WHEN** the lines of any refusal that gives some are written where it says, and the same command runs again
- **THEN** it takes a drive

### Requirement: A choice of drive that the files leave open is refused

A command that names no drive SHALL be refused where two listed drives keep its repository, and a command that names a drive by a name SHALL be refused where two listed drives have it, each with an error of kind `ambiguous` that names both by their ids. Where a `host.toml` does not read and no file that reads gives the drive, the command SHALL be refused naming that file and why.

#### Scenario: Two drives keep one repository

- **WHEN** a command that names no drive runs in a clone of a repository that the drives `d1` and `d2` both keep
- **THEN** it is refused naming the repository, `d1` and `d2`, and no store is opened

#### Scenario: A file that does not read

- **WHEN** an account's `host.toml` is not TOML, another file lists `d1`, and a command is given `--drive d1` and then `--drive d3`
- **THEN** the first reaches `d1`, and the second is refused naming the file that does not read

### Requirement: A printed command names its drive unless the folder gives it

Each command of Rollway's that a command prints to run next, also inside the words of a refusal, SHALL name the drive by its id with `--drive`, except where the command took its drive from its folder's repository or from the computer's default, which the next command takes too. No drive's id SHALL be an exception. A planning run's step SHALL name the drive of its brief so.

#### Scenario: The drive local by its name

- **WHEN** a command given `--drive local`, or run with `ROLLWAY_DRIVE` set to `local`, prints a command to run next
- **THEN** the printed command ends with `--drive local`

#### Scenario: A drive that the folder gives

- **WHEN** a command that names no drive takes the drive `d1` from its folder's repository, and prints a command to run next
- **THEN** the printed command names no drive

#### Scenario: No proposal waits on a named drive

- **WHEN** `rollway --drive d1 approve` is run, and no proposal waits on `d1`
- **THEN** the refusal says that `rollway ask --drive d1` asks for one

#### Scenario: An answer passed over on a named drive

- **WHEN** a member approves a proposal with `--drive d1`, and a change of the proposal reaches the cloud before the answer does
- **THEN** the refusal says to see how things stand with `rollway show --drive d1`

#### Scenario: An act that cannot be judged on a named drive

- **WHEN** the store of `d1` holds a yes that cannot be judged, and a command that writes is given `--drive d1`, or a planning run's step is given a brief of `d1`
- **THEN** the refusal says that `rollway plan --drive d1` shows the plan meanwhile

### Requirement: A unit whose versions in force Boom does not give reads so

A queued unit whose start only `rule-not-known` refuses SHALL say `waits for Boom: it does not say whether a rule of it changed`, wherever a unit that waits for planning says so. `rollway status`, `rollway show` and `rollway run` SHALL add Boom's words. The command SHALL still show the rest of the plan and exit as it does with Boom there. No command SHALL count the unit among what waits for a run or among what a yes starts.

#### Scenario: The plan with Boom away

- **WHEN** `rollway plan` is run, Boom does not run, and the plan has a queued unit with a rule and one that waits for it
- **THEN** it exits 0, the first line says that the unit waits for Boom, and the second says after which unit it comes

#### Scenario: The refused start

- **WHEN** the rules refuse a start under `rule-not-known`, with `--json` and no `--drive`
- **THEN** `next` is `rollway status` alone

### Requirement: The JSON of a unit says why its versions in force are not known

The JSON of a unit that gives `waits_for_planning` SHALL give `rules_unread` too: the words of why Boom did not give a version in force, for a queued unit that names one such rule, and else null. Such a unit SHALL have `waits_for_planning` as true only where another rule or an amendment has it wait.

#### Scenario: A unit with Boom away and with Boom there

- **WHEN** `rollway --json plan` gives a queued unit with a rule, once with Boom away and once with Boom there and the rule unchanged
- **THEN** `rules_unread` holds Boom's words the first time and is null the second, and `waits_for_planning` is false both times

### Requirement: What a yes starts counts only units on rules in force

A command that says what a yes, an approval or a start brings SHALL read the versions in force for the units of the plan and for those that the yes would queue.

#### Scenario: A yes to a unit on a replaced version

- **WHEN** a member is asked for their key on a proposal of two units, one of which names a replaced version
- **THEN** the words say that the yes starts the other alone

### Requirement: A bolt's drop names the launch that the plan holds

The drop of a bolt SHALL name the launch that brought the bolt back, else the one that its start names, else none, as the plan holds it, and SHALL ask flume for no launch to learn it. Where the plan holds an ask for the bolt's merge and no start of the bolt, the drop SHALL be refused before anything is dropped, with the `rollway run` that writes the start.

#### Scenario: A drop of a bolt that has started

- **WHEN** a member drops a bolt whose start the plan holds and none of whose units runs
- **THEN** the store gains one `v1.WorkRemoved` that names the launch of that start

#### Scenario: A drop of a bolt that never started

- **WHEN** a member drops a bolt that no pass has started, beside a place of the bolt's name that somebody launched by hand
- **THEN** the `v1.WorkRemoved` names no launch

#### Scenario: A drop of a bolt from before its start was written

- **WHEN** a member drops a bolt whose merge an older Rollway asked for, and the plan holds no start of the bolt
- **THEN** nothing is dropped, and the refusal names `rollway run`, after which the same drop takes the ask back

### Requirement: A drop of a started unit reads flume's launches once

On a drive with no cloud, `rollway drop --unit` of a started unit SHALL read flume's launches once, and SHALL look there for the id that the unit's start names, before any key is asked. It SHALL NOT ask flume for the launch, since that could start the work. On a drive with the cloud it SHALL ask flume nothing, and the rules SHALL refuse the drop of a started unit (`a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`).

#### Scenario: One read and no launch

- **WHEN** a member drops a started unit whose launch flume's store does not hold
- **THEN** flume was asked once for its launches, and for no launch

#### Scenario: A place by hand of the unit's name

- **WHEN** a member drops a started unit, and flume's store holds only a launch by hand with the unit's repository, kind and name
- **THEN** the unit is dropped, and the answer names no place

#### Scenario: A started unit on a drive with the cloud

- **WHEN** a member drops a started unit on a drive with the cloud
- **THEN** the rules refuse it, no key is asked, and flume was asked nothing

### Requirement: A started unit that flume holds is not dropped

Where flume's store holds the launch of the started unit, the drop SHALL be refused, with nothing written and no key asked. While the launch's place is live, the refusal SHALL give the `flume drop` that ends the place first. Where the place has ended, it SHALL give the `rollway run` that records the end (`a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677`).

#### Scenario: A live place

- **WHEN** a member drops a started unit whose place flume holds
- **THEN** the refusal says that the unit is started and gives `flume drop` with the place and its repository, the store gains no event, and no key signed

#### Scenario: A place that ended

- **WHEN** a member drops a started unit whose place has landed, and no pass has recorded that yet
- **THEN** the refusal gives `rollway run` and no `flume drop`, and the store gains no event

### Requirement: One drop takes back a launch that flume never confirmed

Where flume gives no answer to that read, or holds no such launch, one write SHALL hold the end of the launch, `v1.WorkAttemptFinished` with the outcome `canceled` and no `seq`, and then the member's signed `v1.WorkRemoved` with each queued unit that waits for the unit. The end's words SHALL say that flume never confirmed the launch, and why. The key SHALL be asked once (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@fcbe02b90112`).

#### Scenario: A flume that gives no answer

- **WHEN** flume does not run at a unit's launch, and a member drops the unit while flume does not run
- **THEN** one key signed once, the store gained the two events in one write, and the unit is dropped

#### Scenario: A flume that holds no such launch

- **WHEN** a member drops a started unit, and flume answers with a store that lacks the launch
- **THEN** the unit is dropped, and the words of the end say that flume's store holds no such launch

#### Scenario: A unit that waits for one that hangs

- **WHEN** a member drops a started unit whose launch flume never confirmed, and a queued unit waits for it
- **THEN** the words before the signature say that the launch is taken back and name the queued unit, and both units are dropped

#### Scenario: A key that does not sign

- **WHEN** the member's key does not sign the drop
- **THEN** the store gains neither event, and the unit is still started

### Requirement: Work that a run takes up again does not wait for the person

While a follow is at work on the drive, `rollway plan`, `rollway show` and `rollway status` SHALL count no place whose question has `cut_off_by` among what waits for the person, also before flume took its retry. A unit SHALL read `at work` there, with an empty `asks`. Where the follow has said of that question that it waits, or no follow is at work, it SHALL wait for the person as any stopped work does (`each-wait-names-whom-or-what-it-waits-on@0976537a1238`).

#### Scenario: A cut-off unit beside a run

- **WHEN** a restart cut off a unit's stage, a run is at work that has not asked for the retry yet, and `rollway plan` and `rollway show` of the unit are run
- **THEN** the plan says that nothing waits, the unit reads `at work` with an empty `asks`, and `rollway show` gives no command

#### Scenario: A cut-off unit with no run

- **WHEN** the same is read while no run is at work
- **THEN** the plan says that an agent does not go on, and the unit's `asks` holds the `flume retry` that starts it

#### Scenario: A retry that flume refused

- **WHEN** the run at work has said that the cut-off unit waits, since flume refused its retry twice
- **THEN** the plan counts the unit among what waits for the person

#### Scenario: A cut-off fix of a bolt

- **WHEN** a restart cut off the fix of a bolt that was sent back, a run is at work, and `rollway status` and `rollway plan` are run
- **THEN** neither gives anything of the fix that waits, and the bolt reads `came back, and an agent mends it`

### Requirement: The plan says why the resident starts no run

While the resident runs and no run is at work, where a drive's runs end soon, `rollway plan` SHALL say after its counts since when, why, and when the next start is. Where a `host.toml` does not read, it SHALL say that nothing starts, and which file and why. The line SHALL give no command and SHALL not count among what waits for the person.

#### Scenario: Runs that die at their start

- **WHEN** each run since 3:51 PM died at once with the words `git is not there`, the next start is at 4:01 PM, and `rollway plan` is run
- **THEN** it says `Rollway's run ends at once since 3:51 PM: git is not there. The next try is at 4:01 PM.`

#### Scenario: A file that does not read

- **WHEN** an account's `host.toml` does not read, the resident runs, and `rollway plan` is run on the computer's own drive
- **THEN** it says that Rollway starts nothing until that file reads, with its path and why

### Requirement: The JSON of a run gives the resident

On a drive with no cloud, the `run` of `rollway --json plan`, `status` and `proposals` SHALL give `resident`: null where none runs, and else an object with `since_at`, `why` and `next_at`, each null where the drive's runs do not end soon. `next_at` SHALL be null too where a file that does not read holds the start back.

#### Scenario: With and without a resident

- **WHEN** `rollway --json plan` is run with no resident, with one whose runs go well, and with one whose runs die at their start
- **THEN** `resident` is null, then an object of three nulls, and then one with the two moments in RFC 3339 and the reason

### Requirement: The plan and the status say that a drive is joining a cloud

While a drive joins a cloud, `rollway status` SHALL say as its first line, and `rollway plan` below its first, `This drive is joining a cloud since <time>. What has started goes on, and nothing new starts here.`, with the day where it is not today. Where it is not known whether the drive is joining, they SHALL say that nothing new starts, and why. They SHALL count it as nothing that waits for the person, and give no command for it.

#### Scenario: A drive that joins

- **WHEN** a drive began to join a cloud today, and another yesterday, and `rollway status` and `rollway plan` are run on each
- **THEN** each says so once, with the time for the first, and with the time and the day for the second

#### Scenario: No join

- **WHEN** new work may start in the drive
- **THEN** neither says anything of a join

### Requirement: A unit that waits for a join says so wherever the plan is shown

A queued unit that would have its turn but for its drive's join to a cloud SHALL say `waits for this drive to join a cloud`. `rollway plan`, `rollway status`, `rollway show`, `rollway retry`, `rollway run` and a follow SHALL each say so. A unit that waits for something else as well SHALL say that instead. No command SHALL count such a unit among what waits for a run.

#### Scenario: Three queued units

- **WHEN** a drive is joining a cloud, and of three queued units one waits for nothing else, one waits for the first, and one waits for planning
- **THEN** the first says that it waits for the join, the second `after` with the first's title, and the third that it waits for planning, and no line says that a run would start one

#### Scenario: A unit tried again

- **WHEN** a member runs `rollway retry` on a unit that came back, on a drive that is joining a cloud
- **THEN** the retry is written, and its answer says that the unit waits for this drive to join a cloud

### Requirement: The JSON says whether new work may start

The JSON of `rollway plan` and `rollway status` SHALL hold `new_work`, an object with `starts`, true or false, `joining_since_at`, the time in RFC 3339 in UTC or null, and `why`, why it is not known or null. On a drive with the cloud it SHALL be null. The JSON of a unit in `rollway plan`, in `rollway show` and among the queued ones of `rollway status` SHALL give `waits_for_join`, true or false.

#### Scenario: Each answer

- **WHEN** `rollway --json plan` and `rollway --json status` run on a drive where new work may start, on one that is joining a cloud, on one where it is not known, and on one with the cloud
- **THEN** `new_work` has `starts` true, then false with the time, then false with why, and is null for the last

### Requirement: rollway status gives the next open milestone

`rollway status` SHALL give, as its last line of the plan, the first open milestone of the drive's order by its name, with how many of its targets are left and how many of those are not known, where some are. Where each is met, it SHALL say that the milestone is not yet written as reached. Where no milestone is open, it SHALL give no such line. Its JSON SHALL hold `milestone`, with `milestone`, `name`, `targets`, `left` and `not_known`, or null.

#### Scenario: Two open milestones

- **WHEN** the first milestone was reached, the second has three targets of which one is met and one is not known, a third is open, and `rollway status` is run
- **THEN** one line names the second alone and says `2 of 3 targets left, 1 of them not known`, and the JSON gives `targets` 3, `left` 2 and `not_known` 1

#### Scenario: No open milestone

- **WHEN** a drive has no milestone, and another has a reached one alone, and `rollway status` is run on each
- **THEN** neither names a milestone, and the JSON of each gives `milestone` as null
