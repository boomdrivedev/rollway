# Spec Delta

## MODIFIED Requirements

### Requirement: An act is an event of Rollway's store as its log holds it

The JSON text of an act SHALL be an event of version 1, 2, 4 or 5 of Rollway's store as its log holds it: the event's `name`, such as `v1.ProposalChanged`, `v2.BoltApproved`, `v4.BoltOwned` or `v5.PartAnswered`, and its `args`. The rules SHALL read the arguments that they judge. They SHALL judge an event alike whatever its other arguments hold, such as its signature, its notes, its place, its branch, its time and a unit run's `seq`.

#### Scenario: A change with its signature and its time

- **WHEN** a change to a waiting proposal is judged once with its `signature`, `place` and `at` and once without them
- **THEN** the two verdicts are equal

#### Scenario: An approval with its signature and its time

- **WHEN** an approval of a manual bolt is judged once with its `signature` and `at` and once without them
- **THEN** the two verdicts are equal, and each takes the approval

#### Scenario: A bolt's owner with another branch and time

- **WHEN** a `v4.BoltOwned` of an open bolt is judged once with one `branch` and `at`, and once with another `branch` and `at`
- **THEN** the two verdicts are equal

#### Scenario: The module judges a bolt's owner

- **WHEN** a JavaScript host gives the module's `judge` a plan with an open bolt and the JSON text of a `v4.BoltOwned` of that bolt
- **THEN** `judge` gives JSON text whose verdict takes the act, with the bolt's owner in the standing that it gives

#### Scenario: A part's answer with its notes, signature and time

- **WHEN** a `v5.PartAnswered` of a waiting proposal's one part is judged once with one `notes`, `signature` and `at`, and once with others
- **THEN** the two verdicts are equal

#### Scenario: The module judges a part's answer

- **WHEN** a JavaScript host gives the module's `judge` a standing whose waiting proposal has two parts, and the JSON text of a yes of one of them
- **THEN** `judge` gives JSON text whose verdict takes the act, with the part's yes in the standing that it gives and the plan as it stood
