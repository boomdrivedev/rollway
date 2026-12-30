# Spec Delta

## ADDED Requirements

### Requirement: The tables hold a bolt's start

The store's tables SHALL hold of each bolt whether it has started, and the launch and the branch that its last start named, as the rules leave them. A bolt's start SHALL not move the position in flume's store. A start that the rules refuse SHALL be passed over, as each act is.

#### Scenario: A bolt's start read back

- **WHEN** a bolt is started by a `v1.WorkAttemptStarted`, its launch ends dropped, a member tries it again, and it is started a second time
- **THEN** the tables give the bolt as started by the first launch, then as back with one try that holds that launch, and at the end as started by the second launch, each start with its branch

#### Scenario: A second start of one try

- **WHEN** the store's order holds two starts of one bolt's first try
- **THEN** the tables hold the first, and `passed_over` holds the second under `launch-not-last` with the bolt's id

### Requirement: The store holds that a bolt's branch was made

The store SHALL take a `v1.BoltBranchCreated` with the bolt, its launch, its branch, and the number and the time of that launch in flume's store. The event SHALL change nothing of the plan and SHALL not move the position in flume's store. The store SHALL give which launches its log holds one of.

#### Scenario: A branch's record read back

- **WHEN** the store takes the `v1.BoltBranchCreated` of a started bolt's launch, whose number is past the position
- **THEN** it gives that launch as one whose branch was made, and the plan and the position are as before

## MODIFIED Requirements

### Requirement: The store's tree grows with every event

The store's tree, by whose heads a signed act says how far its member read, SHALL grow with every event of the store's log, one that is no act and one that Rollway reads nowhere among them. An event of version 1 whose name Rollway's build does not know SHALL stop no opening and no later event. The build's heads SHALL then end at the event before it, and an act that the build makes SHALL name that head as how far its member read.

#### Scenario: An event that Rollway reads nowhere

- **WHEN** the store's order holds a `v1.BoltMergeStatusChanged` and then a `v1.ProposalMade`
- **THEN** the tables hold the proposal, waiting, and a yes that reads up to the last of them counts

#### Scenario: An event of a name that the build does not know

- **WHEN** the store's order holds a proposal and then an event of version 1 whose name the build does not know, and a member approves the proposal
- **THEN** the yes names the head at the event before the unknown one, and it counts
