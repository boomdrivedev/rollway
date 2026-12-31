# resident Specification

## Purpose

`rollway host`, the one process of a user on a computer that goes on by itself with the approved work of each drive that no cloud leads: which drives it keeps, when it starts a run and when it starts none, how it waits after a run that ends soon, and how it ends.

## Requirements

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

### Requirement: The resident keeps each drive that the computer lists

The resident SHALL keep each drive that the computer's `host.toml` files list, by Weir's one reading of them, and SHALL read them again each minute. A drive that comes into them SHALL be kept from then on, and one that goes SHALL get no new run. What fails or hangs in one drive SHALL hold back no other.

#### Scenario: A drive that is added

- **WHEN** a second drive with a unit whose turn has come is listed while the resident runs
- **THEN** a run of it is started within a minute, and the first drive's goes on

#### Scenario: A drive that fails

- **WHEN** the store of one of two drives does not open, and the other has a unit whose turn has come
- **THEN** the other's run is started, and the log names the failure once, however many looks find it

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

Where all that is left of a plan waits for an act on Rollway's store, such as an approval, a retry, a drop or an answer to a proposal, the resident SHALL start no run. Where only a run can judge that, one run SHALL be enough, until the store holds a new event or Flume's holds a later launch or end of the plan's work.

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

Where nothing entered a drive's store since the last look, and whether new work may start there is as it was, a look SHALL read the store no more and start no process, unless a start is due then or Flume's store holds a later launch or end of the plan's work. A drive that has no store on this computer SHALL get none.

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

### Requirement: The resident holds and serves each drive's store

The resident SHALL hold Rollway's store open for each drive that the computer's `host.toml` files list and that has a store here, whether or not an account attaches it. It SHALL serve them on `host.sock` in Rollway's state folder, which only processes of its own user reach. Where that socket can't be made, it SHALL end with exit 1, name the path and hold no store. It SHALL make no store.

#### Scenario: Two drives

- **WHEN** the `host.toml` files list a drive with no cloud and one that an account attaches, each with a store here, and the resident runs
- **THEN** a caller on the socket reads the events of both

#### Scenario: A store that comes later

- **WHEN** a listed drive has no store here, a command then writes its first act, and a minute passes
- **THEN** the command made the store, and the resident serves it

#### Scenario: A path that holds a file

- **WHEN** `host.sock` is a file and no socket, and `rollway host` is started
- **THEN** it exits 1 naming the path, the file is as it was, and a command opens the store by itself

### Requirement: A caller reads, follows and commits a store's events

On its socket the resident SHALL answer three calls for a store that it holds: each event after a number, in order; a subscription, which gives each event as it enters the store; and a commit of one event or several as one. It SHALL check each event of a commit as the store's object checks a pushed one, and write all or none. Where a commit names the last event that its caller read, it SHALL write only where that is still the last.

#### Scenario: The three calls

- **WHEN** a caller subscribes to a store after its last event, and another commits an act
- **THEN** the commit is answered with the act's number, the subscriber gets the event with that number, and a call for the events after the number before it gives that event alone

#### Scenario: A commit that does not fit

- **WHEN** a caller commits two events, and the second does not fit its schema
- **THEN** the commit is refused naming the second, and the store holds neither

#### Scenario: A commit after another write

- **WHEN** a caller commits an act and names a last event that another write has followed
- **THEN** the commit is refused, and nothing is written

### Requirement: The resident looks at once at a new event of Rollway's store

At each event that enters a drive's store, one of a command here or one that the cloud brings, the resident SHALL look at that drive at once. Events that enter during a look SHALL bring one look after it. An event SHALL decide nothing but that there is a look.

#### Scenario: An answer in another window

- **WHEN** nothing is due on a drive, and a command writes a retry of a unit that came back
- **THEN** the resident starts the drive's run before the minute is over, with no other event

#### Scenario: Events during a look

- **WHEN** three events enter the store while a look reads it
- **THEN** one look follows, and it reads all three

### Requirement: The resident looks at once at news of Flume

The resident SHALL hold one subscription to Flume's resident. At each change that it tells, the resident SHALL ask that resident for the launches and ends of each drive with no cloud after the last one that it read, first after the position that Rollway's store holds. It SHALL look at once at a drive where one is new. News SHALL decide nothing: a late, repeated or lost one SHALL change no act.

#### Scenario: A unit ends while nothing runs

- **WHEN** a run has ended since Flume was silent, and Flume's store then gains the end of the plan's unit
- **THEN** the resident looks at the drive at once, and the unit is recorded with one launch in Flume

#### Scenario: News that comes twice

- **WHEN** Flume tells two changes, and its store holds no new launch or end
- **THEN** no look is made for them

#### Scenario: News that is lost

- **WHEN** the end of a unit enters Flume's store while the subscription is broken
- **THEN** the look of the next minute finds it

### Requirement: Flume's later news ends what a run had settled

