# unit-runs Specification

## Purpose
How Rollway runs a drive's units through flume where the drive has no cloud: whose turn has come, what flume is asked to run and from which branch, and how each launch and end in flume's store becomes a unit's start, merge or return in Rollway's.

## Requirements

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

### Requirement: A unit's turn comes when it can start and its bolt has not come back

A unit's turn SHALL have come where Rollway's rules take its start against the plan as it stands, its bolt, if it has one, has not come back, it does not wait for planning, and its drive is not joining a cloud. Rollway SHALL start no other unit. It SHALL start them in the one order of the drive's work, over all repositories, by the yes that put each in the plan.

#### Scenario: Each unit whose turn has come

- **WHEN** the property runs over each standing that a sequence of acts makes from an empty plan
- **THEN** the rules take the start of each unit whose turn has come, and each other unit whose start they take is in a bolt that came back, where no ended try had an amendment

#### Scenario: Two bolts and a chore

- **WHEN** a pass runs on a repository with a queued unit in each of two open bolts and a queued unit with no bolt, none waiting
- **THEN** flume is asked to run the unit of the line's first bolt, then the unit of its second, then the unit with no bolt, where one yes approved the three

#### Scenario: Two repositories and one seat

- **WHEN** a bolt of `acme/zephyr` was approved before a bolt of `acme/atlas`, each with a queued unit, and a pass runs
- **THEN** flume is asked for the work of `acme/zephyr` first, so it takes the one seat

#### Scenario: Any plan of a drive that joins a cloud

- **WHEN** the property runs over the same standings, each of a drive that is joining a cloud
- **THEN** no unit has its turn, and those that the join holds back are the ones that have their turn without it

### Requirement: Nothing starts from an approval that does not count

A pass SHALL start only units of the plan, which holds a unit only by a yes that counts, or by the signed act that added it to an open bolt. A yes that does not count SHALL change no unit and no bolt, and an approval of a bolt that does not count SHALL let no head through.

#### Scenario: A yes whose words changed after its signature

- **WHEN** a store's log holds a yes of a proposal of one unit whose notes changed after its signature, and a pass runs
- **THEN** flume is asked to run nothing, the plan holds no such unit, and the proposal waits

#### Scenario: A unit added by an act that does not count

- **WHEN** a store's log holds a `v1.UnitAdded` that carries no signature, one over another unit, or a member's own that names no form
- **THEN** the store passes it over under `act-not-counted`, and the plan holds no such unit

### Requirement: Rollway names the branch that a unit starts from

Rollway SHALL ask flume to run a unit under the unit's name and kind, in the unit's repository and on Rollway's drive. For a unit in a bolt it SHALL name the bolt's branch, `bolt/<the bolt's name>`, as the branch to start from. For a unit with no bolt it SHALL name the repository's default branch, as flume gives it. The unit's start SHALL hold the same branch. No argument but the branch and the brief SHALL name the bolt.

#### Scenario: A bolt's unit

- **WHEN** a pass asks flume to run a unit of the bolt `the-bolt`
- **THEN** the launch names the unit's name, its kind, its repository's folder, the drive and the base `bolt/the-bolt`, and no argument but the base and the brief holds the bolt's name or its id

#### Scenario: A chore

- **WHEN** a pass asks flume to run a unit with no bolt
- **THEN** the launch names as its base the default branch that flume gives of the repository, and the start that Rollway wrote before holds that branch

### Requirement: A launch's brief carries its unit alone

The brief of a unit's launch SHALL hold the unit's words, each claim that it makes hold by name and version, and its bolt's name, each left out where the unit has none. It SHALL say how each earlier try of the unit ended, with the words of that end and those of the retry after it. It SHALL hold nothing of another unit.

#### Scenario: The brief of a unit

- **WHEN** a pass asks flume to run a unit with a claim that waited for a merged unit of its bolt
- **THEN** the brief holds the unit's words, the claim as `<name>@<version>` and the bolt's name, and neither the merged unit's name nor its words

#### Scenario: The same brief from both builds

- **WHEN** the machine's build and the WebAssembly module's `unit_brief` each read a case of `crates/rules/tests/briefs`
- **THEN** each gives the text that the case's snapshot holds

### Requirement: A brief ends with its newest retry's words and says who wrote them

The words of the newest retry SHALL stand last in the brief of a unit's launch, after everything else. Wherever the brief gives a retry's words, it SHALL say who wrote them, the member by their id or the agent by its place, and that nobody approved them. It SHALL ask the agent to stop short and ask where the newest words ask for more than what was approved.

#### Scenario: The brief of a unit tried again

- **WHEN** a unit's place was dropped, the unit is tried again with words, and a pass asks flume to run it
- **THEN** the brief says that its place was dropped, who wrote the words of the retry, that nobody approved them, and that the agent stops short where they ask for more than was approved, and ends with those words

#### Scenario: The brief of a unit tried again twice

- **WHEN** a unit came back twice, and each retry gave words
- **THEN** the brief gives the first retry's words with the try that they answered and who wrote them, and only the second's at its end

### Requirement: A launch's brief says what is missing

Where a unit's words say that something is missing, the brief of its launch SHALL open with each such thing. It SHALL say that the first stage of the work, the propose stage of a change or the one stage of a fix or a chore, stops short there and asks for it before it plans or writes, and never guesses it, and that a stage which has the answer goes on.

#### Scenario: A unit that lacks two things

- **WHEN** the brief is composed of a unit whose words open with two lines that begin `Missing: `
- **THEN** the brief opens with both, then says which stage stops short and asks, and then gives the unit's other words

### Requirement: A launch's brief names the intents that its unit serves

The brief of a unit's launch SHALL name each intent that the unit's claims name in Boom, by its words and its version, with the command that gives it whole, `boom intent show <name>`, on the launch's drive. It SHALL ask the agent to read the intent before it begins, and again whenever it is unsure what its work is for. The brief of a unit of no intent SHALL say nothing of one.

#### Scenario: A claim under an intent

- **WHEN** a pass asks flume to run a unit whose claim names an intent in Boom
- **THEN** the brief holds the intent's words, its version and `boom intent show` with its name

### Requirement: A brief with no answer from Boom names the intents of its part

Where nobody read the claims' intents in Boom, the brief of a unit's launch SHALL name the intents of the unit's part of the newest proposal that made work of it, also while the rest of that proposal waits, by their versions, and SHALL say that they are the part's. A proposal that nobody approved SHALL give none, and nor SHALL a part with no yes, as one that a member dropped.

#### Scenario: A Boom that does not answer

- **WHEN** the brief is composed of a unit whose part of an approved proposal names an intent, and nobody read its claims in Boom
- **THEN** the brief names the intent by its version as one of the part's, with `boom intent show` and its name

#### Scenario: A waiting proposal that names another intent

- **WHEN** a proposal that waits names another intent for the same unit, with no yes for its bolt, and nobody read its claims in Boom
- **THEN** the brief names the approved proposal's intent alone

#### Scenario: A dropped part that names another intent

- **WHEN** a member dropped the unit's part of a newer proposal, which another part's yes approved, and nobody read the unit's claims in Boom
- **THEN** the brief names the intent of the earlier proposal's approved part alone

#### Scenario: A unit of a proposal that still waits

- **WHEN** a member approved one bolt of a proposal, new work with a new parts set then joined the rest, and a unit of that bolt is launched
- **THEN** the brief names the intent that the proposal's parts name for the unit

### Requirement: A launch's brief gives the path to the unit's context

The brief of a unit's launch SHALL end with the path by which its agent learns the rest, the same lines for each unit and each kind, from the command line and from the cloud: `rollway show` of the unit by its id, `boom show` of each claim at its version, `boom query`, and the code.

#### Scenario: What the agent does with what it read

- **WHEN** a unit's brief is composed
- **THEN** its last lines ask the agent to say what its work is for and what binds it before it begins, and to stop short, naming what is missing, where a claim doesn't say what it needs to know

### Requirement: Each command of a brief's path runs as it stands

Each command of a brief's path SHALL name the launch's drive, except that on the drive `local` each command of `boom` SHALL name none, so that Boom answers from the drive that it reads by default.

#### Scenario: A unit on a named drive

- **WHEN** the brief of a unit is composed for the drive `d1`
- **THEN** its path names `rollway show <the unit's id> --drive d1`, `boom show <name>@<version> --drive d1` and `boom query --drive d1`

#### Scenario: A chore on the drive local

- **WHEN** the brief of a chore with no bolt is composed for the drive `local`
- **THEN** its path is the same lines, with `rollway show <the unit's id> --drive local`, and `boom show` and `boom query` with no drive

### Requirement: flume says where a repository's folder is

Rollway SHALL ask flume for the folder of a unit's repository by its address, `<owner>/<name>`, and SHALL give that folder to the launch. Where flume holds no folder of the repository, Rollway SHALL ask for no launch of the unit, and the answer SHALL name the unit and say that the host keeps no clone of its repository.

#### Scenario: A repository with no clone

- **WHEN** a pass meets a unit whose turn has come, and flume answers no folder for its repository
- **THEN** flume is asked to run nothing for the unit, it stays queued, and the answer names it and its repository

### Requirement: Each run is recorded from flume's store with its number

Rollway SHALL write a unit's landing as `v1.UnitMerged`, and each other end of its launch as `v1.WorkAttemptFinished`, each from one record of flume's store, with that record's number as `seq` and its time as `at`. It SHALL write no end from the answer to a launch that flume took, nor from an answer of sluice. A merge SHALL name the commit that the end gives and the branch that the unit started from. A start SHALL be read from no record of flume's.

#### Scenario: A start

- **WHEN** a pass starts the first try of a unit of the bolt `the-bolt`
- **THEN** it writes `v1.WorkAttemptStarted` of the unit with its launch's id, the attempt 1, the branch `bolt/the-bolt` and the moment, and no `v1.UnitStarted`

#### Scenario: A merge

- **WHEN** flume's store holds, as number 31, the end of a started unit's place, landed at a commit
- **THEN** the pass writes `v1.UnitMerged` of the unit with that commit, the branch that it started from, the end's time and `seq` 31

#### Scenario: A drop

- **WHEN** flume's store holds, as number 32, the end of a started unit's place, dropped
- **THEN** the pass writes `v1.WorkAttemptFinished` of the unit with its launch, the outcome `dropped`, the end's time and `seq` 32, and the unit came back

### Requirement: A refusal that flume holds no record of is recorded with its words

Where flume refuses a launch and its store holds no record of it, Rollway SHALL write the end of the launch as refused, with flume's words, the moment of the refusal and no `seq`.

#### Scenario: A launch that flume refuses

- **WHEN** flume refuses the launch of a unit in its answer
- **THEN** the pass writes one `v1.WorkAttemptFinished` of the unit with the outcome `refused`, flume's words and a null `seq`

### Requirement: A unit ends with its launch

A unit whose place landed, or ended done with nothing left to do, SHALL be merged. A unit whose place ended done SHALL say in one line that its work was there already. A unit whose place was dropped, or whose launch was refused or canceled, SHALL come back: it is not finished, its bolt SHALL wait, each unit that waits for it SHALL wait on, and no pass SHALL start it again without an answer. A landing SHALL merge a unit that came back since, or that runs in a later try.

#### Scenario: A bolt with a unit that came back

- **WHEN** one unit of a bolt has merged and another came back
- **THEN** no pass asks for the bolt's merge, and one does after a member drops the unit that came back

#### Scenario: A place with nothing left to do

- **WHEN** one unit's place ends done, and another unit waits for it
- **THEN** the pass says that the first counts as merged with nothing to merge, and starts the second

#### Scenario: A landing after a drop

- **WHEN** flume's store ends a unit's place dropped, and then gives a landing of the same place
- **THEN** the unit is merged at that landing's commit

### Requirement: A unit tried again takes up the branch that flume kept

The launch of a unit that is tried again SHALL name the head of the branch of its last try, from that try's end, else from the host's clone, where either gives one. A launch in flume's store from before the retry SHALL NOT start the unit.

#### Scenario: A second try

- **WHEN** a unit whose place was dropped is tried again, and the host's clone holds its branch
- **THEN** flume is asked once to run it, with that branch's head to take up

