# Spec Delta

## MODIFIED Requirements

### Requirement: An ask that cannot launch says why and exits 1

Where the composition refuses the brief, `boom` or `flume` does not run, refuses, or gives an answer that does not read, the ask SHALL be refused with words that name the program and give its own reason, and SHALL exit 1. An ask SHALL open no store of Rollway's before its run is launched.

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
