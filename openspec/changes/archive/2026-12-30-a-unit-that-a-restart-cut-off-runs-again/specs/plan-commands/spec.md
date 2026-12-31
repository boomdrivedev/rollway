# Spec Delta

## ADDED Requirements

### Requirement: Work that a run takes up again does not wait for the person

While a follow is at work on the drive, `rollway plan`, `rollway show` and `rollway status` SHALL count no place whose question has `cut_off_by` among what waits for the person, also before flume took its retry. A unit SHALL read `at work` there, with an empty `asks`. Where the follow has said of that question that it waits, or no follow is at work, it SHALL wait for the person as any stopped work does (`each-wait-names-whom-or-what-it-waits-on@0976537a1238`).

#### Scenario: A cut-off unit beside a run

- **WHEN** a restart cut off a unit's stage, a run is at work that has not asked for the retry yet, and `rollway plan` and `rollway show` of the unit are run
- **THEN** the plan says that nothing waits, the unit reads `at work` with an empty `asks`, and `rollway show` gives no command

#### Scenario: A cut-off unit with no run

- **WHEN** the same is read while no run is at work
- **THEN** the plan says that an agent does not go on, and the unit's `asks` holds the `flume retry` that starts it

#### Scenario: A retry that flume refused

- **WHEN** the run at work has said that the cut-off unit waits, since flume refused its retry twice
- **THEN** the plan counts the unit among what waits for the person

#### Scenario: A cut-off fix of a bolt

- **WHEN** a restart cut off the fix of a bolt that was sent back, a run is at work, and `rollway status` and `rollway plan` are run
- **THEN** neither gives anything of the fix that waits, and the bolt reads `came back, and an agent mends it`

## MODIFIED Requirements

### Requirement: A place that stopped never reads as at work

Where flume gives the one line of a place and not its whole status in time, and the line says that the place waits, `rollway plan` SHALL count it among what waits for the person, unless the last record says that a role is to answer, that it is held, or, while a run is at work, that it goes on. A state that is no question, as `stopped` or `stalled`, SHALL stand as the unit's state where no record does. A state that Rollway does not know SHALL count as one that waits.

#### Scenario: An agent that stalled

- **WHEN** flume gives the line of a unit whose state is `stalled`, no whole status in time, and no run recorded a wait of it
- **THEN** the unit reads `stalled`, and the plan says that an agent does not go on, with `rollway show` and the unit's name

#### Scenario: A cut-off agent whose status comes late

- **WHEN** the run at work said last that a unit goes on, and flume gives the unit's line with the state `lost` and no whole status in time
- **THEN** the plan counts nothing of the unit among what waits for the person
