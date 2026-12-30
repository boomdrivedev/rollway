# Spec Delta

## ADDED Requirements

### Requirement: The module takes the versions in force

A host SHALL be able to give `due` a fourth text, the list `newest` of `{ "claim", "in_force" }`, and SHALL get no `start_unit` of a unit that the rules then hold back. Where the host leaves it out, the `newest` of its standing SHALL stand, by which `judge` and `judge_event` refuse the start too. An entry without `in_force`, or with a field that the rules do not know, SHALL throw an `Error` whose words name the list.

#### Scenario: A queued unit whose rule was replaced

- **WHEN** a JavaScript host gives `due` a queued unit that was never tried, and a `newest` with a newer version in force for a rule of it
- **THEN** `due` gives no `start_unit` of it, and gives it once the plan names the version in force

#### Scenario: A list that says nothing of the unit's rule

- **WHEN** a JavaScript host gives `due` the empty list as `newest`, and a queued unit with a rule
- **THEN** `due` gives no `start_unit` of it

#### Scenario: The same answers from both builds

- **WHEN** the machine's build and the module's `due` each read a case of the table with `newest`
- **THEN** each gives the text that the case's snapshot holds

#### Scenario: An entry that does not read

- **WHEN** a JavaScript host gives an entry of `newest` with no `in_force`
- **THEN** `due` throws an `Error` whose words name the versions in force and the field
