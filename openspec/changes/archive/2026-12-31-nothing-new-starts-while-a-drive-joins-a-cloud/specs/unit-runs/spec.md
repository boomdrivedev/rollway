# Spec Delta

## MODIFIED Requirements

### Requirement: A unit's turn comes when it can start and its bolt has not come back

A unit's turn SHALL have come where Rollway's rules take its start against the plan as it stands, its bolt, if it has one, has not come back, it does not wait for planning, and its drive is not joining a cloud. Rollway SHALL start no other unit. It SHALL start them in the order of the repositories' names, each repository's bolts in the order of its line and then its units with no bolt.

#### Scenario: Each unit whose turn has come

- **WHEN** the property runs over each standing that a sequence of acts makes from an empty plan
- **THEN** the rules take the start of each unit whose turn has come, and each other unit whose start they take is in a bolt that came back, where no ended try had an amendment

#### Scenario: Two bolts and a chore

- **WHEN** a pass runs on a repository with a queued unit in each of two open bolts and a queued unit with no bolt, none waiting
- **THEN** flume is asked to run the unit of the line's first bolt, then the unit of its second, then the unit with no bolt

#### Scenario: Any plan of a drive that joins a cloud

- **WHEN** the property runs over the same standings, each of a drive that is joining a cloud
- **THEN** no unit has its turn, and those that the join holds back are the ones that have their turn without it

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

### Requirement: A follow goes on until nothing of the plan is left to run

`rollway run --follow` SHALL make a pass, then look at flume's store and Rollway's own again, and make the next pass where either holds something new, until no unit runs, nothing is due and no merge is asked for. It SHALL write no event that a pass does not write. It SHALL exit 0 where nothing is left, else exit 1 naming each unit and bolt left, those that came back first, with why and the commands that answer it, and saying that only a person can take the plan further, or that a join holds it.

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

### Requirement: A bolt from before its start was written goes on

Where the plan holds no start of an open bolt with a unit that was not dropped, a pass SHALL write one, also where each of its units has started or merged. While the drive joins a cloud, it SHALL write one only where a unit has started or merged. Where flume's store holds a launch by the id that the start names already, the pass SHALL ask flume for no launch, and the bolt SHALL go on in that launch's place.

#### Scenario: A bolt that an older Rollway launched

- **WHEN** flume's store holds the live place of a bolt by the id of its first try, each unit of the bolt has merged, its merge is asked for, and the plan holds no start of it
- **THEN** a pass writes the bolt's one start, asks flume for no launch and for no second merge, and the bolt closes once its place lands

#### Scenario: A bolt with no start while the drive joins a cloud

- **WHEN** a pass runs on a drive that is joining a cloud, over an open bolt that the plan holds no start of and whose one unit is queued
- **THEN** the pass writes no start of the bolt and asks flume for no launch

## ADDED Requirements

### Requirement: Nothing new starts while a drive joins a cloud

While a drive joins a cloud, a pass SHALL write no start of a unit or of a bolt and ask flume for no launch but one whose start the plan holds. It SHALL ask whether new work may start at its beginning and again right before each start. Where that is not known, it SHALL start nothing new either, and SHALL say why. `rollway run`, `rollway run --follow` and the resident's run SHALL each keep this.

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
