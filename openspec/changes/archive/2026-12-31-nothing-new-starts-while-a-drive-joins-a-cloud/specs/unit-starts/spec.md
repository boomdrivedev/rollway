# Spec Delta

## ADDED Requirements

### Requirement: A start by hand is refused while the drive joins a cloud

While the command's drive joins a cloud, `rollway start` SHALL be refused with `This drive is joining a cloud. New work starts there.`, before the store is read and before the key is asked. Where it is not known whether the drive is joining, it SHALL be refused with why. In a session with a place it SHALL propose as at any other time, since a proposal starts nothing.

#### Scenario: A person starts a unit

- **WHEN** a person runs `rollway start` on a drive that is joining a cloud, and again with `--json`
- **THEN** each exits 1 with those words, no key is asked, and the store holds no new event

#### Scenario: An agent proposes a unit

- **WHEN** the same command runs in a session with a place
- **THEN** the unit is proposed and waits for a person
