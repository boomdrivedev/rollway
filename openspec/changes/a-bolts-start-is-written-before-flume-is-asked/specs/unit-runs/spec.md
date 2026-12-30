# Spec Delta

## ADDED Requirements

### Requirement: A bolt's start is in the plan before its launch is asked for

A pass SHALL write `v1.WorkAttemptStarted` of a bolt at the head of Rollway's store, and SHALL ask flume for the bolt's place only once the store holds that event. Where the store or the rules do not take the start, it SHALL ask flume for nothing of the bolt, and the answer SHALL name the bolt as not started, with why (`a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4`).

#### Scenario: The plan during the launch of a bolt

- **WHEN** another command reads the plan while flume is asked for a bolt's place
- **THEN** the plan holds the bolt as started, by the id that flume is asked with

#### Scenario: A bolt dropped before its start is written

- **WHEN** a member drops a bolt between the pass's read of the plan and the write of the bolt's start
- **THEN** no start is written, flume is asked for nothing of the bolt, and the answer names it as not started, since it was dropped from the plan

#### Scenario: A bolt dropped before flume is asked

- **WHEN** a member drops a bolt between the write of its start and the ask of flume
- **THEN** flume is asked for nothing of the bolt, and the answer names it as not started

### Requirement: The launch of a bolt's try has one id

The id of a bolt's launch SHALL be made from the drive, the bolt and the number of the try, which is one past the bolt's tries that ended. The start SHALL hold the id and the number, and each ask of flume for that try SHALL give the id. The next try SHALL have another (`a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`).

#### Scenario: Two tries of a bolt

- **WHEN** a bolt's place is dropped, a member tries the bolt again, and a pass runs
- **THEN** the first start holds the attempt 1 and the second the attempt 2, each with an id of its own, and flume was asked once by each

### Requirement: A bolt's place is the one that its start's launch made

Rollway SHALL take a place in flume's store as a bolt's only where the bolt's start names the id of the launch that made it, never by a name, a kind, a repository or a time. The bolt's units, the ask for its merge, its close and its return SHALL go by that place alone.

#### Scenario: A place of a bolt's name that a person launched

- **WHEN** a person launched a place of a bolt's repository, kind and name with no id, the pass starts the bolt, and flume refuses its launch and names that place
- **THEN** the bolt came back with flume's words, no unit of it starts, and neither that place nor its end starts, closes or ends the bolt

#### Scenario: A place of an earlier bolt of the same name

- **WHEN** flume's store holds the landed place of an earlier bolt with a new bolt's repository and name
- **THEN** the pass takes nothing from it, writes the new bolt's start, and asks flume by the id that the start names

### Requirement: A pass records that a bolt's branch was made

Once flume's store holds the launch that a bolt's start names, and did not refuse it, a pass SHALL write one `v1.BoltBranchCreated` for that launch, before the launch's end or the bolt's close. It SHALL hold `bolt/<bolt>`, and the number and the time of the launch's record (`a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended@e2c300ed6c28`). Where the store does not take it, the answer SHALL say why, and the next pass SHALL write it.

#### Scenario: A bolt's place that flume's store shows

- **WHEN** a pass starts a bolt, flume's store then holds the launch, and a second pass runs
- **THEN** Rollway's store holds one `v1.BoltBranchCreated`, with the bolt, the start's launch, `bolt/<bolt>`, and the number and the time of that launch in flume's store

#### Scenario: A bolt's launch that made no place

- **WHEN** flume refuses a bolt's launch, in its answer or in its store
- **THEN** no `v1.BoltBranchCreated` is written

#### Scenario: A place that ended before a pass saw it

- **WHEN** a bolt's place was made and then landed or dropped before any pass read its launch
- **THEN** the pass writes the `v1.BoltBranchCreated` first, and the bolt's close or its end after it

#### Scenario: A second try of a bolt

- **WHEN** a bolt whose place was dropped is tried again, and flume's store holds both launches
- **THEN** the store holds one `v1.BoltBranchCreated` for each of the two launches

#### Scenario: A launch whose record does not read

- **WHEN** the record of a bolt's launch in flume's store does not read
- **THEN** none is written, the answer names the bolt as not recorded with why, and the bolt goes on

