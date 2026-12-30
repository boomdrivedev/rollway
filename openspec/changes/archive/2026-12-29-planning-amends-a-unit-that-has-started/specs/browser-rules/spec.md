# Spec Delta

## ADDED Requirements

### Requirement: The module says what an attempt rests on

The module's `rests_on` SHALL take the JSON text of a unit's `claims`, the attempt's `amendments` and the ids in `refused`, and SHALL give the JSON text of `claims` and `last`, the id of the last amendment that counts or null. A text that does not read SHALL be thrown as an `Error` that names it.

#### Scenario: The cases of the machine's build

- **WHEN** bun gives `rests_on` each case of the rules' table
- **THEN** each answer is the JSON that the machine's build gives, and each refused text throws the machine's words
