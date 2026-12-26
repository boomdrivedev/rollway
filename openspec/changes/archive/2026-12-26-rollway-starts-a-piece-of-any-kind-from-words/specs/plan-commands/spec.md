# Spec Delta

## MODIFIED Requirements

### Requirement: The plan gives each repository's line of open bolts

`rollway plan` SHALL give, for each repository of the plan, its open bolts in the order of its line, each with its name, its goal, whether it is held, its policy, and each of its units with its name, its kind, its points, its state and the units that it waits for, by name. A policy SHALL be `auto`, `manual`, or the branch's where none is set, with its newest approval's artifact and each approver of it. It SHALL give each piece of the repository with no bolt that is queued or started.

#### Scenario: Two open bolts and a chore

- **WHEN** a repository's line holds the open bolts A and B in that order, B held, and a piece of the repository with no bolt is queued
- **THEN** the plan gives A, then B marked held, each with its units, and the piece with no bolt under the repository's pieces with no bolt

#### Scenario: A manual bolt approved at its head

- **WHEN** the open bolt A is manual and approved at one head by `member-7f3a`, then at the same head by `member-91c2`, the open bolt B has no policy, and `rollway plan` is run, then `rollway --json plan`
- **THEN** the text gives A manual, approved at the head's short id by `member-7f3a` and `member-91c2`, and B under its branch's policy; the JSON gives A's `policy` `manual` and `approved` with the full artifact and both approvers, and B's `policy` and `approved` null

### Requirement: The plan gives each bolt's owner, and each unit its bolt's owner

`rollway plan` SHALL give each open bolt with its owner as the standing holds it: the member, or no owner, with where the owner came from and its intent. Where the standing holds no owner of the bolt, it SHALL say that Rollway recorded none. Each unit of a bolt SHALL give its bolt's owner as its own. Each piece with no bolt SHALL give that Rollway records no owner for it.

#### Scenario: A bolt that a member owns

- **WHEN** `rollway --json plan` is run, and an open bolt's owner is member A from `intent`, naming an intent
- **THEN** the bolt gives A, `intent` and the intent as its owner, and each of its units gives the same owner

#### Scenario: A bolt with no owner and a bolt with none recorded

- **WHEN** `rollway plan` is run, and one open bolt has no owner from `drive` while the standing holds no owner of another
- **THEN** the first bolt gives no owner, from the drive's member for its repository, and the second gives that Rollway recorded no owner for it

#### Scenario: A bolt whose owner left

- **WHEN** `rollway plan` is run, then `rollway --json plan`, and an open bolt has no owner from `left`
- **THEN** the text gives the bolt no owner, as its owner left the account, and the JSON gives its owner's `member` null and `from` `left`
