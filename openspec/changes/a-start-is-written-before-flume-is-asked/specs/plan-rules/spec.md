# Spec Delta

## ADDED Requirements

### Requirement: The start of a unit's try names its launch and its number

The rules SHALL take a `v1.WorkAttemptStarted` of a unit where they would start the unit, its `attempt` is one past the unit's tries that ended, and none of those names its `launch`. Its `branch` SHALL be the branch of the unit's bolt, and no bolt's branch for a unit with none. The unit is then started. They SHALL refuse any other, and the plan stays as it stood.

#### Scenario: A first and a second start

- **WHEN** the start of a queued unit's first try is judged, and then the same start again
- **THEN** the rules take the first, and refuse the second under the rule that a unit is not queued

#### Scenario: A start with the number of another try

- **WHEN** a unit came back once and is queued again, and a start with the attempt 1 is judged, and then one with the attempt 2 and a new launch
- **THEN** the rules refuse the first under the rule that a launch is not the last, and take the second

#### Scenario: A start from the branch of another bolt

- **WHEN** a unit was moved to another bolt, and a start that names the branch of its old bolt is judged
- **THEN** the rules refuse it under the rule that the work changed since

#### Scenario: A drop after the start

- **WHEN** a unit's start is taken, and then a member's removal of the unit is judged
- **THEN** the rules refuse the removal under the rule that a unit is not queued

### Requirement: The start of a bolt's try changes nothing of the plan

The rules SHALL take a `v1.WorkAttemptStarted` of a bolt, whatever its number, and SHALL leave the plan and its proposals as they stood.

#### Scenario: A bolt's start

- **WHEN** a `v1.WorkAttemptStarted` of an open bolt with a queued unit is judged
- **THEN** the rules take it, and the plan is equal to the plan before it
