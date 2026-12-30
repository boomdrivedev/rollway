# Spec Delta

## MODIFIED Requirements

### Requirement: Each launch is asked for by the plan as it stands then

A pass SHALL read the plan again right before it writes the start of a unit or a bolt. It SHALL pass over work that was dropped, moved or changed since, or that is not due any more, and its answer SHALL name that work with why, as not started. Where the plan does not read, it SHALL start and ask nothing of it. A merge that was due before the launches SHALL be asked for only where it is still due after them (`rollways-rules-judge-each-act-against-the-plan-as-it-stands`).

#### Scenario: Work dropped while flume launches other work

- **WHEN** a member drops a queued unit, or a bolt with its unit, while flume takes the launch of another
- **THEN** flume is not asked for what was dropped, and the answer names it as not started, since it was dropped from the plan

#### Scenario: A drop during the unit's own launch

- **WHEN** a drop of a unit is written while flume takes that unit's launch
- **THEN** the rules refuse a drop that comes alone, since the unit is started, and take one that comes behind the end of the launch as `canceled`

### Requirement: A read begins past the greatest number that Rollway holds

Rollway's position in flume's store SHALL be the greatest `seq` of the unit runs in its own store that the rules took, or 0 where it holds none, and the store's tables SHALL hold it. A pass SHALL ask flume for the launches and ends past that position, and once from the store's start where the plan has an open bolt, a unit that started or came back, a launch that ended `canceled`, or an answered proposal. It SHALL write every run of one read in one commit, in flume's order.

#### Scenario: An end read once

- **WHEN** a pass has recorded a unit's merge read as number 31, and a second pass runs
- **THEN** the second pass writes no event

#### Scenario: A start and an end in one read

- **WHEN** one read gives the launch that a unit's start names as number 40 and the landed end of its place as number 44
- **THEN** the pass writes the unit's merge with `seq` 44, and no second start

#### Scenario: The position reads every run that carries a number

- **WHEN** the tests read which events of the Rust's list of names carry `seq`, among those that the rules read as an act
- **THEN** they are the events that move the position once the rules take them as a unit's run, `v1.UnitStarted`, `v1.UnitMerged` and `v1.WorkAttemptFinished`

### Requirement: An amendment waits for the launch that a unit's start names

An amendment's attempt SHALL be the unit's by the launch's id that the unit's start names, and the plan alone SHALL say that the unit started. While Flume holds no launch of that id, the attempt SHALL have no place yet, also beside a launch by hand of the unit's name. Its amendment SHALL then be judged as that of any started unit, and one that no check refuses SHALL wait for the place.

#### Scenario: A launch that Flume has not confirmed

- **WHEN** the plan holds a unit's start, Flume does not run at its launch, and planning wrote an amendment for that launch
- **THEN** the pass and `rollway status` name the amendment as waiting for the unit's place, and the pass whose launch Flume takes hands it over

#### Scenario: A drop between the start and the launch

- **WHEN** a member drops the unit before Flume confirmed its launch
- **THEN** the unit is dropped, and the next pass that Flume answers asks for no launch and refuses the amendment with `ended`

## ADDED Requirements

### Requirement: A pass has flume drop the place of a launch that was taken back

Each pass SHALL look in flume's store for each launch of a unit that the plan holds as ended `canceled`, by its id alone. Where flume holds a live place for it, the pass SHALL have flume drop that place before it asks flume for any launch or merge, and SHALL say so with the unit. It SHALL write no event for it, and SHALL touch no place of another launch (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@fcbe02b90112`).

#### Scenario: A place that flume made after the drop

- **WHEN** a member dropped a unit whose launch flume never confirmed, flume's store then gives a live place for that launch, and two passes run
- **THEN** the first pass has flume drop that place once and says so, neither asks for a launch, and the second has nothing dropped

#### Scenario: Before other work

- **WHEN** flume holds a live place for a launch that was taken back, and another unit's turn has come
- **THEN** flume is asked to drop the place first, and then for the launch of the other unit

#### Scenario: Another place of the same name

- **WHEN** a launch was taken back, and flume holds a live place of the unit's repository, kind and name that another launch made
- **THEN** no pass has that place dropped

### Requirement: A place whose agent works is dropped by force after a wait

Where flume refuses to drop such a place because its agent is not quiet, the pass SHALL wait 60 seconds and then ask once more with `--force`. It SHALL force no drop that flume refused for another reason.

#### Scenario: An agent at work

- **WHEN** flume refuses the drop since the place's agent is not quiet
- **THEN** 60 seconds later flume is asked for the same drop with `--force`, and the pass says that the place is dropped

### Requirement: Work that landed after its launch was taken back stands

Where the place of a launch that was taken back has landed and its unit is dropped, a pass that reads that end SHALL say that the work landed after the drop, on which branch and at which commit, and that nothing is undone. It SHALL write no event for it, and SHALL ask flume to drop nothing. A follow SHALL say it once.

#### Scenario: A landing after the member's drop

- **WHEN** a member dropped a unit whose launch flume never confirmed, and flume's store then gives that launch and its landing at a commit
- **THEN** the pass names the unit, the branch and the commit, the unit stays dropped, and the store gains no event

### Requirement: A place that flume did not drop is named with its command

Where flume does not drop such a place, the pass SHALL name the unit with why and the `flume drop` that ends the place, and SHALL go on with the other work. The next pass SHALL read flume's store again, and ask for the drop again only where the place is still live there. A follow with nothing else left SHALL then end with exit 1 naming it (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`).

#### Scenario: A drop that flume refuses

- **WHEN** flume refuses in words of its own to drop the place, and a follow runs over a plan with nothing else left
- **THEN** the follow says it once with flume's words and the command, and ends with exit 1

#### Scenario: A drop with no answer that happened

- **WHEN** flume gives no answer to the drop, and its store then holds the place as dropped
- **THEN** the next pass asks for no second drop

### Requirement: A follow looks once more for a launch that was taken back

Where nothing else of the plan is left to run, and flume's store holds no launch for one that was taken back, a follow SHALL make one more pass after a wait, and SHALL end once flume has answered it. Where flume refuses or gives no answer to the first read, a follow over such a plan SHALL ask again, as in a later pass. The next run SHALL look again.

#### Scenario: A place that shows at the second look

- **WHEN** a follow over a plan with one launch that was taken back finds nothing in flume's store, and flume holds its place at the next look
- **THEN** the follow has flume drop that place, and ends with exit 0

#### Scenario: A flume that is away at first

- **WHEN** flume refuses the first read of such a follow, and then answers that it holds no such launch
- **THEN** the follow says once that flume's store was not read, and ends with exit 0 once flume has answered

#### Scenario: A follow with nothing taken back

- **WHEN** a follow runs over a plan with nothing left and no launch that was taken back
- **THEN** it makes one pass, and ends with exit 0

### Requirement: An ask that flume drop a place ends at five minutes

Rollway SHALL end each ask that flume drop a place at five minutes, and SHALL count one that ended there as not dropped, with words that name the call and its limit.

#### Scenario: The limit of the drop

- **WHEN** flume gives no answer to the drop of a place
- **THEN** the call ends at five minutes, with words that name `flume drop` and its limit
