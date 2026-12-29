# background-runs Specification

## Purpose
How the work of a plan goes on after a yes on a drive with no cloud, with no window that has to stay open: what starts it, the one run of a drive at a time, what a window that watches it shows, and what a second yes, a closed window, a death and a sleep do.

## Requirements

### Requirement: A yes starts the work in the background

On a drive with no cloud, an approval of a proposal or of a bolt that leaves work in the plan SHALL start `rollway run --follow` in the background once the approval is written. The run SHALL have a session of its own and no terminal, and SHALL go on after the command that started it. It SHALL end by itself once nothing of the plan is left to run. No other answer SHALL start one. Where the run cannot start, the approval SHALL stand, and the answer SHALL say why and give `rollway run --follow`.

#### Scenario: A proposal approved

- **WHEN** a member approves the last open part of a proposal with a unit that waits for nothing
- **THEN** one run is started for that yes, after the answer's event is written

#### Scenario: Answers that start nothing

- **WHEN** a member sends a part back, drops one, or approves one of two parts
- **THEN** no run is started

#### Scenario: The command that started it ends

- **WHEN** the program that started a run ends right after, with its process group
- **THEN** the run is in another session, and goes on until the unit and its bolt have landed, and then ends

#### Scenario: A run that does not start

- **WHEN** the run's program does not start after a yes is written
- **THEN** the answer exits 0, says why nothing started, and ends with `Start it: rollway run --follow`

### Requirement: A run belongs to its drive and not to the window that started it

A run that a yes starts SHALL take no variable that names the window of the yes: none of flume's (`FLUME_*`), and none of a terminal multiplexer's session or pane (`HERDR_*`, `REX_*`, `ZELLIJ*`, `TMUX`, `TMUX_PANE`). Each launch that it asks for SHALL name the drive as the recipient of the place's ends, so that a question of an agent goes to no pane, and `rollway plan` gives it.

#### Scenario: A yes in an agent's window

- **WHEN** a yes is given in a session with `FLUME_PLACE`, `FLUME_RECIPIENT` and `HERDR_PANE_ID` set, on the drive `local`
- **THEN** flume gets none of the three from the run, and each launch has `--recipient local`

### Requirement: One run of a drive makes passes at a time

Whatever makes passes over a drive SHALL hold the drive's one lock, which the system frees when its process ends in whatever way. A `rollway run` that finds the lock held SHALL say that a run is at work, SHALL ask flume nothing and write nothing, and SHALL exit 0. A `rollway run --follow` that finds it held SHALL only watch that run.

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

Where `rollway approve` prints text to a terminal and has started a run, it SHALL go on with the run's lines from its own yes on, until the run ends or the person stops watching, and SHALL exit 0 whatever the run ends with. With `--json`, or with no terminal, it SHALL answer and return once a run has read the yes.

#### Scenario: An approval in a terminal

- **WHEN** a member approves a proposal of one unit in a terminal
- **THEN** the window prints the answer, then the unit's lines up to its landing, and exits 0

#### Scenario: An approval into a pipe

- **WHEN** the same is approved with `--json`, and then with no terminal
- **THEN** each answers and returns while the run is at work, and gives `rollway run --follow`

### Requirement: An approval with no window says where no run has read it

Where no run has read the yes within 30 seconds, an approval with `--json`, or with no terminal, SHALL say that none has said yet that it read it, never that nothing started, give that in the JSON's `not_begun`, and exit 0. It SHALL then give `rollway run --follow` after `See it:` where a run is at work, and else after `Start it:`.

#### Scenario: A run that has not read the yes

- **WHEN** a member approves a proposal of one unit with no terminal, and no run reads the yes within 30 seconds, once with no run at work and once beside one
- **THEN** each answer says that no run has said yet that it read it, and the first ends with `Start it: rollway run --follow` and the second with `See it: rollway run --follow`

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

A yes that is written while anything holds the drive's lock SHALL be taken up by the run that holds it, or by a run that begins once the lock is free. Where nothing holds the lock, the run started for the yes SHALL take it and make its pass, whatever the drive's file says; one that finds nothing to do ends by itself. Only the run at work SHALL make another run needless, once it has read the yes in the store that holds it now.

#### Scenario: A yes as the run ends

- **WHEN** a yes is written after the last pass of a run and before that run frees the lock
- **THEN** the run started for the yes takes the lock and starts the yes's unit

#### Scenario: A yes that the run has read

- **WHEN** a yes is written while a run is at work, and the run reads it at its next look
- **THEN** the run started for the yes ends with no pass of its own, and flume holds one launch of the yes's unit

#### Scenario: A yes beside a single pass

- **WHEN** a yes is written while `rollway run` makes its pass
- **THEN** a run begins once that pass has ended, and starts the yes's unit

### Requirement: A drive begun anew takes a yes like any other

A drive's data can be begun anew, and its yeses then count from the start again. So each read that a run writes to the drive's file SHALL name the store too, and a window and a run SHALL take no read of another store for one of the yes.

#### Scenario: A yes of a drive begun anew

- **WHEN** a run has read a yes and ended, the drive's store is begun anew, and a member approves a unit in a terminal with a yes of a lower number
- **THEN** the run started for the yes starts the unit, and the window prints that unit's lines alone, up to its landing

#### Scenario: A drive begun anew under a run

- **WHEN** a drive's store is begun anew while a run is at work, and a yes is then written
- **THEN** that run reads the new store at its next look and starts the yes's unit, and the run started for the yes ends with no pass of its own

### Requirement: A run that dies loses nothing

Where a run ends with no last value, a window that watches it SHALL say that the run ended before its work was done, SHALL give `rollway run --follow`, and that command SHALL exit 1. Each command that reads the drive SHALL then say since when nothing runs, by the moment at which the run last looked at its work. A run started after it, by a person or by the computer's service manager, SHALL go on from Rollway's position in flume's store, and SHALL ask for no launch that flume holds.

#### Scenario: A run that is killed

- **WHEN** a run is killed while a unit's agent works, and `rollway run --follow` is started
- **THEN** the lock is free, the second run goes on until the unit and its bolt have landed, and flume holds one launch of each

#### Scenario: A window whose run is killed

- **WHEN** a run is killed while `rollway run --follow` watches it
- **THEN** the window says that the run ended before its work was done, gives the command, and exits 1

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