### Requirement: A bolt's start whose launch flume does not hold is asked for again

A pass SHALL ask flume for the place of each open bolt whose start names a launch that flume's store does not hold, by the same id and from the branch that the start holds, before it starts a unit of the bolt. It SHALL write no second start. Where flume did not run or gave no answer, the bolt SHALL stay started, and the answer SHALL name it as not started, with why.

#### Scenario: A stop between a bolt's start and the ask

- **WHEN** a pass is stopped once the plan holds a bolt's start and before flume is asked, and another pass runs
- **THEN** flume is asked once for the place by the id that the start names, and the plan holds one start of the bolt

#### Scenario: A stop before flume's answer for a bolt

- **WHEN** flume makes a bolt's place, and the pass is stopped before it gets the answer
- **THEN** the next pass finds the launch in flume's store, asks for none, and starts the bolt's first unit

#### Scenario: A flume that did not run at a bolt's launch

- **WHEN** flume does not run at a bolt's launch, and runs at the next pass
- **THEN** no end is written, the first answer names the bolt as not started with why, and the next pass asks by the same id

### Requirement: A bolt comes back where its launch ended with nothing merged

Where flume's store ends the place of a bolt's start as dropped, refused or canceled, or flume refuses the launch in its answer, a pass SHALL write `v1.WorkAttemptFinished` of the bolt once, as it writes a unit's, and the bolt came back. No pass SHALL start the bolt or a unit of it until a member's retry (`a-unit-that-came-back-is-tried-again-or-dropped@1836fc544649`).

#### Scenario: A bolt's place that is dropped

- **WHEN** flume's store ends a bolt's place dropped, and two passes run
- **THEN** the plan holds one end of the bolt's launch, with the outcome `dropped`, that end's time and its number as `seq`, and flume is asked to launch nothing of the bolt

#### Scenario: A bolt's launch that flume refuses

- **WHEN** flume refuses a bolt's launch in its answer
- **THEN** the pass writes one end of it with the outcome `refused`, flume's words and a null `seq`, and goes on to the next bolt

#### Scenario: A bolt whose kind no lock records

- **WHEN** flume refuses a bolt's launch because no lock records its kind, a person locks it and tries the bolt again, and a pass runs
- **THEN** the first answer gives the command that locks the kind, and the pass starts the bolt by the id of its second try

### Requirement: One line says that a bolt came back

The answer of `rollway run`, a follow and the end of a follow SHALL each say in one line that a bolt came back, after the units that did: the words of its end, the command that locks its kind where flume refused it for that, `rollway retry --bolt` and `rollway drop --bolt`. A follow SHALL say it once for each try. The JSON of `rollway run` SHALL hold it in `came_back`. A queued unit of the bolt SHALL be named as waiting for its bolt, where it waits neither for planning nor for Boom.

#### Scenario: A follow over a bolt whose place is dropped

- **WHEN** a follow runs over a bolt whose place is dropped while its unit is queued
- **THEN** the follow says once that the bolt came back since its place was dropped, with both commands, and ends with exit 1, naming the bolt first and the unit as waiting for its bolt

#### Scenario: A unit of the bolt on a replaced rule

- **WHEN** a follow ends over a bolt that came back, with one queued unit on a replaced version of a rule and one that names no rule
- **THEN** the first is named as waiting for planning, with the `rollway ask` of the rule, and the second as waiting for its bolt

### Requirement: A bolt tried again takes up its own branch

The launch of a bolt that is tried again SHALL name the head of the bolt's branch, from the host's clone, else from the end of its last try, where an earlier launch of the bolt made a place. Else it SHALL name none, so that flume refuses a branch that anything else made (`a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended@e2c300ed6c28`).

#### Scenario: A second try with work on the branch

- **WHEN** a unit has landed on a bolt's branch, the bolt's place is dropped, a member tries the bolt again, and the host's clone holds the branch
- **THEN** flume is asked to take up the branch at the head that the clone gives, and the bolt's next unit starts once the place stands

#### Scenario: A branch that the bolt did not make

- **WHEN** a bolt's first launch was refused, since a branch of its name stands, and a member tries it again
- **THEN** the launch names no head to take up

