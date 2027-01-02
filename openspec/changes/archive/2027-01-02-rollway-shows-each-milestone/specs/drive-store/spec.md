# Spec Delta

## MODIFIED Requirements

### Requirement: A command that only reads answers at once without the cloud

`rollway plan`, `rollway show`, `rollway proposals`, `rollway milestones` and `rollway status` only read. On a drive with the cloud, each SHALL first try one connection to the cloud, for up to 1,000 milliseconds. Where there is none, it SHALL answer from the copy as last read with no other wait. The sync SHALL ask the cloud for the newest events while the command reads.

#### Scenario: A read with no network

- **WHEN** no connection to the cloud can be made, and `rollway plan` runs on a drive whose copy caught up before
- **THEN** it answers from the host's copy with no wait for a pull, and its first line says that the cloud can't be reached and how old the copy is

#### Scenario: The milestones with no network

- **WHEN** no connection to the cloud can be made, and `rollway milestones` runs on a drive whose copy caught up before
- **THEN** it answers from the host's copy with no wait for a pull, and its first line says that the cloud can't be reached and how old the copy is
