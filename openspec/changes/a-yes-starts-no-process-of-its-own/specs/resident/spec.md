# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A yes still starts its own run`
- TO: `### Requirement: A yes starts no process of its own`

## MODIFIED Requirements

### Requirement: The resident starts the run of a drive that has something due

At its start, at news and once each minute, where something is due on a drive and nothing holds the drive's lock, the resident SHALL start the drive's run as its child. The run SHALL take the lock, write its lines to the drive's file, and name the drive as the recipient of each place. A run that finds the lock held SHALL end at once with exit 0 and make no pass.

#### Scenario: A run that was killed

- **WHEN** a unit has landed, the next one has its turn, the run is killed, and the resident looks
- **THEN** one run is started, the plan is taken to its end, and Flume holds one launch of each unit and of the bolt

#### Scenario: A yes while the resident looks

- **WHEN** a yes is written at the moment at which the resident looks at the drive
- **THEN** one run makes passes, and Flume holds one launch of the yes's unit

#### Scenario: A run at work

- **WHEN** a run that an earlier version of Rollway started for a yes is at work at a look
- **THEN** the resident starts none until that run has ended

### Requirement: The resident ends within its bound and takes its children with it

At SIGTERM, SIGINT or SIGHUP the resident SHALL write one line that says why it ends, end each run that it started, and end within 12 seconds, whatever another tool does. No other tool's answer SHALL be waited for past that. A start after it SHALL go on with each plan and need no new yes.

#### Scenario: A sign-out

- **WHEN** the resident gets SIGTERM while its run follows a unit whose agent works, and is started again
- **THEN** it ends within 12 seconds with its line, its run is gone, and the second one's run takes the unit and its bolt to main, with one launch of each

#### Scenario: Killed twice

- **WHEN** the resident is killed with SIGKILL twice within ten minutes, each time while its run is at work, and started again
- **THEN** one run is at work after each start, and Flume holds one launch of each unit

#### Scenario: Timber does not answer

- **WHEN** a look waits for Timber, and the resident is told to stop
- **THEN** it ends within 12 seconds

### Requirement: A run beside the resident hears of news at once

While the resident serves its drive's store, a run that waits for its next look SHALL look again at an event of Rollway's store or a change that Flume tells, 2 seconds after its last look at the earliest. Without a resident, or where that connection ends, it SHALL look as often as before.

#### Scenario: A unit that ends while a run waits

- **WHEN** a run waits 10 seconds for its next look, and the unit that it follows ends in Flume after 3
- **THEN** the run reads the end at once and starts the next unit

#### Scenario: The resident goes while a run waits

- **WHEN** a run waits for its next look, and the resident is killed
- **THEN** the run goes on and looks within 10 seconds, until the next resident ends it and starts its own

### Requirement: A yes starts no process of its own

A yes SHALL start no run and no other process that runs work. The resident's look at the event SHALL start the one run of the drive, where none is at work.

#### Scenario: A yes beside the resident

- **WHEN** a member approves a unit while the resident runs and no run is at work
- **THEN** the resident's run is the only one that is started, and Flume holds one launch of the unit

### Requirement: A hand-over ends the resident as a stop does

A resident that gives way SHALL end as at SIGTERM: with its line, within 12 seconds, and with each run that it started, whatever another tool does. The next resident SHALL go on with each plan with no new yes, also with a yes that is written during the hand-over. Flume SHALL hold one launch of each unit and of each bolt.

#### Scenario: A hand-over while an agent works

- **WHEN** a resident of 0.8.0 has a run at work on a unit, and a command of 0.9.0 has it end and a resident of 0.9.0 follows
- **THEN** the new resident's run takes the unit and its bolt to main, and Flume holds one launch of each

#### Scenario: A hand-over beside a yes's run

- **WHEN** a yes is written after one resident has let its stores go and before the next one holds them
- **THEN** the next resident's first look starts a run, which starts the yes's unit, launched once

#### Scenario: A hand-over while Flume says nothing

- **WHEN** Flume takes the resident's connection and answers nothing, and a newer client asks the resident to give way
- **THEN** it ends within 12 seconds

## ADDED Requirements

### Requirement: The resident looks again at once where a yes outlived a run

Where a run of the resident's ended, and the store then holds a newer yes than at that run's start with something due, the resident SHALL look again at once and start a run, with no wait for the next minute or the next event. No wait of runs that ended soon SHALL stand before it.

#### Scenario: A yes that the run did not read

- **WHEN** a run reads the store for the last time, a yes with a unit is written, and the run then ends well after 10 seconds
- **THEN** the resident starts the next run at once, and Flume holds one launch of the yes's unit

#### Scenario: A run that left the same yes

- **WHEN** a run ends soon with work due and no newer yes
- **THEN** the next start waits as after any run that ended soon

### Requirement: The resident waits for a lock that another holds

Where something other than a run of its own holds a drive's lock at a look, the resident SHALL look again within 5 seconds of the moment at which the lock is free. Meanwhile it SHALL test the lock alone and read no store for that wait. The wait SHALL hold back no other drive and no stop.

#### Scenario: A pass that takes a minute

- **WHEN** `rollway run` holds the lock for a minute, and a yes is written in its first second
- **THEN** the resident starts one run within 5 seconds of the pass's end

#### Scenario: A stop during the wait

- **WHEN** something holds the lock of a drive, and the resident gets SIGTERM
- **THEN** it ends within 12 seconds
