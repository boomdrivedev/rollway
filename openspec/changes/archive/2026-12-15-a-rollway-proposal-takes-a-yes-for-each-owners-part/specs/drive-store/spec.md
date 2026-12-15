# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The store's events are versions 1, 2 and 4 of the published schema for Rollway`
- TO: `### Requirement: The store's events are versions 1, 2, 4 and 5 of the published schema for Rollway`

- FROM: `### Requirement: The store speaks versions 1, 2 and 4, and a bolt's hold and release name their maker`
- TO: `### Requirement: The store speaks versions 1, 2, 4 and 5, and a bolt's hold and release name their maker`

## MODIFIED Requirements

### Requirement: The store's events are versions 1, 2, 4 and 5 of the published schema for Rollway

The store's events SHALL be versions 1, 2, 4 and 5 of Rollway's schema as boomdrive-cloud defines them and `boomdrivedev/schemas` publishes them, each version with its shared definitions, held in `schema/v1/`, `schema/v2/`, `schema/v4/` and `schema/v5/` byte for byte as the published copy holds them. The Rust that reads and writes the events SHALL be what weir's generator writes from `schema/`.

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/UnitAdded.schema.json`, and its Rust is not written again
- **THEN** `moon run rollway:schema-generated` fails, naming the generated file that differs

#### Scenario: Each example reads as Rollway's rules read it

- **WHEN** each example of each event of `schema/v1/`, `schema/v2/`, `schema/v4/` and `schema/v5/` is read by Rollway's rules
- **THEN** each example of each of the twenty-two events reads as an act: the eleven of version 1's plan, `v1.ElaborationProposed`, `v1.ElaborationAnswered`, version 2's three unit runs as version 1's, `v2.BoltPolicySet`, `v2.BoltApproved`, `v4.BoltOwned`, `v5.ProposalPartsSet`, `v5.PartAnswered` and `v5.BoltUnowned`

### Requirement: The store speaks versions 1, 2, 4 and 5, and a bolt's hold and release name their maker

Rollway SHALL open each store speaking versions 1, 2, 4 and 5, and naming `by` as the maker of `v1.BoltHeld` and `v1.BoltReleased`, as the cloud names them. The store SHALL refuse a commit that holds an event of another version, naming the store, the event and its version, and SHALL hold nothing of that commit.

#### Scenario: A commit of another version

- **WHEN** the store `rollway_local` is given `v1.BoltHeld` and `v3.BoltHeld` in one commit
- **THEN** the commit is refused naming `rollway_local`, `v3.BoltHeld` and version 3, and the store holds neither event

#### Scenario: The makers of the store's events

- **WHEN** the makers that Rollway gives at the opening of its store are read
- **THEN** `v1.BoltHeld` and `v1.BoltReleased` each name `by`, and no other event names a maker, `v2.BoltPolicySet`, `v2.BoltApproved`, `v4.BoltOwned` and each event of version 5 among them

#### Scenario: A policy and an approval in one commit

- **WHEN** the store `rollway_local` is given the first example of `v2.BoltPolicySet` and the first example of `v2.BoltApproved` in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

#### Scenario: A proposal and a bolt's owner in one commit

- **WHEN** the store `rollway_local` is given a `v1.ProposalMade` that makes a bolt, and a `v4.BoltOwned` of that bolt, in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

#### Scenario: A proposal and its parts in one commit

- **WHEN** the store `rollway_local` is given a `v1.ProposalMade` and a `v5.ProposalPartsSet` of that proposal at change 0, in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

### Requirement: The tables hold the plan as the rules leave it in the store's order

The store's tables SHALL hold the plan, its proposals with their parts and answers, and each bolt's owner that Rollway's rules leave, judging each event's act in the store's order against what the events before it left. Each event SHALL change them only as its act does, and by what it adds: a proposal's place, point and reasons, an answer's notes, each act's signature, a unit's place and branch, where a unit or a bolt landed, a policy's setter, a bolt owner's branch, and each event's time.

#### Scenario: Read back as written

- **WHEN** a proposal that makes a bolt with two units is made and approved, and one unit is then started and merged
- **THEN** the tables give the bolt open at the head of its repository's line, made by the proposal, the merged unit with its place, branch and revision, the other unit queued, and the proposal approved

#### Scenario: A policy and two approvals read back

- **WHEN** an open bolt is set manual by `member-7f3a`, then approved at one head by `member-7f3a` and at the same head by `member-91c2`
- **THEN** the tables give the bolt manual, set by `member-7f3a` at the policy's time, and both approvals in the store's order, each with its artifact, its approver, its time and its signature

#### Scenario: A unit's run of version 2

- **WHEN** a queued unit is started by a `v2.UnitStarted` and merged by a `v2.UnitMerged`, each with its `seq`
- **THEN** the tables give the unit merged with its place, branch and revision, as the same runs of version 1 give it

#### Scenario: A bolt's owner read back

- **WHEN** a proposal that makes a bolt is made with that bolt's owner from `intent`, the bolt is then owned again from `drive`, and the proposal is approved
- **THEN** the tables give the bolt open, with its newest owner, from `drive`, and the branch and the time of the second `v4.BoltOwned`

#### Scenario: A proposal's parts and answers read back

- **WHEN** a proposal is made with two parts, member A's and member B's, A's part is sent back with notes and then approved, and B's part is approved
- **THEN** the tables give the proposal approved, its parts set with each part's owner, intents, bolts and units, and each part's answers in the store's order, each with its notes, signature and time, and the standing's reader gives each part's newest answer

#### Scenario: A bolt left with no owner read back

- **WHEN** an open bolt owned by member A from `intent` is left with no owner by a `v5.BoltUnowned`
- **THEN** the tables give the bolt with no owner, from `left`, with no intent, and the branch and the time of the `v5.BoltUnowned`

#### Scenario: Any sequence of acts

- **WHEN** any sequence of acts is committed to a store in turn, each whether the rules take it or not
- **THEN** after each event, the plan, the proposals with their parts and answers, and the owners that the tables give equal those that the rules give, judging the same acts in the same order and passing over each act that they refuse
