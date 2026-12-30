# Spec Delta

## ADDED Requirements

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

Wherever a run stops, runs that begin after it SHALL bring the plan to the same end as one that never stopped. The plan SHALL then hold one start for each try, and flume one place for each launch.

#### Scenario: Each point of a run

- **WHEN** a run over a bolt of two units is stopped before or after any one of its calls to another program, and is started again until nothing is left
- **THEN** both units merged, the plan holds one start of each, and flume holds one launch of each

#### Scenario: A stop after a refusal

- **WHEN** flume refuses a unit's launch, and the pass is stopped before it writes that end
- **THEN** the next pass asks by the same id, and the plan then holds one end of the try, refused, with flume's words

### Requirement: A unit's launch is never asked for without its id

Where flume does not take the id of a unit's launch, Rollway SHALL NOT ask for the launch with none, since nothing would tell its place from another. Where flume refuses the launch for its id, the unit SHALL come back with flume's words. Where flume does not know the option, the answer SHALL name the unit as not started, and a later pass SHALL ask again.

#### Scenario: A flume that gives the ids itself

- **WHEN** flume refuses a unit's launch because the launches of the drive get their ids from flume
- **THEN** flume was asked once, and the unit came back with flume's words

#### Scenario: A flume that knows no id

- **WHEN** flume answers a unit's launch with the error of an option that it does not know
- **THEN** flume was asked by the id alone, no end is written, and the answer names the unit as not started with flume's words

### Requirement: flume says which branch is a repository's default

Rollway SHALL ask flume for the default branch of the repository of a unit with no bolt, before it writes the unit's start. Where flume gives none, it SHALL write no start of the unit, and the answer SHALL name the unit and why.

#### Scenario: A default branch with another name

- **WHEN** a pass starts a unit with no bolt in a repository whose default branch is `trunk`
- **THEN** the start holds the branch `trunk`, and the launch names it as its base

#### Scenario: A flume that gives no default branch

- **WHEN** flume refuses to say how it holds the unit's repository
- **THEN** the unit stays queued, flume is asked for no launch of it, and the answer names it with flume's words

## MODIFIED Requirements

### Requirement: One pass records, launches and records

`rollway run` without `--follow` SHALL make one pass over its drive and end. It SHALL first record each end of the plan's units that flume's store holds and no run of the plan does. It SHALL then write the start of each unit that is due and ask flume for its launch, and do what is due of each bolt. Where it asked for a launch, it SHALL then record what flume's store holds since its first read.

#### Scenario: A unit launched and recorded in one pass

- **WHEN** a pass runs on a drive with one queued unit whose turn has come, and flume's store holds nothing of it
- **THEN** Rollway's store holds the unit's start, written before flume was asked, and flume is asked once to run the unit

#### Scenario: A merge that brings a unit's turn

- **WHEN** a pass reads the landed end of a started unit, and a queued unit waits for that unit alone
- **THEN** the pass records the merge, and asks flume to run the queued unit

#### Scenario: Nothing to do

- **WHEN** a pass runs on a drive whose plan has no unit whose turn has come, and flume's store holds nothing past the position
- **THEN** flume is asked to run nothing, and Rollway's store gains no event

### Requirement: A unit's turn comes when it can start and its bolt has not come back

A unit's turn SHALL have come where Rollway's rules take its start against the plan as it stands and its bolt, if it has one, has not come back. Rollway SHALL start no other unit. It SHALL start them in the order of the repositories' names, each repository's bolts in the order of its line and then its units with no bolt.

#### Scenario: Each unit whose turn has come

- **WHEN** the property runs over each standing that a sequence of acts makes from an empty plan
- **THEN** the rules take the start of each unit whose turn has come, and each other unit whose start they take is in a bolt that came back

#### Scenario: Two bolts and a chore

- **WHEN** a pass runs on a repository with a queued unit in each of two open bolts and a queued unit with no bolt, none waiting
- **THEN** flume is asked to run the unit of the line's first bolt, then the unit of its second, then the unit with no bolt

### Requirement: Rollway names the branch that a unit starts from

Rollway SHALL ask flume to run a unit under the unit's name and kind, in the unit's repository and on Rollway's drive. For a unit in a bolt it SHALL name the bolt's branch, `bolt/<the bolt's name>`, as the branch to start from. For a unit with no bolt it SHALL name the repository's default branch, as flume gives it. The unit's start SHALL hold the same branch. No argument but the branch and the brief SHALL name the bolt.

#### Scenario: A bolt's unit

