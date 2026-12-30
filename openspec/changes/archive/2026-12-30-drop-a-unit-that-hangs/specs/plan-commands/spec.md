# Spec Delta

## MODIFIED Requirements

### Requirement: rollway drop takes work out of the plan

`rollway drop --unit` and `rollway drop --bolt` SHALL drop work of the plan that is queued or came back, and a unit whose launch flume never confirmed, signed by the member's own key. Before the key signs, the command SHALL name each unit that goes with the work, and the bolt that the drop ends. The rules SHALL judge the drop before the key is asked. On a drive with no cloud it SHALL start the drive's run in the background, as an approval does.

#### Scenario: A drop with a unit that waits

- **WHEN** a member drops a unit that came back, and a queued unit waits for it
- **THEN** the words before the signature name the queued unit, and the store gains one `v1.WorkRemoved` that names it

## ADDED Requirements

### Requirement: A drop of a started unit reads flume's launches once

On a drive with no cloud, `rollway drop --unit` of a started unit SHALL read flume's launches once, and SHALL look there for the id that the unit's start names, before any key is asked. It SHALL NOT ask flume for the launch, since that could start the work. On a drive with the cloud it SHALL ask flume nothing, and the rules SHALL refuse the drop of a started unit (`a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`).

#### Scenario: One read and no launch

- **WHEN** a member drops a started unit whose launch flume's store does not hold
- **THEN** flume was asked once for its launches, and for no launch

#### Scenario: A place by hand of the unit's name

- **WHEN** a member drops a started unit, and flume's store holds only a launch by hand with the unit's repository, kind and name
- **THEN** the unit is dropped, and the answer names no place

#### Scenario: A started unit on a drive with the cloud

- **WHEN** a member drops a started unit on a drive with the cloud
- **THEN** the rules refuse it, no key is asked, and flume was asked nothing

### Requirement: A started unit that flume holds is not dropped

Where flume's store holds the launch of the started unit, the drop SHALL be refused, with nothing written and no key asked. While the launch's place is live, the refusal SHALL give the `flume drop` that ends the place first. Where the place has ended, it SHALL give the `rollway run` that records the end (`a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677`).

#### Scenario: A live place

- **WHEN** a member drops a started unit whose place flume holds
- **THEN** the refusal says that the unit is started and gives `flume drop` with the place and its repository, the store gains no event, and no key signed

#### Scenario: A place that ended

- **WHEN** a member drops a started unit whose place has landed, and no pass has recorded that yet
- **THEN** the refusal gives `rollway run` and no `flume drop`, and the store gains no event

### Requirement: One drop takes back a launch that flume never confirmed

Where flume gives no answer to that read, or holds no such launch, one write SHALL hold the end of the launch, `v1.WorkAttemptFinished` with the outcome `canceled` and no `seq`, and then the member's signed `v1.WorkRemoved` with each queued unit that waits for the unit. The end's words SHALL say that flume never confirmed the launch, and why. The key SHALL be asked once (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@fcbe02b90112`).

#### Scenario: A flume that gives no answer

- **WHEN** flume does not run at a unit's launch, and a member drops the unit while flume does not run
- **THEN** one key signed once, the store gained the two events in one write, and the unit is dropped

#### Scenario: A flume that holds no such launch

- **WHEN** a member drops a started unit, and flume answers with a store that lacks the launch
- **THEN** the unit is dropped, and the words of the end say that flume's store holds no such launch

#### Scenario: A unit that waits for one that hangs

- **WHEN** a member drops a started unit whose launch flume never confirmed, and a queued unit waits for it
- **THEN** the words before the signature say that the launch is taken back and name the queued unit, and both units are dropped

#### Scenario: A key that does not sign

- **WHEN** the member's key does not sign the drop
- **THEN** the store gains neither event, and the unit is still started
