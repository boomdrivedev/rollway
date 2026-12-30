# Spec Delta

## ADDED Requirements

### Requirement: A bolt's drop names the launch that the plan holds

The drop of a bolt SHALL name the launch that brought the bolt back, else the one that its start names, else none, as the plan holds it, and SHALL ask flume for no launch to learn it. Where the plan holds an ask for the bolt's merge and no start of the bolt, the drop SHALL be refused before anything is dropped, with the `rollway run` that writes the start.

#### Scenario: A drop of a bolt that has started

- **WHEN** a member drops a bolt whose start the plan holds and none of whose units runs
- **THEN** the store gains one `v1.WorkRemoved` that names the launch of that start

#### Scenario: A drop of a bolt that never started

- **WHEN** a member drops a bolt that no pass has started, beside a place of the bolt's name that somebody launched by hand
- **THEN** the `v1.WorkRemoved` names no launch

#### Scenario: A drop of a bolt from before its start was written

- **WHEN** a member drops a bolt whose merge an older Rollway asked for, and the plan holds no start of the bolt
- **THEN** nothing is dropped, and the refusal names `rollway run`, after which the same drop takes the ask back

## MODIFIED Requirements

### Requirement: rollway status gives first what waits for a person

`rollway status` SHALL give first each unit that came back, with how its launch ended, the words of that end, and the two commands that answer it, `rollway retry` and `rollway drop --unit`. On a drive with no cloud it SHALL give, after each bolt that came back, each bolt whose merge failed, with the command that tries it again and `rollway drop --bolt`. It SHALL then give each unit that runs, and each that is queued with what it waits for.

#### Scenario: A unit that came back

- **WHEN** a unit's place was dropped, a second unit waits for it, and `rollway status` is run
- **THEN** its first line names the unit, that its place was dropped, and both commands, and the second unit stands after it as queued

### Requirement: rollway status gives each bolt that came back

After the units that came back, `rollway status` SHALL give each bolt that the store holds as back, on a drive with the cloud and with none, with how its launch ended, the words of that end, `rollway retry --bolt` and `rollway drop --bolt`, and where no lock records the bolt's kind the command that locks it first. Each queued unit of such a bolt SHALL wait for the bolt first.

#### Scenario: A bolt that came back

- **WHEN** the store holds the refused end of a bolt's launch, and `rollway status` is run
- **THEN** it names the bolt with the words of the refusal and both commands, and each queued unit of the bolt as waiting for the bolt

#### Scenario: A bolt whose place was dropped on a drive with no cloud

- **WHEN** a pass recorded that a bolt's place was dropped, and `rollway status` is run while flume does not run
- **THEN** it gives the bolt in one line, that its place was dropped, and both commands
