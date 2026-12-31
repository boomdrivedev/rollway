# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A yes starts the work in the background`
- TO: `### Requirement: The resident starts the work of a yes`

- FROM: `### Requirement: A run belongs to its drive and not to the window that started it`
- TO: `### Requirement: A run belongs to its drive and to no window`

- FROM: `### Requirement: An approval with no window says where no run has read it`
- TO: `### Requirement: An approval says where no run has read it`

## MODIFIED Requirements

### Requirement: The resident starts the work of a yes

On a drive with no cloud, an answer that leaves something due SHALL write its event and start no run: `rollway host` SHALL hear of the event as it enters the store, and start the drive's run. The run SHALL go on after the command that wrote the yes, and SHALL end by itself once nothing of the plan is left to run. Where no resident answers and the command can start none, the yes SHALL stand, and the answer SHALL say that nothing started and end with `Start it: rollway host`.

#### Scenario: A proposal approved

- **WHEN** a member approves the last open part of a proposal with a unit that waits for nothing, while `rollway host` runs
- **THEN** the command starts no process of a run, and the resident starts one run after the answer's event is written

#### Scenario: Answers that start nothing

- **WHEN** a member sends a part back, drops one, or approves one of two parts
- **THEN** no run is started

#### Scenario: The command that started it ends

- **WHEN** the command that wrote a yes ends right after, with its process group
- **THEN** the run is a child of the resident, goes on until the unit and its bolt have landed, and then ends

#### Scenario: A run that does not start

- **WHEN** a yes is written, no resident answers and none can be started
- **THEN** the answer exits 0, says `Nothing started: no rollway host runs.` and ends with `Start it: rollway host`, the JSON gives `starts` as 0, why in `not_begun` and `rollway host` in `next`, and the plan holds the unit queued with its signed yes

#### Scenario: A run that does not start while the resident runs

- **WHEN** a yes is written while `rollway host` runs, and a `host.toml` of the computer does not read
- **THEN** the answer exits 0, says that no run has said yet that it read it and which file holds the start back, and ends with `See it: rollway run --follow`

#### Scenario: A yes that brings nothing due

- **WHEN** a member approves a proposal whose one unit waits for a unit that came back
- **THEN** no run is started and none is waited for, and the answer says `No unit starts yet.` and returns

### Requirement: A run belongs to its drive and to no window

The drive's run SHALL take no variable that names a window: none of flume's (`FLUME_*`), and none of a terminal multiplexer's session or pane (`HERDR_*`, `REX_*`, `ZELLIJ*`, `TMUX`, `TMUX_PANE`), also where the resident that starts it was started in one. Each launch that it asks for SHALL name the drive as the recipient of the place's ends, so that a question of an agent goes to no pane, and `rollway plan` gives it.

#### Scenario: A yes in an agent's window

- **WHEN** a resident with `FLUME_PLACE`, `FLUME_RECIPIENT` and `HERDR_PANE_ID` set starts the run of a yes on the drive `local`
- **THEN** flume gets none of the three from the run, and each launch has `--recipient local`

### Requirement: One run of a drive makes passes at a time

Whatever makes passes over a drive, the resident's run or a single `rollway run`, SHALL hold the drive's one lock, which the system frees when its process ends in whatever way. A `rollway run` that finds the lock held SHALL say that a run is at work, SHALL ask flume nothing and write nothing, and SHALL exit 0. A `rollway run --follow` SHALL never take the lock.

#### Scenario: A single pass beside a run

- **WHEN** `rollway run` is started while a run of the drive is at work
- **THEN** it says that a run is at work and gives `rollway run --follow`, flume is asked nothing, and the store gains no event

#### Scenario: A second follow

- **WHEN** `rollway run --follow` is started twice while a run is at work
- **THEN** each prints the run's lines, and flume gets no call but the run's

#### Scenario: Another drive

- **WHEN** a run of one drive is at work, and `rollway run` is started on another
- **THEN** the second makes its pass

### Requirement: After a yes the same window shows the work

Where `rollway approve` prints text to a terminal and its yes leaves something due while the resident runs, it SHALL go on with the lines of the resident's run from its own yes on, until that run ends or the person stops watching, and SHALL exit 0 whatever the run ends with. With `--json`, or with no terminal, it SHALL answer and return once a run has read the yes.

