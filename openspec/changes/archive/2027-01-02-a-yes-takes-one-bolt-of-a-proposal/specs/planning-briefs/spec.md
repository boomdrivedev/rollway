# Spec Delta

## MODIFIED Requirements

### Requirement: A rule that lost its unit by an approved plan waits again

A caller SHALL give the state `dropped-by-plan` for a unit that a yes dropped from the plan, also while the rest of its proposal waits. A rule that such a unit names, and that no unit still in the plan or in a waiting proposal names, SHALL wait again, whatever run or entry of Boom took it before, unless a later run found that it needs no work (`a-member-shapes-a-waiting-proposal-before-answering-it`). A caller SHALL give a run that wrote a plan and found that a rule needs no work once for each.

#### Scenario: The other rule of a cancelled unit

- **WHEN** a run planned a rule on a unit, and an approved proposal cancels the unit for the new version of another rule that it names
- **THEN** the first rule waits, and a run is started for it

#### Scenario: A later run that found no work

- **WHEN** a run after that found that the rule needs no work
- **THEN** a run is started for the rule

#### Scenario: A yes for one bolt that drops a unit

- **WHEN** a yes for one bolt of a proposal drops a unit, and the rest of the proposal waits
- **THEN** the unit's state is `dropped-by-plan`
