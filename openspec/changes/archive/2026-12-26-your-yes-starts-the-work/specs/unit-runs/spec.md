# Spec Delta

## MODIFIED Requirements

### Requirement: A follow goes on until nothing of the plan is left to run

`rollway run --follow` SHALL make a pass, then look at flume's store and at Rollway's own again, and make the next pass where either holds something new, until no unit runs, nothing is due and no merge is asked for. It SHALL write no event that a pass does not write. It SHALL exit 0 where nothing is left, and else exit 1 naming each piece that is left and why.

#### Scenario: A unit that waits for another

- **WHEN** a follow runs over two queued units, the second waiting for the first, and each lands
- **THEN** it starts the first, then the second once the first has merged, and ends with exit 0

#### Scenario: A held bolt whose units have landed

- **WHEN** a follow runs over an open bolt that is held and whose units have landed
- **THEN** it ends with exit 1 naming the bolt as held

#### Scenario: Stopped and started again

- **WHEN** a follow is stopped after flume took a unit's launch, and is started again
- **THEN** flume holds one launch of the unit, and the second follow ends once it lands

#### Scenario: A second yes while a unit runs

- **WHEN** a follow runs over one unit, whose agent works, and a proposal with a second unit is approved
- **THEN** the follow's next look finds it, and flume is asked once to run the second unit while the first still works

#### Scenario: A follow's own writes

- **WHEN** a pass of a follow records a unit's start, and nothing else moves either store
- **THEN** the follow makes no pass until flume's store or Rollway's holds something new
