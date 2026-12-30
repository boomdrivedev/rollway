# Spec Delta

## MODIFIED Requirements

### Requirement: The tables hold the plan as the rules leave it in the store's order

The store's tables SHALL hold the plan, its proposals with their parts and answers, and each bolt's owner that Rollway's rules leave, judging each event's act in the store's order against what the events before it left. Each event SHALL change them only as its act does, and by what it adds: a proposal's place, point and reasons, an answer's notes, each act's signature, a unit's launch, place, branch, where a unit or a bolt landed, a policy's setter, a bolt owner's branch, and each event's time.

#### Scenario: Read back as written

- **WHEN** a proposal that makes a bolt with two units is made and approved, and one unit is then started and merged
- **THEN** the tables give the bolt open at the head of its repository's line, made by the proposal, the merged unit with its place, branch and revision, the other unit queued, and the proposal approved

#### Scenario: A policy and two approvals read back

- **WHEN** an open bolt is set manual by `member-7f3a`, then approved at one head by `member-7f3a` and at the same head by `member-91c2`
- **THEN** the tables give the bolt manual, set by `member-7f3a` at the policy's time, and both approvals in the store's order, each with its artifact, its approver, its time and its signature

#### Scenario: A unit's run

- **WHEN** a queued unit is started by a `v1.UnitStarted` and merged by a `v1.UnitMerged`
- **THEN** the tables give the unit merged with its place, branch and revision

#### Scenario: A unit's try

- **WHEN** a queued unit is started by a `v1.WorkAttemptStarted` and merged by a `v1.UnitMerged`
- **THEN** the tables give the unit merged with its launch, its branch and its revision, and no place

#### Scenario: A bolt's owner read back

- **WHEN** a proposal that makes a bolt is made with that bolt's owner from `intent`, the bolt is then owned again from `drive`, and the proposal is approved
- **THEN** the tables give the bolt open, with its newest owner, from `drive`, and the branch and the time of the second `v1.BoltOwnerSet`

#### Scenario: A proposal's parts and answers read back

- **WHEN** a proposal is made with two parts, member A's and member B's, A's part is sent back with notes and then approved, and B's part is approved
- **THEN** the tables give the proposal approved, its parts set with each part's owner, intents, bolts and units, and each part's answers in the store's order, each with whether the rules keep it, its notes, signature and time, and the standing's reader gives each part's newest answer

#### Scenario: A bolt left with no owner read back

- **WHEN** an open bolt owned by member A from `intent` is left with no owner by a `v1.BoltOwnerRemoved`
- **THEN** the tables give the bolt with no owner, from `left`, with no intent, and the branch and the time of the `v1.BoltOwnerRemoved`

#### Scenario: Any sequence of acts

- **WHEN** any sequence of acts is committed to a store in turn, each whether the rules take it or not
- **THEN** after each event, the plan, the proposals with their parts and answers, and the owners that the tables give equal those that the rules give, judging the same acts in the same order and passing over each act that they refuse

### Requirement: The tables hold each try that merged nothing

The store's tables SHALL hold each launch of a unit that ended with nothing merged, in the order of the tries: its outcome, the words of its end, the head that flume kept, the launch, the place where its start named one, and the branch where it ran, and the words and the time of the retry after it. They SHALL hold the same of a bolt's launch, but no place and no branch, and whether the bolt came back.

#### Scenario: A try read back

- **WHEN** a started unit's launch ends dropped, and the unit is tried again with words
- **THEN** the tables give the unit queued, with one try that holds its launch, its outcome, its branch, the place where its start named one, and the retry's words and time

### Requirement: The store's tree grows with every event

The store's tree, by whose heads a signed act says how far its member read, SHALL grow with every event of the store's log, one that is no act and one that Rollway reads nowhere among them. An event of version 1 whose name Rollway's build does not know SHALL stop no opening and no later event. The build's heads SHALL then end at the event before it, and an act that the build makes SHALL name that head as how far its member read.

#### Scenario: An event that Rollway reads nowhere

- **WHEN** the store's order holds a `v1.BoltBranchCreated` and then a `v1.ProposalMade`
- **THEN** the tables hold the proposal, waiting, and a yes that reads up to the last of them counts

#### Scenario: An event of a name that the build does not know

- **WHEN** the store's order holds a proposal and then an event of version 1 whose name the build does not know, and a member approves the proposal
- **THEN** the yes names the head at the event before the unknown one, and it counts
