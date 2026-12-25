# Spec Delta

## ADDED Requirements

### Requirement: An ask reads a program's reason in each form that it prints

Where `boom` or `flume` refuses an ask and prints JSON, the ask SHALL give as the program's reason the `message` of its `error`. Where the JSON has none, it SHALL give the `reason` of its `refused`, of its `not_run` or of the `refusal` in its `refused`, and else what the program printed. A member of `error` that the ask does not know, and a `kind` that it does not know, SHALL change nothing.

#### Scenario: A reason in each form

- **WHEN** `boom` refuses with one reason, once as the `message` of an `error` of a kind that Rollway does not know, once under `refused`, and once under `not_run`
- **THEN** the ask is refused each time in the same words, which hold that reason and no JSON

#### Scenario: flume refuses the launch in the one form

- **WHEN** `flume` refuses the launch and prints an `error` with a `kind`, a `message` and a `next`
- **THEN** the ask exits 1 with that `message` as flume's reason
