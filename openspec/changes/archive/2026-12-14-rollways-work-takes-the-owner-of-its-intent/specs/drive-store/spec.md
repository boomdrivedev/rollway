## RENAMED Requirements

- FROM: `### Requirement: The store's events are version 1 of the cloud's schema for Rollway`
- TO: `### Requirement: The store's events are versions 1 and 4 of the cloud's schema for Rollway`

- FROM: `### Requirement: The store speaks version 1 alone, and a bolt's hold and release name their maker`
- TO: `### Requirement: The store speaks versions 1 and 4, and a bolt's hold and release name their maker`

- FROM: `### Requirement: An act is judged at the head of the host's copy before it is committed`
- TO: `### Requirement: Each act of a write is judged at the head of the host's copy before the write commits`

## MODIFIED Requirements

### Requirement: The store's events are versions 1 and 4 of the cloud's schema for Rollway

The store's events SHALL be versions 1 and 4 of Rollway's schema as boomdrive-cloud defines them. Version 1's thirteen events and their shared definitions SHALL be held in `schema/v1/`, byte for byte as the cloud holds them. Version 4's one event, `v4.BoltOwned`, and its shared definitions SHALL be held in `schema/v4/`, byte for byte as `boomdrivedev/schemas` publishes them. The Rust that reads and writes the events SHALL be what weir's generator writes from `schema/`.

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/UnitAdded.schema.json`, and its Rust is not written again
- **THEN** `moon run rollway:schema-generated` fails, naming the generated file that differs

#### Scenario: Each example reads as Rollway's rules read it

- **WHEN** each example of each event of `schema/v1/` and `schema/v4/` is read by Rollway's rules
- **THEN** each example of each of the fourteen events reads as an act: the eleven of the plan, `v1.ElaborationProposed`, `v1.ElaborationAnswered` and `v4.BoltOwned`

### Requirement: The store speaks versions 1 and 4, and a bolt's hold and release name their maker

Rollway SHALL open each store speaking versions 1 and 4, and naming `by` as the maker of `v1.BoltHeld` and `v1.BoltReleased`, as the cloud names them. The store SHALL refuse a commit that holds an event of another version, naming the store, the event and its version, and SHALL hold nothing of that commit.

#### Scenario: A commit of another version

- **WHEN** the store `rollway_local` is given `v1.BoltHeld` and `v2.BoltHeld` in one commit
- **THEN** the commit is refused naming `rollway_local`, `v2.BoltHeld` and version 2, and the store holds neither event

#### Scenario: The makers of the store's events

- **WHEN** the makers that Rollway gives at the opening of its store are read
- **THEN** `v1.BoltHeld` and `v1.BoltReleased` each name `by`, and no other event names a maker, `v4.BoltOwned` among them

#### Scenario: A proposal and a bolt's owner in one commit

- **WHEN** the store `rollway_local` is given a `v1.ProposalMade` that makes a bolt, and a `v4.BoltOwned` of that bolt, in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

### Requirement: Each act of a write is judged at the head of the host's copy before the write commits

Rollway SHALL judge each act of a write by its rules, in the write's order. It SHALL judge each act against the plan and its proposals that the tables of the host's copy hold at its head, as the acts before it in the write leave them. Where the rules refuse an act, the write SHALL commit nothing, and SHALL give the rule, its words and its offer. Where the rules take each act, the write SHALL commit the acts' events in one commit.

#### Scenario: A refused act

- **WHEN** a proposal for `boomdrivedev/rollway` is written, while a proposal that covers `boomdrivedev/rollway` waits in the store
- **THEN** the act is refused under `repository-waits`, and the store holds the events that it held before

#### Scenario: A taken act

- **WHEN** a proposal is written to an empty store
- **THEN** the store holds one `v1.ProposalMade`, and its tables hold the proposal, waiting

#### Scenario: A write whose second act is refused

- **WHEN** a write gives a proposal that makes a bolt, then that bolt's owner set under another repository
- **THEN** the write is refused under `bolt-of-another-repository`, and the store holds the events that it held before

#### Scenario: A proposal and its bolt's owner in one write

- **WHEN** a write gives a proposal that makes a bolt, then that bolt's owner set, to an empty store
- **THEN** the store holds the `v1.ProposalMade` and then the `v4.BoltOwned`, and its tables hold the proposal waiting and the bolt's owner

### Requirement: The tables hold the plan as the rules leave it in the store's order

The store's tables SHALL hold the plan, its proposals and each bolt's owner that Rollway's rules leave, judging the act of each event in the store's order against what the events before it left. Each event SHALL change the tables only as its act changes them, and by what the event adds: a proposal's place, point and reasons, an answer's notes and signature, a unit's place and branch, where a unit or a bolt landed, and a bolt owner's branch and time.

#### Scenario: Read back as written

- **WHEN** a proposal that makes a bolt with two units is made and approved, and one unit is then started and merged
- **THEN** the tables give the bolt open at the head of its repository's line, made by the proposal, the merged unit with its place, branch and revision, the other unit queued, and the proposal approved

#### Scenario: A bolt's owner read back

- **WHEN** a proposal that makes a bolt is made with that bolt's owner from `intent`, the bolt is then owned again from `drive`, and the proposal is approved
- **THEN** the tables give the bolt open, with its newest owner, from `drive`, and the branch and the time of the second `v4.BoltOwned`

#### Scenario: Any sequence of acts

- **WHEN** any sequence of acts is committed to a store in turn, each whether the rules take it or not
- **THEN** after each event, the plan, the proposals and the owners that the tables give equal those that the rules give, judging the same acts in the same order and passing over each act that they refuse