Where a run settled that only a new event of Rollway's store takes the plan further, the resident SHALL start one more run once Flume's store holds a launch or an end, later than that run read, of a launch that the plan names. One of other work in the drive SHALL start none.

#### Scenario: The end of a launch that a member took back

- **WHEN** a run settled, and Flume's store then gains the end of a launch that the plan names
- **THEN** the resident starts one run, and no second one while nothing else comes

#### Scenario: Other work of the drive

- **WHEN** a run settled, and Flume's store then gains ten launches that the plan does not name
- **THEN** the resident starts no run

#### Scenario: The end of a launch while the drive joins a cloud

- **WHEN** a run settled while its drive joins a cloud, with one queued unit left, and Flume's store then gains the end of a launch that the plan names
- **THEN** the resident starts one run, which starts nothing new

### Requirement: A run beside the resident hears of news at once

While the resident serves its drive's store, a run that waits for its next look SHALL look again at an event of Rollway's store or a change that Flume tells, 2 seconds after its last look at the earliest. Without a resident, or where that connection ends, it SHALL look as often as before.

#### Scenario: A unit that ends while a run waits

- **WHEN** a run waits 10 seconds for its next look, and the unit that it follows ends in Flume after 3
- **THEN** the run reads the end at once and starts the next unit

#### Scenario: The resident goes while a run waits

- **WHEN** a run waits for its next look, and the resident is killed
- **THEN** the run goes on and looks within 10 seconds, until the next resident ends it and starts its own

### Requirement: The resident asks another tool only by its socket

The resident SHALL ask Flume and Timber only on the sockets of their residents, and SHALL start no command of theirs. Its runs are commands and ask as each command does. It SHALL ask Timber only as it opens a store that counts by the computer's own ledger, for 5 seconds at most, and else SHALL take the ledger that a command gives it.

#### Scenario: No Timber answers after a restart

- **WHEN** the resident starts, no process answers on Timber's socket, and a unit of a signed yes has its turn
- **THEN** it starts no process of Timber's, it starts the drive's run, and the run counts the yes by the ledger that it read itself

### Requirement: A tool that does not answer holds up nothing else

While Flume or Timber takes a connection and answers nothing, the resident SHALL look at each other drive on time, SHALL answer each ask of a client within its bound for a line, and SHALL end within its bound for a stop. It SHALL say once in its log that a tool does not answer. It SHALL ask Flume again each minute, and Timber at the next opening of a store that counts by the computer's own ledger.

#### Scenario: Flume takes the connection and says nothing

- **WHEN** Flume's resident answers no line for ten minutes, and a command reads a drive's plan and writes an act there
- **THEN** both are answered, each minute's look is made, the log names Flume once, and SIGTERM ends the resident within 12 seconds

#### Scenario: Timber says nothing for one drive

- **WHEN** Timber answers no line while the resident opens one of two drives, and the other has a unit whose turn has come
- **THEN** the other's run is started without that wait

#### Scenario: Timber says nothing at two openings

- **WHEN** Timber takes the connection and answers no line at two openings of a store that holds a signed yes, and a command then hands over Timber's answer
- **THEN** the resident asks at each opening, its log names Timber once, the yes is one that cannot be judged until the command's answer comes, and it counts by that answer

### Requirement: A store is opened again as its attachment changes

At its reading of the `host.toml` files each minute, the resident SHALL open a drive's store again where another file attaches it now, or none does. It SHALL shut the store of a drive that the files no longer list. While a file does not read, it SHALL leave each store as it is.

#### Scenario: A drive that an account attaches while the resident runs

- **WHEN** an account's `host.toml` comes to name a drive with Rollway's store, and a minute passes
- **THEN** the resident holds the store with the cloud as its backend, and starts no run there

#### Scenario: A drive that goes

- **WHEN** a drive goes from the files, and a minute passes
- **THEN** another process can open its store

### Requirement: A yes starts no process of its own

A yes SHALL start no run and no other process that runs work. The resident's look at the event SHALL start the one run of the drive, where none is at work.

#### Scenario: A yes beside the resident

- **WHEN** a member approves a unit while the resident runs and no run is at work
- **THEN** the resident's run is the only one that is started, and Flume holds one launch of the unit

### Requirement: The resident ends for a newer version

Where a client of a version newer than the resident's, and not older than the newest that has run, asks the resident to give way, it SHALL answer that it ends and whether a service keeps it, and then end. It SHALL refuse any other client, with the versions in its words, and run on. The form of this ask and of its answer SHALL stay the same in each later version of the resident's protocol.

#### Scenario: A newer client

- **WHEN** a client of 0.9.0 asks a resident of 0.8.0 to give way
- **THEN** it answers that it ends, its last log line names 0.9.0 as what takes over, and its lock is free

#### Scenario: Clients that are not newer

- **WHEN** clients of 0.7.0, of 0.8.0 and of no version ask a resident of 0.8.0 to give way
- **THEN** each is refused, and the resident runs on by the same process ID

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
