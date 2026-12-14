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

### Requirement: The store's events are versions 1 and 2 of the published schema for Rollway

The store's events SHALL be versions 1 and 2 of Rollway's schema as boomdrive-cloud defines them and `boomdrivedev/schemas` publishes them: version 1's thirteen events and version 2's five, with each version's shared definitions, held in `schema/v1/` and `schema/v2/` byte for byte as the published copy holds them. The Rust that reads and writes the events SHALL be what weir's generator writes from `schema/`.

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/UnitAdded.schema.json`, and its Rust is not written again
- **THEN** `moon run rollway:schema-generated` fails, naming the generated file that differs

#### Scenario: Each example reads as Rollway's rules read it

- **WHEN** each example of each event of `schema/v1/` and `schema/v2/` is read by Rollway's rules
- **THEN** each example of each of the eighteen events reads as an act: the eleven of version 1's plan, `v1.ElaborationProposed`, `v1.ElaborationAnswered`, version 2's three unit runs as version 1's, `v2.BoltPolicySet` and `v2.BoltApproved`

### Requirement: The store speaks versions 1 and 2, and a bolt's hold and release name their maker

Rollway SHALL open each store speaking versions 1 and 2, and naming `by` as the maker of `v1.BoltHeld` and `v1.BoltReleased`, as the cloud names them. The store SHALL refuse a commit that holds an event of another version, naming the store, the event and its version, and SHALL hold nothing of that commit.

#### Scenario: A commit of another version

- **WHEN** the store `rollway_local` is given `v1.BoltHeld` and `v3.BoltHeld` in one commit
- **THEN** the commit is refused naming `rollway_local`, `v3.BoltHeld` and version 3, and the store holds neither event

#### Scenario: The makers of the store's events

- **WHEN** the makers that Rollway gives at the opening of its store are read
- **THEN** `v1.BoltHeld` and `v1.BoltReleased` each name `by`, and no other event names a maker, `v2.BoltPolicySet` and `v2.BoltApproved` among them

#### Scenario: A policy and an approval in one commit

- **WHEN** the store `rollway_local` is given the first example of `v2.BoltPolicySet` and the first example of `v2.BoltApproved` in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

### Requirement: An act is judged at the head of the host's copy before it is committed

Rollway SHALL judge each act by its rules against the plan and its proposals that the tables of the host's copy hold at its head. A refused act SHALL commit nothing, and SHALL give the rule, its words and its offer. A taken act SHALL commit its one event.

#### Scenario: A refused act

- **WHEN** a proposal for `boomdrivedev/rollway` is written, while a proposal that covers `boomdrivedev/rollway` waits in the store
- **THEN** the act is refused under `repository-waits`, and the store holds the events that it held before

#### Scenario: A taken act

- **WHEN** a proposal is written to an empty store
- **THEN** the store holds one `v1.ProposalMade`, and its tables hold the proposal, waiting

### Requirement: The tables hold the plan as the rules leave it in the store's order

The store's tables SHALL hold the plan and its proposals that Rollway's rules leave, judging the act of each event in the store's order against what the events before it left. Each event SHALL change the tables only as its act changes the plan and its proposals, and by what the event adds: a proposal's place, point and reasons, an answer's notes and signature, a unit's place and branch, where a unit or a bolt landed, who set a bolt's policy and when, and an approval's time and signature.

#### Scenario: Read back as written

- **WHEN** a proposal that makes a bolt with two units is made and approved, and one unit is then started and merged
- **THEN** the tables give the bolt open at the head of its repository's line, made by the proposal, the merged unit with its place, branch and revision, the other unit queued, and the proposal approved

#### Scenario: A policy and two approvals read back

- **WHEN** an open bolt is set manual by `member-7f3a`, then approved at one head by `member-7f3a` and at the same head by `member-91c2`
- **THEN** the tables give the bolt manual, set by `member-7f3a` at the policy's time, and both approvals in the store's order, each with its artifact, its approver, its time and its signature

#### Scenario: A unit's run of version 2

- **WHEN** a queued unit is started by a `v2.UnitStarted` and merged by a `v2.UnitMerged`, each with its `seq`
- **THEN** the tables give the unit merged with its place, branch and revision, as the same runs of version 1 give it

#### Scenario: Any sequence of acts

- **WHEN** any sequence of acts is committed to a store in turn, each whether the rules take it or not
- **THEN** after each event, the plan and the proposals that the tables give equal those that the rules give, judging the same acts in the same order and passing over each act that they refuse

### Requirement: An event that the rules refuse in the store's order is passed over

Where Rollway's rules refuse an event's act against what the events before it in the store's order left, the store SHALL pass the event over. The tables of the plan and its proposals SHALL stay as they were, and `passed_over` SHALL hold the event's number in the store's order, its name, the rule and its words.

#### Scenario: Two hosts propose for one repository

- **WHEN** the store's order holds two `v1.ProposalMade` for `boomdrivedev/rollway`, each made at the same head on its own host
- **THEN** the tables hold the first proposal, waiting, and no row of the second, and `passed_over` holds the second event under `repository-waits`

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
