# Spec Delta

## MODIFIED Requirements

### Requirement: A process that Rollway starts by itself has no resident end

A run that the resident started, and the process that gives a head to Timber, SHALL use a resident as it is, SHALL start none, and SHALL say nothing of it. Else the resident's own run would have its owner end, and end with it before the next one is there.

#### Scenario: The program was replaced under the resident

- **WHEN** an installer writes 0.9.0 in the place of the program of a resident of 0.8.0, which then starts a run
- **THEN** the run reads and writes through that resident, and asks it nothing that ends it

### Requirement: The first command that changes something starts the resident

Where no resident answers and no service keeps one, a command that can change something SHALL start one before its first read of the store, and go on through it once it answers. `proposals`, `show`, `plan`, `status` and `run --follow` only read, and SHALL start none, except in place of one that they had end. Two commands at once SHALL start one. Where it does not answer within 5 seconds, the command SHALL say so and go on by itself.

#### Scenario: The first yes on a bare install

- **WHEN** no service starts the resident, none runs, and a member approves a proposal
- **THEN** one resident runs after it, the yes is written, and Flume holds one launch of its unit

#### Scenario: A read on a bare install

- **WHEN** none runs, and each of the five commands that only read is run
- **THEN** none is started, and each has its answer from the store that it opened by itself

#### Scenario: Two commands at once

- **WHEN** two commands that change something start at the same moment and none runs
- **THEN** one resident runs, and both have their answers

#### Scenario: A resident that does not come up

- **WHEN** the resident that a command started ends at its start
- **THEN** the command says so with the path of its log, and its act is written

## ADDED Requirements

### Requirement: An answer that brings work looks for the resident again after its write

After the write of a yes, a retry or a drop that leaves something due on a drive with no cloud, the command SHALL look whether a resident answers. One that holds its lock and answers nothing SHALL count as none. Where none answers, the command SHALL start one by the rules of its first look, ask none to end, and say no line of the resident a second time. No resident and no connection SHALL be waited on while the key waits.

#### Scenario: A resident that was idle while the key waited

- **WHEN** a command started the resident, the key waits for its touch for 15 minutes, the resident ends for being idle, and the yes is then signed
- **THEN** one resident is started after the write, and Flume holds one launch of the yes's unit

#### Scenario: A resident that is about to end

- **WHEN** the resident lets its socket go before the yes is written, and holds its lock for 2 seconds more
- **THEN** the command waits for that, one resident is started, and it starts the yes's unit

#### Scenario: A service manager that refuses

- **WHEN** launchd refuses the start before the first read and again after the write
- **THEN** the refusal is said once on standard error, and the answer says that nothing started and gives `Start it: rollway host`

#### Scenario: A service that is stopped

- **WHEN** the service's resident got SIGTERM while the key waited, and none follows
- **THEN** no resident is started, the yes stands, and the answer says that nothing started and gives `Start it: rollway host`
