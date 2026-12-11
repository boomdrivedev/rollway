# drive-store Specification

## Purpose
Rollway's store for a drive: where the command line keeps each drive's proposals, bolts, units and chores as events, when the store syncs, the events it speaks, how each act is judged before it is committed, and how its tables hold the plan in the store's order.

## Requirements

### Requirement: Each drive's plan is Rollway's store for the drive

Rollway SHALL keep each drive's proposals, bolts, units and chores, with their order and their waits, as events of the store `rollway_<drive>`. The store SHALL be kept in `stores/rollway_<drive>/` of Rollway's state folder, `$XDG_STATE_HOME/rollway`, else `~/.local/state/rollway`. Rollway SHALL keep none of them on a branch, in a file of its own, in a database of its own, or in Boom.

#### Scenario: The local drive's store

- **WHEN** an act is written to the drive `local`, with Rollway's state folder in a scratch folder
- **THEN** `stores/rollway_local/` of that folder holds the store, and the store holds the act's event

#### Scenario: The state folder

- **WHEN** Rollway's state folder is found with `XDG_STATE_HOME` set to `/s`, and then with `XDG_STATE_HOME` unset and `HOME` set to `/h`
- **THEN** the first is `/s/rollway`, and the second is `/h/.local/state/rollway`

### Requirement: The store syncs while an account's host.toml names its drive

The store SHALL have the cloud's backend where an account's `host.toml` names its drive: the first account, in the order of its folder's name under `$XDG_CONFIG_HOME/flume/accounts/`, else `~/.config/flume/accounts/`, whose file reads and names the drive. The store SHALL have no backend for the drive `local`, or for a drive that no account names.

#### Scenario: No account names the drive

- **WHEN** the store of a drive is opened, and no account's `host.toml` names the drive
- **THEN** the store has no backend

#### Scenario: Two accounts name the drive

- **WHEN** the accounts `a` and `b` each hold a `host.toml` that names the drive
- **THEN** the store syncs through `a`'s `host.toml`

### Requirement: The store's events are version 1 of the cloud's schema for Rollway

