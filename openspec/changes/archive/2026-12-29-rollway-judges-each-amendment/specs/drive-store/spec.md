# Spec Delta

## MODIFIED Requirements

### Requirement: The store's events are the published schema that Rollway pins

The store's events SHALL be `stores/rollway/` of the copy of `boomdrivedev/schemas` that Rollway's devenv shell pins, and the repository SHALL hold no schema folder of its own. The Rust that reads and writes the events SHALL be what weir's generator writes from that copy into Rollway's rules, which the command line takes from them.

#### Scenario: The pinned copy and its Rust

- **WHEN** the devenv shell pins a commit of `boomdrivedev/schemas` whose `stores/rollway/` holds `v1.WorkAttemptAmended`
- **THEN** `moon run command:test` passes, and the generated Rust holds version 1 alone, that event among it

#### Scenario: A schema changed and its Rust not

- **WHEN** the pin moves to a commit whose `stores/rollway/` differs, and the Rust is not written again
- **THEN** `moon run command:test` fails, naming the generated file that differs

#### Scenario: Each example reads as Rollway's rules read it

- **WHEN** each example of each event of the Rust's list of names is read by Rollway's rules
- **THEN** `v1.RepositoriesPlanned`, the start of the plan's work, an amendment of that work and the events of a bolt's branch and merge read as no act, and each example of each other event reads as the act of its event

## ADDED Requirements

### Requirement: The store takes each amendment and judges none

The store SHALL take each `v1.WorkAttemptAmended` that has the published form, also one that it holds already and one of work that is over. The event SHALL change nothing of the plan, and the store SHALL NOT name it among the events that it passed over. A read SHALL give the amendments in the store's order, each whole, with its unit, its launch and its host.

#### Scenario: An amendment, again, and of ended work

- **WHEN** the store is given an amendment of a started unit, the same event again, and an amendment of a unit that merged
- **THEN** its log holds the three, the plan is as before, nothing is passed over, and a read gives the three in that order

#### Scenario: An amendment and the store's tree

- **WHEN** a member approves a proposal after an amendment entered the store
- **THEN** the yes names the head at the amendment, and it counts
