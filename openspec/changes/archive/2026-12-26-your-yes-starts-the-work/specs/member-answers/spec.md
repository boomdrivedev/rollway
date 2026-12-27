# Spec Delta

## MODIFIED Requirements

### Requirement: The member reads the sheet and what a yes starts before the key signs

Before the key is asked to sign, the command SHALL print the proposal's sheet, what the answer does, and each unit whose turn comes with it. Once a yes is written, its text SHALL say the time of day at which it was signed, on the host's clock, and how many pieces start now, or what the proposal still waits on. Where the answer approves the proposal on a drive with no cloud and the command returns, it SHALL give `rollway run --follow` as the command to run next.

#### Scenario: A yes that starts work

- **WHEN** a member approves a proposal whose one part holds a unit that waits for nothing
- **THEN** the words told before the signature hold the sheet and that unit's name, and the answer, with no terminal, ends with `rollway run --follow`

#### Scenario: The line after the touch

- **WHEN** a member approves, at 15:51 on the host's clock, a proposal that gives three units their turn
- **THEN** the first line after the signature is `Yes, signed at 3:51 PM. 3 pieces start now.`

#### Scenario: A yes that gives nothing its turn

- **WHEN** a member approves a proposal whose one unit waits for a unit that runs, and then one part of a proposal of two
- **THEN** the first says `No piece starts yet.` after the time, and the second names the part that the proposal waits on
