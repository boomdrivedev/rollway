# unit-runs Specification

## Purpose
How Rollway runs a drive's units through flume where the drive has no cloud: whose turn has come, what flume is asked to run and from which branch, and how each launch and end in flume's store becomes a unit's start, merge or drop in Rollway's.

## Requirements

### Requirement: One pass records, launches and records

`rollway run` without `--follow` SHALL make one pass over its drive and end. It SHALL first record each launch and end of the plan's units that flume's store holds past Rollway's position. It SHALL then ask flume to run each unit whose turn has come. Where it asked for one, it SHALL then record what flume's store holds since its first read.

#### Scenario: A unit launched and recorded in one pass

- **WHEN** a pass runs on a drive with one queued unit whose turn has come, and flume's store holds nothing of it
- **THEN** flume is asked once to run the unit, and Rollway's store holds the unit started, read from flume's store after the launch

#### Scenario: A merge that brings a unit's turn

- **WHEN** a pass reads the landed end of a started unit, and a queued unit waits for that unit alone
- **THEN** the pass records the merge, and asks flume to run the queued unit

#### Scenario: Nothing to do

- **WHEN** a pass runs on a drive whose plan has no unit whose turn has come, and flume's store holds nothing past the position
- **THEN** flume is asked to run nothing, and Rollway's store gains no event

### Requirement: A unit's turn comes when it can start and its bolt is not held

A unit's turn SHALL have come where Rollway's rules take its start against the plan as it stands and its bolt, if it has one, is not held. Rollway SHALL ask flume to run no other unit. It SHALL ask in the order of the repositories' names, each repository's bolts in the order of its line and then its chores.

#### Scenario: Each unit whose turn has come

- **WHEN** the property runs over each standing that a sequence of acts makes from an empty plan
- **THEN** the rules take the start of each unit whose turn has come, and each other unit whose start they take is in a held bolt

#### Scenario: A held bolt

- **WHEN** a pass runs on a plan whose one queued unit is in a held bolt
- **THEN** flume is asked to run nothing

#### Scenario: Two bolts and a chore

- **WHEN** a pass runs on a repository with a queued unit in each of two open bolts and a queued chore, none waiting
- **THEN** flume is asked to run the unit of the line's first bolt, then the unit of its second, then the chore

### Requirement: Rollway names the branch that a unit starts from

Rollway SHALL ask flume to run a unit under the unit's name and kind, in the unit's repository and on Rollway's drive. For a unit in a bolt it SHALL name the bolt's branch, `bolt/<the bolt's name>`, as the branch to start from. For a chore it SHALL name no branch, so that flume starts it from the repository's default branch. No argument but the branch and the brief SHALL name the bolt.

#### Scenario: A bolt's unit

- **WHEN** a pass asks flume to run a unit of the bolt `the-bolt`
- **THEN** the launch names the unit's name, its kind, its repository's folder, the drive and the base `bolt/the-bolt`, and no argument but the base and the brief holds the bolt's name or its id

#### Scenario: A chore

- **WHEN** a pass asks flume to run a chore
- **THEN** the launch names no base, and the start that Rollway records holds the base that flume's launch record gives

### Requirement: A launch's brief carries its unit alone

The brief of a unit's launch SHALL hold the unit's words, each claim that it makes hold by name and version, the name of each unit that it waited for, and its bolt's name and goal. It SHALL hold nothing of another unit but that name.

#### Scenario: The brief of a unit

- **WHEN** a pass asks flume to run a unit with a claim that waited for a merged unit of its bolt
- **THEN** the brief holds the unit's words, the claim as `<name>@<version>`, the merged unit's name, and the bolt's name and goal, and not the merged unit's words

### Requirement: flume says where a repository's folder is

Rollway SHALL ask flume for the folder of a unit's repository by its address, `<owner>/<name>`, and SHALL give that folder to the launch. Where flume holds no folder of the repository, Rollway SHALL ask for no launch of the unit, and the answer SHALL name the unit and say that the host keeps no clone of its repository.

#### Scenario: A repository with no clone

- **WHEN** a pass meets a unit whose turn has come, and flume answers no folder for its repository
- **THEN** flume is asked to run nothing for the unit, it stays queued, and the answer names it and its repository

### Requirement: Each run is recorded from flume's store with its number

Rollway SHALL write a unit's start, merge and drop as `v2.UnitStarted`, `v2.UnitMerged` and `v2.UnitDropped`, each from one record of flume's store, with that record's number as `seq` and its time as `at`. It SHALL write none from the answer to a launch, and SHALL ask sluice for nothing. A merge SHALL name the commit that the end gives and the branch that the unit started from.

#### Scenario: A start

- **WHEN** flume's store holds, as number 20, the launch of a place for a unit, from `bolt/the-bolt`
- **THEN** the pass writes `v2.UnitStarted` of the unit with the place, that branch, the launch's time and `seq` 20

