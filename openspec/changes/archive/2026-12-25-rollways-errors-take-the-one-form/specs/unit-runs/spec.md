# Spec Delta

## ADDED Requirements

### Requirement: A pass reads flume's reason in each form that flume prints

Where flume refuses a call of `rollway run` and prints JSON, flume's words SHALL be the `message` of its `error`, else the `reason` of the `refusal` in its `refused`, else the whole JSON. A member of `error` that Rollway does not know, and a `kind` that it does not know, SHALL change nothing.

#### Scenario: A launch refused in the one form

- **WHEN** flume refuses a unit's launch and prints an `error` with a `kind`, a `message` and a `next`
- **THEN** the unit stays queued, and the answer gives that `message` alone as why

#### Scenario: A launch refused in today's form

- **WHEN** flume refuses a unit's launch and prints a `refused` whose `refusal` holds a `reason`
- **THEN** the unit stays queued, and the answer gives that `reason` alone as why
