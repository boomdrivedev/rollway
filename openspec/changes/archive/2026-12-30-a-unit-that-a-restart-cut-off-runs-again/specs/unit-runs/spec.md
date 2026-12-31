# Spec Delta

## ADDED Requirements

### Requirement: A follow starts work again that a restart cut off

Where the question that a place waits on has `cut_off_by`, a follow SHALL ask flume, as the place's caller, for the retry of that stage by the key of the question. It SHALL do so for the place of a unit, of a bolt whose merge was asked for, and of a live fix. It SHALL judge by `cut_off_by` alone, and SHALL write no event of it (`rollway-has-a-resident-rollway-host@809eca224870`).

#### Scenario: A stage cut off before its first commit, and one after it

- **WHEN** a restart cut off the stage of one unit before its first commit and that of another after it, and a follow runs
- **THEN** flume gets one retry of each by the key of its question, both units land, and Rollway's store holds no event but those of their starts and landings

#### Scenario: A bolt and a fix cut off

- **WHEN** a restart cut off a stage in the place of a bolt whose merge was asked for, and in another run the stage of a bolt's live fix
- **THEN** each gets one retry by the key of its question, and the bolt lands

### Requirement: What no restart cut off waits as before

A follow SHALL ask for no retry of a stage whose question has no `cut_off_by`, or one that it does not know, or that somebody holds. That question SHALL be said as before, with the command that answers it, or as a hold. No single pass and no wait of `rollway ask` SHALL ask for such a retry.

#### Scenario: A question, and an agent lost for another reason

- **WHEN** a follow looks at a unit whose agent asks a question and at one whose agent was lost, neither with `cut_off_by`
- **THEN** flume gets no retry, and the follow says of each that it waits, with its `flume retry`

#### Scenario: A single pass

- **WHEN** `rollway run` makes its pass while a restart has cut off a unit's stage
- **THEN** flume gets no retry

#### Scenario: A planning run that was cut off

- **WHEN** a restart cut off a stage of a planning run that `rollway ask` waits for
- **THEN** flume gets no retry, and the wait ends as for any stage that failed

### Requirement: One stop gives one retry

Where an ask for such a retry gets no answer in time, or the follow ends before it reads one, the next look that still finds the question SHALL ask by the same key, at most once every 30 seconds. A question with another key SHALL get a retry of its own (`each-wait-of-a-place-on-its-caller-is-one-question@288cbc33acd4`).

#### Scenario: A run that ends before its answer

- **WHEN** flume takes a retry, the follow is stopped before it reads the answer, and a follow is started again
- **THEN** flume holds one retry of the question, and the unit lands

#### Scenario: An answer that never comes

- **WHEN** flume takes a retry, gives no answer to it, and still shows the question at the next look
- **THEN** the follow asks again by the same key, flume refuses that as answered, one agent was started, and the unit lands

#### Scenario: Two restarts within ten minutes

- **WHEN** a restart cuts off a unit's stage, the stage runs again, and a second restart cuts it off within ten minutes
- **THEN** flume gets two retries, each by the key of its own question, and the unit lands

### Requirement: A follow says that cut-off work goes on

A follow SHALL say once for each such question, under the unit's title, `goes on: the computer was restarted while its agent worked`, or after a sign-out `goes on: you signed out while its agent worked`. It SHALL give no command, and its live line SHALL NOT count the place among what asks. With `--json` the record's `change` SHALL be `goes_on`.

#### Scenario: A restart and a sign-out

- **WHEN** a follow finds one unit cut off by `computer_stopped` and one by `user_signed_out`
- **THEN** it says each unit's own line once and that neither waits, and then that the agent of each goes on

### Requirement: A retry that flume keeps refusing is left to the person

Where flume refused such a retry twice in a row, or the question still stands 30 minutes after the first ask, the follow SHALL say that the work waits for the person, once, with the question's words, why flume did not start it, and the `flume retry` that starts it. It SHALL still ask by the same key, and SHALL say the work that then goes on.

#### Scenario: Two refusals

- **WHEN** flume refuses the retry of a cut-off stage twice in words of its own, and takes the third
- **THEN** the follow says that the work goes on, then once that it waits, with flume's words and the `flume retry`, and then that the agent goes on, until the unit lands

#### Scenario: One refusal

- **WHEN** flume refuses the first retry of a cut-off stage and takes the second
- **THEN** the follow never says that the unit waits

### Requirement: A retry holds back no other place

Each ask for such a retry SHALL end at five minutes, and SHALL hold back no look at another place, no launch and no landing (`a-call-that-can-wait-never-holds-a-queue@86cf773b3995`).

#### Scenario: A slow retry beside another unit

- **WHEN** flume takes four minutes to answer the retry of one unit, and another unit lands meanwhile
- **THEN** the follow says the landing before the retry is answered

#### Scenario: The limit of the retry

- **WHEN** flume gives no answer to the retry of a stage
- **THEN** the call ends at five minutes, with words that name `flume retry` and its limit
