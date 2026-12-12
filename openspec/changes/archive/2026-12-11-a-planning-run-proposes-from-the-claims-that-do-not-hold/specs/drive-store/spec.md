## MODIFIED Requirements

### Requirement: The store's events are version 1 of the cloud's schema for Rollway

The store's events SHALL be version 1 of Rollway's schema as boomdrive-cloud defines it: its thirteen events and their shared definitions, held in `schema/v1/` byte for byte as the cloud holds them. The Rust that reads and writes the events SHALL be what weir's generator writes from `schema/v1/`.

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/UnitAdded.schema.json`, and its Rust is not written again
- **THEN** `moon run rollway:schema-generated` fails, naming the generated file that differs

#### Scenario: Each example reads as Rollway's rules read it

- **WHEN** each example of each event of `schema/v1/` is read by Rollway's rules
- **THEN** each example of each of the thirteen events reads as an act: the eleven of the plan, `v1.ElaborationProposed` and `v1.ElaborationAnswered`

## REMOVED Requirements

### Requirement: An intent's next elaboration stays in the store's log

**Reason**: An intent's next elaboration is a planning object of Rollway's rules, with its own table and state machine (`planning-objects-are-fixed-in-code`), so its two events are acts that the store judges in its order.

**Migration**: The store keeps each next elaboration in its table `next_elaborations`, and passes over an event that the rules refuse, as the capability `next-elaborations` gives it. A store built again from its log fills the table from the events that it already holds.
