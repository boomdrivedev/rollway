# Spec Delta

## ADDED Requirements

### Requirement: A unit on a replaced rule waits for planning before its first start

A host SHALL be able to give a standing `newest`, for each version of a rule that a queued unit names `{ "claim", "in_force" }`: the version in force in its place, of the same rule or of one that superseded it, or null where none is. The rules SHALL refuse the start of a queued unit that names a `claim` with another version `in_force`, tried before or not, under `unit-waits-for-planning`, with the `next` that they give for an amendment. A null SHALL hold nothing back.

#### Scenario: A unit that never started

- **WHEN** the start of a queued unit that no try ended is judged, and `newest` gives a newer version in force for a rule that it names
- **THEN** the rules refuse it under `unit-waits-for-planning`, with `rollway ask <repository> <rule>` as `next`, and the unit has no turn

#### Scenario: Planning has answered

- **WHEN** the plan puts that unit on the version in force, and `newest` gives that version for itself
- **THEN** the rules take the start, and the unit has its turn

#### Scenario: A rule of another name

- **WHEN** `newest` gives, for a rule that the unit names, a version of the rule that superseded it
- **THEN** the start is refused, and `next` names the rule in force

#### Scenario: A rule that nothing replaced and that is no longer in force

- **WHEN** `newest` gives null for the one rule that a unit names
- **THEN** the rules take the start

### Requirement: No start rests on a version that nothing told of

Where a standing has `newest`, and it gives nothing for a version that a queued unit names, the rules SHALL refuse the unit's start under `rule-not-known`, in words that name each such version. Any other refusal of the start SHALL come first. A unit that names no rule SHALL start.

#### Scenario: A version that the list lacks

- **WHEN** `newest` is an empty list, and the start of a queued unit with one rule is judged, and that of one with none
- **THEN** the first is refused under `rule-not-known` with the rule's version in its words, and the second is taken

#### Scenario: A unit that waits for another too

- **WHEN** `newest` is an empty list, and the unit waits for one that has not merged
- **THEN** the start is refused under the rule that a wait has not merged

### Requirement: A standing without the versions in force is judged as before

Where a standing has no `newest`, the rules SHALL take and refuse each start as they do with no such list. No act SHALL put `newest` into a standing or change it. So a start that a store's log holds stays taken, whatever version came into force since.

#### Scenario: A start in the log of a rule that changed since

- **WHEN** a store's log holds the start of a unit, a newer version of its rule is accepted later, and the tables are built again from the log
- **THEN** the unit is started

#### Scenario: Each act over a standing with the list

- **WHEN** the property runs each generated act over a standing with `newest`
- **THEN** the standing after it has the same `newest`, and each unit that has its turn names no replaced version and none that the list lacks
