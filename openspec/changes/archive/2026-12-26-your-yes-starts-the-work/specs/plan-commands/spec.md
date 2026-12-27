# Spec Delta

## ADDED Requirements

### Requirement: The plan says where nothing runs its work

On a drive with no cloud, where no run is at work, the first line of `rollway plan` SHALL say how many queued units have their turn and that nothing runs them, with `rollway run --follow`. Where none has its turn and a started unit or the merge of a bolt that needs no approval is still to end, it SHALL say that nothing takes the plan's work further, with the same command. The JSON SHALL give the same as `run`.

#### Scenario: Three pieces and no run

- **WHEN** three queued units have their turn, no run is at work, and `rollway plan` is run
- **THEN** its first line is `3 pieces have their turn, and nothing runs them: rollway run --follow`, and the JSON's `run` gives `at_work` false, `with_turn` 3 and the command in `next`

#### Scenario: A started unit and no run

- **WHEN** the plan's one unit is started, no run is at work, and `rollway plan` is run
- **THEN** its first line is `Nothing takes the plan's work further: rollway run --follow`

#### Scenario: A run at work, and a plan with nothing to do

- **WHEN** `rollway plan` is run while a run is at work, and again once the plan holds no work and no run
- **THEN** neither begins with such a line, and the JSON's `run` gives `at_work` true and then false, each with an empty `next`

#### Scenario: A drive with the cloud

- **WHEN** `rollway plan` is run on a drive that an account's `host.toml` attaches, with a queued unit whose turn has come
- **THEN** it gives no such line, and the JSON's `run` is null

#### Scenario: Work that a run would not start

- **WHEN** no run is at work, and the plan's queued units are one whose approval does not verify and one in a held bolt
- **THEN** the plan gives no such line, and `with_turn` is 0
