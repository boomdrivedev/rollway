# Spec Delta

## MODIFIED Requirements

### Requirement: The plan gives each repository's line of open bolts

`rollway plan` SHALL give, for each repository of the plan, its open bolts in the order of its line, each with its name, its goal, whether it is held, its policy, and each of its units with its name, its kind, its points, its state and the units that it waits for, by name. A policy SHALL be `auto`, `manual`, or the branch's where none is set, with its newest approval's artifact and each approver of it. It SHALL give each chore of the repository that is queued or started.

#### Scenario: Two open bolts and a chore

- **WHEN** a repository's line holds the open bolts A and B in that order, B held, and a chore of the repository is queued
- **THEN** the plan gives A, then B marked held, each with its units, and the chore under the repository's chores

#### Scenario: A manual bolt approved at its head

- **WHEN** the open bolt A is manual and approved at one head by `member-7f3a`, then at the same head by `member-91c2`, the open bolt B has no policy, and `rollway plan` is run, then `rollway --json plan`
- **THEN** the text gives A manual, approved at the head's short id by `member-7f3a` and `member-91c2`, and B under its branch's policy; the JSON gives A's `policy` `manual` and `approved` with the full artifact and both approvers, and B's `policy` and `approved` null
