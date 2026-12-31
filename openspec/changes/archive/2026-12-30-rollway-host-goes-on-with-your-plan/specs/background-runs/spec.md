# Spec Delta

## MODIFIED Requirements

### Requirement: A yes starts the work in the background

On a drive with no cloud, an approval of a proposal or of a bolt that leaves work in the plan SHALL start `rollway run --follow` in the background once the approval is written. The run SHALL have a session of its own and no terminal, and SHALL go on after the command that started it. It SHALL end by itself once nothing of the plan is left to run. No other answer SHALL start one. Where the run cannot start, the approval SHALL stand, and the answer SHALL say why and what starts it.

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

#### Scenario: A run that does not start while the resident runs

- **WHEN** the run's program does not start after a yes is written while `rollway host` runs
- **THEN** the answer exits 0, says why nothing started and `Rollway starts it by itself within a minute.`, and ends with `See it: rollway run --follow`

### Requirement: An approval with no window says where no run has read it

Where no run has read the yes within 30 seconds, an approval with `--json`, or with no terminal, SHALL say that none has said yet that it read it, never that nothing started, give that in the JSON's `not_begun`, and exit 0. It SHALL then give `rollway run --follow` after `See it:` where a run is at work or the resident runs, and else after `Start it:`.

#### Scenario: A run that has not read the yes

- **WHEN** a member approves a proposal of one unit with no terminal, and no run reads the yes within 30 seconds, once with no run at work and once beside one
- **THEN** each answer says that no run has said yet that it read it, and the first ends with `Start it: rollway run --follow` and the second with `See it: rollway run --follow`

#### Scenario: A yes that no run has read while the resident runs

- **WHEN** the same is approved while `rollway host` runs and no run is at work
- **THEN** the answer says that no run has said yet that it read it, and ends with `See it: rollway run --follow`

### Requirement: A run that dies loses nothing

Where a run ends with no last value, a window that watches it SHALL say that the run ended before its work was done, SHALL give `rollway run --follow`, and that command SHALL exit 1. Each read of the drive SHALL then say since when nothing runs, by the run's last look, where no resident runs. A run started after it, by a person or by the resident, SHALL go on from Rollway's position in flume's store, and SHALL ask for no launch that flume holds.

#### Scenario: A run that is killed

- **WHEN** a run is killed while a unit's agent works, and `rollway run --follow` is started
- **THEN** the lock is free, the second run goes on until the unit and its bolt have landed, and flume holds one launch of each

#### Scenario: A window whose run is killed

- **WHEN** a run is killed while `rollway run --follow` watches it
- **THEN** the window says that the run ended before its work was done, gives the command, and exits 1

#### Scenario: A window whose run is killed while the resident runs

- **WHEN** a run is killed while `rollway run --follow` watches it and `rollway host` runs
- **THEN** the window says that the run ended before its work was done and that Rollway goes on with it by itself within a minute, gives `rollway run --follow` after `See it:`, and exits 1

## ADDED Requirements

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

Where a run ends by itself and nothing that is left can go on before Rollway's store holds a new event, the run's file SHALL say so, with how far the run had read the store. A unit or a bolt that waits for an answer of flume or of Boom SHALL not count as such. No window SHALL print it, as text or with `--json`.

#### Scenario: A bolt that waits for an approval

- **WHEN** a run ends with a manual bolt that waits for its approval as all that is left, and a window with `--json` watches it
- **THEN** the file says that the store alone takes the plan further, and the window's last object is what a follow prints

#### Scenario: A launch that flume refuses to answer

- **WHEN** a run ends with a unit for which flume holds no launch
- **THEN** the file does not say so