### Requirement: A launch in flume's store is matched to its unit by what Rollway asked

Rollway SHALL take a launch in flume's store as a unit's only where the unit's start names the launch's id, never by a name, a kind, a branch or a time. It SHALL take an end as a unit's where it ends the place of such a launch, or the place that a `v1.UnitStarted` of the unit names. It SHALL pass over every other record.

#### Scenario: Launches of other places

- **WHEN** a read gives, beside the launch that a unit's start names, one whose `repository` is null and one with a field of another form
- **THEN** the pass asks for no second launch of the unit, and names neither of the others

#### Scenario: A pass that stopped after its launch

- **WHEN** a pass runs, and flume's store holds the launch that a unit's start names, which an earlier pass asked for before it stopped
- **THEN** the pass writes no second start of the unit, and asks flume for no second launch of it

#### Scenario: A launch of an earlier unit of the same name

- **WHEN** flume's store holds a launch with a queued unit's repository, name, kind and base, whose id no start names or that has none
- **THEN** the pass takes nothing from it, writes the unit's start, and asks flume to run the unit by the id that the start names

#### Scenario: A launch that made no place

- **WHEN** one read gives the launch that a unit's start names and the end of its place, refused
- **THEN** the pass writes one end of the unit's launch, refused, and the unit came back

#### Scenario: Places of no unit

- **WHEN** one read gives launches and ends of places that no unit of the plan runs in
- **THEN** the pass writes no event for them

#### Scenario: A launch by hand

- **WHEN** a place that a person launched has a unit's repository, kind and name, the pass starts the unit, and flume refuses its launch and names that place
- **THEN** the unit came back with flume's words, and neither the launch by hand nor its end starts, merges or ends the unit

### Requirement: A read begins past the greatest number that Rollway holds

Rollway's position in flume's store SHALL be the greatest `seq` of the unit runs in its own store that the rules took, or 0 where it holds none, and the store's tables SHALL hold it. A pass SHALL ask flume for the launches and ends past that position, and once from the store's start where the plan has an open bolt, a unit that started or came back, a launch that ended `canceled`, or an answered proposal. It SHALL write every run of one read in one commit, in flume's order.

#### Scenario: An end read once

- **WHEN** a pass has recorded a unit's merge read as number 31, and a second pass runs
- **THEN** the second pass writes no event

#### Scenario: A start and an end in one read

- **WHEN** one read gives the launch that a unit's start names as number 40 and the landed end of its place as number 44
- **THEN** the pass writes the unit's merge with `seq` 44, and no second start

#### Scenario: The position reads every run that carries a number

- **WHEN** the tests read which events of the Rust's list of names carry `seq`, among those that the rules read as an act
- **THEN** they are the events that move the position once the rules take them as a unit's run, `v1.UnitStarted`, `v1.UnitMerged` and `v1.WorkAttemptFinished`

### Requirement: A record that no run can hold is named and changes nothing

Where a started unit's place ended with an outcome that Rollway does not know, or landed with no commit, or where the rules refuse the run that a record gives, Rollway SHALL write no event for that record and SHALL name it in the answer with its number and why. The other runs of the read SHALL be written.

#### Scenario: A landing with no commit

- **WHEN** one read gives the landed end of a started unit's place with no commit, and the landed end of another's with one
- **THEN** the pass writes the other's merge alone, and the answer names the first unit, the number and that the end names no commit

#### Scenario: A launch before the unit's turn

- **WHEN** flume's store holds a launch with the repository, name, kind and base of a queued unit that waits for a started unit
- **THEN** the pass writes nothing for it and does not name it, since no start names it, and the unit stays queued

### Requirement: A started unit whose place ended without a run stays named

Where a started unit's place ended and Rollway holds no run for that end, each pass SHALL name the unit again while it is started, with the command that asks for its work again. A follow SHALL look at the place no more, and SHALL end with exit 1 naming the unit.

#### Scenario: A pass after the end

- **WHEN** a started unit's place landed with no commit, another unit's merge was recorded since, and `rollway run` or a follow is started
- **THEN** the answer names the unit, that the end names no commit and the `rollway ask` or `rollway propose` that asks for its work again

### Requirement: A unit that flume does not start stops no other

Where flume refuses to run a unit, also since no lock records its kind or since flume does not know an option of the launch, the unit SHALL come back, and the answer SHALL name it with flume's words and the command that locks the kind, where that is why. Rollway SHALL go on to the next unit whose turn has come.

#### Scenario: A bolt whose branch does not stand

- **WHEN** flume refuses the launch of one unit because its base is gone, and takes the launch of the next
- **THEN** the first unit came back and the answer gives flume's words for it, and the second is started

#### Scenario: A kind that no lock records

- **WHEN** flume refuses a unit's launch because no lock records its kind, a person locks it, and another pass runs
- **THEN** the first answer says that the unit came back, with flume's words and the command that locks the kind, the second pass asks flume for nothing of it, and a pass after `rollway retry` starts it by the id of a second try

### Requirement: A unit whose launch got no answer stays started

Where flume did not run, broke or gave no answer, or says that its host was not reached, did not run the launch or gave no answer, the unit SHALL stay started, the answer SHALL name it with why, and each later pass SHALL ask for the same launch again. A follow SHALL make that pass by itself, also where nothing else runs. Rollway SHALL go on to the next unit whose turn has come.

#### Scenario: A flume that did not run

- **WHEN** flume does not run at a unit's launch, and runs at the next pass
- **THEN** no end is written, the first answer names the unit as not started with why, and the next pass asks by the same id and starts it

#### Scenario: A flume whose host broke off

- **WHEN** flume answers a unit's launch with exit 1 and the reason that its host was given the command and gave no answer, or that its host answers on no socket, and takes the launch at the next pass
- **THEN** no end is written, the first answer names the unit as not started with flume's words, and the next pass asks by the same id and starts it

#### Scenario: A follow whose launch gets no answer

- **WHEN** flume's host does not answer the one launch of a follow, and nothing else runs
- **THEN** the follow says once that the unit is not started, with flume's words, and asks by the same id until flume takes the launch

### Requirement: Each launch is asked for by the plan as it stands then

A pass SHALL read the plan again right before it writes the start of a unit or a bolt. It SHALL pass over work that was dropped, moved or changed since, or that is not due any more, and its answer SHALL name that work with why, as not started. Where the plan does not read, it SHALL start and ask nothing of it. A merge that was due before the launches SHALL be asked for only where it is still due after them (`rollways-rules-judge-each-act-against-the-plan-as-it-stands`).

#### Scenario: Work dropped while flume launches other work

- **WHEN** a member drops a queued unit, or a bolt with its unit, while flume takes the launch of another
- **THEN** flume is not asked for what was dropped, and the answer names it as not started, since it was dropped from the plan

#### Scenario: A drop during the unit's own launch

- **WHEN** a drop of a unit is written while flume takes that unit's launch
- **THEN** the rules refuse a drop that comes alone, since the unit is started, and take one that comes behind the end of the launch as `canceled`

### Requirement: A launch names a recipient where flume finds none

A launch that Rollway asks for SHALL name the recipient that `--recipient` gives. Where none is given and flume refuses the launch because it finds nobody to answer it, Rollway SHALL ask again with the recipient `rollway`. The resident's run names the drive as the recipient.

#### Scenario: A plain terminal

- **WHEN** `rollway run` or `rollway ask` launches with no `--recipient`, and flume finds nobody to answer the launch
- **THEN** the launch that flume takes names `rollway`, and nothing is refused

### Requirement: A launch carries the priority that the person names

Each launch that `rollway run --priority <number>` asks for, of a unit and of a bolt's place alike, SHALL carry that number as flume's `--priority`, the higher number first. `rollway ask --priority <number>` SHALL do the same for its planning run. Without the option a launch SHALL carry none, and Rollway SHALL choose no number itself.

#### Scenario: A bolt and its unit with a number

- **WHEN** `rollway run --priority 5` starts a bolt's place and its first unit
- **THEN** both launches name `--priority 5`

#### Scenario: A run with no number

- **WHEN** `rollway run` starts a bolt's place and its first unit
- **THEN** neither launch names a priority

### Requirement: A priority that is not given is said

Where flume refuses the number of a launch, Rollway SHALL say so in one line with flume's words, once for a run, and SHALL ask for the launch without it. Where a run is at work already, the number changes nothing, and `rollway run` SHALL say so.

#### Scenario: A flume that refuses the number

- **WHEN** a run with the priority 5 launches three places, and flume refuses the number each time
- **THEN** each place is launched without it, and the run says so once, in one line with flume's words

### Requirement: A follow goes on until nothing of the plan is left to run

A follow is the run that `rollway host` starts for a drive. It SHALL make a pass, then look at flume's store and Rollway's own again, and make the next pass where either holds something new, until no unit runs, nothing is due and no merge is asked for. It SHALL write no event that a pass does not. It SHALL exit 0 where nothing is left, else exit 1 naming each unit and bolt left, those that came back first, with why and the commands that answer it, and that only a person or a join holds the plan.

#### Scenario: A unit that waits for another

- **WHEN** a follow runs over two queued units, the second waiting for the first, and each lands
- **THEN** it starts the first, then the second once the first has merged, and ends with exit 0

#### Scenario: Stopped and started again

- **WHEN** a follow is stopped after flume took a unit's launch, and is started again
- **THEN** flume holds one launch of the unit, and the second follow ends once it lands

#### Scenario: A second yes while a unit runs

- **WHEN** a follow runs over one unit, whose agent works, and a proposal with a second unit is approved
- **THEN** the follow's next look finds it, and flume is asked once to run the second unit while the first still works

#### Scenario: A follow's own writes

- **WHEN** a pass of a follow records a unit's start, and nothing else moves either store
- **THEN** the follow makes no pass until flume's store or Rollway's holds something new

#### Scenario: Only a join holds back what is left

- **WHEN** a follow ends on a drive that is joining a cloud, and all that is left is queued units that wait for the join
- **THEN** it exits 1 and names the join and the units, and does not say that only a person can take the plan further

### Requirement: A follow looks at the places of the plan alone

Each look of a follow SHALL ask flume for the records past the last that it read, and for the status of each place of the plan that runs, by its name, and of no other. It SHALL look again after 2 seconds where something changed, and wait longer, up to 10 seconds, while nothing does. Where flume does not answer a look, the follow SHALL say so once and look again.

#### Scenario: The places that are read

- **WHEN** a follow runs over the units of one bolt
- **THEN** each status that it asks of flume names one place

#### Scenario: A later pass that flume does not answer

- **WHEN** flume refuses the first read of a follow's later pass, and answers the next
- **THEN** the follow says it once, waits as after a look, and goes on until the unit lands

### Requirement: A follow says each change of a unit once

A follow SHALL print one record for each change of a unit or a bolt: started, the stage that works, its merge asked for, under test, sent back with the merge queue's words, landed with the commit, came back with the words of its end and the two commands that answer it, not started with flume's words, and what waits for the person with the command that answers it. As text a record SHALL be a line, and with `--json` one JSON object on a line, as SHALL the last value be.

#### Scenario: A unit sent back

- **WHEN** the merge queue fails a unit's first submission, and lands its second
- **THEN** the follow gives the merge queue's words once, then the stage that works again, and then the landing with its commit

#### Scenario: A place that asks

- **WHEN** one place waits on its caller for an answer while another works
- **THEN** the follow says the question once, with the `flume retry` that answers it, and goes on with the other until it lands

### Requirement: A follow says each change of a bolt's fix

