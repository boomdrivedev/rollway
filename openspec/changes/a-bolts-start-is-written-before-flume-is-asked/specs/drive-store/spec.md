# Spec Delta

## ADDED Requirements

### Requirement: The tables hold a bolt's start

The store's tables SHALL hold of each bolt whether it has started, and the launch and the branch that its last start named, as the rules leave them. A bolt's start SHALL not move the position in flume's store. A start that the rules refuse SHALL be passed over, as each act is.

#### Scenario: A bolt's start read back

- **WHEN** a bolt is started by a `v1.WorkAttemptStarted`, its launch ends dropped, a member tries it again, and it is started a second time
- **THEN** the tables give the bolt as started by the first launch, then as back with one try that holds that launch, and at the end as started by the second launch, each start with its branch

#### Scenario: A second start of one try

- **WHEN** the store's order holds two starts of one bolt's first try
- **THEN** the tables hold the first, and `passed_over` holds the second under `launch-not-last` with the bolt's id