#### Scenario: An approval in a terminal

- **WHEN** a member approves a proposal of one unit in a terminal
- **THEN** the window prints the answer, then the unit's lines up to its landing, and exits 0

#### Scenario: An approval into a pipe

- **WHEN** the same is approved with `--json`, and then with no terminal
- **THEN** each answers and returns while the run is at work, and gives `rollway run --follow`

#### Scenario: A window that is closed

- **WHEN** the window of an approval is killed with its process group while an agent works
- **THEN** the resident and its run go on, and the unit lands with one launch

### Requirement: An approval says where no run has read it

Where no run has read the yes within 30 seconds of it, whatever holds the drive's lock meanwhile, an approval SHALL say, in a window too, that none has said yet that it read it, never that nothing started, and why the resident starts none where it says so. It SHALL give the first in the JSON's `not_begun`, and exit 0. It SHALL then give `rollway run --follow` after `See it:` where a run is at work or the resident runs, and else `rollway host` after `Start it:`.

#### Scenario: A run that has not read the yes

- **WHEN** a member approves a proposal of one unit with no terminal, and no run reads the yes within 30 seconds, once where the resident ended meanwhile and once beside a run
- **THEN** each answer says that no run has said yet that it read it, and the first ends with `Start it: rollway host` and the second with `See it: rollway run --follow`

#### Scenario: A yes that no run has read while the resident runs

- **WHEN** the same is approved while `rollway host` runs and no run is at work
- **THEN** the answer says that no run has said yet that it read it, and ends with `See it: rollway run --follow`

#### Scenario: A window whose yes no run has read

- **WHEN** the same is approved in a terminal while `rollway host` runs, and no run begins within 30 seconds
- **THEN** the window says that no run has said yet that it read it, gives `See it: rollway run --follow`, and exits 0

#### Scenario: A window beside a held lock

- **WHEN** the same is approved in a terminal while something holds the drive's lock for a minute, once where no run reads the yes meanwhile and once where the run that holds the lock reads it after 20 seconds
- **THEN** the first window says after 30 seconds that no run has said yet that it read it, gives `See it: rollway run --follow` and exits 0, and the second prints that run's lines until the run ends

### Requirement: No yes is lost to a run that ends

A yes that is written while anything holds the drive's lock SHALL be taken up by the run that holds it, or by a run that the resident starts within 5 seconds of the moment at which the lock is free. Where nothing holds the lock, the resident's run SHALL take it and make its pass, whatever the drive's file says. Only a run at work that has read the yes, in the store that holds it now, SHALL make another needless.

#### Scenario: A yes as the run ends

- **WHEN** a yes is written after the last look of the resident's run at the store and before that run frees the lock
- **THEN** the resident starts one more run within 5 seconds of that run's end, which starts the yes's unit

#### Scenario: A yes that the run has read

- **WHEN** a yes is written while a run is at work, and the run reads it at its next look
- **THEN** no other run is started, and flume holds one launch of the yes's unit

#### Scenario: A yes beside a single pass

- **WHEN** a yes is written while `rollway run` makes its pass
- **THEN** the resident starts a run within 5 seconds of that pass's end, which starts the yes's unit

### Requirement: A drive begun anew takes a yes like any other

A drive's data can be begun anew, and its yeses then count from the start again. So each read that a run writes to the drive's file SHALL name the store too, and a window and a run SHALL take no read of another store for one of the yes.

#### Scenario: A yes of a drive begun anew

- **WHEN** a run has read a yes and ended, the drive's store is begun anew, and a member approves a unit in a terminal with a yes of a lower number
- **THEN** the resident's run starts the unit, and the window prints that unit's lines alone, up to its landing

#### Scenario: A drive begun anew under a run

- **WHEN** a drive's store is begun anew while a run is at work, and a yes is then written
- **THEN** that run reads the new store at its next look and starts the yes's unit, and no other run makes a pass

### Requirement: A run that dies loses nothing