Where flume's status of a bolt whose merge was asked for names a live fix, a follow SHALL look at the fix's place too, and SHALL say its stages, what it asks of the person with the command that answers it, and its end, as it does of a unit. Its text SHALL name it by the bolt's goal, and its JSON as `fix/<the fix's name>`.

#### Scenario: A fix that asks

- **WHEN** flume launches a fix of a bolt that was sent back, and the fix waits for an answer
- **THEN** the follow says the question once, with the `flume retry` that answers it, then the stage that works, and then the landing on the bolt's branch

### Requirement: One rule says what is due of a plan

The rules SHALL say what is due of a plan from the plan and its bolts' places as the caller knows them. The place of an open bolt with a unit that was not dropped SHALL be due first, while it has none, its units while its branch stands and no request for its merge does, and its merge once each unit has merged or was dropped, one has merged, and an approval names a manual bolt's head. While the drive joins a cloud, no unit SHALL be due, nor the place of a bolt of which nothing has started.

#### Scenario: Each case in both builds

- **WHEN** the machine's build and the WebAssembly module's `due` each read a case of `crates/rules/tests/due`
- **THEN** each gives what the case's snapshot holds

#### Scenario: A bolt with no place whose units have merged

- **WHEN** the caller gives no place of an open bolt whose one unit has merged and that no launch brought back
- **THEN** the bolt's place is due

#### Scenario: A plan of a drive that joins a cloud

- **WHEN** what is due is asked of a drive that is joining a cloud, with one bolt that has no place and only queued units, one that has no place and a unit that merged, and a queued unit whose turn has come without the join
- **THEN** the place of the second bolt is due, and neither that of the first nor the unit is

### Requirement: Nothing of a bolt that came back is due until its retry

Of a bolt that came back nothing SHALL be due. Once a member's retry answers it, its place SHALL be due while the caller gives none for it, also where each of its units has merged.

#### Scenario: A bolt tried again whose units have merged

- **WHEN** a bolt whose units have each merged came back, a member tries it again, and the caller gives no place of it
- **THEN** its place is due

### Requirement: A new unit makes the ask for a merge due to be taken back

While the merge of a bolt is asked for and one of its units is queued, the rules SHALL say that the ask is due to be taken back, and that no unit of the bolt is due. While the drive joins a cloud, the ask SHALL stand, and the merge SHALL go on to its end.

#### Scenario: A new unit while the merge is asked for

- **WHEN** a unit is queued in a bolt whose merge is requested
- **THEN** the ask for the bolt's merge is due to be taken back, and the unit is not due

#### Scenario: A new unit after the merge

- **WHEN** a unit is queued in a bolt that is merged
- **THEN** nothing of the bolt is due

#### Scenario: A new unit while the drive joins a cloud

- **WHEN** a unit is queued in a bolt whose merge is requested, and the drive is joining a cloud
- **THEN** nothing of the bolt is due

### Requirement: A pass makes a bolt's branch and asks for its merge

A pass SHALL do what is due of each bolt. It SHALL start a bolt's place by a launch of the kind `rollway/bolt` under the bolt's name, before any of its units. It SHALL ask for the bolt's merge only where flume says that nobody asked and names no live fix of the bolt. Where the bolt has no place, no unit of it SHALL start. Of several bolts, the one that was approved first SHALL be asked for first, whatever its repository.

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

### Requirement: A bolt's merge is asked for by a number

The launch of a bolt's place SHALL give flume an id. A pass SHALL ask for the bolt's merge by `flume merge <id> --number <n> --head <commit>`, at the head that the bolt's branch has now, which an approval names where the bolt is manual. The number SHALL be one past the newest that flume's store holds for that launch or that Rollway's store wrote for the bolt. Where flume does not take the ask, the answer SHALL give flume's words.

#### Scenario: A first ask

- **WHEN** each unit of a bolt has ended, and flume's store holds no request of the bolt's launch
- **THEN** flume is asked for the merge by the number 1 at the commit where flume says that the bolt's branch stands

#### Scenario: An ask that flume rejected

- **WHEN** flume rejects the request 1, and later passes run, each by a new process
- **THEN** the merge is asked for once more, by the number 2

### Requirement: The head of a bolt's branch is the one that flume gives now

A pass SHALL take the head from flume's status of the bolt's place, where a landing in flume's store, flume's newest take of the base or the newest ask names that commit. Where flume gives no head, or a take of the base is under way, the first one too, the bolt SHALL wait, SHALL say which of the two it is, and SHALL NOT be asked for.

#### Scenario: Main taken in after the last unit

- **WHEN** flume takes main into a bolt's branch after its last unit landed, and three passes run
- **THEN** the merge is asked for once, at the commit where that take landed

#### Scenario: Two units that landed in one push

- **WHEN** the last two units of a bolt land in one push, flume reads the end of the earlier one last, and two passes run
- **THEN** the merge is asked for once, at the commit where flume says that the branch stands

#### Scenario: Main being taken in

- **WHEN** a take of main into the branch is under way, whether or not a landing names the head that flume's status gives, and flume says of the place that it waits on no caller
- **THEN** no merge is asked for, and the pass says that main is being taken in and names no policy

#### Scenario: A head that flume does not say

- **WHEN** flume's status of the place of a bolt whose units have ended gives no head
- **THEN** no merge is asked for, the pass says that flume does not say the head yet, and a later pass asks once flume gives it

#### Scenario: A bolt that landed at another head

- **WHEN** flume's store ends a bolt's place landed, at a commit that no ask names
- **THEN** the bolt closes at that landing, and nothing is asked for again

### Requirement: An auto bolt's merge is asked for only at a head that holds its units' work

A pass SHALL ask for the merge of a bolt that is not manual only at a commit that holds each commit at which a unit of the bolt landed, as git says in the host's clone. Else the bolt SHALL wait, and SHALL name each unit whose work the branch lacks. Where git does not answer, the bolt SHALL wait and SHALL say so. An approver judges the head of a manual bolt.

#### Scenario: A branch set back to an earlier landing

- **WHEN** the units `first` and `second` of an auto bolt have landed, and its branch stands at the landing of `first`, which lacks that of `second`
- **THEN** no merge is asked for, and each pass says that the branch lacks the work of `second`

#### Scenario: A branch that holds the work again

- **WHEN** flume then gives the landing of `second` as the head
- **THEN** the next pass asks for the merge at that commit

### Requirement: A follow waits 30 minutes for a head

A follow in which nothing is at work but bolts that wait for the head of their branch SHALL end with exit 1 once each has waited for 30 minutes, and SHALL say why each waits and which command follows again. While it waits, it SHALL make a pass where flume gives another head or another take, and else once a minute.

#### Scenario: A take that never ends

- **WHEN** a take of main into the branch of a bolt whose units have ended stays under way, and nothing else is at work
- **THEN** the follow ends with exit 1 after 30 minutes, says that main is being taken in, names no policy, and asks for no merge

### Requirement: A head that flume names nothing for waits for a person

Where the branch stands at a commit that no landing, no take and no ask names, and no take is under way, a pass SHALL NOT ask for the merge until an approval names that commit. It SHALL name the commit, say to look at it, and give the `rollway bolt policy` that sets an auto bolt to manual, or the `rollway approve --bolt` of a manual one. The commit alone at which the branch stands is judged, and none under a later landing.

#### Scenario: A commit under a later landing

- **WHEN** a commit is pushed by hand onto a bolt's branch, and a unit then lands on top of it
- **THEN** the merge is asked for at that landing, and nothing is said of the commit under it

#### Scenario: A commit that nobody landed

- **WHEN** the branch of a bolt whose units have ended stands at a commit that flume names no landing and no take for
- **THEN** no merge is asked for, and a follow ends with exit 1 naming that commit and the command

### Requirement: A head that nothing names for a moment asks nobody

A follow SHALL ask a person about a commit that flume names nothing for only once it saw the branch there for 60 seconds, or for six minutes where flume's newest take was withdrawn or refused, and until then SHALL wait and look again. Each look that finds a take under way SHALL begin that time anew. It SHALL NOT wait where an approval of a manual bolt names the commit.

#### Scenario: A take that a newer one replaces

- **WHEN** flume holds the newest take of main as withdrawn, a follow with nothing else to run looks, flume reads the newer take 20 seconds later, and the same happens once more some minutes later
- **THEN** the follow goes on, names no policy, and asks for the merge once the last take landed

#### Scenario: A take that stays withdrawn

- **WHEN** the newest take of main stays withdrawn for longer than six minutes, and nothing names the head
- **THEN** the follow ends with exit 1, naming the commit to look at and the command

### Requirement: A single pass leaves a replaced take to the follow

Where nothing names the head and flume's newest take was withdrawn or refused, a single pass SHALL wait, since a newer take can follow it, and SHALL name the follow. It SHALL NOT wait where an approval of a manual bolt names the commit.

#### Scenario: A single pass at a withdrawn take

- **WHEN** a single pass runs while flume holds the newest take of main as withdrawn, and nothing names the head
- **THEN** no merge is asked for, and the pass names the follow and no policy

### Requirement: An ask that found another head is made at the new one

Where flume says `head-changed` of the newest ask, the next pass SHALL ask at the head that flume's status then gives, by the next number, and Rollway's store SHALL hold both asks. While the status still gives the commit of that ask, no pass SHALL ask, and each SHALL say why. A follow SHALL go on by itself.

#### Scenario: A branch that moves as its merge is asked for

- **WHEN** flume takes main into a bolt's branch just before it reads the ask 1, and three more passes run
- **THEN** the merge is asked for once more, by the number 2 at the new head, and the store holds both asks

### Requirement: No number of an ask is used for a second ask

An ask at the same head that flume does not hold yet, or still works for, SHALL keep its number. A request that flume rejected, failed, canceled or found at another head SHALL be asked for again only by the next number, also by a run that starts anew.

#### Scenario: A run that stopped before it asked flume

- **WHEN** Rollway's store holds the ask 1 for a head, flume's store holds none, and a new run makes a pass
- **THEN** flume is asked by the number 1

#### Scenario: A follow that starts anew after an ask that never reached flume

- **WHEN** Rollway's store holds the ask 2 for a head, flume's store holds the canceled request 1 alone, and a follow starts anew
- **THEN** its first look finds that flume holds no ask 2, its next pass asks flume by the number 2, and neither the follow nor `rollway plan` says that the bolt waits for the person

#### Scenario: A follow that starts anew after an ask that flume rejected

- **WHEN** flume's store holds the canceled request 1 and the request 2, which it rejected, the bolt's place still shows the submission of the request 1 withdrawn, and a follow starts anew
- **THEN** its next pass asks flume by the number 3, and neither the follow nor `rollway plan` says that the bolt waits for the person

#### Scenario: A number that a person used

- **WHEN** flume's store holds a failed request 4 of the bolt's launch, and Rollway's store holds the ask 1
- **THEN** the next ask is by the number 5

### Requirement: An ask that flume holds by no number says so

Where flume knows no `flume merge`, a pass SHALL ask for the bolt's merge by `flume retry <place> --submission`, and SHALL say that no command of Rollway's takes the ask back.

#### Scenario: A flume with no requests to merge

- **WHEN** each unit of a bolt has ended, and flume's store gives no requests to merge
- **THEN** the merge is asked for by `flume retry`, and the record of the ask says that no command takes it back

### Requirement: A command takes the ask for a bolt's merge back

On a drive with no cloud, `rollway drop --bolt`, and `rollway bolt policy` with `manual`, SHALL take back the ask for the bolt's merge that stands: by `v1.BoltMergeCancelRequested`, and then by `flume merge <id> --number <n> --cancel`. The answer SHALL say whether that came in time, and with `--json` SHALL give it as `merge`, with `taken_back` and `words`.

#### Scenario: A bolt set to manual while its merge is asked for

- **WHEN** a bolt whose merge is under test is set to `manual`, and flume cancels the request
- **THEN** the answer says that the ask was taken back in time, and the bolt waits for an approval of its head

### Requirement: A bolt is dropped only where its merge did not come first

Where flume holds the ask for a bolt's merge by a number, the bolt's drop SHALL be written only once flume says that the request is canceled. It SHALL be refused where the merge came first or where flume does not say which came first. Where flume holds the ask by no number, the drop SHALL say that the ask stands and that the bolt can still land.

#### Scenario: A drop in time

- **WHEN** a member drops a bolt whose merge is under test, and flume cancels the request
- **THEN** the bolt is dropped, the answer says that the ask was taken back in time, and no pass asks for the merge again

#### Scenario: A drop that came too late

- **WHEN** a member drops a bolt whose merge is asked for, and flume says that the merge came before the cancel
- **THEN** nothing is dropped, the refusal says that the bolt has landed, and the next pass closes the bolt

#### Scenario: An ask with no number

- **WHEN** a member drops a bolt whose merge was asked for by `flume retry`
- **THEN** the bolt is dropped, and the answer says that the ask stands and that the bolt can still land

### Requirement: A drop is judged once more before the ask is taken back

The rules SHALL judge a bolt's signed drop at the head of the store once more before the ask for its merge is taken back. A plan that changed while the key signed SHALL refuse the drop and leave the ask as it stands.

#### Scenario: A plan that changes while the key signs

- **WHEN** a unit joins a bolt whose merge is asked for, between the read of the plan that a member signs its drop by and the cancel
- **THEN** the rules refuse the drop, and the ask for the merge stands

### Requirement: A refused drop says what became of the ask

Where a bolt's drop is refused after the ask for its merge was taken back, the refusal SHALL say what holds: that the ask is gone, and that the resident asks again once the merge is due, or where none runs `rollway host`; that the merge was asked for again since; or that the bolt has landed. A refused drop SHALL ask for no merge itself. Where it is not known whether the ask was taken back, the refusal SHALL say so, with the command that drops the bolt and the one that keeps it.

#### Scenario: A plan that changes while the ask is taken back

- **WHEN** a unit joins a bolt after its drop had the ask for its merge canceled, and before the drop is written, once while the resident runs and once with none
- **THEN** nothing is dropped, and the refusal says that the ask was taken back, first with `rollway run --follow` to see the work and then with `rollway host` to start it, and a run asks for the merge by the next number once the unit has landed

#### Scenario: A merge that lands as the plan changes

- **WHEN** a unit joins a bolt while its drop takes the ask back, and flume says that the merge came before the cancel
- **THEN** nothing is dropped, and the refusal says that the bolt has landed

### Requirement: A pass takes the ask for a merge back for a new unit

Where a bolt's merge is asked for and a unit of it is queued, a pass SHALL, unless the drive joins a cloud, write `v1.BoltMergeCancelRequested` of the newest ask, once. It SHALL then have flume cancel the request by its number, or, where flume holds the ask by none, ask sluice to withdraw the bolt's submission. It SHALL start no unit of the bolt until flume's status shows the withdrawal. The merge SHALL be asked for again, by the next number, once each unit of the bolt has ended.

#### Scenario: A unit added while the merge is under test

- **WHEN** a yes adds a unit to a bolt whose merge is under test, and a follow runs
- **THEN** the ask is taken back once, by its number where flume holds one and else by sluice's withdrawal, the unit starts from the bolt's branch once flume shows the withdrawal, and the merge is asked for a second time after the unit has landed

#### Scenario: A bolt that lands before its merge is taken back

- **WHEN** a yes adds a unit to a bolt whose merge is asked for, and the submission has landed before it is withdrawn
- **THEN** the bolt closes at that landing, the unit starts nowhere, and a follow ends with exit 1 naming the unit and that its bolt has landed without it

#### Scenario: A unit added to a bolt that has landed

- **WHEN** a proposal that adds a unit to a closed bolt is made or answered
- **THEN** the rules refuse it under the rule that a bolt is not open, before a security key is asked for

#### Scenario: A unit added while the drive joins a cloud

- **WHEN** a yes adds a unit to a bolt whose merge is asked for, on a drive that is joining a cloud, and a pass runs
- **THEN** the ask stands, nothing is written, and the pass names the unit with the join that it waits for

### Requirement: A follow says that an ask was taken back

A follow SHALL say once that a bolt's ask was taken back, and SHALL ask nothing of the person for a submission that Rollway took back. A submission that a person withdrew SHALL wait for the person.

#### Scenario: A submission that Rollway took back

- **WHEN** Rollway takes a bolt's ask back for a new unit, and flume then says that the withdrawn submission waits for a retry
- **THEN** the follow says that the ask was taken back, gives no command to the person, and asks for the merge itself once the unit has landed

### Requirement: A pass closes a bolt that has merged

Where flume's store holds the landed end of the place of a bolt's start, a pass SHALL write `v1.BoltClosed` once, with the branch that the start holds, and the commit and the time of that end. Where the rules refuse the close, the bolt SHALL stay open, and the answer SHALL say that it has merged and why it stays open. A follow SHALL end only once each merge that was asked for has landed.

#### Scenario: A bolt on main

- **WHEN** flume's store holds the landed end of a bolt's place, and a pass runs, and then a second
- **THEN** the store gains one `v1.BoltClosed`, and `rollway plan` gives the bolt as merged with its commit

#### Scenario: A bolt sent back

- **WHEN** the merge queue sends a bolt's merge back, and flume waits for the person
- **THEN** a follow gives the merge queue's words and the `flume retry` that answers, and goes on until the bolt lands

### Requirement: A pass names each unit that its bolt landed without

A queued unit of a bolt that closes SHALL stay queued, and one that came back SHALL stay so with its drop as its one command, and no pass SHALL start it there. Each pass SHALL name it, and say that its bolt has landed without it, so that a new plan moves it to another bolt or drops it.

#### Scenario: A unit moved to the next bolt

- **WHEN** a bolt has landed without a unit, and a yes moves that unit to a new bolt of the repository
- **THEN** the next follow starts the new bolt's place and then the unit from its branch, and ends with exit 0 once both have landed

### Requirement: rollway run is refused where the drive has the cloud

Where an account's `host.toml` attaches the drive's store of Rollway to the cloud, `rollway run` SHALL be refused, saying that the cloud's broker runs the drive's units. It SHALL ask flume nothing and write nothing.

#### Scenario: A drive with the cloud

- **WHEN** `rollway run` runs on a drive that an account's `host.toml` attaches
- **THEN** it is refused naming the drive and the broker, flume is asked nothing, and the store gains no event

### Requirement: A pass that cannot read flume first does nothing

Where flume does not answer the first read of a pass, or refuses it, `rollway run` SHALL be refused with flume's words, and SHALL ask for no launch and write nothing. Where the read after the launches fails, the starts SHALL stand, and the answer SHALL give each unit that flume launched as started, and flume's words once. The next pass SHALL read again.

#### Scenario: flume does not answer

- **WHEN** flume refuses the first read of a pass
- **THEN** `rollway run` is refused with flume's words, flume is asked to run nothing, and the store gains no event

#### Scenario: The read after the launches fails

- **WHEN** flume takes a unit's launch and refuses the read after it
- **THEN** the answer gives the unit as started with a null number, and flume's words, and the next pass asks for no second launch

### Requirement: A follow asks again where flume does not answer its first read

With `--follow`, a read that gets no answer in time SHALL be asked again, and SHALL not refuse the follow. Where flume says at a follow's first read that its host is not up, the follow SHALL say so once with flume's words, and SHALL ask again every 30 seconds, for as long as it does where flume stays silent.

#### Scenario: A follow whose first read is slow

- **WHEN** flume gives no answer in time to the first read of a follow, and answers the next
- **THEN** the follow is not refused, and its next pass does what is due

#### Scenario: A follow that begins before flume is up

- **WHEN** flume says at a follow's first reads that its host answers on no socket, and answers a later one
- **THEN** the follow says so once, and starts what is due once flume answers

### Requirement: The store is shut while flume works

`rollway run` SHALL hold the drive's store only while it reads or writes it, and SHALL hold it for no call to flume.

#### Scenario: Another command during a launch

- **WHEN** flume is asked for a read or a launch by a pass, and another opening of the drive's store is made before flume answers
- **THEN** that opening reads the plan

### Requirement: The answer gives each unit that the pass moved

The answer of `rollway run` SHALL give each unit started, merged and dropped, with its repository, its name and the number of its record in flume's store, a start's that of its launch, or null where none was read, each unit not started with why, each record that no run holds with why, and each change of a bolt. With `--json` it SHALL give them as one object, with an empty list for each that has none. A pass that did nothing SHALL say so.

#### Scenario: A pass as JSON

- **WHEN** a pass with `--json` merges one unit, starts a second, and has flume refuse a third
- **THEN** the object's `merged`, `started` and `not_started` each hold their unit, the first two with their numbers and the third with flume's words, and `dropped` and `unrecorded` are empty

#### Scenario: The command run whole

- **WHEN** the built `rollway run` runs with a stand-in `flume` first on its `PATH`, over a store whose approved plan has one unit
- **THEN** it exits 0, the stand-in was asked for the records, the folder and the launch, and `rollway plan` gives the unit as started

### Requirement: A pass reads flume's reason in each form that flume prints

Where flume refuses a call of `rollway run` and prints JSON, flume's words SHALL be the `message` of its `error`, else the `reason` of the `refusal` in its `refused`, else the whole JSON. A member of `error` that Rollway does not know, and a `kind` that it does not know, SHALL change nothing.

#### Scenario: A launch refused in the one form

- **WHEN** flume refuses a unit's launch and prints an `error` with a `kind`, a `message` and a `next`
- **THEN** the unit came back, and the answer gives that `message` alone as why

#### Scenario: A launch refused in today's form

- **WHEN** flume refuses a unit's launch and prints a `refused` whose `refusal` holds a `reason`
- **THEN** the unit came back, and the answer gives that `reason` alone as why

### Requirement: A follow says what each agent was given

Where an agent begins a stage of a unit, a follow SHALL say so in one record: that the agent plans, where the stage writes a plan, writes, where it writes the work, or else works. For the first stage of a unit's place it SHALL name what the unit's launch gave: the unit's words, and the claims that the unit makes hold, as the first one's name and how many more. Of a later stage, a later start or a fix it SHALL name nothing given. A later start that mends no failure SHALL read `goes on`.

#### Scenario: A unit with one claim

- **WHEN** a follow launches the unit titled `Greet a friend`, which makes `a-greeting-is-friendly` hold, and its agent begins the stage `code`
- **THEN** the plain follow says `code      Greet a friend  a Claude writes, with your words and the rule a-greeting-is-friendly`

#### Scenario: A unit with three claims, and one with none

- **WHEN** the agents of a unit with three claims and of a unit with no claim begin
- **THEN** the first line ends with the first claim's name and `and 2 more`, and the second with `with your words`

#### Scenario: A later stage

- **WHEN** a unit's place goes on from the stage `propose` to the stage `apply`, each with an agent of its own
- **THEN** the record of `propose` says that a Claude plans, and that of `apply` that a Claude writes, which names no words and no rule

#### Scenario: A follow that comes later

- **WHEN** a follow starts while a unit's agent is at work in its first stage, whose start flume gives
- **THEN** it says what the agent does, with the unit's words and its rules, and in a terminal at the time when the agent began

### Requirement: A follow says each new commit of an agent once

While an agent works at a stage, and once the stage has ended, a follow SHALL say each commit that is new on the unit's branch, oldest first, by its subject. It SHALL take the branch's head from flume's status, and the subjects from the host's clone. It SHALL pass over merges and the commits of the branch that the place was cut from. Where the clone does not give the commits, it SHALL say none and ask at the next look.

#### Scenario: Two commits between two looks

- **WHEN** an agent at `code` makes the commits `test: greet a friend` and `feat: say hello friend` between two looks at the unit titled `Greet a friend`
- **THEN** the plain follow says `code      Greet a friend  wrote: test: greet a friend`, then the same of `feat: say hello friend`, and neither again

#### Scenario: A branch that takes its base

- **WHEN** a unit's branch gains a merge of its base with two commits of another unit, and then one commit of its agent
- **THEN** the follow says the agent's commit alone

#### Scenario: A clone that does not answer

- **WHEN** the clone does not give the commits at one look, and gives them at the next
- **THEN** the follow says nothing of them at the first, and each once at the next

### Requirement: A follow says how many of a unit's tasks are done

Where flume's status gives the tasks of a unit, a follow SHALL say how many of them are done, at the stage that works, at each change of that number. It SHALL say nothing of a unit with no tasks, and nothing before the first task is done.

#### Scenario: Tasks that are ticked

- **WHEN** looks at the unit titled `Greet a friend` at `apply` find 0, then 3, then 3 and then 4 of 13 tasks done
- **THEN** the plain follow says `apply     Greet a friend  3 of 13 tasks done` once and then `4 of 13 tasks done` once

### Requirement: A follow says how each agent ended

Where a stage at which a follow said an agent has delivered, the follow SHALL say that the agent is done, how many commits it made at the stage, and how long it took. It SHALL say that the agent made no commit only where the branch's head did not move. It SHALL leave out the count where it does not know each commit, and the time where neither flume nor a look of its own gives the start. An agent that stopped short SHALL be said by what its place waits for alone.

#### Scenario: One commit

- **WHEN** a follow sees an agent of the unit titled `Greet a friend` begin `code`, make one commit and deliver 92 seconds after it began
- **THEN** the plain follow says `code      Greet a friend  done, 1 commit in 1 min 32 s`

#### Scenario: No commit

- **WHEN** an agent delivers and the branch's head is where it was at the agent's start
- **THEN** the follow says `done`, with no commit, and how long it took

#### Scenario: A start that nobody saw

- **WHEN** a follow starts while an agent works at a stage whose start flume does not give, and the agent then delivers
- **THEN** the follow says `done` and gives no time

### Requirement: In a terminal the last line says what an agent does now

Where a window shows a follow's text in a terminal with color, its last line SHALL be the look's live line: how many agents work and for how long the longest, how many ask, the person or an agent, and how many are held, with the note `Ctrl-C stops watching, the work goes on`. Where one agent alone works and waits for something it started, it SHALL say so, with since when and what. Records SHALL stand above it, and it SHALL be gone at the end. Elsewhere, and with `--json`, there SHALL be none.

#### Scenario: An agent at work

- **WHEN** 2 minutes and 10 seconds have passed since the one agent at work began, in a terminal
- **THEN** the live line's words are `1 at work for 2 min`

#### Scenario: An agent that waits for its checks

- **WHEN** flume's status gives the one agent at work as waiting, with its own task `run the suite` running since 4 minutes and 35 seconds
- **THEN** the live line's words are `1 waits for what it started 4 min ago: run the suite`

#### Scenario: Several agents

- **WHEN** three agents are at work at once, the first for 13 minutes, one unit asks the person and one is on hold
- **THEN** the live line's words are `3 at work for 13 min, 1 asks you, 1 held`

#### Scenario: A pipe

- **WHEN** the same run is followed with no terminal
- **THEN** it prints each record, no line that counts and no control sequence

### Requirement: A follow says once that flume is slow, and asks again

Where flume takes longer than 30 seconds for a read of a place, a follow SHALL say `Flume is slow to answer; the work goes on`, and SHALL go on with the other places, launches and ends. Where a read of its launches or of a clone gets no answer in time, it SHALL say `Flume is slow to answer; asked again in 30 s`, and ask again then, its first pass included. It SHALL say either once until flume answers in time.

#### Scenario: One slow status

- **WHEN** flume gives no answer in time to one status of a unit, and answers the next
- **THEN** the follow says once that flume is slow, never says `not recorded`, and goes on until the unit lands

#### Scenario: Three units under a flume that takes a minute

- **WHEN** flume takes 60 seconds for each answer about a place, and three units are at work, one of which asks a question
- **THEN** each unit is said as started and as landed, the question is said, flume's slowness is said once, and nothing reads as lost

#### Scenario: A slow read after a launch

- **WHEN** flume takes a unit's launch and gives no answer in time to the read after it
- **THEN** the follow says that the unit started and that flume is slow, and flume holds one launch of it

### Requirement: Only what the plan lacks reads as not recorded

`rollway run` SHALL say `not recorded` only of an end or an ask for a merge that the plan does not hold, with that the next pass sees to it. It SHALL say `not read` of what flume refuses to say, and neither of a read that got no answer in time.

#### Scenario: A start that a stopped run did not read

- **WHEN** the plan holds a unit's start, flume made its launch, and the run was stopped before it read that
- **THEN** the next pass says nothing of the unit as not recorded, and launches it no second time

### Requirement: A follow asks for a place in flume's short form

A follow SHALL learn each start and each end from `flume launches --after` its own position. It SHALL read what a place does by `flume status --line`, and ask for the whole status only where the line gives another stage, run or state, or, at most every 30 seconds, where the place can wait for a person. It SHALL read each place apart, so that a slow one holds back no other, no launch and no landing.

#### Scenario: An agent that works on

- **WHEN** six looks find a place at the same stage and run, working
- **THEN** flume is asked once for its whole status, and six times for its line

### Requirement: A follow ends where flume stays silent

Where flume gave no answer to any read for 30 minutes, a follow SHALL end with exit 1. It SHALL say that what flume did since is not recorded, that what runs goes on, and the command that follows it again.

#### Scenario: Flume stays silent

- **WHEN** flume gives no answer to any read for 30 minutes
- **THEN** the follow ends with exit 1, says once that what flume did since is not recorded, and gives `rollway run --follow` for the drive

### Requirement: A follow with --json gives the facts of an agent as fields

With `--json`, each record of an agent SHALL give its facts as fields beside those that each record has: the agent's program, the claims given by name and version and whether the unit's words were, a commit with its subject, the tasks done and in all, the number of commits, and the start and the end. The record of a slow flume SHALL give when it is asked again. Each time SHALL be RFC 3339 in UTC in a field whose name ends in `_at`, and a fact that is not known SHALL be null.

#### Scenario: The end of an agent as JSON

- **WHEN** a follow with `--json` says that an agent is done with one commit
- **THEN** the object gives `change` as `done`, `commits` as 1, `started_at` and `finished_at`, and `subject` and `tasks` as null

### Requirement: A follow with --json gives a hold as a field

With `--json`, the record of work that somebody holds SHALL give the hold as `hold`: `by`, `since_at`, `until`, what the place waited for `before`, and `let_go`, the command that ends the hold. Every other record SHALL give `hold` as null. A window SHALL read a record that lacks a member, or that has one it does not know.

#### Scenario: A record of another build

- **WHEN** a window reads a run's record with no `hold` and with a member that the window does not know
- **THEN** it reads the change that the record gives

### Requirement: Each call to flume ends at its limit

Rollway SHALL end each read of flume, and each ask that a planning run's place be done, and each ask that sluice withdraw a submission, at 30 seconds, but a follow's read of a place, which nothing waits for, at five minutes, each launch at one hour, and each ask for a bolt's merge, and each cancel of one by its number, at five minutes. A call that ends at its limit SHALL count as one that the program refused, with words that name the call and its limit.

#### Scenario: The limit of each call

- **WHEN** flume answers no call
- **THEN** a read ends at 30 seconds, and a follow's read of a place at five minutes, with words that name the read and its limit, a launch ends at one hour, and an ask for a merge ends at five minutes

### Requirement: A unit's launch names the unit's rules

The launch that Rollway asks of flume for a unit SHALL name each claim of the unit as a rule of the work, by `--rule <name>@<version>`, beside the brief. It SHALL name each once, at the version that the unit holds, in the unit's order. It SHALL name no other rule, and none for a unit with no claim. The launch of a bolt SHALL name none.

#### Scenario: A unit with two claims

- **WHEN** a pass asks flume to run a unit that holds the claims `b-rule@0123456789ab` and `a-rule@ba9876543210`, in that order
- **THEN** the launch gives `--rule b-rule@0123456789ab` and then `--rule a-rule@ba9876543210`, and its brief names both claims too

#### Scenario: A claim that a unit holds twice

- **WHEN** a pass asks flume to run a unit whose claims hold one claim at one version twice
- **THEN** the launch names that claim once, at its first place

#### Scenario: A unit with no claim

- **WHEN** a pass asks flume to run a unit with no claim
- **THEN** the launch gives no `--rule`

#### Scenario: A bolt and its units

- **WHEN** a follow launches a bolt and two units of it, each of which holds a claim
- **THEN** the bolt's launch gives no `--rule`, and the launch of each unit gives its own claim alone

### Requirement: A launch gives the title that its work lands under

Each launch of a unit SHALL give flume, by `--title`, the title of the unit, and each launch of a bolt's place the title of the bolt's goal with no full stop at its end, so that the history of main names the work by it (`flume-lands-a-place-under-its-title-and-its-kinds-type@5da0e64a820a`). Rollway SHALL add no type to a title.

#### Scenario: A bolt and its unit

- **WHEN** a pass launches a bolt whose goal is `Friends are greeted.` and its unit titled `Greet a friend`
- **THEN** the bolt's launch gives the title `Friends are greeted`, and the unit's `Greet a friend`

#### Scenario: A goal that opens with a title

- **WHEN** a pass launches a bolt whose goal is `Friends are greeted`, an empty line and `Each mail says hello.`
- **THEN** the bolt's launch gives the title `Friends are greeted`

### Requirement: A launch's title names no path of the computer

The title that a launch gives SHALL hold `<path>` in place of each path of the computer that a unit's title or a bolt's goal names, by weir's one reading of what a path is, since the history of main can be public (`no-tool-repeats-a-secret-or-a-private-name`). The plan SHALL keep the words as they were written.

#### Scenario: A title and a goal that name a path

- **WHEN** a pass launches a bolt whose goal is `Read /Users/ada/plans first.` and its unit titled `Fix ~/plans/a.md`
- **THEN** the bolt's launch gives the title `Read <path> first`, and the unit's `Fix <path>`

### Requirement: A launch's title is one line of at most 200 characters

The title that a launch gives SHALL be one line of at most 200 characters, cut after a whole word where it is longer, or within its first word where that alone is longer. It SHALL be the name in plain words where a unit's words open with no title or a bolt's goal says nothing.

#### Scenario: A unit with no title

- **WHEN** a pass launches the unit `greet-a-friend`, whose words open with no title
- **THEN** its launch gives the title `greet a friend`

#### Scenario: A goal of several lines with no title, or of more than 200 characters

- **WHEN** a pass launches a bolt with such a goal
- **THEN** its launch gives one line, which ends after the last whole word within 200 characters

### Requirement: In a terminal the live line says that flume is slow

Where a follow prints text to a terminal with color, its live line SHALL say that flume is slow, with for how long, and no record SHALL say it. Elsewhere one record SHALL say it.

#### Scenario: A slow place in a terminal

- **WHEN** flume takes longer than 30 seconds for the place of a unit at work, in a terminal with color
- **THEN** the live line says `Flume is slow to answer; the work goes on` with for how long, and no record says it

### Requirement: A follow names each unit by its title

The text of a follow SHALL name each unit by its title, and a bolt and its fix by the bolt's goal. In a terminal with color, a line with the time of day and the title SHALL stand above the records of a unit, again only where the unit changes, and each record SHALL give the time where it differs from the last one's, a mark of its state and what happened. No name of a stage and no id SHALL stand there, but in a command. Where the title is not known, the name SHALL stand.

#### Scenario: A made-up run

- **WHEN** a made-up run of six units, with a check that fails, a mended unit, a question and a unit on hold, is printed in color and plain, at 80 and at 120 columns
- **THEN** each is its snapshot; that in color gives each title above its unit's records and no stage; and in the plain one each record starts with its first word, and a longer one wraps at the width

#### Scenario: Two units in turn

- **WHEN** an agent of one unit writes a commit, then one of another, and then the first writes again, in a terminal
- **THEN** each title stands above its commit, the first unit's twice

### Requirement: In a terminal a run opens with how much it works on

In a terminal with color, the text of a follow SHALL open with `Rollway works on <n> units`, of the units of the plan that have not ended, or `1 unit`, with how many are at work and how many are to come at the right edge. Elsewhere, and with `--json`, it SHALL give no such line.

#### Scenario: Six units

- **WHEN** a follow starts in a terminal on a plan with three units at work and three queued
- **THEN** its first line is `Rollway works on 6 units`, with `3 at work, 3 to come` at the right edge

### Requirement: A follow says each check that failed with its reason

Where the merge queue fails a unit or a bolt, a follow SHALL ask sluice once for the checks that failed, and SHALL say each by name, with the reason that sluice gives: why it could not run, or which check it needs failed. Where sluice gives none, it SHALL give the command that shows what the check printed (`a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677`), and SHALL take no reason from that. Where sluice gives no answer in time or names no check, the queue's words SHALL stand.

#### Scenario: A check with a reason and one without

- **WHEN** the merge queue fails a unit, and sluice says that `check-static` failed and that `check-openspec` could not run since no host took it
- **THEN** the follow says `check-static failed` with the command that shows what it printed, and `check-openspec failed: could not run, no host took it`, each once

#### Scenario: A sluice that does not answer

- **WHEN** the merge queue fails a unit, and sluice gives no answer within its limit
- **THEN** the follow gives the words that flume holds of the failure, and goes on

### Requirement: A follow says a hold as a hold

Where a place that a follow looks at is on hold, the follow SHALL say once `held, by <who>, since <when>, until <what>`, with the hold's reason, as `rollway plan` says it (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`), and SHALL give no command that answers it. It SHALL say it again only where the hold changes. In plain text the record's first word SHALL be `held`, and its JSON SHALL give the hold as `hold`, with `command` as null.

