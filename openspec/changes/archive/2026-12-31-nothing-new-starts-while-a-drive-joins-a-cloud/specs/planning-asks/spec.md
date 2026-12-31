# Spec Delta

## ADDED Requirements

### Requirement: An ask is refused while the drive joins a cloud

While the command's drive joins a cloud, `rollway ask` SHALL be refused with `This drive is joining a cloud. New work starts there.`, before Boom or flume is asked for anything. Where it is not known whether the drive is joining, it SHALL be refused with why. A planning run that was launched before SHALL go on, and its proposal SHALL be taken.

#### Scenario: An ask during a join

- **WHEN** a member runs `rollway ask` on a drive that is joining a cloud
- **THEN** it exits 1 with those words, and neither `boom` nor `flume` was called
