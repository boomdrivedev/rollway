# Spec Delta

## MODIFIED Requirements

### Requirement: A refusal writes nothing and exits 1

A command that is refused SHALL write no event, SHALL give why on standard error, or as the JSON `{"error": ...}` on standard output with `--json`, and SHALL exit 1. A refusal by Rollway's rules SHALL give the rule, its words and each change that it offers.

#### Scenario: A proposal that the rules refuse

- **WHEN** an agent proposes a unit for `boomdrivedev/rollway` with `--json`, under the name of a queued unit of that repository
- **THEN** it exits 1, standard output holds an `error` of kind `refused` with the rule `name-taken` and a `message` that names the queued unit, and the store holds the events that it held before