#### Scenario: One on hold beside one that asks

- **WHEN** a follow looks at one place that the role `example/planner` holds back and at one whose agent asks a question
- **THEN** it says the hold with its reason and no command, and the question with the `flume retry` that answers it, and in a terminal the live line says `1 asks you, 1 held`

### Requirement: A follow says whom a question is for

Where flume says that an agent addressed its question to a role, the text of a follow SHALL say `asks <role>` with the question and no command, and its live line SHALL count it apart from what asks the person (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`). Its first word SHALL stay `waits`, and its JSON SHALL be that of each question.

#### Scenario: A question to a role

- **WHEN** an agent asks the role `design` a question, and another agent one that names nobody
- **THEN** the follow says `asks design` with the first question and no command, and `asks you` with the second and its `flume retry`, and in a terminal the live line says `1 asks you, 1 asks an agent`

### Requirement: A follow says which try mends a failure

Where an agent starts on a unit after the merge queue failed it, the text of a follow SHALL say that the agent mends it, and which try that is, counted from flume's number of the unit's submissions. Where flume gives no such number, it SHALL name no try.

#### Scenario: A second try

- **WHEN** the merge queue failed the first submission of a unit, and its agent starts again
- **THEN** the follow says `a Claude mends it, second try`

#### Scenario: A number that flume does not give

- **WHEN** the same happens and flume's status gives no number of submissions
- **THEN** the follow says `a Claude mends it`

### Requirement: A pass judges each amendment that Flume does not hold

On a drive with no cloud, a pass SHALL judge, after it asked for its launches, each amendment of the store that Flume does not hold with the place of its attempt, by the one function of Rollway's rules. It SHALL give the function what Rollway's store, Boom, the drive's ledger and Flume's own records hold. An amendment whose id Flume gives with the place SHALL be neither judged nor handed over again.

#### Scenario: A good amendment of a running unit

- **WHEN** a pass finds one amendment of a started unit, and the place's `amendments` in Flume are empty
- **THEN** Flume is asked once to keep the amendment, and the answer names it as handed over

#### Scenario: One that Flume holds

- **WHEN** a pass stopped after Flume kept an amendment, and a next pass runs
- **THEN** the next pass reads the amendment in the place's status, asks Flume to keep nothing, and names nothing of it

#### Scenario: A drive with no amendment

- **WHEN** a pass runs on a drive whose store holds no amendment
- **THEN** it reads Boom's log for none, and asks Flume for the status of no place for one

### Requirement: An amendment waits for the launch that a unit's start names

An amendment's attempt SHALL be the unit's by the launch's id that the unit's start names, and the plan alone SHALL say that the unit started. While Flume holds no launch of that id, the attempt SHALL have no place yet, also beside a launch by hand of the unit's name. Its amendment SHALL then be judged as that of any started unit, and one that no check refuses SHALL wait for the place.

#### Scenario: A launch that Flume has not confirmed

- **WHEN** the plan holds a unit's start, Flume does not run at its launch, and planning wrote an amendment for that launch
- **THEN** the pass and `rollway status` name the amendment as waiting for the unit's place, and the pass whose launch Flume takes hands it over

#### Scenario: A drop between the start and the launch

- **WHEN** a member drops the unit before Flume confirmed its launch
- **THEN** the unit is dropped, and the next pass that Flume answers asks for no launch and refuses the amendment with `ended`

### Requirement: An attempt whose launch Flume refused has ended

Where Flume refuses the launch that a unit's start names, each amendment of that attempt SHALL be refused with `ended`. The unit's next start SHALL have what the plan says then, and no amendment of the attempt before it.

#### Scenario: Flume refuses the launch

- **WHEN** Flume refuses the launch that an amendment waits for, the plan is changed, and the unit is tried again
- **THEN** the amendment is refused with `ended`, and the next launch has the plan's present words and rules

### Requirement: A unit whose ended try had an amendment waits for planning

A queued unit SHALL wait for planning, and SHALL NOT start, while a try of it that ended with nothing merged had an amendment that replaced a version which the unit still names in the plan. It SHALL start by itself once the plan names no such version, whatever words planning answered with, and in whatever order the retry, the amendment and the answer came. Nobody SHALL be asked to try it again.

#### Scenario: A try with an amendment, tried again

- **WHEN** a unit's try had an amendment and ended with nothing merged, and a member tries the unit again
- **THEN** each pass starts nothing and names the unit as not started, since it waits for planning, with the `rollway ask` that has planning answer

#### Scenario: Planning answers

- **WHEN** a plan that puts that unit on the rule as it stands is approved
- **THEN** the next pass starts the unit with no other retry, and its brief holds the plan's new words, and neither its older ones nor the amendment's

#### Scenario: Planning answers with the same words

- **WHEN** the approved plan changes the unit's versions and keeps its words
- **THEN** the next pass starts the unit

### Requirement: An amendment that no place took counts as one that a place took

Whether a place took the amendment of an ended try SHALL make no difference: one whose launch was refused, whose place ended before it, or that Flume did not keep SHALL have the unit wait too. What does not read SHALL NOT let the unit start.

#### Scenario: A place that ended before the amendment

- **WHEN** an amendment was written for a try whose place ended without it, and a member tries the unit again
- **THEN** each pass starts nothing, and says that the unit waits for planning

#### Scenario: A launch that Flume refused

- **WHEN** a unit has an amendment, Flume refuses the launch that its start names, and a member tries the unit again
- **THEN** each pass starts nothing, and says that the unit waits for planning

### Requirement: An amendment that was refused for what it is holds no unit back

An amendment of an ended try that is refused for `follows`, `claims` or `made_by`, judged as if the try worked still, SHALL NOT have its unit wait for planning. A version that a later one replaced since SHALL count as in force there. On a drive with the cloud, `rollway` SHALL count each amendment of an ended try where it shows the plan, since the broker alone knows which it refused.

#### Scenario: An amendment that no planning run made

- **WHEN** the one amendment of an ended try names no planning run of the drive, and a member tries the unit again
- **THEN** the next pass starts the unit

### Requirement: An amendment to a version that nobody accepted holds no unit back

An amendment of an ended try whose version Boom answers that it does not hold, or holds as proposed, SHALL be refused for `claims`, and SHALL NOT have its unit wait for planning. Where Boom gives no answer, the unit SHALL wait.

#### Scenario: An amendment to a version that nobody accepted

- **WHEN** the one amendment of an ended try names a version that Boom does not hold, or holds as proposed, and a member tries the unit again
- **THEN** the next pass starts the unit

### Requirement: A pass reads again whether a unit waits for planning

Each read of the plan in a pass SHALL say anew which units wait for planning. A unit that was due and waits for planning by the time that its start is written SHALL NOT start, and the pass SHALL say that it waits for planning. A follow that ends SHALL say it too of each such unit that is left.

#### Scenario: An amendment that comes before the start

- **WHEN** a unit is due that is tried again, and an amendment of its ended try is in the store when the pass reads the plan before the start
- **THEN** the pass starts nothing of it, and gives as its reason that it waits for planning

### Requirement: An amendment waits where its place is not known

Where Flume's records do not read, an amendment of work that is over SHALL wait where those records alone name the work's place, since nothing else says what the place took.

#### Scenario: Landed work with records that do not read

- **WHEN** a unit landed that started by its launch, its place took an amendment, and Flume does not give its records
- **THEN** the amendment waits, and is not named once the records read

### Requirement: Flume's own records say what a planning run is

A pass SHALL count an amendment's `made_by` as a planning run only where this host's Flume holds a place of that id, in this drive, whose kind is Rollway's planning kind, live or ended. It SHALL read Flume's records from their start for this, wherever its own position is. An amendment that names a host SHALL be refused with `made_by`, since a drive with no cloud gives none.

#### Scenario: A planning run that ended before the last pass

- **WHEN** an amendment names a planning run whose end Rollway read in an earlier pass
- **THEN** the pass finds it in Flume's records, and hands the amendment over

#### Scenario: A place that is no planning run

- **WHEN** an amendment names the place of the unit's own agent as its planning run
- **THEN** it is refused with `made_by`, and Flume is asked to keep nothing

### Requirement: An amendment goes to Flume whole and as it was written

A pass SHALL hand an amendment over by `flume amend <place> --amendment <file> --json`, whose file holds the event's whole `amendment`, unchanged. Flume's answer `kept` SHALL count as handed over, and the pass SHALL say where it is `queued`, that the work can land without it. Flume's answer `refused` SHALL count as a refusal for its reason, `landed` or `ended`. After a hand-over with none of the published answers, the attempt's later amendments SHALL wait for the next pass.

#### Scenario: Work in the merge queue

- **WHEN** Flume answers `kept` with `queued` as true
- **THEN** the amendment is handed over, and its words say that the work can land without it

#### Scenario: Work that landed meanwhile

- **WHEN** Flume answers `refused` with `landed`
- **THEN** the answer names the amendment as refused with `landed`

#### Scenario: Flume does not answer

- **WHEN** an attempt has two good amendments, and Flume gives no answer to the first
- **THEN** both wait, the first with Flume's words, the second is not handed over, and the next pass reads the place's status before it asks again

### Requirement: An amendment that Flume does not keep stops none after it

Flume's answer `not_kept` SHALL be final for that amendment's id: the pass SHALL name it as `not_kept` with Flume's reason, one of `secret_in_words`, `secret_in_change`, `path_in_words`, `path_in_change`, `no_agent`, `follows` and `other`. The pass SHALL then judge the attempt's later amendments as if that one was not there, and SHALL hand over those that the rules let through. The words SHALL NOT repeat what Flume found.

#### Scenario: A path in the first of three

- **WHEN** an attempt has three amendments, Flume answers the first `not_kept` with `path_in_words`, the second follows the first, and the third follows none
- **THEN** the answer names the first as `not_kept` with that reason and the second as refused with `follows`, and the third is handed over

#### Scenario: Each reason

- **WHEN** Flume answers `not_kept` with each of its seven reasons
- **THEN** the answer gives each reason as Flume's word, and words that say what it means

### Requirement: What cannot be read makes an amendment wait

Where Boom, the ledger or the status of an open attempt's place cannot be read, or Flume's status gives no `amendments`, each amendment that needs it SHALL wait, with the words of what did not read, and SHALL NOT be refused. The rest of the pass SHALL go on.

#### Scenario: Boom does not answer

- **WHEN** a pass launches one unit, and Boom does not answer for an amendment of another
- **THEN** the unit is started, and the answer names the amendment as waiting, with Boom's words

#### Scenario: Boom answers for a claim and not for what it superseded

- **WHEN** a unit rests on two claims, a newer version of the first supersedes the second, and Boom gives the versions of the first and does not answer for what the newer one supersedes, for one amendment that names both or for two that name one each
- **THEN** the amendment that replaces the second claim waits, with Boom's words, and each later one of the attempt waits for it

#### Scenario: A Flume that knows no amendments

- **WHEN** Flume's status of the place has no `amendments`
- **THEN** the amendment waits, the words say that this Flume takes none, and Flume is asked to keep nothing

### Requirement: Work that is over stays answered after its place is gone

Where Flume removed the place of an attempt that is over, a pass SHALL read from Flume's store how the place ended and which amendments it took, since the store keeps both. Each amendment that the place did not take SHALL stay refused with `landed` or `ended`, as before the removal, and one that it took SHALL NOT be named. Where Flume's store does not say which amendments the place took, the amendment SHALL wait with words that say so.

#### Scenario: A place that Flume removed

- **WHEN** a pass refuses an amendment with `landed`, Flume removes the place, and a second pass runs
- **THEN** the second pass refuses the amendment with `landed`, in the same words

#### Scenario: One that the removed place took

- **WHEN** a place took one amendment and landed before a second came, and Flume removed it
- **THEN** a pass names the second alone, as refused with `landed`

#### Scenario: Another attempt of the same name

- **WHEN** an attempt was dropped and its place removed, and the unit's next attempt works in a place of the same name
- **THEN** an amendment of the first attempt is refused with `ended`, and Flume is asked to keep nothing for the second

### Requirement: The answer gives each amendment and why

The answer of `rollway run` SHALL give `amendments`, each with its unit's repository and name, its launch, its id, `answer` as `handed_over`, `waits`, `refused` or `not_kept`, its `reason` where it is refused or not kept, and its words. It SHALL hold an empty list where there is none. As text each SHALL be one line. Rollway SHALL write no event of a refusal, and each pass SHALL judge again what Flume does not hold.

#### Scenario: One of each, as JSON

- **WHEN** a pass with `--json` hands one amendment over, finds one that waits for an accept and refuses one with `claims`
- **THEN** `amendments` holds the three with their `answer`, and `reason` is `claims` for the third and null for the others

#### Scenario: The same refusal in a next pass

- **WHEN** a second pass runs after one that refused one amendment for each of the five reasons, and no record changed
- **THEN** its `amendments` are the same JSON, and the store gained no event

### Requirement: A follow says each answer for an amendment once

A follow SHALL give a record where an amendment is handed over, waits, is refused or is not kept, and SHALL give it again only where its answer, reason or words changed. It SHALL keep the amendments of one unit apart by their ids. It SHALL read an attempt that is over once.

#### Scenario: A refusal that stays

- **WHEN** three passes of a follow refuse the same amendment for the same reason
- **THEN** the follow says it once

#### Scenario: Two amendments of one unit

- **WHEN** one amendment of a unit is refused and another waits, over two passes, and then the second is handed over
- **THEN** the follow gives three records: the refusal, the wait and the hand-over

### Requirement: A follow looks again while an amendment waits

While work of the plan runs and an amendment waits, a follow SHALL make its next pass no later than a minute and one look after the last one, though neither Flume's records nor Rollway's store moved.

#### Scenario: The accept arrives while the agent works

- **WHEN** an amendment waits for an accept, the unit's agent works on, and Boom's log then gives the accept
- **THEN** the follow hands the amendment over within two minutes, with nothing else changed

### Requirement: The store is shut while a pass reads for an amendment

A pass SHALL hold the drive's store for no call to Boom or to Flume that it makes for an amendment.

#### Scenario: Another command during a hand-over

- **WHEN** Boom is asked for a claim, or Flume to keep an amendment, and another opening of the drive's store is made before the answer
- **THEN** that opening reads the plan

### Requirement: A unit's start is in the plan before its launch is asked for

A pass SHALL write `v1.WorkAttemptStarted` of a unit at the head of Rollway's store, and SHALL ask flume for the unit's launch only once the store holds that event. Where the store or the rules do not take the start, it SHALL ask flume for nothing of the unit, and the answer SHALL name the unit as not started, with why (`a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4`).

#### Scenario: The plan during the launch

- **WHEN** another command reads the plan while flume is asked for a unit's launch
- **THEN** the plan holds the unit as started

#### Scenario: A start that the store does not take

- **WHEN** a unit is moved to another bolt between the pass's read of the plan and the write of the unit's start
- **THEN** the rules refuse the start, flume is asked for nothing of the unit, and the answer names it as not started

### Requirement: The launch of a unit's try has one id

The id of a unit's launch SHALL be made from the drive, the unit and the number of the try, which is one past the unit's tries that ended. The start SHALL hold the id and the number, and each ask of flume for that try SHALL give the id. The next try SHALL have another (`a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`).

#### Scenario: Two tries

- **WHEN** a unit's place is dropped, the unit is tried again, and a pass runs
- **THEN** the first start holds the attempt 1 and the second the attempt 2, each with an id of its own, and flume was asked once by each

### Requirement: A start whose launch flume does not hold is asked for again

Before it starts other units, a pass SHALL ask flume for the launch of each started unit whose start names a launch that flume's store does not hold, by the same id, from the branch that the start holds. It SHALL write no second start.

#### Scenario: A stop between the start and the ask

- **WHEN** a pass is stopped once the plan holds a unit's start and before flume is asked, and another pass runs
- **THEN** flume is asked once for the launch by the id that the start names, and the plan holds one start of the unit

#### Scenario: A stop before flume's answer

- **WHEN** flume makes a unit's place, and the pass is stopped before it gets the answer
- **THEN** the next pass finds the launch in flume's store and asks for none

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

### Requirement: A unit's launch is never asked for without its id

Where flume does not take the id of a unit's launch, Rollway SHALL NOT ask for the launch with none, since nothing would tell its place from another. Where flume refuses the launch for its id, or does not know the option, the unit SHALL come back with flume's words.

#### Scenario: A flume that gives the ids itself

- **WHEN** flume refuses a unit's launch because the launches of the drive get their ids from flume
- **THEN** flume was asked once, and the unit came back with flume's words

#### Scenario: A flume that knows no id

- **WHEN** flume answers a unit's launch with the error of an option that it does not know
- **THEN** flume was asked by the id alone, one end of the try is written, refused, and the unit came back with flume's words

### Requirement: flume says which branch is a repository's default

Rollway SHALL ask flume for the default branch of the repository of a unit with no bolt, before it writes the unit's start. Where flume gives none, it SHALL write no start of the unit, and the answer SHALL name the unit and why.

#### Scenario: A default branch with another name

- **WHEN** a pass starts a unit with no bolt in a repository whose default branch is `trunk`
- **THEN** the start holds the branch `trunk`, and the launch names it as its base

#### Scenario: A flume that gives no default branch

- **WHEN** flume refuses to say how it holds the unit's repository
- **THEN** the unit stays queued, flume is asked for no launch of it, and the answer names it with flume's words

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

### Requirement: Each refusal of a pass is written by itself

Where flume refuses the launches of several units in one pass, Rollway SHALL write the end of each in a write of its own. Where the store does not take one, the answer SHALL name that unit as not recorded, with why, and the end of each other SHALL be written.

#### Scenario: Two refusals, one with a path in its words

- **WHEN** flume refuses the launches of two units in one pass, the first in words that hold a path
- **THEN** the plan holds the end of each, and both units came back with their own words

#### Scenario: Two refusals, one that the store does not take

- **WHEN** flume refuses the launches of two units in one pass, and another command ended the first one's try meanwhile, so that the rules refuse its end
- **THEN** the second unit's end is written and it came back, and the answer names the first alone as not recorded

### Requirement: A queued unit starts only on rules in force

Before it starts anything, a pass SHALL ask Boom which version is in force in the place of each that a queued unit names. A unit that names a replaced one SHALL NOT start, tried before or not, and the answer SHALL name it as not started, since it waits for planning, with the command that lets it go on. It SHALL start by itself once an approved plan puts it on the versions in force, with those words and versions in its brief.

#### Scenario: A rule accepted anew while the unit is queued

- **WHEN** a unit is queued, a member accepts a newer version of its rule, and a pass runs
- **THEN** flume is asked to run nothing of the unit, and the answer says that it waits for planning, with the `rollway ask` of that rule

#### Scenario: Planning keeps the unit

- **WHEN** an approved plan changes that unit's versions and keeps its words
- **THEN** the next pass starts the unit, and its brief names the version in force and not the older one

#### Scenario: A yes to a plan on an older version

- **WHEN** a proposal waits, a newer version of its unit's rule is accepted, and a member approves the proposal
- **THEN** the next pass does not start the unit, and says that it waits for planning

#### Scenario: A rule that another superseded

- **WHEN** a rule of another name superseded the one that a queued unit names, and was itself amended since
- **THEN** the unit waits for planning, and its command names the rule in force

### Requirement: A pass asks Boom again right before it writes a start

After it has gathered all else of a unit's launch, and before it writes the unit's start, a pass SHALL ask Boom anew for the unit's rules. It SHALL write no start of a unit that then waits for planning or whose rules Boom does not give.

#### Scenario: An accept while an earlier launch is made

- **WHEN** two units are due, and a newer version of the second's rule is accepted while flume is asked for the first
- **THEN** the pass starts the first alone, and says that the second waits for planning

### Requirement: A start with Boom away says so

Where Boom does not run, does not answer in time or does not give a version that a unit names, the pass SHALL NOT start the unit, and SHALL name it as not started, with that it waits for Boom, and Boom's words. It SHALL still start each unit that names no rule, and do all else that it does. After a call that Boom did not answer, the pass SHALL make no other call for the versions in force.

#### Scenario: Boom does not run

- **WHEN** a pass runs with two queued units with rules and one with none, and Boom does not run
- **THEN** flume is asked to run the one with no rule, the answer names the other two as waiting for Boom with why, and Boom was asked once for the versions in force

#### Scenario: Boom answers again

- **WHEN** the next pass runs, Boom answers, and nothing was replaced
- **THEN** it starts both units

#### Scenario: A version that Boom does not hold

- **WHEN** Boom answers for a rule, and does not hold the version that the unit names
- **THEN** the unit is not started, and the words name that version

### Requirement: A follow asks Boom again while a unit waits for it

While work of the plan runs and a unit is not started because Boom did not say its versions in force, a follow SHALL make its next pass no later than a minute and one look after the last one. Where nothing else runs, it SHALL end with exit 1, naming the unit with Boom's words.

#### Scenario: Boom comes back while an agent works

- **WHEN** Boom does not answer for a queued unit, another unit's agent works on, and Boom then answers
- **THEN** the follow starts the unit within two minutes, with nothing else changed

#### Scenario: Nothing else runs

- **WHEN** the one unit of a plan waits for Boom
- **THEN** the follow ends with exit 1, and its words name the unit and that it waits for Boom

### Requirement: The store is shut while a pass asks for the versions in force

A pass SHALL hold the drive's store for no call to Boom that it makes for the versions in force.

#### Scenario: Another command during the call

- **WHEN** Boom is asked for a rule's version in force, and another opening of the drive's store is made before the answer
- **THEN** that opening reads the plan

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

A pass SHALL ask flume for the place of each open bolt whose start names a launch that flume's store does not hold, by the same id and from the branch that the start holds, before it starts a unit of the bolt. It SHALL write no second start. Where flume did not run or gave no answer, or says that its host was not reached, did not run the launch or gave no answer, the bolt SHALL stay started, and the answer SHALL name it as not started, with why.

#### Scenario: A stop between a bolt's start and the ask

- **WHEN** a pass is stopped once the plan holds a bolt's start and before flume is asked, and another pass runs
- **THEN** flume is asked once for the place by the id that the start names, and the plan holds one start of the bolt

#### Scenario: A stop before flume's answer for a bolt

- **WHEN** flume makes a bolt's place, and the pass is stopped before it gets the answer
- **THEN** the next pass finds the launch in flume's store, asks for none, and starts the bolt's first unit

#### Scenario: A flume whose host broke off at a bolt's launch

- **WHEN** flume answers a bolt's launch with exit 1 and the reason that its host was given the command and gave no answer, or that its host answers on no socket, and takes the launch at the next pass
- **THEN** no end is written, the first answer names the bolt as not started with flume's words, and the next pass asks by the same id and starts it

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

Where the plan holds no start of an open bolt with a unit that was not dropped, a pass SHALL write one, also where each of its units has started or merged. While the drive joins a cloud, it SHALL write one only where a unit has started or merged. Where flume's store holds a launch by the id that the start names already, the pass SHALL ask flume for no launch, and the bolt SHALL go on in that launch's place.

#### Scenario: A bolt that an older Rollway launched

- **WHEN** flume's store holds the live place of a bolt by the id of its first try, each unit of the bolt has merged, its merge is asked for, and the plan holds no start of it
- **THEN** a pass writes the bolt's one start, asks flume for no launch and for no second merge, and the bolt closes once its place lands

#### Scenario: A bolt with no start while the drive joins a cloud

- **WHEN** a pass runs on a drive that is joining a cloud, over an open bolt that the plan holds no start of and whose one unit is queued
- **THEN** the pass writes no start of the bolt and asks flume for no launch

### Requirement: An end that a bolt's plan cannot hold is named

Where the place of a bolt's start ended done, with an outcome that Rollway does not know, landed with no commit, or in a record that does not read, Rollway SHALL write nothing for it. Each pass SHALL name the bolt as not recorded, with why and `rollway drop --bolt`, and SHALL start nothing of the bolt. A follow SHALL end with exit 1 naming it.

#### Scenario: A bolt's landing with no commit

- **WHEN** flume's store holds the landed end of a bolt's place with no commit, and two passes run
- **THEN** the plan gains no event of the bolt, and each answer names it with why and the command that drops it

### Requirement: A pass has flume drop the place of a launch that was taken back

Each pass SHALL look in flume's store for each launch of a unit that the plan holds as ended `canceled`, by its id alone. Where flume holds a live place for it, the pass SHALL have flume drop that place before it asks flume for any launch or merge, and SHALL say so with the unit. It SHALL write no event for it, and SHALL touch no place of another launch (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@fcbe02b90112`).

