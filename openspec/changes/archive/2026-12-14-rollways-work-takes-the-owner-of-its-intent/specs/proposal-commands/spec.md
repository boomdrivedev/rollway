## ADDED Requirements

### Requirement: The sheet gives each bolt's owner

`rollway show` SHALL give each bolt that the sheet draws, new or open, with its owner as the standing holds it: the member, or no owner, with where the owner came from and its intent. Where the standing holds no owner of the bolt, the sheet SHALL say that Rollway recorded none.

#### Scenario: A new bolt and an open bolt

- **WHEN** a proposal that makes a bolt owned by member A from `drive`, and that adds a unit to an open bolt with no owner recorded, is shown
- **THEN** the sheet gives the new bolt with A as its owner, from the drive's member for its repository, and the open bolt with no owner recorded
