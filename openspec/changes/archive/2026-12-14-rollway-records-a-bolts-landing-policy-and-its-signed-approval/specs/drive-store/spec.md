# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The store's events are version 1 of the cloud's schema for Rollway`
- TO: `### Requirement: The store's events are versions 1 and 2 of the published schema for Rollway`

- FROM: `### Requirement: The store speaks version 1 alone, and a bolt's hold and release name their maker`
- TO: `### Requirement: The store speaks versions 1 and 2, and a bolt's hold and release name their maker`

## MODIFIED Requirements

### Requirement: The store's events are versions 1 and 2 of the published schema for Rollway

The store's events SHALL be versions 1 and 2 of Rollway's schema as boomdrive-cloud defines them and `boomdrivedev/schemas` publishes them: version 1's thirteen events and version 2's five, with each version's shared definitions, held in `schema/v1/` and `schema/v2/` byte for byte as the published copy holds them. The Rust that reads and writes the events SHALL be what weir's generator writes from `schema/`.

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/UnitAdded.schema.json`, and its Rust is not written again
- **THEN** `moon run rollway:schema-generated` fails, naming the generated file that differs

#### Scenario: Each example reads as Rollway's rules read it

- **WHEN** each example of each event of `schema/v1/` and `schema/v2/` is read by Rollway's rules
- **THEN** each example of each of the eighteen events reads as an act: the eleven of version 1's plan, `v1.ElaborationProposed`, `v1.ElaborationAnswered`, version 2's three unit runs as version 1's, `v2.BoltPolicySet` and `v2.BoltApproved`

### Requirement: The store speaks versions 1 and 2, and a bolt's hold and release name their maker

Rollway SHALL open each store speaking versions 1 and 2, and naming `by` as the maker of `v1.BoltHeld` and `v1.BoltReleased`, as the cloud names them. The store SHALL refuse a commit that holds an event of another version, naming the store, the event and its version, and SHALL hold nothing of that commit.

#### Scenario: A commit of another version

- **WHEN** the store `rollway_local` is given `v1.BoltHeld` and `v3.BoltHeld` in one commit
- **THEN** the commit is refused naming `rollway_local`, `v3.BoltHeld` and version 3, and the store holds neither event

#### Scenario: The makers of the store's events

- **WHEN** the makers that Rollway gives at the opening of its store are read
- **THEN** `v1.BoltHeld` and `v1.BoltReleased` each name `by`, and no other event names a maker, `v2.BoltPolicySet` and `v2.BoltApproved` among them

#### Scenario: A policy and an approval in one commit

- **WHEN** the store `rollway_local` is given the first example of `v2.BoltPolicySet` and the first example of `v2.BoltApproved` in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

### Requirement: The tables hold the plan as the rules leave it in the store's order

The store's tables SHALL hold the plan and its proposals that Rollway's rules leave, judging the act of each event in the store's order against what the events before it left. Each event SHALL change the tables only as its act changes the plan and its proposals, and by what the event adds: a proposal's place, point and reasons, an answer's notes and signature, a unit's place and branch, where a unit or a bolt landed, who set a bolt's policy and when, and an approval's time and signature.

#### Scenario: Read back as written

- **WHEN** a proposal that makes a bolt with two units is made and approved, and one unit is then started and merged
- **THEN** the tables give the bolt open at the head of its repository's line, made by the proposal, the merged unit with its place, branch and revision, the other unit queued, and the proposal approved

#### Scenario: A policy and two approvals read back

- **WHEN** an open bolt is set manual by `member-7f3a`, then approved at one head by `member-7f3a` and at the same head by `member-91c2`
- **THEN** the tables give the bolt manual, set by `member-7f3a` at the policy's time, and both approvals in the store's order, each with its artifact, its approver, its time and its signature

#### Scenario: A unit's run of version 2

- **WHEN** a queued unit is started by a `v2.UnitStarted` and merged by a `v2.UnitMerged`, each with its `seq`
- **THEN** the tables give the unit merged with its place, branch and revision, as the same runs of version 1 give it

#### Scenario: Any sequence of acts

- **WHEN** any sequence of acts is committed to a store in turn, each whether the rules take it or not
- **THEN** after each event, the plan and the proposals that the tables give equal those that the rules give, judging the same acts in the same order and passing over each act that they refuse