#### Scenario: A place that flume made after the drop

- **WHEN** a member dropped a unit whose launch flume never confirmed, flume's store then gives a live place for that launch, and two passes run
- **THEN** the first pass has flume drop that place once and says so, neither asks for a launch, and the second has nothing dropped

#### Scenario: Before other work

- **WHEN** flume holds a live place for a launch that was taken back, and another unit's turn has come
- **THEN** flume is asked to drop the place first, and then for the launch of the other unit

#### Scenario: Another place of the same name

- **WHEN** a launch was taken back, and flume holds a live place of the unit's repository, kind and name that another launch made
- **THEN** no pass has that place dropped

### Requirement: A place whose agent works is dropped by force after a wait

Where flume refuses to drop such a place because its agent is not quiet, the pass SHALL wait 60 seconds and then ask once more with `--force`. It SHALL force no drop that flume refused for another reason.

#### Scenario: An agent at work

- **WHEN** flume refuses the drop since the place's agent is not quiet
- **THEN** 60 seconds later flume is asked for the same drop with `--force`, and the pass says that the place is dropped

### Requirement: Work that landed after its launch was taken back stands

Where the place of a launch that was taken back has landed and its unit is dropped, a pass that reads that end SHALL say that the work landed after the drop, on which branch and at which commit, and that nothing is undone. It SHALL write no event for it, and SHALL ask flume to drop nothing. A follow SHALL say it once.

