# Spec Delta

## ADDED Requirements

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

- **WHEN** a run that a person started waits for its next look, and the resident ends
- **THEN** the run goes on and looks within 10 seconds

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

### Requirement: A yes still starts its own run

A yes SHALL start its own run beside the resident's look. Whichever run takes the drive's lock SHALL make the passes, and the other SHALL make none.

#### Scenario: A yes beside the resident

- **WHEN** a member approves a unit while the resident runs and no run is at work
- **THEN** one run makes passes, and Flume holds one launch of the unit

## MODIFIED Requirements

### Requirement: The resident starts the run of a drive that has something due

At its start, at news and once each minute, where something is due on a drive and nothing holds the drive's lock, the resident SHALL start `rollway run --follow` for it as its child. The run SHALL take the lock, write its lines to the drive's file, and name the drive as the recipient of each place. A run that finds the lock held SHALL end at once with exit 0 and make no pass.

#### Scenario: A run that was killed

- **WHEN** a unit has landed, the next one has its turn, the run is killed, and the resident looks
- **THEN** one run is started, the plan is taken to its end, and Flume holds one launch of each unit and of the bolt

#### Scenario: A yes while the resident looks

- **WHEN** a yes is written and starts its run at the moment at which the resident starts one
- **THEN** one of the two makes passes, the other ends with none, and Flume holds one launch of the yes's unit

#### Scenario: A run at work

- **WHEN** a run that a yes started is at work at a look
- **THEN** the resident starts none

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

## REMOVED Requirements

### Requirement: The resident hears of news at its looks alone

**Reason**: The resident now leads the stores, serves them on its socket and looks at each new event of Rollway's and Flume's stores.

**Migration**: `The resident holds and serves each drive's store`, `The resident looks at once at a new event of Rollway's store` and `The resident looks at once at news of Flume` say what holds instead, and `A yes still starts its own run` keeps what it said of a yes.
