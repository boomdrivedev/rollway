# background-runs Specification

## Purpose
How the work of a plan goes on after a yes on a drive with no cloud, with no window that has to stay open: what starts it, the one run of a drive at a time, what a window that watches it shows, and what a second yes, a closed window, a death and a sleep do.

## Requirements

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

### Requirement: A window prints the run's lines

A run SHALL write each of its records, and its last value, as one JSON object on a line into a file of the drive in Rollway's state folder: the JSON of `--json`, and in one field, `shown`, what its text gives besides. A window that watches SHALL print them from there: as text the lines of a follow, and with `--json` the objects without `shown`. It SHALL pass over as text a line that it does not know. `rollway run --follow` SHALL end as the run ends, with its last words and its exit.

#### Scenario: The same lines

- **WHEN** a unit runs to its landing under a run, with a window that watches as text and one with `--json`
- **THEN** the first prints the text and the second the objects that a follow of the same steps prints, and both exit 0

#### Scenario: A run that leaves work

- **WHEN** the run that a `rollway run --follow` watches ends with a manual bolt that waits for its approval
- **THEN** the window gives the run's last words, which name the bolt and its command, and exits 1

#### Scenario: A line of another version

- **WHEN** the file holds a record whose `change` this Rollway does not know, and then a landing with no `shown`
- **THEN** the window as text prints the landing alone, by the unit's name, and with `--json` both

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

### Requirement: An approval that no run has read counts no start

As a run can have started the work before it says that it read the yes, the JSON of an approval that no run has read in time SHALL give `starts` as null, never as 0. It SHALL still give in `from_before` the units approved before that can have started (`a-figure-a-tool-cannot-measure-is-absent-with-its-reason`).

#### Scenario: The count of a yes that no run has read

- **WHEN** a member approves a proposal of one unit with no terminal, and no run reads the yes within 30 seconds
- **THEN** the JSON gives `starts` as null, and `not_begun` says that no run has said yet that it read the approval

### Requirement: The end of a window ends the watching alone

A window that watches SHALL end nothing but itself, on Ctrl-C or in any other way. In a terminal with color its live line SHALL say what that of a follow says, where an agent works, with the note `Ctrl-C stops watching, the work goes on` at the right edge, which the look leaves out where it does not fit. After Ctrl-C it SHALL say that the work goes on, give `rollway run --follow`, and exit 0.

#### Scenario: Ctrl-C

- **WHEN** a person presses Ctrl-C in a window that watches while an agent works
- **THEN** the window says that the work goes on, gives `rollway run --follow` and exits 0, and the run holds the lock and goes on until the unit lands

#### Scenario: The last line

- **WHEN** one agent has been at work at `code` for 2 minutes and 10 seconds in a window that watches, in a terminal
- **THEN** the live line's words are `1 at work for 2 min`, and its note is `Ctrl-C stops watching, the work goes on`

### Requirement: A later window shows the work from the last yes on

`rollway run --follow` that watches SHALL print the run's lines from the last yes on that the run has read, and then each new one.

#### Scenario: A window opened later

- **WHEN** a unit has landed under a run, a second yes brings another unit, whose agent begins, and `rollway run --follow` is then started
- **THEN** it prints the second unit's start and its agent's, and not the first unit's landing

#### Scenario: A run started again

- **WHEN** a run is killed after a unit's start, the run is started again with no new yes, and a window then watches
- **THEN** it prints the unit's start and what the second run said since

### Requirement: A run that ends looks for a new yes until its last value

A run with nothing left to run that still waits for the end of a planning run's place SHALL look for a new yes at least every 10 seconds, and once more before its last value.

#### Scenario: A yes while the run waits for a place's end

- **WHEN** nothing of the plan is left to run, flume takes minutes to end the place of an answered planning run, and a yes is written meanwhile
- **THEN** the run at work reads the yes within 10 seconds and starts its unit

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

### Requirement: A run goes on after the computer slept

A run SHALL go on after the computer slept as after any wait, and SHALL count no time asleep as time in which flume gave no answer.

#### Scenario: Eight hours between two looks

- **WHEN** the time of day is 8 hours later at a run's next look, and flume gives no answer in time to that look and answers the next
- **THEN** the run does not end for flume's silence, and goes on until the unit lands, launched once

### Requirement: A drive with the cloud starts nothing on the host

On a drive whose store of Rollway an account's `host.toml` attaches to the cloud, an approval SHALL start no run and SHALL watch none. Its answer SHALL say that the cloud starts the units.

#### Scenario: An approval on a drive with the cloud

- **WHEN** a member approves a proposal of one unit on a drive that an account's `host.toml` attaches
- **THEN** no run is started, the answer ends with `The cloud starts 1 unit.`, and the command returns

### Requirement: The lines after a pause say how long nothing ran

Where approved work was left with no run and the resident starts one, the run's lines SHALL begin with one that says since when nothing ran on the drive, with the day where that is not today, and with how many units and bolts Rollway went on by itself. With `--json` it SHALL be a record whose `change` is `went_on`, with the moment as `since_at`. A run that begins for a yes that no run has read SHALL write none.

#### Scenario: A window opened after a restart

- **WHEN** the last run was at work at 3:51 PM with 2 units left, the resident starts a run, and `rollway run --follow` is then started
- **THEN** it prints `Nothing ran on this drive since 3:51 PM. Rollway went on with 2 units by itself.` before what that run says

#### Scenario: A new yes

- **WHEN** nothing ran since yesterday, a yes is written, and the resident's run is the first to read it
- **THEN** its lines hold no such line

### Requirement: A run that ends as the last one did adds no line

A run that the resident starts, and that ends within 30 seconds with the same last value as the last run in the file, with no agent at work and no new yes, SHALL leave the file of the lines as it was. In any other case it SHALL write each of its lines, in their order.

#### Scenario: The same end at each start

- **WHEN** ten runs that the resident started one after the other each end at once with the same words
- **THEN** the file holds the lines of one of them

#### Scenario: Another end

- **WHEN** the eleventh ends with other words
- **THEN** the file holds its lines after those of the first

### Requirement: A run's end says whether the store alone takes the plan further

Where a run ends by itself and nothing that is left can go on before Rollway's store holds a new event, the run's file SHALL say so, with how far the run had read that store and Flume's, and whether new work was held back then. Such an end SHALL count only while that is as it was, and Flume's store holds no later launch or end of the plan's work. A unit or a bolt that waits for an answer of flume or of Boom SHALL not count as such. No window SHALL print it, as text or with `--json`.

#### Scenario: A bolt that waits for an approval

- **WHEN** a run ends with a manual bolt that waits for its approval as all that is left, and a window with `--json` watches it
- **THEN** the file says that the store alone takes the plan further, and the window's last object is what a follow prints

#### Scenario: A launch that flume refuses to answer

- **WHEN** a run ends with a unit for which flume holds no launch
- **THEN** the file does not say so

#### Scenario: A run that ended during a join

- **WHEN** a run ends with one unit left, which waits for the drive's join to a cloud, and the join is then given up
- **THEN** the file says that new work was held back, and the resident's next look starts a run

#### Scenario: A launch that ends after the run

- **WHEN** a run ends so, and Flume's store then gains the end of a launch that the plan names
- **THEN** the resident's next look starts one run, and that run's file gives the number of that end as how far it read Flume's store

#### Scenario: A file of an earlier Rollway

- **WHEN** the last value of a drive's file says that the store alone takes the plan further, and gives no number of Flume's store
- **THEN** it reads as an end of a run that had read nothing of Flume's store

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