### Requirement: A bolt's launch is never asked for without its id

Where flume does not take the id of a bolt's launch, Rollway SHALL NOT ask for the place with none, since nothing would tell it from another. Where flume refuses the launch for its id, or does not know the option, the bolt SHALL come back with flume's words.

#### Scenario: A flume that takes no id of a bolt's launch

- **WHEN** flume answers a bolt's launch with the error of an option that it does not know, or says that it gives the ids itself
- **THEN** flume was asked by the id alone, and the bolt came back with flume's words

### Requirement: A bolt starts from the default branch that flume names

Rollway SHALL ask flume for the default branch of a bolt's repository before it writes the bolt's start. The start SHALL hold that branch, and the launch SHALL name it as its base. Where flume gives none, it SHALL write no start of the bolt, and the answer SHALL name the bolt and why.

#### Scenario: A bolt in a repository whose default branch has another name

- **WHEN** a pass starts a bolt in a repository whose default branch is `trunk`
- **THEN** the start holds the branch `trunk`, and the launch names it as its base

#### Scenario: A flume that gives no default branch for a bolt

- **WHEN** flume refuses to say how it holds the bolt's repository
- **THEN** no start is written, flume is asked for no launch of the bolt, and the answer names the bolt with flume's words

### Requirement: A bolt from before its start was written goes on

Where the plan holds no start of an open bolt with a unit that was not dropped, a pass SHALL write one, also where each of its units has started or merged. Where flume's store holds a launch by the id that the start names already, the pass SHALL ask flume for no launch, and the bolt SHALL go on in that launch's place.

#### Scenario: A bolt that an older Rollway launched

- **WHEN** flume's store holds the live place of a bolt by the id of its first try, each unit of the bolt has merged, its merge is asked for, and the plan holds no start of it
- **THEN** a pass writes the bolt's one start, asks flume for no launch and for no second merge, and the bolt closes once its place lands

### Requirement: An end that a bolt's plan cannot hold is named

Where the place of a bolt's start ended done, with an outcome that Rollway does not know, landed with no commit, or in a record that does not read, Rollway SHALL write nothing for it. Each pass SHALL name the bolt as not recorded, with why and `rollway drop --bolt`, and SHALL start nothing of the bolt. A follow SHALL end with exit 1 naming it.

#### Scenario: A bolt's landing with no commit

- **WHEN** flume's store holds the landed end of a bolt's place with no commit, and two passes run
- **THEN** the plan gains no event of the bolt, and each answer names it with why and the command that drops it

## MODIFIED Requirements

### Requirement: One pass records, launches and records

`rollway run` without `--follow` SHALL make one pass over its drive and end. It SHALL first record each end of the plan's units and bolts that flume's store holds and the plan does not. It SHALL then write the start of each bolt and then of each unit that is due, each before it asks flume for its launch, and ask for each merge that is due. Where it asked for a launch, it SHALL then record what flume's store holds since its first read.

#### Scenario: A unit launched and recorded in one pass

- **WHEN** a pass runs on a drive with one queued unit whose turn has come, and flume's store holds nothing of it
- **THEN** Rollway's store holds the unit's start, written before flume was asked, and flume is asked once to run the unit

#### Scenario: A merge that brings a unit's turn

- **WHEN** a pass reads the landed end of a started unit, and a queued unit waits for that unit alone
- **THEN** the pass records the merge, and asks flume to run the queued unit

#### Scenario: Nothing to do

- **WHEN** a pass runs on a drive whose plan has no unit whose turn has come, and flume's store holds nothing past the position
- **THEN** flume is asked to run nothing, and Rollway's store gains no event

#### Scenario: A bolt launched and recorded in one pass

- **WHEN** a pass runs on a drive with a new bolt of one queued unit
- **THEN** Rollway's store holds the bolt's start before flume is asked for its place, then the unit's start before flume is asked to run the unit, and flume is asked once for each

### Requirement: Each launch is asked for by the plan as it stands then

A pass SHALL read the plan again right before it writes the start of a unit or a bolt. It SHALL pass over work that was dropped, moved or changed since, or that is not due any more, and its answer SHALL name that work with why, as not started. Where the plan does not read, it SHALL start and ask nothing of it. A merge that was due before the launches SHALL be asked for only where it is still due after them (`rollways-rules-judge-each-act-against-the-plan-as-it-stands`).