#### Scenario: A landing after the member's drop

- **WHEN** a member dropped a unit whose launch flume never confirmed, and flume's store then gives that launch and its landing at a commit
- **THEN** the pass names the unit, the branch and the commit, the unit stays dropped, and the store gains no event

### Requirement: A place that flume did not drop is named with its command

Where flume does not drop such a place, the pass SHALL name the unit with why and the `flume drop` that ends the place, and SHALL go on with the other work. The next pass SHALL read flume's store again, and ask for the drop again only where the place is still live there. A follow with nothing else left SHALL then end with exit 1 naming it (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`).

#### Scenario: A drop that flume refuses

- **WHEN** flume refuses in words of its own to drop the place, and a follow runs over a plan with nothing else left
- **THEN** the follow says it once with flume's words and the command, and ends with exit 1

#### Scenario: A drop with no answer that happened

- **WHEN** flume gives no answer to the drop, and its store then holds the place as dropped
- **THEN** the next pass asks for no second drop

### Requirement: A follow looks once more for a launch that was taken back

Where nothing else of the plan is left to run, and flume's store holds no launch for one that was taken back, a follow SHALL make one more pass after a wait, and SHALL end once flume has answered it. Where flume refuses or gives no answer to the first read, a follow over such a plan SHALL ask again, as in a later pass. The next run SHALL look again.

