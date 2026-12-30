# Spec Delta

## MODIFIED Requirements

### Requirement: An ask that cannot launch says why and exits 1

Where the composition refuses the brief, `boom` or `flume` does not run, refuses, or gives an answer that does not read, the ask SHALL be refused with words that name the program and give its own reason, and SHALL exit 1. An ask SHALL make no store of Rollway's before its run is launched.

#### Scenario: flume refuses the launch

- **WHEN** flume refuses the launch
- **THEN** the ask exits 1 with flume's reason, and the drive has no store of Rollway's

#### Scenario: A kind that is not locked

- **WHEN** flume refuses the launch because no lock records the kind `rollway/plan@9`
- **THEN** the ask exits 1, says that nothing was launched, and gives the whole command `flume kinds lock --host rollway/plan@9 rollway/bolt@1`, which locks the bolt's kind too

#### Scenario: A program that is not there

- **WHEN** `boom` is not on `PATH`
- **THEN** the ask exits 1 with words that name `boom`

## ADDED Requirements

### Requirement: An ask names the refused amendments in its brief

On a drive with no cloud, the brief of an ask SHALL name in `refused_amendments` each amendment of the present attempt of a started unit of its repository that `rollway status` gives as refused for `follows`, `claims` or `made_by`, and no other. One that does not read SHALL NOT be named. On a drive with the cloud the brief of an ask SHALL leave the field out.

#### Scenario: A refused amendment and one that waits

- **WHEN** a drive with no cloud has two started units in the asked repository, the amendment of one is refused for `claims`, and that of the other waits
- **THEN** the brief names the first alone

#### Scenario: A refused amendment in another repository

- **WHEN** the only refused amendment is of a started unit of another repository
- **THEN** the brief names none

#### Scenario: A drive with the cloud

- **WHEN** an ask is made on a computer of a drive with the cloud, whose store holds an amendment
- **THEN** the brief has no `refused_amendments`, and flume and Boom are not asked of the amendment

### Requirement: Refused amendments that do not read refuse no ask

Where Rollway's store does not read, an ask on a drive with no cloud SHALL launch its run with a brief that names no refused amendment, and SHALL say why, in JSON as `refused_unread`.

#### Scenario: A store that does not read

- **WHEN** an ask is made, and Rollway's store of the drive does not open
- **THEN** its run is launched, the brief has no `refused_amendments`, and the ask says why

### Requirement: An ask says which started units its run amended

Where the run's `planned.json` gives amended units, an ask that waits SHALL say each by its title, with its new words and what its agent is to change, or that its work stays as it is. Where the run is over with no proposal, the ask SHALL say so too, give them in its JSON, and exit 0.

#### Scenario: A run that amended a unit and proposed nothing

- **WHEN** the one rule of an ask changed under a started unit alone, and its run amended the unit
- **THEN** the ask says the unit with its new words and the change, and exits 0

#### Scenario: A run that amended one unit and proposed another

- **WHEN** a run amended a started unit and made a proposal
- **THEN** the words before the sheet say the amended unit, and the sheet follows with the command that approves it

### Requirement: A claim that a started unit is behind is not planned already

An ask SHALL give the function that says which rules wait each started unit with the versions that it rests on, by its plan and its amendments. A claim that such a unit rests on at another version SHALL NOT be said to be planned already.

#### Scenario: One unit on the new version and one behind

- **WHEN** a queued unit names an asked claim's version, and a started unit rests on an older one
- **THEN** the ask launches its run and does not say that the claim is planned already
