# Spec Delta

## ADDED Requirements

### Requirement: A hold is no question

Where flume's status of a unit's place gives a hold on the move that the place waits for, or says that the place waits on a hold, Rollway SHALL say of the unit `on hold, by <who>, until <what>`, with the reason that the hold gives, in `rollway plan`, `rollway show` and a run. It SHALL NOT count it among what waits for the person, and SHALL give no command that answers it. What flume does not give of the hold, it SHALL leave out. The same SHALL hold for a bolt's merge and its fix.

#### Scenario: One on hold beside one that asks

- **WHEN** a plan holds one started unit whose stage the role `planner` holds back with a reason, and one whose agent asks a question, and the plan is printed
- **THEN** one thing waits for the person, and not two; the first unit reads `on hold, by planner, until it is started`, with the reason under it; and the second reads `asks you`

#### Scenario: A question that is held

- **WHEN** a unit's agent asked a question, and the role `planner` put a hold with a reason on it
- **THEN** the unit reads `on hold, by planner, until its question is answered`, and is not counted among what waits for the person

#### Scenario: A hold on a later merge

- **WHEN** a unit's submission is on hold, and its agent asks a question that no hold covers
- **THEN** the unit reads `asks you`, and is counted among what waits for the person

#### Scenario: A hold with no name and no reason

- **WHEN** flume gives of a hold on a submission neither who put it nor why
- **THEN** the unit reads `on hold, until it is sent to the merge queue`, and nothing stands in the place of the two

#### Scenario: One unit on hold, whole

- **WHEN** `rollway show` is given a unit whose hold has a reason of five lines
- **THEN** the text gives the hold and the whole reason, and no command that answers it

## MODIFIED Requirements

### Requirement: The plan gives what a unit's agent asks

On a drive with no cloud, `rollway plan` SHALL ask flume for the place of each started unit, and of each live fix of a bolt whose units have ended. Its text SHALL say which agent waits for the person, and its JSON SHALL give what the agent waits for, with the command that answers it, a unit's as `asks`. A unit on hold SHALL have an empty `asks`.

#### Scenario: A question of an agent

- **WHEN** the agent of a started unit asks which color to take, and `rollway plan` is run
- **THEN** the text says that an agent asks a question, with `rollway show` and the unit's name, and the unit's `asks` holds the question and the `flume retry` that answers it

#### Scenario: A hold as JSON

- **WHEN** `rollway plan` is run with `--json` while a unit is on hold
- **THEN** the unit has each field that it has with no hold, and its `asks` is empty

### Requirement: The plan gives next what waits for the person

After its counts, the plan's text SHALL give how many things wait for the person, and each on one line in the person's words with the one command that answers it: that nothing runs the work, each waiting proposal, each manual bolt that lacks its approval, each question of an agent, each merge that came back and that no agent mends, each approval that does not verify, and each unit that its bolt landed without, in this order. Where nothing waits, it SHALL give none.

#### Scenario: A question and a merge that came back

- **WHEN** the agent of a started unit asks a question, the merge of another bolt came back, and the plan is printed
- **THEN** the lines after the counts say that 2 wait, and give each with one command, before the first repository

#### Scenario: Nothing waits

- **WHEN** a plan with one started unit whose agent asks nothing is printed while a run is at work
- **THEN** the first repository follows the counts

### Requirement: A unit's line says where it stands or what it waits for

A started unit's line SHALL say `on hold`, by whom and until what, where it is on hold, `asks you` where its agent waits for the person, `checks run` where the merge queue tests it, and else `at work`. A queued unit's SHALL say `held` in a held bolt, `after` and the title of the first unit that it waits for and that has not merged, with how many more, `next` where its turn has come, and else `later`.

#### Scenario: Queued units

- **WHEN** a plan holds a queued unit whose turn has come, one that waits for it, one that waits for both, and one in a held bolt
- **THEN** they say `next`, `after` with the first's title, `after` with the first's title and `and 1 more`, and `held`
