# Spec Delta

## MODIFIED Requirements

### Requirement: An act is an event of Rollway's store as its log holds it

The JSON text of an act SHALL be an event of version 1 or 2 of Rollway's store as its log holds it: the event's `name`, such as `v1.ProposalChanged` or `v2.BoltApproved`, and its `args`. The rules SHALL read the arguments that they judge, and SHALL judge an event alike whatever its other arguments hold, such as its signature, its place, its time and a unit run's `seq`.

#### Scenario: A change with its signature and its time

- **WHEN** a change to a waiting proposal is judged once with its `signature`, `place` and `at` and once without them
- **THEN** the two verdicts are equal

#### Scenario: An approval with its signature and its time

- **WHEN** an approval of a manual bolt is judged once with its `signature` and `at` and once without them
- **THEN** the two verdicts are equal, and each takes the approval
