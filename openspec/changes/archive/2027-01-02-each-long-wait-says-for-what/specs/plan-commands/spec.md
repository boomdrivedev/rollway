# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A bolt of which flume is slow says that it is on its way`
- TO: `### Requirement: A bolt of which flume is slow reads as not known`

## MODIFIED Requirements

### Requirement: The plan says first how much is done, at work and to come

The text of `rollway plan` SHALL begin with `Your plan` and, at the right edge, how many units are done, at work, waiting, not known, to come and came back, each 0 left out. A merged unit is done, a queued one to come, and a started one at work, or waiting or not known where `work-waits` says so. A dropped unit SHALL count nowhere. With no unit started, back or to come, no ended bolt still to land and nothing that waits for the person, it SHALL say that nothing is left to do.

#### Scenario: The counts

- **WHEN** a plan with four merged units, two started whose agents work, six queued and one dropped is printed
- **THEN** its first line is `Your plan` with `4 done, 2 at work, 6 to come` at the right edge

#### Scenario: A plan with no work left

- **WHEN** a plan whose units have all merged, with no proposal that waits, is printed
- **THEN** its first line gives how many are done and no other number, and it says that nothing is left to do

#### Scenario: Started units that are not at work

- **WHEN** a plan has one unit at work, one that waits for a seat and one of which Flume gives no answer, all started
- **THEN** its first line gives `1 at work, 1 waiting, 1 not known`

### Requirement: A slow flume makes nothing of the plan read as lost

`rollway plan` SHALL ask for a unit's place by its one line first, and for its whole status only where the place can wait for a person. Where flume gives no answer in time, the text SHALL say once, below its first line, `Flume is slow to answer; the work goes on`, and the JSON SHALL give this as `slow`. The plan SHALL give nothing of it as not recorded. Where a one line got no answer, it SHALL ask flume for no other unit.

#### Scenario: A slow flume

- **WHEN** flume gives no answer in time for the first of two started units
- **THEN** the plan says once that flume is slow, gives both as `not known` where no run recorded a wait of either, and neither as not recorded, and flume is not asked for the second

#### Scenario: A question whose words come late

- **WHEN** flume gives the line of a unit that waits on an answer, and not its whole status in time
- **THEN** the plan says once that flume is slow, its text says that an agent asks a question, with `rollway show` and the unit's name, and the unit's `asks` holds the `flume status` that shows the question

### Requirement: A slow flume leaves what was last known

Where flume does not say in time how a place stands, `rollway plan` and `rollway show` SHALL give the wait or the hold that the drive's run last recorded of it, with `known since` and the time and day (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`), also of a bolt's merge and its fixes. Its JSON SHALL give that time as `known_since_at`, and a `flume status` or null as its `command`, never one that answers it. With no such record it SHALL be `not known`.

#### Scenario: A question that a run found before

- **WHEN** a run recorded at 9:41 PM that a unit's agent asks the person, and flume gives no answer in time for the unit
- **THEN** the plan counts the question among what waits for the person, and the unit reads `asks you, known since 9:41 PM UTC` with the day

#### Scenario: Work that went on since

- **WHEN** the run recorded after the question that the agent works again
- **THEN** the unit reads `not known`, and not the question

### Requirement: A unit's line says where it stands or what it waits for

A started unit's line SHALL say `held`, with by whom, since when and until what, `asks you`, or `asks` and the role, where its agent asks, `checks run` where the merge queue tests it, `waits for a free seat`, `waits for the merge queue` or `not known` as `work-waits` says, and else `at work`. A queued unit's SHALL say `after its bolt` where its bolt came back, `after` and the title of the first unmerged unit that it waits for, with how many more, `next` where its turn has come, and else `later`.

#### Scenario: Queued units

- **WHEN** a plan holds a queued unit whose turn has come, one that waits for it, one that waits for both, and one in a bolt that came back
- **THEN** they say `next`, `after` with the first's title, `after` with the first's title and `and 1 more`, and `after its bolt`

### Requirement: The units under a repository stand by what they need

Under a repository, the lines SHALL stand in this order: what waits for the person or failed, what is at work, what started and waits for something else or is not known, what has its turn, and what comes later. Within each, the bolts stand in the order of the repository's line, then the units with no bolt.

#### Scenario: A question in the second bolt

- **WHEN** the first bolt of a line holds a started unit, and the second one whose agent asks a question
- **THEN** the second bolt's unit stands above the first's

#### Scenario: A unit that waits for a seat

- **WHEN** a repository has a queued unit with its turn, a started one that waits for a seat and one at work
- **THEN** the one at work stands first, then the one that waits for a seat, then the queued one

### Requirement: A bolt of which flume is slow reads as not known

Where flume gives no answer in time on the merge of a bolt whose units have merged, nothing in Rollway's store says that the bolt waits for the person, and no run recorded a wait of it, its line SHALL say `not known`, with no mark of work.

#### Scenario: A slow flume and an ended bolt

- **WHEN** flume gives no answer in time for the place of a bolt whose units have merged and that needs no approval, and `rollway plan` is run
- **THEN** the bolt's line says `not known`, and nothing of it waits for the person

### Requirement: rollway status gives first what waits for a person

`rollway status` SHALL give first each unit that came back, with how its launch ended, the words of that end, and the two commands that answer it, `rollway retry` and `rollway drop --unit`. On a drive with no cloud it SHALL give, after each bolt that came back, each bolt whose merge failed, with the command that tries it again and `rollway drop --bolt`. Then come the started units, each as `runs`, `waits` or `not known`, and the queued ones, each with what it waits for, as they start.

#### Scenario: A unit that came back

- **WHEN** a unit's place was dropped, a second unit waits for it, and `rollway status` is run
- **THEN** its first line names the unit, that its place was dropped, and both commands, and the second unit stands after it as queued

#### Scenario: Started units that do not run

- **WHEN** of three started units one works, one waits for a seat and Flume refuses to say where the third stands, and `rollway status` is run
- **THEN** their lines start with `runs`, `waits` and `not known`, the second says that it waits for a free seat, and the JSON gives all three under `started`