#### Scenario: A place that shows at the second look

- **WHEN** a follow over a plan with one launch that was taken back finds nothing in flume's store, and flume holds its place at the next look
- **THEN** the follow has flume drop that place, and ends with exit 0

#### Scenario: A flume that is away at first

- **WHEN** flume refuses the first read of such a follow, and then answers that it holds no such launch
- **THEN** the follow says once that flume's store was not read, and ends with exit 0 once flume has answered

#### Scenario: A follow with nothing taken back

- **WHEN** a follow runs over a plan with nothing left and no launch that was taken back
- **THEN** it makes one pass, and ends with exit 0

### Requirement: An ask that flume drop a place ends at five minutes

Rollway SHALL end each ask that flume drop a place at five minutes, and SHALL count one that ended there as not dropped, with words that name the call and its limit.

#### Scenario: The limit of the drop

- **WHEN** flume gives no answer to the drop of a place
- **THEN** the call ends at five minutes, with words that name `flume drop` and its limit

### Requirement: A follow starts work again that a restart cut off

Where the question that a place waits on has `cut_off_by`, a follow SHALL ask flume, as the place's caller, for the retry of that stage by the key of the question. It SHALL do so for the place of a unit, of a bolt whose merge was asked for, and of a live fix. It SHALL judge by `cut_off_by` alone, and SHALL write no event of it (`rollway-has-a-resident-rollway-host@809eca224870`).

