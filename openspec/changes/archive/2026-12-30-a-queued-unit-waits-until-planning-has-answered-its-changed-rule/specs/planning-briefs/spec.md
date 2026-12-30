# Spec Delta

## MODIFIED Requirements

### Requirement: A rule waits while a unit that waits for planning is behind it

A caller SHALL give a queued unit that waits for planning, tried before or not, as `waits-for-planning`, with the rules that the plan names. A rule that such a unit names at another version SHALL wait as one that a started unit is behind, also where a run took the rule before, but where no started unit is behind it, it SHALL be later until `a-waiting-proposal-has-ended` while a proposal waits in the repository.

#### Scenario: A unit that waits for planning

- **WHEN** a run wrote a plan with a rule, and a unit that is tried again waits for planning on an older version of it
- **THEN** a run is started for the rule, and while a proposal waits in the repository none is

#### Scenario: A unit that was never tried beside one on the rule

- **WHEN** a queued unit with no `since` waits for planning on an older version of a rule, another unit names the rule's version, and one run took the rule
- **THEN** a run is started for the rule, and after a second run it is later until a member asks