#### Scenario: A merge

- **WHEN** flume's store holds, as number 31, the end of a started unit's place, landed at a commit
- **THEN** the pass writes `v2.UnitMerged` of the unit with that commit, the branch that it started from, the end's time and `seq` 31

#### Scenario: A drop

- **WHEN** flume's store holds, as number 32, the end of a started unit's place, dropped
- **THEN** the pass writes `v2.UnitDropped` of the unit with the place, the end's time and `seq` 32

### Requirement: A launch in flume's store is matched to its unit by what Rollway asked

Rollway SHALL take a launch in flume's store as a queued unit's where it holds the unit's repository, name and kind, whatever the kind's version, and the unit's bolt's branch as its base, was made no earlier than the unit entered the plan, and did not end `refused` in the same read. Rollway SHALL take an end as a unit's where it ends the place that the unit started in. It SHALL pass over every other record.

#### Scenario: Launches of other places

- **WHEN** a read gives, beside a queued unit's launch, one whose `repository` is null and one with a field of another form
- **THEN** the pass records the unit's start, and names neither of the others

#### Scenario: A pass that stopped after its launch

- **WHEN** a pass runs, and flume's store holds a launch of a queued unit that an earlier pass asked for and did not record
- **THEN** the pass records the unit's start from that launch, and asks flume for no second launch of it

#### Scenario: A launch of an earlier unit of the same name

- **WHEN** flume's store holds a launch with a queued unit's repository, name, kind and base, made before the proposal that adds the unit was approved
- **THEN** the pass records no start from it, and asks flume to run the unit

#### Scenario: A launch that made no place

- **WHEN** one read gives a launch of a queued unit and the end of its place, refused
- **THEN** the pass records no start from it

#### Scenario: Places of no unit

- **WHEN** one read gives launches and ends of places that no unit of the plan runs in
- **THEN** the pass writes no event for them

### Requirement: A read begins past the greatest number that Rollway holds

Rollway's position in flume's store SHALL be the greatest `seq` of the unit runs in its own store, or 0 where it holds none, and it SHALL keep no other record of it. A pass SHALL ask flume for the launches and ends past that position. It SHALL write every run of one read in one commit, in flume's order, so that the position moves with the runs or not at all.

#### Scenario: An end read once

- **WHEN** a pass has recorded a unit's merge read as number 31, and a second pass runs
- **THEN** the second pass asks flume for the records past 31, and writes no event

#### Scenario: A start and an end in one read

- **WHEN** one read gives the launch of a queued unit as number 40 and the landed end of its place as number 44
- **THEN** one commit holds the unit's start with `seq` 40 and then its merge with `seq` 44

#### Scenario: The position reads every run that carries a number

- **WHEN** the tests read which events of the Rust's list of names carry `seq`
- **THEN** they are the events that the position selects, `v2.UnitStarted`, `v2.UnitMerged` and `v2.UnitDropped`

### Requirement: A record that no run can hold is named and changes nothing

Where a started unit's place ended with an outcome other than `landed` or `dropped`, or landed with no commit, or where the rules refuse the run that a record gives, Rollway SHALL write no event for that record and SHALL name it in the answer with its number and why. The other runs of the read SHALL be written.

#### Scenario: A place that ended done

- **WHEN** one read gives the end of a started unit's place, done, and the landed end of another's
- **THEN** the pass writes the other's merge alone, and the answer names the first unit, the number and the outcome `done`

#### Scenario: A launch before the unit's turn

- **WHEN** flume's store holds a launch of a queued unit that waits for a started unit
- **THEN** the pass records no start of it, and the answer names the unit, the number and the rules' words

### Requirement: A unit that flume does not start stops no other

Where flume refuses to run a unit, the unit SHALL stay queued, and the answer SHALL name it with flume's words. Rollway SHALL go on to the next unit whose turn has come. A later pass SHALL ask for the unit again.

#### Scenario: A bolt whose branch does not stand

- **WHEN** flume refuses the launch of one unit because its base does not stand, and takes the launch of the next
- **THEN** the first unit is queued and the answer gives flume's words for it, and the second is started

### Requirement: A launch names a recipient where flume finds none

A launch that Rollway asks for SHALL name the recipient that `--recipient` gives. Where none is given and flume refuses the launch because it finds nobody to answer it, Rollway SHALL ask again with the recipient `rollway`.

#### Scenario: A plain terminal

- **WHEN** `rollway run` or `rollway ask` launches with no `--recipient`, and flume finds nobody to answer the launch
- **THEN** the launch that flume takes names `rollway`, and nothing is refused

### Requirement: A follow goes on until nothing of the plan is left to run

