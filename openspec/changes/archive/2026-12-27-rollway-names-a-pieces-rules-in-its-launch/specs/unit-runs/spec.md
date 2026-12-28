# Spec Delta

## ADDED Requirements

### Requirement: A unit's launch names the unit's rules

The launch that Rollway asks of flume for a unit SHALL name each claim of the unit as a rule of the work, by `--rule <name>@<version>`, beside the brief. It SHALL name each once, at the version that the unit holds, in the unit's order. It SHALL name no other rule, and none for a unit with no claim. The launch of a bolt SHALL name none.

#### Scenario: A unit with two claims

- **WHEN** a pass asks flume to run a unit that holds the claims `b-rule@0123456789ab` and `a-rule@ba9876543210`, in that order
- **THEN** the launch gives `--rule b-rule@0123456789ab` and then `--rule a-rule@ba9876543210`, and its brief names both claims too

#### Scenario: A claim that a unit holds twice

- **WHEN** a pass asks flume to run a unit whose claims hold one claim at one version twice
- **THEN** the launch names that claim once, at its first place

#### Scenario: A unit with no claim

- **WHEN** a pass asks flume to run a unit with no claim
- **THEN** the launch gives no `--rule`

#### Scenario: A bolt and its units

- **WHEN** a follow launches a bolt and two units of it, each of which holds a claim
- **THEN** the bolt's launch gives no `--rule`, and the launch of each unit gives its own claim alone
