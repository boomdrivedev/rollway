# Spec Delta

## MODIFIED Requirements

### Requirement: A command that reads the drive says first where nothing runs its work

On a drive with no cloud, where approved work waits, no run is at work and no resident runs, `rollway proposals`, `rollway approve` and `rollway run --follow` SHALL say so first, and `rollway plan` first of what waits for the person. Each SHALL give since when, with the day where that is not today, how many units and bolts wait, and `rollway host`, which starts the work. With `--json` none SHALL print it, and the plan and the proposals SHALL give it as `run`.

#### Scenario: Two units and a run that died

- **WHEN** a run was last at work at 3:51 PM, one unit has started, another has its turn, and `rollway plan` is run
- **THEN** the first of what waits is `Nothing runs on this drive since 3:51 PM, and 2 units wait for it` with the command `rollway host`

#### Scenario: Three units and no run ever

- **WHEN** three queued units have their turn, no run was ever at work, and `rollway --json plan` is run
- **THEN** its `run` gives `at_work` false, `since_at` null, `with_turn` 3, `started` 0, `merges` 0 and the command in `next`

#### Scenario: A yes beside work that nothing runs

- **WHEN** a member approves a second proposal while nothing runs the first one's unit
- **THEN** the line comes before the sheet that the key is to sign

#### Scenario: A follow after a run that died

- **WHEN** a run died while a unit's agent worked, no resident runs, and `rollway run --follow` is started, and then `rollway host`
- **THEN** the first says since when nothing runs and ends with `Start it: rollway host`, and the second takes the unit to its landing

#### Scenario: A run at work, and a plan with nothing to do

- **WHEN** `rollway plan` is run while a run is at work, and again once the plan holds no work and no run
- **THEN** neither gives such a line, and the JSON's `run` gives `at_work` true and then false, each with an empty `next`

#### Scenario: A drive with the cloud

- **WHEN** `rollway plan` is run on a drive that an account's `host.toml` attaches, with a queued unit whose turn has come
- **THEN** it gives no such line, and the JSON's `run` is null

#### Scenario: Work that a run would not start

- **WHEN** no run is at work, and the store passed over the yes of the one unit that is proposed
- **THEN** the plan gives no such line, and `with_turn` is 0

#### Scenario: The resident runs

- **WHEN** a run died a moment ago with a unit in work, `rollway host` runs, and `rollway plan`, `rollway status`, `rollway proposals` and `rollway --json plan` are run
- **THEN** none says that nothing runs or gives `rollway host` to start it, and the JSON's `run` gives an empty `next`

### Requirement: What waits is answered by the command beside it

The command of what waits SHALL be `rollway approve` for a proposal, with the start of its id only where several wait, `rollway approve --bolt <name>` for a manual bolt, `rollway host` where nothing runs, `rollway status` for a unit or a bolt that came back, and else `rollway show <name>` of the unit, or of the bolt's first unit, which gives the words whole with the command that answers them. Each but `rollway host` SHALL name the drive that `--drive` gave, and each SHALL run as it stands.

#### Scenario: One proposal, then two

- **WHEN** the plan is printed while one proposal waits, and again while two do
- **THEN** the first gives `rollway approve`, and the second gives each proposal with a start of its id that names it alone

#### Scenario: A name that two repositories have

- **WHEN** the agents of two started units with one name in two repositories each ask a question
- **THEN** the command of each names its own unit, and neither is refused as a name of several

### Requirement: rollway retry tries a unit again

`rollway retry` SHALL ask for a unit that came back to be tried again, with the words of `--words` for its next try. It SHALL need no signature, and SHALL name who asks: the member for whom the drive's ledger holds the key that timber names, or an agent's place. A key of no member and an agent with no place's id SHALL be refused. It SHALL start no run: on a drive with no cloud the resident does, and the answer SHALL say what an approval's does.

#### Scenario: An agent tries a unit again

- **WHEN** an agent with a place runs `rollway retry` on a unit that came back
- **THEN** the store gains `v1.WorkRetryRequested` with that place and no member, and the unit is queued

#### Scenario: A key of no member

- **WHEN** a person runs `rollway retry`, and the drive's ledger holds the key that timber names for no member
- **THEN** the retry is refused, naming the key's fingerprint and `--place`, and the unit stays as it came back

### Requirement: rollway drop takes work out of the plan

`rollway drop --unit` and `rollway drop --bolt` SHALL drop work of the plan that is queued or came back, and a unit whose launch flume never confirmed, signed by the member's own key. Before the key signs, the command SHALL name each unit that goes with the work, and the bolt that the drop ends. The rules SHALL judge the drop before the key is asked. It SHALL start no run: on a drive with no cloud the resident does, and the answer SHALL say what an approval's does.

#### Scenario: A drop with a unit that waits

- **WHEN** a member drops a unit that came back, and a queued unit waits for it
- **THEN** the words before the signature name the queued unit, and the store gains one `v1.WorkRemoved` that names it
