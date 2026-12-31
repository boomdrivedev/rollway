# Spec Delta

## MODIFIED Requirements

### Requirement: One resident runs for each user on a computer

One `rollway host` SHALL run for each user on a computer. With `--managed`, which says that the computer's service starts it and starts it again, it SHALL not end for having nothing to do. A second one that nobody makes room for SHALL end with exit 1, and name the first by its process ID. It SHALL take no drive: it needs no default drive, and SHALL refuse `--drive`.

#### Scenario: A second resident

- **WHEN** `rollway host` is started while another of the same user runs
- **THEN** it exits 1, its words give the process ID of the first, and the first goes on

#### Scenario: The first one was killed

- **WHEN** the resident is killed, and `rollway host` is started again
- **THEN** it runs, and its log says that the last run ended with no line

#### Scenario: No drive to take

- **WHEN** `rollway host` is started on a computer whose `host.toml` files list no drive, and again with `--drive local`
- **THEN** the first runs, and the second is refused before it takes the lock

#### Scenario: A service's resident with nothing to do

- **WHEN** `rollway host --managed` runs, nothing is due on any drive and nobody asks it for an hour
- **THEN** it still answers, by the same process ID

## ADDED Requirements

### Requirement: The resident ends for a newer version

Where a client of a version newer than the resident's, and not older than the newest that has run, asks the resident to give way, it SHALL answer that it ends and whether a service keeps it, and then end. It SHALL refuse any other client, with the versions in its words, and run on. The form of this ask and of its answer SHALL stay the same in each later version of the resident's protocol.

#### Scenario: A newer client

- **WHEN** a client of 0.9.0 asks a resident of 0.8.0 to give way
- **THEN** it answers that it ends, its last log line names 0.9.0 as what takes over, and its lock is free

#### Scenario: Clients that are not newer

- **WHEN** clients of 0.7.0, of 0.8.0 and of no version ask a resident of 0.8.0 to give way
- **THEN** each is refused, and the resident runs on by the same process ID

### Requirement: A hand-over ends the resident as a stop does

A resident that gives way SHALL end as at SIGTERM: with its line, within 12 seconds, and with each run that it started, whatever another tool does. The next resident SHALL go on with each plan with no new yes. A run that a yes started SHALL go on through the hand-over. Flume SHALL hold one launch of each unit and of each bolt.

#### Scenario: A hand-over while an agent works

- **WHEN** a resident of 0.8.0 has a run at work on a unit, and a command of 0.9.0 has it end and a resident of 0.9.0 follows
- **THEN** the new resident's run takes the unit and its bolt to main, and Flume holds one launch of each

#### Scenario: A hand-over beside a yes's run

- **WHEN** the run of a yes is at work while one resident gives way to the next
- **THEN** that run goes on, and the new resident starts none beside it

#### Scenario: A hand-over while Flume says nothing

- **WHEN** Flume takes the resident's connection and answers nothing, and a newer client asks the resident to give way
- **THEN** it ends within 12 seconds

### Requirement: The service's resident takes the place of a command's

`rollway host --managed` that finds another resident SHALL ask it to end, one time, unless a service keeps that one or that one is newer, and SHALL wait up to 30 seconds for its place. Where another that a command started takes the place first, it SHALL ask that one once too. A resident that a service keeps SHALL refuse such an ask, and so SHALL each resident where the asker is older or gives no version.

#### Scenario: A command's resident of the same version

- **WHEN** a command started a resident of 0.9.0, and `rollway host --managed` of 0.9.0 starts
- **THEN** the first ends, its last log line names 0.9.0 and the process ID that asked, and the second serves the stores

#### Scenario: A command's resident of a newer version

- **WHEN** a command started a resident of 0.9.0, and `rollway host --managed` of 0.8.0 starts
- **THEN** the first is asked nothing and runs on, and the second exits 1 with its process ID

#### Scenario: Two of a service

- **WHEN** `rollway host --managed` starts while another with `--managed` of the same version runs
- **THEN** the first runs on, and the second exits 1 with its process ID

### Requirement: A resident that no service keeps ends for being idle

A resident without `--managed` SHALL end, with its line, once for 10 minutes nobody asked it anything, no event entered a store, and it is at rest. It is not at rest while something is due on a drive, a run is at work there, a drive joins a cloud, a `host.toml` does not read, or an event waits for the cloud. An ask that is being answered SHALL hold it. It SHALL never end so in the middle of an ask.

#### Scenario: Nothing left

- **WHEN** the last unit and its bolt have landed, and nobody asks a resident that a command started for 10 minutes
- **THEN** it ends, and its last log line says that it was idle

#### Scenario: Work that is left

- **WHEN** an agent works at a unit for an hour, or a unit waits an hour for the next start of its run, and nobody asks the resident
- **THEN** it runs on

#### Scenario: A plan that waits for the person

- **WHEN** all that is left is a unit that came back, nobody asks for 10 minutes, and the person then tries it again
- **THEN** the resident has ended, and the retry starts one, whose run takes the unit up

#### Scenario: An ask at the end

- **WHEN** a client asks at the moment at which the resident finds itself idle
- **THEN** the client is answered and the resident runs on, or its connection ends with nothing taken
