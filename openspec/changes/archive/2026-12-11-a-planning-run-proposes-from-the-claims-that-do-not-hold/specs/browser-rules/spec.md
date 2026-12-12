## MODIFIED Requirements

### Requirement: Text that the rules cannot read is refused with its reason

The rules SHALL refuse text that is not JSON, an event that is no act on the plan or a proposal, and an act or a plan that lacks a field the rules read, each with words that say why. The module SHALL throw an `Error` with those words, and the machine's build SHALL give them as an error.

#### Scenario: An event of no act

- **WHEN** the module's `judge` is given a `v1.UnitRenamed` event, which no version of Rollway's store holds
- **THEN** it throws an `Error` whose words say that the event is no act on the plan or a proposal

#### Scenario: An elaboration's event

- **WHEN** the module's `judge` is given a `v1.ElaborationProposed` event and a standing with no next elaboration
- **THEN** it gives JSON text whose verdict takes the act, with the elaboration waiting in the standing that it gives