#### Scenario: A stage cut off before its first commit, and one after it

- **WHEN** a restart cut off the stage of one unit before its first commit and that of another after it, and a follow runs
- **THEN** flume gets one retry of each by the key of its question, both units land, and Rollway's store holds no event but those of their starts and landings

#### Scenario: A bolt and a fix cut off

- **WHEN** a restart cut off a stage in the place of a bolt whose merge was asked for, and in another run the stage of a bolt's live fix
- **THEN** each gets one retry by the key of its question, and the bolt lands

### Requirement: What no restart cut off waits as before

A follow SHALL ask for no retry of a stage whose question has no `cut_off_by`, or one that it does not know, or that somebody holds. That question SHALL be said as before, with the command that answers it, or as a hold. No single pass and no wait of `rollway ask` SHALL ask for such a retry.

#### Scenario: A question, and an agent lost for another reason

- **WHEN** a follow looks at a unit whose agent asks a question and at one whose agent was lost, neither with `cut_off_by`
- **THEN** flume gets no retry, and the follow says of each that it waits, with its `flume retry`

#### Scenario: A single pass

- **WHEN** `rollway run` makes its pass while a restart has cut off a unit's stage
- **THEN** flume gets no retry

#### Scenario: A planning run that was cut off

- **WHEN** a restart cut off a stage of a planning run that `rollway ask` waits for
- **THEN** flume gets no retry, and the wait ends as for any stage that failed

### Requirement: One stop gives one retry

Where an ask for such a retry gets no answer in time, or the follow ends before it reads one, the next look that still finds the question SHALL ask by the same key, at most once every 30 seconds. A question with another key SHALL get a retry of its own (`each-wait-of-a-place-on-its-caller-is-one-question@288cbc33acd4`).

#### Scenario: A run that ends before its answer

- **WHEN** flume takes a retry, the follow is stopped before it reads the answer, and a follow is started again
- **THEN** flume holds one retry of the question, and the unit lands

#### Scenario: An answer that never comes

- **WHEN** flume takes a retry, gives no answer to it, and still shows the question at the next look
- **THEN** the follow asks again by the same key, flume refuses that as answered, one agent was started, and the unit lands

#### Scenario: Two restarts within ten minutes

- **WHEN** a restart cuts off a unit's stage, the stage runs again, and a second restart cuts it off within ten minutes
- **THEN** flume gets two retries, each by the key of its own question, and the unit lands

### Requirement: A follow says that cut-off work goes on

A follow SHALL say once for each such question, under the unit's title, `goes on: the computer was restarted while its agent worked`, or after a sign-out `goes on: you signed out while its agent worked`. It SHALL give no command, and its live line SHALL NOT count the place among what asks. With `--json` the record's `change` SHALL be `goes_on`.

#### Scenario: A restart and a sign-out

- **WHEN** a follow finds one unit cut off by `computer_stopped` and one by `user_signed_out`
- **THEN** it says each unit's own line once and that neither waits, and then that the agent of each goes on

### Requirement: A retry that flume keeps refusing is left to the person

Where flume refused such a retry twice in a row, or the question still stands 30 minutes after the first ask, the follow SHALL say that the work waits for the person, once, with the question's words, why flume did not start it, and the `flume retry` that starts it. It SHALL still ask by the same key, and SHALL say the work that then goes on.

#### Scenario: Two refusals

- **WHEN** flume refuses the retry of a cut-off stage twice in words of its own, and takes the third
- **THEN** the follow says that the work goes on, then once that it waits, with flume's words and the `flume retry`, and then that the agent goes on, until the unit lands

#### Scenario: One refusal

- **WHEN** flume refuses the first retry of a cut-off stage and takes the second
- **THEN** the follow never says that the unit waits

### Requirement: A retry holds back no other place

Each ask for such a retry SHALL end at five minutes, and SHALL hold back no look at another place, no launch and no landing (`a-call-that-can-wait-never-holds-a-queue@86cf773b3995`).

#### Scenario: A slow retry beside another unit

- **WHEN** flume takes four minutes to answer the retry of one unit, and another unit lands meanwhile
- **THEN** the follow says the landing before the retry is answered

#### Scenario: The limit of the retry

- **WHEN** flume gives no answer to the retry of a stage
- **THEN** the call ends at five minutes, with words that name `flume retry` and its limit

### Requirement: Nothing new starts while a drive joins a cloud

While a drive joins a cloud, a pass SHALL write no start of a unit or of a bolt and ask flume for no launch but one whose start the plan holds. It SHALL ask whether new work may start at its beginning and again right before each start. Where that is not known, it SHALL start nothing new either, and SHALL say why. `rollway run` and the resident's run SHALL each keep this.

#### Scenario: A pass over new work

- **WHEN** `rollway run` makes a pass on a drive that is joining a cloud, with a queued unit in a bolt that never started and one in no bolt
- **THEN** no start is written, flume is asked for no launch, and the pass names each unit with the join that it waits for

#### Scenario: A join that begins during a pass

- **WHEN** two units have their turn, and the drive begins to join a cloud once the first was launched
- **THEN** the second is not started, and the pass says that it waits for the join

#### Scenario: An answer that does not come

- **WHEN** it is not known whether the drive is joining a cloud, and one unit is at work and another is queued
- **THEN** the first goes on, the second is not started, and the pass says why

### Requirement: What has started goes on to its landing while a drive joins a cloud

While a drive joins a cloud, each started unit SHALL go on to its end, and flume SHALL be asked for a launch that the plan holds and flume does not. The place of a bolt that has started, or of which a unit has started or merged, SHALL be due where the bolt has none, and the merge of a bolt SHALL be due as at any other time.

#### Scenario: A bolt whose last unit is at work

- **WHEN** a follow runs on a drive that is joining a cloud, over a bolt whose one unit is at work, and the unit then lands
- **THEN** the bolt's merge is asked for, the bolt lands, and the follow ends

#### Scenario: A start that flume never had

- **WHEN** the plan holds the start of a unit whose launch flume does not hold, and the drive is joining a cloud
- **THEN** flume is asked for that launch by its id

### Requirement: A follow ends where only a join holds the plan back

A follow SHALL ask again each minute whether new work may start, while something still runs, and SHALL start what is due once it may. Where all that is left waits for the join, it SHALL end with exit 1, and say that the drive is joining a cloud, since when, and which units wait for it. It SHALL not say that only a person can take these further.

#### Scenario: A join that is given up while a unit runs

- **WHEN** one unit is at work, another waits for the join alone, and the join is given up
- **THEN** the follow starts the second within a minute, with no new yes

#### Scenario: Only the join is left

- **WHEN** the last started unit of a drive that is joining a cloud lands, and a queued unit is left
- **THEN** the follow ends with exit 1 and names the unit, the join and its time

### Requirement: A brief gives the notes that were written on the unit's bolt

Where a member wrote notes on a yes for some bolts of a proposal, the brief of a unit's launch SHALL give them only to the units that the yes named. It SHALL give no notes of a send back that came once the unit was work.

#### Scenario: Two yeses with notes

- **WHEN** a member approves bolt A with one note and then bolt B with another, and a unit of each is launched
- **THEN** each brief holds the note of its own yes alone
