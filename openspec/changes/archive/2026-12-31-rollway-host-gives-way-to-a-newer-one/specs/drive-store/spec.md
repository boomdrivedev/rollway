# Spec Delta

## MODIFIED Requirements

### Requirement: A command of another build borrows the store

A command whose build is not the resident's SHALL read none of its tables. Where the resident does not give way to the command, the command SHALL ask it to lend the store. The resident then SHALL shut the store, and the command SHALL open it by itself for its one read or act. The resident SHALL take it back once the command's connection ends, or after 2 minutes, and SHALL go on running.

#### Scenario: A newer command beside an older resident

- **WHEN** `rollway plan` of another build, which gives no newer version, is run while the resident holds the store
- **THEN** it answers from tables that its own build filled, and the resident then serves the store again from tables that its build filled

#### Scenario: A command that dies with the store

- **WHEN** a command that borrowed the store is killed
- **THEN** the resident serves the store again, and the log holds each event that it held
