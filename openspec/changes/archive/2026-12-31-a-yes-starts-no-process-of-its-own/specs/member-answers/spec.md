# Spec Delta

## MODIFIED Requirements

### Requirement: The member reads the sheet before the key signs

Before the key is asked to sign, the command SHALL print the proposal's sheet, whose first line asks for the answer and whose units each name what they come after. Where the proposal then still waits on another part, it SHALL say so. With `--full` it SHALL also name each unit whose turn comes with the answer.

#### Scenario: A yes that starts work

- **WHEN** a member approves a proposal whose one part holds a unit that waits for nothing, while the resident runs
- **THEN** the words told before the signature hold the sheet, which asks whether to build the unit, and the answer, with no terminal, ends with `rollway run --follow`

### Requirement: The member reads which earlier units start with the yes

Where a yes approves the proposal while no run is at work, and the run that takes it up also starts units that the plan held before and that the proposal does not name, a line right above the sheet's question SHALL say `This also starts <n> units that you approved before:`, or `1 unit`, with the title of each. The JSON's `from_before` SHALL give each by its unit, its repository and its name.

#### Scenario: Two units from before

- **WHEN** nothing runs the plan, which holds two approved units that never started, and a member approves a proposal of three units
- **THEN** the words told before the signature open with `This also starts 2 units that you approved before: Mend the gate, sweep up.` and then the question, and the answer says `5 units start now, 2 of them from before.`

### Requirement: An answer that approves names the command that follows the work

Where an answer approves the proposal on a drive with no cloud and the command returns, it SHALL give `rollway run --follow` after `See it:`. Where something is due and no resident answers, it SHALL say that nothing started and give `rollway host` after `Start it:`. A drop of the last part that waited approves a proposal whose other parts have a yes, and its text SHALL say the same.

#### Scenario: A drop of the last part

- **WHEN** a member approves one part of a proposal of two on a drive with no cloud, another then drops the other part, and no resident runs or can be started
- **THEN** the second answer says that the proposal is approved and that nothing started, and ends with `Start it: rollway host`

#### Scenario: A drop of the last part while the resident runs

- **WHEN** the same is done while `rollway host` runs
- **THEN** the resident starts the run, and the second answer says that the proposal is approved and ends with `See it: rollway run --follow`