#### Scenario: Work dropped while flume launches other work

- **WHEN** a member drops a queued unit, or a bolt with its unit, while flume takes the launch of another
- **THEN** flume is not asked for what was dropped, and the answer names it as not started, since it was dropped from the plan

#### Scenario: A drop during the unit's own launch

- **WHEN** a member drops a unit while flume takes that unit's launch
- **THEN** the rules refuse the drop, since the unit is started, and the unit goes on

### Requirement: One rule says what is due of a plan

The rules SHALL say what is due of a plan from the plan and what is known of its bolts' places: a bolt's place to start, a unit to start, a bolt's merge to ask for, or that ask to take back. The place of an open bolt with a unit that was not dropped SHALL be due first, while the caller gives none for it, its units while its branch stands and no request for its merge does, and its merge once each unit has merged or was dropped, one has merged, and an approval names a manual bolt's head.

#### Scenario: Each case in both builds

- **WHEN** the machine's build and the WebAssembly module's `due` each read a case of `crates/rules/tests/due`
- **THEN** each gives what the case's snapshot holds

#### Scenario: A bolt with no place whose units have merged

- **WHEN** the caller gives no place of an open bolt whose one unit has merged and that no launch brought back
- **THEN** the bolt's place is due

### Requirement: A pass makes a bolt's branch and asks for its merge

A pass SHALL do what is due of each bolt. It SHALL start a bolt's place by a launch of the kind `rollway/bolt` under the bolt's name, before any of its units. It SHALL ask for the bolt's merge only where flume says that nobody asked and names no live fix of the bolt. Where the bolt has no place, no unit of it SHALL start.

#### Scenario: A bolt of two units

- **WHEN** passes run over a new bolt of two units, or a follow that is stopped at each look and started again
- **THEN** flume holds one launch of the bolt's place, made first, and each unit starts from `bolt/<bolt>`, and the merge is asked for once, after both have merged

#### Scenario: A bolt that its fix mends

- **WHEN** the merge queue fails a bolt's merge, and the fix that flume launches for it lands
- **THEN** the merge is asked for a second time, and a follow ends once the bolt has landed

#### Scenario: A live fix of a bolt that waits for its ask

- **WHEN** flume says that nobody asked for a bolt's merge, and names one of the bolt's fixes as live
- **THEN** the merge is not asked for until that fix has ended

#### Scenario: A pass that does not learn where the merge stands

- **WHEN** flume does not say, at the pass after the last unit's landing, that nobody asked for the bolt's merge, and says so at a later look of a follow
- **THEN** the follow makes a pass, which asks for the merge once

#### Scenario: A bolt whose place stands

- **WHEN** flume's store holds the live place of the launch that the bolt's start names
- **THEN** the pass launches no second one, and starts the bolt's unit

#### Scenario: A bolt whose units were all dropped

- **WHEN** each unit of a bolt was dropped
- **THEN** no merge is asked for, and a follow ends with exit 0

#### Scenario: A manual bolt

- **WHEN** the units of a bolt whose policy is manual have merged, and no approval names its head
- **THEN** no merge is asked for, and a follow ends with exit 1 naming the `rollway approve --bolt` of that head, also where an approval names an earlier head

#### Scenario: A bolt whose place was dropped

- **WHEN** flume's store ends the bolt's place dropped
- **THEN** the bolt came back, no pass starts it again, and the answer gives `rollway retry --bolt` and `rollway drop --bolt`, and no `flume launch`

### Requirement: An ask that flume holds by no number says so

Where flume knows no `flume merge`, a pass SHALL ask for the bolt's merge by `flume retry <place> --submission`, and SHALL say that no command of Rollway's takes the ask back.

#### Scenario: A flume with no requests to merge

- **WHEN** each unit of a bolt has ended, and flume's store gives no requests to merge
- **THEN** the merge is asked for by `flume retry`, and the record of the ask says that no command takes it back

### Requirement: A pass that stops at any point starts no unit twice and loses none