`rollway run --follow` SHALL make a pass, then look at flume's store again, and make the next pass where it holds something new, until no unit runs, no unit's turn has come and no landing is due. It SHALL write no event that a pass does not write. It SHALL exit 0 where nothing is left, and else exit 1 naming each piece that is left and why.

#### Scenario: A unit that waits for another

- **WHEN** a follow runs over two queued units, the second waiting for the first, and each lands
- **THEN** it starts the first, then the second once the first has merged, and ends with exit 0

#### Scenario: Stopped and started again

- **WHEN** a follow is stopped after flume took a unit's launch, and is started again
- **THEN** flume holds one launch of the unit, and the second follow ends once it lands

### Requirement: A follow looks at the places of the plan alone

Each look of a follow SHALL ask flume for the records past the last that it read, and for the status of each place of the plan that runs, by its name, and of no other. It SHALL look again after 2 seconds where something changed, and wait longer, up to 10 seconds, while nothing does. Where flume does not answer a look, the follow SHALL say so once and look again.

#### Scenario: The places that are read

- **WHEN** a follow runs over the units of one bolt
- **THEN** each status that it asks of flume names one place

### Requirement: A follow says each change of a piece once

A follow SHALL print one record for each change of a unit or a bolt: started, the stage that works, under test, sent back with the merge queue's words, landed with the commit, dropped, not started with flume's words, and what waits for the person with the command that answers it. As text a record SHALL be a line, and with `--json` one JSON object on a line, as SHALL the last value be.

#### Scenario: A piece sent back

- **WHEN** the merge queue fails a unit's first submission, and lands its second
- **THEN** the follow gives the merge queue's words once, then the stage that works again, and then the landing with its commit

#### Scenario: A place that asks

- **WHEN** one place waits on its caller for an answer while another works
- **THEN** the follow says the question once, with the `flume retry` that answers it, and goes on with the other until it lands

### Requirement: A follow makes a bolt's branch and asks for its landing

Before a unit whose turn has come starts from a bolt with no live place, a follow SHALL ask flume to launch the bolt's kind `bolt` under the bolt's name. Once each unit of the bolt has merged or was dropped, and one has merged, it SHALL ask flume once to submit that place. It SHALL ask for no landing of a manual bolt until an approval names its head. Where flume refuses the branch, it SHALL say so and ask for the units.

#### Scenario: A new bolt to main

- **WHEN** a follow runs over a new bolt of two units
- **THEN** flume is asked for the bolt's place before the first unit, and to submit it once after the second lands

#### Scenario: A manual bolt

- **WHEN** the units of a bolt whose policy is manual have landed, and no approval names its head
- **THEN** the follow asks for no landing, and ends with exit 1 naming the `rollway approve --bolt` of that head

### Requirement: rollway run is refused where the drive has the cloud

Where an account's `host.toml` attaches the drive's store of Rollway to the cloud, `rollway run` SHALL be refused, saying that the cloud's broker runs the drive's units. It SHALL ask flume nothing and write nothing.

#### Scenario: A drive with the cloud

- **WHEN** `rollway run` runs on a drive that an account's `host.toml` attaches
- **THEN** it is refused naming the drive and the broker, flume is asked nothing, and the store gains no event

### Requirement: A pass that cannot read flume first does nothing

Where flume does not answer the first read of a pass, or refuses it, `rollway run` SHALL be refused with flume's words, and SHALL ask for no launch and write nothing. Where the read after the launches fails, or its write does, the answer SHALL name each unit that flume launched and why its start is not recorded, and the next pass SHALL record it.

#### Scenario: flume does not answer

- **WHEN** flume refuses the first read of a pass
- **THEN** `rollway run` is refused with flume's words, flume is asked to run nothing, and the store gains no event

#### Scenario: The read after the launches fails

- **WHEN** flume takes a unit's launch and refuses the read after it
- **THEN** the answer names the unit as launched and not recorded, with flume's words

### Requirement: The store is shut while flume works

`rollway run` SHALL hold the drive's store only while it reads or writes it, and SHALL hold it for no call to flume.

#### Scenario: Another command during a launch

- **WHEN** flume is asked for a read or a launch by a pass, and another opening of the drive's store is made before flume answers
- **THEN** that opening reads the plan

### Requirement: The answer gives each unit that the pass moved

The answer of `rollway run` SHALL give each unit started, merged and dropped, with its repository, its name and the number that it was read from, each unit not started with why, and each record that no run holds with why. With `--json` it SHALL give them as one object, with an empty list for each that has none. A pass that did nothing SHALL say so.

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
- **THEN** the unit stays queued, and the answer gives that `message` alone as why

#### Scenario: A launch refused in today's form

- **WHEN** flume refuses a unit's launch and prints a `refused` whose `refusal` holds a `reason`
- **THEN** the unit stays queued, and the answer gives that `reason` alone as why
