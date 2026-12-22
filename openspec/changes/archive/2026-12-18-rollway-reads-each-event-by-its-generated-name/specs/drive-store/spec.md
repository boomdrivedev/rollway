## MODIFIED Requirements

### Requirement: The store's events are versions 1, 2, 4 and 5 of the published schema for Rollway

The store's events SHALL be versions 1, 2, 4 and 5 of Rollway's schema as boomdrive-cloud defines them and `boomdrivedev/schemas` publishes them, each version with its shared definitions, held in `schema/v1/`, `schema/v2/`, `schema/v4/` and `schema/v5/` byte for byte as the published copy holds them. The Rust that reads and writes the events SHALL be what weir's generator writes from `schema/` into Rollway's rules, which the command line takes from them.

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/UnitAdded.schema.json`, and its Rust is not written again
- **THEN** `moon run rollway:schema-generated` fails, naming the generated file that differs

#### Scenario: Each example reads as Rollway's rules read it

- **WHEN** each example of each event of the Rust's list of names is read by Rollway's rules
- **THEN** each example of each of the twenty-two events reads as the act of its event: the eleven of version 1's plan, `v1.ElaborationProposed`, `v1.ElaborationAnswered`, version 2's three unit runs as version 1's, `v2.BoltPolicySet`, `v2.BoltApproved`, `v4.BoltOwned`, `v5.ProposalPartsSet`, `v5.PartAnswered` and `v5.BoltUnowned`

## ADDED Requirements

### Requirement: Rollway names each event by the Rust that weir writes

Rollway's rules and its command line SHALL take each event's name from the Rust that weir writes from `schema/`, and no expression of their code outside tests SHALL spell an event's name. Each reading of the store that selects events by name SHALL select each event that the rules read as its act, and a test SHALL hold each such selection to the Rust's list of names.

#### Scenario: A unit's landing selects each merge

- **WHEN** the tests read which events of the Rust's list of names the rules read as a unit's merge
- **THEN** they are the events that a unit's landing selects, `v1.UnitMerged` and `v2.UnitMerged`

#### Scenario: The sheet selects each answer

- **WHEN** the tests read which events of the Rust's list of names the rules read as a whole answer, and which as a part's answer
- **THEN** the one is `v1.ProposalAnswered` and the other `v5.PartAnswered`, the events that a proposal's sheet selects
