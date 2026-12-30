# Spec Delta

## MODIFIED Requirements

### Requirement: An asked run answers for a unit whatever the intents

Where a repository is due because it was `asked`, the walk and the find SHALL plan a claim of it also where no intent of the claim is in progress, while a unit of the repository waits for planning on that rule, or on one that it superseded. In every other run such a claim SHALL stay unplanned.

#### Scenario: A rule whose intent is done

- **WHEN** a unit waits for planning on a rule whose one intent is done, and a member asks for that rule
- **THEN** the run asks what becomes of the unit

#### Scenario: A run that nobody asked for

- **WHEN** a brief gives the same rule, and its repository is due for another reason than `asked`
- **THEN** the rule is listed as unplanned

#### Scenario: A rule that superseded the unit's

- **WHEN** a queued unit that was never tried names a rule that another superseded, the one intent of the other is done, and a member asks for the other
- **THEN** the run asks what becomes of the unit

### Requirement: A unit that waits for planning has its own question

A rule SHALL be changed where a queued unit names another version of it, tried before or not, whatever else names the due one. `questions.json` SHALL ask of that unit wherever it asks of a queued one.

#### Scenario: Another unit on the due version

- **WHEN** a unit that waits for planning names an older version of a due rule, another queued unit names the due one, and no proposal waits
- **THEN** a question asks of the unit that waits, and none of the other

#### Scenario: A unit that was never tried

- **WHEN** a queued unit that no try ended names an older version of a due rule, a started unit names the due one, and no proposal waits
- **THEN** a question asks of the queued unit

#### Scenario: A unit that a waiting proposal answers for

- **WHEN** a waiting proposal puts a queued unit on the due version, and the plan holds it on the older one
- **THEN** no question asks of the unit, and `found.json` gives it as one that stays until the proposal has ended
