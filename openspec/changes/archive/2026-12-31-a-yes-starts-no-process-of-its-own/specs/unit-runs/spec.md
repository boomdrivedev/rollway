# Spec Delta

## MODIFIED Requirements

### Requirement: A launch names a recipient where flume finds none

A launch that Rollway asks for SHALL name the recipient that `--recipient` gives. Where none is given and flume refuses the launch because it finds nobody to answer it, Rollway SHALL ask again with the recipient `rollway`. The resident's run names the drive as the recipient.

#### Scenario: A plain terminal

- **WHEN** `rollway run` or `rollway ask` launches with no `--recipient`, and flume finds nobody to answer the launch
- **THEN** the launch that flume takes names `rollway`, and nothing is refused

### Requirement: A priority that is not given is said

Where flume refuses the number of a launch, Rollway SHALL say so in one line with flume's words, once for a run, and SHALL ask for the launch without it. Where a run is at work already, the number changes nothing, and `rollway run` SHALL say so.

#### Scenario: A flume that refuses the number

- **WHEN** a run with the priority 5 launches three places, and flume refuses the number each time
- **THEN** each place is launched without it, and the run says so once, in one line with flume's words

### Requirement: A follow goes on until nothing of the plan is left to run

A follow is the run that `rollway host` starts for a drive. It SHALL make a pass, then look at flume's store and Rollway's own again, and make the next pass where either holds something new, until no unit runs, nothing is due and no merge is asked for. It SHALL write no event that a pass does not. It SHALL exit 0 where nothing is left, else exit 1 naming each unit and bolt left, those that came back first, with why and the commands that answer it, and that only a person or a join holds the plan.

#### Scenario: A unit that waits for another

- **WHEN** a follow runs over two queued units, the second waiting for the first, and each lands
- **THEN** it starts the first, then the second once the first has merged, and ends with exit 0

#### Scenario: Stopped and started again

- **WHEN** a follow is stopped after flume took a unit's launch, and is started again
- **THEN** flume holds one launch of the unit, and the second follow ends once it lands

#### Scenario: A second yes while a unit runs

- **WHEN** a follow runs over one unit, whose agent works, and a proposal with a second unit is approved
- **THEN** the follow's next look finds it, and flume is asked once to run the second unit while the first still works

#### Scenario: A follow's own writes

- **WHEN** a pass of a follow records a unit's start, and nothing else moves either store
- **THEN** the follow makes no pass until flume's store or Rollway's holds something new

#### Scenario: Only a join holds back what is left

- **WHEN** a follow ends on a drive that is joining a cloud, and all that is left is queued units that wait for the join
- **THEN** it exits 1 and names the join and the units, and does not say that only a person can take the plan further

### Requirement: A refused drop says what became of the ask

Where a bolt's drop is refused after the ask for its merge was taken back, the refusal SHALL say what holds: that the ask is gone, and that the resident asks again once the merge is due, or where none runs `rollway host`; that the merge was asked for again since; or that the bolt has landed. A refused drop SHALL ask for no merge itself. Where it is not known whether the ask was taken back, the refusal SHALL say so, with the command that drops the bolt and the one that keeps it.

#### Scenario: A plan that changes while the ask is taken back

- **WHEN** a unit joins a bolt after its drop had the ask for its merge canceled, and before the drop is written, once while the resident runs and once with none
- **THEN** nothing is dropped, and the refusal says that the ask was taken back, first with `rollway run --follow` to see the work and then with `rollway host` to start it, and a run asks for the merge by the next number once the unit has landed

#### Scenario: A merge that lands as the plan changes

- **WHEN** a unit joins a bolt while its drop takes the ask back, and flume says that the merge came before the cancel
- **THEN** nothing is dropped, and the refusal says that the bolt has landed

### Requirement: In a terminal the last line says what an agent does now

Where a window shows a follow's text in a terminal with color, its last line SHALL be the look's live line: how many agents work and for how long the longest, how many ask, the person or an agent, and how many are held, with the note `Ctrl-C stops watching, the work goes on`. Where one agent alone works and waits for something it started, it SHALL say so, with since when and what. Records SHALL stand above it, and it SHALL be gone at the end. Elsewhere, and with `--json`, there SHALL be none.

#### Scenario: An agent at work

- **WHEN** 2 minutes and 10 seconds have passed since the one agent at work began, in a terminal
- **THEN** the live line's words are `1 at work for 2 min`

#### Scenario: An agent that waits for its checks

- **WHEN** flume's status gives the one agent at work as waiting, with its own task `run the suite` running since 4 minutes and 35 seconds
- **THEN** the live line's words are `1 waits for what it started 4 min ago: run the suite`

#### Scenario: Several agents

- **WHEN** three agents are at work at once, the first for 13 minutes, one unit asks the person and one is on hold
- **THEN** the live line's words are `3 at work for 13 min, 1 asks you, 1 held`

#### Scenario: A pipe

- **WHEN** the same run is followed with no terminal
- **THEN** it prints each record, no line that counts and no control sequence

### Requirement: Nothing new starts while a drive joins a cloud

While a drive joins a cloud, a pass SHALL write no start of a unit or of a bolt and ask flume for no launch but one whose start the plan holds. It SHALL ask whether new work may start at its beginning and again right before each start. Where that is not known, it SHALL start nothing new either, and SHALL say why. `rollway run` and the resident's run SHALL each keep this.

#### Scenario: A pass over new work

- **WHEN** `rollway run` makes a pass on a drive that is joining a cloud, with a queued unit in a bolt that never started and one in no bolt
- **THEN** no start is written, flume is asked for no launch, and the pass names each unit with the join that it waits for

#### Scenario: A join that begins during a pass

- **WHEN** two units have their turn, and the drive begins to join a cloud once the first was launched
- **THEN** the second is not started, and the pass says that it waits for the join

#### Scenario: An answer that does not come

- **WHEN** it is not known whether the drive is joining a cloud, and one unit is at work and another is queued
- **THEN** the first goes on, the second is not started, and the pass says why
