# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The start of a bolt's try changes nothing of the plan`
- TO: `### Requirement: The start of a bolt's try names its launch and its number`

## MODIFIED Requirements

### Requirement: The start of a bolt's try names its launch and its number

The rules SHALL take a `v1.WorkAttemptStarted` of a bolt where the bolt is open, has not started and did not come back, its `attempt` is one past the bolt's tries that ended, and none of those names its `launch`. Its `branch` SHALL be no bolt's branch. The bolt has then started, until its launch ends with nothing merged. They SHALL refuse any other, and the plan stays as it stood.

#### Scenario: A bolt's start

- **WHEN** a `v1.WorkAttemptStarted` of an open bolt with a queued unit is judged, and then the same start again
- **THEN** the rules take the first, which changes nothing of the bolt but that it has started, and refuse the second under the rule that a launch is not the last

#### Scenario: A bolt's start with the number of another try

- **WHEN** a bolt came back and a member tried it again, and a start with the attempt 1 is judged, and then one with the attempt 2 and a new launch
- **THEN** the rules refuse the first under the rule that a launch is not the last, and take the second

#### Scenario: A start of a bolt that waits for its answer

- **WHEN** a bolt came back, and a start of it is judged before a member's retry
- **THEN** the rules refuse it under the rule that a launch is not the last, and the bolt still waits for its answer

#### Scenario: A start of a bolt that is not open

- **WHEN** a start of a dropped bolt, and one of a closed bolt, is judged
- **THEN** the rules refuse each under the rule that a bolt is not open

#### Scenario: A bolt's start from a bolt's branch

- **WHEN** a start of a bolt that names the branch `bolt/another` is judged
- **THEN** the rules refuse it under the rule that the work changed since
