# Spec Delta

## MODIFIED Requirements

### Requirement: The plan gives each bolt's owner, and each unit its bolt's owner

`rollway plan` SHALL give each open bolt with its owner as the standing holds it: the member, or no owner, with where the owner came from and its intent. Where the standing holds no owner of the bolt, it SHALL say that Rollway recorded none. Each unit of a bolt SHALL give its bolt's owner as its own. Each chore SHALL give that Rollway records no owner for it.

#### Scenario: A bolt that a member owns

- **WHEN** `rollway --json plan` is run, and an open bolt's owner is member A from `intent`, naming an intent
- **THEN** the bolt gives A, `intent` and the intent as its owner, and each of its units gives the same owner

#### Scenario: A bolt with no owner and a bolt with none recorded

- **WHEN** `rollway plan` is run, and one open bolt has no owner from `drive` while the standing holds no owner of another
- **THEN** the first bolt gives no owner, from the drive's member for its repository, and the second gives that Rollway recorded no owner for it

#### Scenario: A bolt whose owner left

- **WHEN** `rollway plan` is run, then `rollway --json plan`, and an open bolt has no owner from `left`
- **THEN** the text gives the bolt no owner, as its owner left the account, and the JSON gives its owner's `member` null and `from` `left`
