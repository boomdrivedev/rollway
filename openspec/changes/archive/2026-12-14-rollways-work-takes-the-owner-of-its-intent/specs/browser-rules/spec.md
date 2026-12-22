## MODIFIED Requirements

### Requirement: An act is an event of Rollway's store as its log holds it

The JSON text of an act SHALL be an event of version 1 or version 4 of Rollway's store as its log holds it: the event's `name`, such as `v1.ProposalChanged` or `v4.BoltOwned`, and its `args`. The rules SHALL read the arguments that they judge. They SHALL judge an event alike whatever its other arguments hold, such as its signature, its place, its branch and its time.

#### Scenario: A change with its signature and its time

- **WHEN** a change to a waiting proposal is judged once with its `signature`, `place` and `at` and once without them
- **THEN** the two verdicts are equal

#### Scenario: A bolt's owner with another branch and time

- **WHEN** a `v4.BoltOwned` of an open bolt is judged once with one `branch` and `at`, and once with another `branch` and `at`
- **THEN** the two verdicts are equal

#### Scenario: The module judges a bolt's owner

- **WHEN** a JavaScript host gives the module's `judge` a plan with an open bolt and the JSON text of a `v4.BoltOwned` of that bolt
- **THEN** `judge` gives JSON text whose verdict takes the act, with the bolt's owner in the standing that it gives
