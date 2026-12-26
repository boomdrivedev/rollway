# Spec Delta

## MODIFIED Requirements

### Requirement: A unit's turn comes when it can start and its bolt is not held

A unit's turn SHALL have come where Rollway's rules take its start against the plan as it stands and its bolt, if it has one, is not held. Rollway SHALL ask flume to run no other unit. It SHALL ask in the order of the repositories' names, each repository's bolts in the order of its line and then its pieces with no bolt.

#### Scenario: Each unit whose turn has come

- **WHEN** the property runs over each standing that a sequence of acts makes from an empty plan
- **THEN** the rules take the start of each unit whose turn has come, and each other unit whose start they take is in a held bolt

#### Scenario: A held bolt

- **WHEN** a pass runs on a plan whose one queued unit is in a held bolt
- **THEN** flume is asked to run nothing

#### Scenario: Two bolts and a chore

- **WHEN** a pass runs on a repository with a queued unit in each of two open bolts and a queued piece with no bolt, none waiting
- **THEN** flume is asked to run the unit of the line's first bolt, then the unit of its second, then the piece with no bolt

### Requirement: Rollway names the branch that a unit starts from

Rollway SHALL ask flume to run a unit under the unit's name and kind, in the unit's repository and on Rollway's drive. For a unit in a bolt it SHALL name the bolt's branch, `bolt/<the bolt's name>`, as the branch to start from. For a piece with no bolt it SHALL name no branch, so that flume starts it from the repository's default branch. No argument but the branch and the brief SHALL name the bolt.

#### Scenario: A bolt's unit

- **WHEN** a pass asks flume to run a unit of the bolt `the-bolt`
- **THEN** the launch names the unit's name, its kind, its repository's folder, the drive and the base `bolt/the-bolt`, and no argument but the base and the brief holds the bolt's name or its id

#### Scenario: A chore

- **WHEN** a pass asks flume to run a piece with no bolt
- **THEN** the launch names no base, and the start that Rollway records holds the base that flume's launch record gives
