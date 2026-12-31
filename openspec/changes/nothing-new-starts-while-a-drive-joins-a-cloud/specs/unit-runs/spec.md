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
