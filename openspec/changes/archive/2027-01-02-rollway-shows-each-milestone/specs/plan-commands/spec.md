# Spec Delta

## ADDED Requirements

### Requirement: rollway status gives the next open milestone

`rollway status` SHALL give, as its last line of the plan, the first open milestone of the drive's order by its name, with how many of its targets are left and how many of those are not known, where some are. Where each is met, it SHALL say that the milestone is not yet written as reached. Where no milestone is open, it SHALL give no such line. Its JSON SHALL hold `milestone`, with `milestone`, `name`, `targets`, `left` and `not_known`, or null.

#### Scenario: Two open milestones

- **WHEN** the first milestone was reached, the second has three targets of which one is met and one is not known, a third is open, and `rollway status` is run
- **THEN** one line names the second alone and says `2 of 3 targets left, 1 of them not known`, and the JSON gives `targets` 3, `left` 2 and `not_known` 1

#### Scenario: No open milestone

- **WHEN** a drive has no milestone, and another has a reached one alone, and `rollway status` is run on each
- **THEN** neither names a milestone, and the JSON of each gives `milestone` as null
