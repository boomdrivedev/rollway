# resident Specification

## Purpose

`rollway host`, the one process of a user on a computer that goes on by itself with the approved work of each drive that no cloud leads: which drives it keeps, when it starts a run and when it starts none, how it waits after a run that ends soon, and how it ends.

## Requirements

### Requirement: One resident runs for each user on a computer

`rollway host` SHALL run until a signal ends it, and SHALL not end for having nothing to do. One SHALL run for each user on a computer. A second one SHALL end at once with exit 1, and name the first by its process ID. It SHALL take no drive: it needs no default drive, and SHALL refuse `--drive`.

#### Scenario: A second resident

- **WHEN** `rollway host` is started while another of the same user runs
- **THEN** it exits 1, its words give the process ID of the first, and the first goes on

#### Scenario: The first one was killed

- **WHEN** the resident is killed, and `rollway host` is started again
- **THEN** it runs, and its log says that the last run ended with no line

#### Scenario: No drive to take

- **WHEN** `rollway host` is started on a computer whose `host.toml` files list no drive, and again with `--drive local`
- **THEN** the first runs, and the second is refused before it takes the lock

### Requirement: The resident keeps each drive that the computer lists

The resident SHALL keep each drive that the computer's `host.toml` files list, by Weir's one reading of them, and SHALL read them again each minute. A drive that comes into them SHALL be kept from then on, and one that goes SHALL get no new run. What fails or hangs in one drive SHALL hold back no other.

#### Scenario: A drive that is added

- **WHEN** a second drive with a unit whose turn has come is listed while the resident runs
- **THEN** a run of it is started within a minute, and the first drive's goes on

#### Scenario: A drive that fails

- **WHEN** the store of one of two drives does not open, and the other has a unit whose turn has come
- **THEN** the other's run is started, and the log names the failure once, however many looks find it

### Requirement: The resident starts the run of a drive that has something due

At its start and once each minute, where something is due on a drive and nothing holds the drive's lock, the resident SHALL start `rollway run --follow` for it as its child. The run SHALL take the lock, write its lines to the drive's file, and name the drive as the recipient of each place. A run that finds the lock held SHALL end at once with exit 0 and make no pass.

#### Scenario: A run that was killed

- **WHEN** a unit has landed, the next one has its turn, the run is killed, and the resident looks
- **THEN** one run is started, the plan is taken to its end, and Flume holds one launch of each unit and of the bolt

#### Scenario: A yes while the resident looks

- **WHEN** a yes is written and starts its run at the moment at which the resident starts one
- **THEN** one of the two makes passes, the other ends with none, and Flume holds one launch of the yes's unit

#### Scenario: A run at work

- **WHEN** a run that a yes started is at work at a look
- **THEN** the resident starts none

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

### Requirement: Work that waits for the person starts no run

Where all that is left of a plan waits for an act on Rollway's store, such as an approval, a retry, a drop or an answer to a proposal, the resident SHALL start no run. Where only a run can judge that, one run SHALL be enough, until the store holds a new event.

#### Scenario: A bolt that lands by hand

- **WHEN** the units of a manual bolt have landed, nobody has approved it, and the resident looks ten times
- **THEN** it starts no process

#### Scenario: A unit that came back

- **WHEN** the one unit that is left came back, and the resident looks ten times
- **THEN** it starts no process

#### Scenario: An approval of an older head

- **WHEN** the approval of a manual bolt names a commit that its branch has left, and the resident looks ten times
- **THEN** it starts one run, which says that the bolt waits for an approval, and no second one until another event is written

### Requirement: The resident starts nothing where a cloud leads or a file does not read

The resident SHALL start no run on a drive whose store of Rollway an account's `host.toml` attaches. While any `host.toml` of the computer does not read, it SHALL start no run on any drive, since that file can be the one that attaches it. Its log SHALL name each such file once while it does not read. A run that is at work SHALL go on.

#### Scenario: A drive that an account attaches

- **WHEN** an account's `host.toml` names a drive with Rollway's store, and a unit there has its turn
- **THEN** the resident starts no process

#### Scenario: A file that does not read

- **WHEN** an account's `host.toml` does not read, and a unit of the computer's own drive has its turn, and then the file is mended
- **THEN** no process is started and the log names the file once, and a run is started within a minute of the mend

### Requirement: A run that ended is started again

A run that died, that ended since Flume was silent, or that stood for ten minutes or more SHALL be started again at the next look, where something is still due. A run that is ended at the limit of its child call SHALL be started again the same way, and lose nothing.

#### Scenario: Flume was silent

- **WHEN** a run ends since Flume gave no answer for 30 minutes, and a unit is still in work
- **THEN** the resident starts a run within a minute of that end

### Requirement: A run that ends soon is tried again later and later

Where a run ends within ten minutes of its start with work left that only the store's events would not settle, the next one SHALL wait 1 minute after that end, and then 2, 4, 8 and at most 10 minutes for each that follows it. A new yes SHALL have the next look start one, and so SHALL a new start of the resident. The resident itself SHALL go on.

#### Scenario: A run that dies at its start

- **WHEN** each run of a drive with a unit whose turn has come dies at once, for an hour
- **THEN** the waits between a run's end and the next start are 1, 2, 4, 8 and then 10 minutes each time, and the resident runs

#### Scenario: A yes while a start waits

- **WHEN** the next start is 9 minutes away and a new yes is written
- **THEN** the next look starts a run, and where that dies too, the wait is 1 minute again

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

### Requirement: The resident ends within its bound and takes its children with it

At SIGTERM, SIGINT or SIGHUP the resident SHALL write one line that says why it ends, end each run that it started, and end within 12 seconds, whatever another tool does. No other tool's answer SHALL be waited for past that. A run that a yes started SHALL go on. A start after it SHALL go on with each plan and need no new yes.

#### Scenario: A sign-out

- **WHEN** the resident gets SIGTERM while its run follows a unit whose agent works, and is started again
- **THEN** it ends within 12 seconds with its line, its run is gone, and the second one's run takes the unit and its bolt to main, with one launch of each

#### Scenario: Killed twice

- **WHEN** the resident is killed with SIGKILL twice within ten minutes, each time while its run is at work, and started again
- **THEN** one run is at work after each start, and Flume holds one launch of each unit

#### Scenario: Timber does not answer

- **WHEN** a look waits for Timber, and the resident is told to stop
- **THEN** it ends within 12 seconds

### Requirement: The resident hears of news at its looks alone

The resident SHALL serve no socket and lead no store, and SHALL hear of a yes or of a change in Flume at its look of each minute alone. So a yes SHALL start its own run as before. The sockets and the events of `rollway-has-a-resident-rollway-host@809eca224870`, its points 2, 4 and 7, are not built.

#### Scenario: A yes beside the resident

- **WHEN** a member approves a unit while the resident runs and no run is at work
- **THEN** the approval starts the run, before the resident's next look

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