The store's events SHALL be version 1 of Rollway's schema as boomdrive-cloud defines it: its thirteen events and their shared definitions, held in `schema/v1/` byte for byte as the cloud holds them. The Rust that reads and writes the events SHALL be what weir's generator writes from `schema/v1/`.

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/UnitAdded.schema.json`, and its Rust is not written again
- **THEN** `moon run rollway:schema-generated` fails, naming the generated file that differs

#### Scenario: Each example reads as Rollway's rules read it

- **WHEN** each example of each event of `schema/v1/` is read by Rollway's rules
- **THEN** each example of the eleven events of the plan reads as an act, and each example of `v1.ElaborationProposed` and `v1.ElaborationAnswered` reads as no act

### Requirement: The store speaks version 1 alone, and a bolt's hold and release name their maker

Rollway SHALL open each store speaking version 1 alone, and naming `by` as the maker of `v1.BoltHeld` and `v1.BoltReleased`, as the cloud names them. The store SHALL refuse a commit that holds an event of another version, naming the store, the event and its version, and SHALL hold nothing of that commit.

#### Scenario: A commit of another version

- **WHEN** the store `rollway_local` is given `v1.BoltHeld` and `v2.BoltHeld` in one commit
- **THEN** the commit is refused naming `rollway_local`, `v2.BoltHeld` and version 2, and the store holds neither event

#### Scenario: The makers of the store's events

- **WHEN** the makers that Rollway gives at the opening of its store are read
- **THEN** `v1.BoltHeld` and `v1.BoltReleased` each name `by`, and no other event names a maker

### Requirement: An act is judged at the head of the host's copy before it is committed

Rollway SHALL judge each act by its rules against the plan and its proposals that the tables of the host's copy hold at its head. A refused act SHALL commit nothing, and SHALL give the rule, its words and its offer. A taken act SHALL commit its one event.

#### Scenario: A refused act

- **WHEN** a proposal for `boomdrivedev/rollway` is written, while a proposal that covers `boomdrivedev/rollway` waits in the store
- **THEN** the act is refused under `repository-waits`, and the store holds the events that it held before

#### Scenario: A taken act

- **WHEN** a proposal is written to an empty store
- **THEN** the store holds one `v1.ProposalMade`, and its tables hold the proposal, waiting

### Requirement: The tables hold the plan as the rules leave it in the store's order

The store's tables SHALL hold the plan and its proposals that Rollway's rules leave, judging the act of each event in the store's order against what the events before it left. Each event SHALL change the tables only as its act changes the plan and its proposals, and by what the event adds: a proposal's place, point and reasons, an answer's notes and signature, a unit's place and branch, and where a unit or a bolt landed.

#### Scenario: Read back as written

- **WHEN** a proposal that makes a bolt with two units is made and approved, and one unit is then started and merged
- **THEN** the tables give the bolt open at the head of its repository's line, made by the proposal, the merged unit with its place, branch and revision, the other unit queued, and the proposal approved

#### Scenario: Any sequence of acts

- **WHEN** any sequence of acts is committed to a store in turn, each whether the rules take it or not
- **THEN** after each event, the plan and the proposals that the tables give equal those that the rules give, judging the same acts in the same order and passing over each act that they refuse

### Requirement: An event that the rules refuse in the store's order is passed over

Where Rollway's rules refuse an event's act against what the events before it in the store's order left, the store SHALL pass the event over. The tables of the plan and its proposals SHALL stay as they were, and `passed_over` SHALL hold the event's number in the store's order, its name, the rule and its words, the client id of the copy that committed it, the proposal, bolt and unit that it names, and the place, the member and the signature that it gives.

#### Scenario: Two hosts propose for one repository

- **WHEN** the store's order holds two `v1.ProposalMade` for `boomdrivedev/rollway`, each made at the same head on its own host
- **THEN** the tables hold the first proposal, waiting, and no row of the second, and `passed_over` holds the second event under `repository-waits`, with the client id of the second host's copy, the second proposal's id and its place

#### Scenario: What an event passed over names

- **WHEN** the store's order holds two `v1.BoltHeld` of one open bolt, each by a member on their own host, and two `v1.ProposalChanged` numbered 1 of one waiting proposal, each signed by a member
- **THEN** `passed_over` holds the second hold under `bolt-held`, with its bolt, its member and no place, and the second change under `change-out-of-order`, with its proposal, its signature and no place, each with the client id of the copy that committed it

### Requirement: An intent's next elaboration stays in the store's log

The store SHALL keep `v1.ElaborationProposed` and `v1.ElaborationAnswered` in its log, and neither SHALL change a table of the plan, its proposals, or `passed_over`.

#### Scenario: An elaboration proposed

- **WHEN** `v1.ElaborationProposed` is committed to a store that holds a waiting proposal
- **THEN** the store's log holds the event, and its tables are as they were before it

### Requirement: A command holds the store only while it reads or writes it

Rollway SHALL open a drive's store only to read it or to write one act, and SHALL shut it after. While another process holds the store, Rollway SHALL wait for it up to 30 seconds, then refuse, naming the store and that another process holds it.

#### Scenario: Two writes at once

- **WHEN** one write holds the drive's store, and a second write opens it
- **THEN** the second waits, writes its act once the first shuts the store, and the store holds both events

#### Scenario: A store held past the wait

- **WHEN** another process holds the store `rollway_local` for longer than 30 seconds
- **THEN** the write is refused, naming `rollway_local` and that another process holds it

### Requirement: A write waits for its events to reach the cloud

Where the store has a backend, a write SHALL wait for its events to reach the cloud, up to 30 seconds, before it shuts the store. An event not pushed by then SHALL stay on the host's copy, and the write SHALL answer as it would have.

#### Scenario: A write while the cloud does not answer

- **WHEN** an act is written to a drive that an account's `host.toml` names, and the cloud does not answer
- **THEN** the write takes the act once the wait of 30 seconds ends, and the host's copy holds its event, waiting to be pushed
