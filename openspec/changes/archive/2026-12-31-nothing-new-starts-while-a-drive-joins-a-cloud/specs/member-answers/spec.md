# Spec Delta

## ADDED Requirements

### Requirement: A yes says that its work waits for the drive's join to a cloud

While a drive joins a cloud, a yes SHALL be taken as at any other time. Where a unit would start with it but for the join, the words before the key signs and the answer SHALL each say `Nothing new starts yet: this drive is joining a cloud`, with since when. Neither SHALL count a unit as one that starts now, nor name one as started from before.

#### Scenario: A proposal approved during a join

- **WHEN** a member approves a proposal of one unit on a drive that is joining a cloud, whose plan holds an approved unit that never started
- **THEN** the yes is written, the words before the signature and the answer say that nothing new starts yet and since when, and neither says that a unit starts