Where a run ends with no last value, a window that watches it SHALL say that the run ended before its work was done, and `rollway run --follow` SHALL exit 1. It SHALL give `rollway run --follow` where the resident runs, and else `rollway host`. Each read of the drive SHALL then say since when nothing runs, by the run's last look, where no resident runs. The resident's next run SHALL go on from Rollway's position in flume's store, and SHALL ask for no launch that flume holds.

#### Scenario: A run that is killed

- **WHEN** a run is killed while a unit's agent works, and the resident starts the next
- **THEN** the lock is free, the second run goes on until the unit and its bolt have landed, and flume holds one launch of each

#### Scenario: A window whose run is killed

- **WHEN** a run is killed while `rollway run --follow` watches it, and no resident runs
- **THEN** the window says that the run ended before its work was done, gives `rollway host`, and exits 1

#### Scenario: A window whose run is killed while the resident runs

- **WHEN** a run is killed while `rollway run --follow` watches it and `rollway host` runs
- **THEN** the window says that the run ended before its work was done and that Rollway goes on with it by itself within a minute, gives `rollway run --follow` after `See it:`, and exits 1

## ADDED Requirements

### Requirement: A person's follow only shows the work

`rollway run --follow` SHALL make no pass, start no run and no resident, ask flume nothing and write nothing. Where a run is at work, it SHALL print that run's lines. Where none is, and something is due while the resident runs, it SHALL wait for the resident's run and then print its lines. It SHALL give up once nothing has held the drive's lock for 30 seconds.

#### Scenario: A follow before the run begins

- **WHEN** `rollway run --follow` is started while the resident runs and a unit has its turn, a moment before the resident's run begins
- **THEN** it prints that run's lines and ends as it does, and flume gets no call but the run's

#### Scenario: A follow beside a single pass

- **WHEN** `rollway run --follow` is started while `rollway run` makes a pass of a minute, and work is left after it
- **THEN** it waits, takes no lock, and then prints the lines of the resident's run

#### Scenario: A follow that is stopped

- **WHEN** a person presses Ctrl-C in `rollway run --follow` while an agent works
- **THEN** it says that the work goes on and exits 0, and the resident and its run go on by the same process IDs

### Requirement: A person's follow says why nothing runs

Where no run is at work and none is to come, `rollway run --follow` SHALL say why and end: with exit 0 where nothing is left to run, else with exit 1. It SHALL give the last run's words where the store stands as that run left it; that what is left waits for the person, with `rollway plan`; the drive's join to a cloud; why the resident starts no run, and when the next try is; or, where work is due and no resident answers, since when nothing runs, with `Start it: rollway host`.

#### Scenario: Nothing left

- **WHEN** `rollway run --follow` is started on a plan whose work has landed, with a resident and without one
- **THEN** it says that nothing of the plan is left to run, and exits 0

#### Scenario: A bolt that waits for its approval

- **WHEN** the last run ended with a manual bolt that waits for its approval, and nothing was written since
- **THEN** it gives that run's words, which name the bolt and its command, and exits 1

#### Scenario: A unit that came back and no run since

- **WHEN** the store gained an event since the last run, nothing is due, and a unit that came back is left
- **THEN** it says that what is left waits for the person, gives `rollway plan`, and exits 1

#### Scenario: A join

- **WHEN** a queued unit waits for the drive's join to a cloud alone, and no run has ended since its yes
- **THEN** it says that the drive is joining a cloud, since when, and that nothing new starts, and exits 1

#### Scenario: Runs that end soon

- **WHEN** each run dies at once, the resident waits for its next start, and `rollway run --follow` is started
- **THEN** it says since when, why and when the next try is, and exits 1 at once

#### Scenario: No resident

- **WHEN** a unit has its turn, no resident runs, and `rollway run --follow` is started
- **THEN** it starts none, says that nothing runs and that 1 unit waits, gives `Start it: rollway host`, and exits 1

### Requirement: A person's follow says that it launches nothing

Given `--recipient` or `--priority`, `rollway run --follow` SHALL say once, in one line, which of them changes nothing, since it only shows the work, whose places have the drive as their recipient and no priority. It SHALL then go on. `rollway run` without `--follow` SHALL take both.

#### Scenario: A follow with a priority

- **WHEN** `rollway run --follow --priority 5` is started beside a run
- **THEN** it says once that the priority 5 is not given and why, and then prints the run's lines