- **WHEN** a pass asks flume to run a unit of the bolt `the-bolt`
- **THEN** the launch names the unit's name, its kind, its repository's folder, the drive and the base `bolt/the-bolt`, and no argument but the base and the brief holds the bolt's name or its id

#### Scenario: A chore

- **WHEN** a pass asks flume to run a unit with no bolt
- **THEN** the launch names as its base the default branch that flume gives of the repository, and the start that Rollway wrote before holds that branch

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

### Requirement: A unit that flume does not start stops no other

Where flume refuses to run a unit, the unit SHALL come back, and the answer SHALL name it with flume's words. Where flume did not run or gave no answer, or where a person first locks the unit's kind, the unit SHALL stay started, the answer SHALL name it with why, and each later pass SHALL ask for the same launch again. Rollway SHALL go on to the next unit whose turn has come.

#### Scenario: A bolt whose branch does not stand

- **WHEN** flume refuses the launch of one unit because its base is gone, and takes the launch of the next
- **THEN** the first unit came back and the answer gives flume's words for it, and the second is started

#### Scenario: A kind that no lock records

- **WHEN** flume refuses a unit's launch because no lock records its kind, a person locks it, and another pass runs
- **THEN** the first answer names the unit as not started with the command that locks the kind, and flume is asked again by the same id and starts it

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

Rollway's position in flume's store SHALL be the greatest `seq` of the unit runs in its own store that the rules took, or 0 where it holds none, and the store's tables SHALL hold it. A pass SHALL ask flume for the launches and ends past that position, and once from the store's start where the plan has an open bolt, a unit that started or came back, or an answered proposal. It SHALL write every run of one read in one commit, in flume's order.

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

### Requirement: Each launch is asked for by the plan as it stands then

A pass SHALL read the plan again right before it writes a unit's start or asks flume for a bolt's place. It SHALL pass over work that was dropped, moved or changed since, or that is not due any more, and its answer SHALL name that work with why, as not started. Where the plan does not read, it SHALL start and ask nothing of it. A merge that was due before the launches SHALL be asked for only where it is still due after them (`rollways-rules-judge-each-act-against-the-plan-as-it-stands`).

#### Scenario: Work dropped while flume launches other work

- **WHEN** a member drops a queued unit, or a bolt with its unit, while flume takes the launch of another
- **THEN** flume is not asked for what was dropped, and the answer names it as not started, since it was dropped from the plan

#### Scenario: A drop during the unit's own launch

- **WHEN** a member drops a unit while flume takes that unit's launch
- **THEN** the rules refuse the drop, since the unit is started, and the unit goes on

### Requirement: An ask that flume holds by no number says so

Where flume knows no `flume merge`, or holds no id of the launch of a bolt's place, a pass SHALL ask for the bolt's merge by `flume retry <place> --submission`, and SHALL say that no command of Rollway's takes the ask back. A launch of a bolt's place whose id flume does not take SHALL be asked for again with none.

#### Scenario: A flume with no requests to merge

- **WHEN** each unit of a bolt has ended, and flume's store gives no requests to merge
- **THEN** the merge is asked for by `flume retry`, and the record of the ask says that no command takes it back

### Requirement: A pass that cannot read flume first does nothing

Where flume does not answer the first read of a pass, or refuses it, `rollway run` SHALL be refused with flume's words, and SHALL ask for no launch and write nothing. Where the read after the launches fails, the starts SHALL stand, and the answer SHALL give each unit that flume launched as started, and flume's words once. The next pass SHALL read again. With `--follow`, a read that gets no answer in time SHALL be asked again instead.

#### Scenario: flume does not answer

- **WHEN** flume refuses the first read of a pass
- **THEN** `rollway run` is refused with flume's words, flume is asked to run nothing, and the store gains no event

#### Scenario: The read after the launches fails

- **WHEN** flume takes a unit's launch and refuses the read after it
- **THEN** the answer gives the unit as started with a null number, and flume's words, and the next pass asks for no second launch

#### Scenario: A follow whose first read is slow

- **WHEN** flume gives no answer in time to the first read of a follow, and answers the next
- **THEN** the follow is not refused, and its next pass does what is due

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

## REMOVED Requirements

### Requirement: A unit dropped as flume was asked for it is named

**Reason**: The plan holds a unit's start before flume is asked for its launch, and the rules refuse to drop a unit that has started, so no unit is dropped as flume is asked for it.

**Migration**: None. The drop is refused, and the member drops the place with `flume drop`, which brings the unit back.
