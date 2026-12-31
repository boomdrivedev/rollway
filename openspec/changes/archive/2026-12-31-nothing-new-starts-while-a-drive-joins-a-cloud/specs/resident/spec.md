# Spec Delta

## MODIFIED Requirements

### Requirement: What is due is what a run would take further

Due SHALL be a unit whose turn has come, a started unit, a bolt whose place or whose merge is to be asked for, a merge that was asked for and has not ended, and a launch that a member took back. The rules SHALL say it from Rollway's store and from whether new work may start in the drive. A manual bolt with an approval SHALL count as due until a run has judged that approval, as the store does not hold the head of a bolt's branch.

#### Scenario: Each thing that is due

- **WHEN** a table of made-up plans holds each of these alone
- **THEN** the rules call each due, and call nothing due of a plan whose units have landed with their bolts

#### Scenario: An agent that asks

- **WHEN** the one unit in work has started, and its agent waits for the person's answer
- **THEN** a run is started once and follows it until the answer, and no look starts another

#### Scenario: The same things while a drive joins a cloud

- **WHEN** the table holds each of these alone, of a drive that is joining a cloud
- **THEN** the queued unit and the place of a bolt with nothing started are not due, and each other is

### Requirement: A resident at rest starts no process

Where nothing was written to a drive's store since the last look, and whether new work may start there is as it was, a look SHALL open no store and start no process, unless a start is due then. A drive that has no store on this computer SHALL get none.

#### Scenario: Ten looks with nothing left

- **WHEN** the plan of a drive is done, and the resident looks ten times
- **THEN** the store is opened once at most, and no process is started

#### Scenario: A drive with no store

- **WHEN** a listed drive has no store of Rollway here, and the resident looks
- **THEN** no store and no folder of a run is made for it

#### Scenario: Ten looks while a drive joins a cloud

- **WHEN** a drive is joining a cloud, one queued unit is all that is left, and the resident looks ten times
- **THEN** the store is opened once at most, and no process is started

## ADDED Requirements

### Requirement: The resident starts nothing new while a drive joins a cloud

At each look the resident SHALL ask whether new work may start in the drive. While the drive joins a cloud, or while that is not known, it SHALL start a run only for what has started. Once the join is given up, it SHALL start a run for what is due within a minute, with no new yes. The join of one drive SHALL hold back no other.

#### Scenario: A join that is given up

- **WHEN** a unit's yes was given, its drive joins a cloud for ten looks, and the join is then given up with nothing written to the store
- **THEN** no process is started during the join, and a run is started within a minute of its end

#### Scenario: Work under way at the join

- **WHEN** a run dies while a unit is at work on a drive that is joining a cloud
- **THEN** the resident starts a run, which follows the unit to its landing and starts nothing new

#### Scenario: Two drives

- **WHEN** one of two drives is joining a cloud, and each has a unit that is approved and queued
- **THEN** a run is started for the other drive alone
