# Spec Delta

## MODIFIED Requirements

### Requirement: A move keeps a unit in its repository and takes its waits along

A move SHALL put a unit in a bolt of its own repository that the proposal makes or that is open, or in no bolt. Each unit that it waits for SHALL be in that bolt or merged, and the rules SHALL refuse the move otherwise. A unit that stays and waits for the moved unit SHALL not refuse the move.

#### Scenario: A move to a bolt of another repository

- **WHEN** a member moves a unit to a bolt of another repository
- **THEN** the rules refuse it under the rule that a bolt is of another repository, and offer no change

#### Scenario: A move that leaves a wait behind

- **WHEN** a member moves unit B to a new bolt, and B waits for queued unit A of its old bolt
- **THEN** the rules refuse it under the rule that a wait is across bolts, and offer the move of A to the new bolt