Wherever a run stops, runs that begin after it SHALL bring the plan to the same end as one that never stopped. The plan SHALL then hold one start for each try of a unit and of a bolt, and flume one place for each launch.

#### Scenario: Each point of a run

- **WHEN** a run over a bolt of two units is stopped before or after any one of its calls to another program, and is started again until nothing is left
- **THEN** both units merged, the plan holds one start of each, and flume holds one launch of each

#### Scenario: A stop after a refusal

- **WHEN** flume refuses a unit's launch, and the pass is stopped before it writes that end
- **THEN** the next pass asks by the same id, and the plan then holds one end of the try, refused, with flume's words

#### Scenario: Each point of a run, for its bolt

- **WHEN** a run over a bolt of two units is stopped before or after any one of its calls to another program, and is started again until nothing is left
- **THEN** the bolt is closed, the plan holds one start of it, the store one record that its branch was made, and flume one launch of it

#### Scenario: A stop after a refusal of a bolt

- **WHEN** flume refuses a bolt's launch, and the pass is stopped before it writes that end
- **THEN** the next pass asks by the same id, and the plan then holds one start and one end of the bolt's try, refused, with flume's words

### Requirement: A pass closes a bolt that has merged

Where flume's store holds the landed end of the place of a bolt's start, a pass SHALL write `v1.BoltClosed` once, with the branch that the start holds, and the commit and the time of that end. Where the rules refuse the close, the bolt SHALL stay open, and the answer SHALL say that it has merged and why it stays open. A follow SHALL end only once each merge that was asked for has landed.

#### Scenario: A bolt on main

- **WHEN** flume's store holds the landed end of a bolt's place, and a pass runs, and then a second
- **THEN** the store gains one `v1.BoltClosed`, and `rollway plan` gives the bolt as merged with its commit

#### Scenario: A bolt sent back

- **WHEN** the merge queue sends a bolt's merge back, and flume waits for the person
- **THEN** a follow gives the merge queue's words and the `flume retry` that answers, and goes on until the bolt lands

### Requirement: A launch gives the title that its work lands under

Each launch of a unit SHALL give flume, by `--title`, the title of the unit, and each launch of a bolt's place the title of the bolt's goal with no full stop at its end, so that the history of main names the work by it (`flume-lands-a-place-under-its-title-and-its-kinds-type@5da0e64a820a`). Rollway SHALL add no type to a title.

#### Scenario: A bolt and its unit

- **WHEN** a pass launches a bolt whose goal is `Friends are greeted.` and its unit titled `Greet a friend`
- **THEN** the bolt's launch gives the title `Friends are greeted`, and the unit's `Greet a friend`

#### Scenario: A goal that opens with a title

- **WHEN** a pass launches a bolt whose goal is `Friends are greeted`, an empty line and `Each mail says hello.`
- **THEN** the bolt's launch gives the title `Friends are greeted`

### Requirement: An end's words are cleaned before they are written

Where Flume's words for the end of the launch of a unit or a bolt hold a path of the computer or a secret, Rollway SHALL write the end with a stand-in in the place of each, `<path>`, `<home>` or `<secret>`. It SHALL cut words of more than 4,000 characters and end them with `…`. This SHALL hold for a refusal in Flume's answer and for an end that Flume's store holds. No words of Flume's SHALL keep the store from taking the end.

#### Scenario: A refusal with a path in its words

- **WHEN** flume refuses a unit's launch with the reason `the clone at /Users/ada/code/atlas has no branch bolt/the-bolt`
- **THEN** the unit came back, and its end and the answer hold `the clone at <path> has no branch bolt/the-bolt`

#### Scenario: A refusal with a secret in its words

- **WHEN** flume refuses a unit's launch in words that hold a token
- **THEN** the unit came back, and neither its end nor the answer holds the token

#### Scenario: An end of flume's store with a path in its reason

- **WHEN** flume's store holds the end of a started unit's place, dropped or refused, with a reason that holds a path
- **THEN** the pass writes the end with `<path>` in the path's place, and the unit came back

#### Scenario: Any words

- **WHEN** the property runs over words of any characters and any length, with paths and secrets among them
- **THEN** the store's check takes the end that Rollway makes of each
