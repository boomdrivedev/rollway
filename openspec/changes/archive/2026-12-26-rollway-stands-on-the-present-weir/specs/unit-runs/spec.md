# Spec Delta

## ADDED Requirements

### Requirement: Each call to flume ends at its limit

Rollway SHALL end each read of flume at 30 seconds, each launch at one hour, and each ask for a bolt's merge at five minutes. A call that ends at its limit SHALL count as one that flume refused, with words that name the call and its limit.

#### Scenario: The limit of each call

- **WHEN** flume answers no call
- **THEN** a read ends at 30 seconds with words that name the read and its limit, a launch ends at one hour, and an ask for a merge ends at five minutes

## MODIFIED Requirements

### Requirement: A read begins past the greatest number that Rollway holds

Rollway's position in flume's store SHALL be the greatest `seq` of the unit runs in its own store, or 0 where it holds none. The store's tables SHALL hold it, filled from those runs alone. A pass SHALL ask flume for the launches and ends past that position, and where the plan holds an open bolt or a started unit once from the store's start, for the places of both. It SHALL write every run of one read in one commit, in flume's order, so that the position moves with the runs or not at all.

#### Scenario: An end read once

- **WHEN** a pass has recorded a unit's merge read as number 31, and a second pass runs
- **THEN** the second pass writes no event

#### Scenario: A start and an end in one read

- **WHEN** one read gives the launch of a queued unit as number 40 and the landed end of its place as number 44
- **THEN** one commit holds the unit's start with `seq` 40 and then its merge with `seq` 44

#### Scenario: The position reads every run that carries a number

- **WHEN** the tests read which events of the Rust's list of names carry `seq`, among those that the rules read as an act
- **THEN** they are the events that move the position, `v2.UnitStarted`, `v2.UnitMerged` and `v2.UnitDropped`
