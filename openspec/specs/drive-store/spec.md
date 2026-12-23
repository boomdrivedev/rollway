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

### Requirement: A store that host.toml does not list stays on the host

The store SHALL sync only where the `host.toml` that names its drive lists `rollway` among the drive's `stores`. Where the drive's `stores` does not list `rollway`, or is not given, the store SHALL have no backend, and SHALL open, take each act and be read as any other, on the host alone.

#### Scenario: The drive lists no store of Rollway's

- **WHEN** an act is written to a drive that an account's `host.toml` names with no `stores`, with `stores = []`, or with `stores = ["timber"]`
- **THEN** the store takes the act with no backend and waits for no push, and a read gives the act

### Requirement: The store's events are the published schema that Rollway pins

The store's events SHALL be `stores/rollway/` of the copy of `boomdrivedev/schemas` that Rollway's devenv shell pins, one folder for each version with its shared definitions, and `marks.json` beside them. The repository SHALL hold no schema folder of its own. The Rust that reads and writes the events SHALL be what weir's generator writes from that copy into Rollway's rules, which the command line takes from them (`a-tool-builds-each-schema-only-from-its-pinned-set`, `each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: The pinned copy and its Rust

- **WHEN** the devenv shell pins `boomdrivedev/schemas` at `ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736`
- **THEN** `moon run rollway:schema-generated` passes, and the generated Rust holds versions 1, 2, 3, 4 and 5

#### Scenario: A schema changed and its Rust not

- **WHEN** the pin moves to a commit whose `stores/rollway/` differs, and the Rust is not written again
- **THEN** `moon run rollway:schema-generated` fails, naming the generated file that differs

#### Scenario: Each example reads as Rollway's rules read it

- **WHEN** each example of each event of the Rust's list of names is read by Rollway's rules
- **THEN** `v3.RepositoriesPlanned`, which Rollway does not write, reads as no act, and each example of each of the other twenty-two events reads as the act of its event: the eleven of version 1's plan, `v1.ElaborationProposed`, `v1.ElaborationAnswered`, version 2's three unit runs as version 1's, `v2.BoltPolicySet`, `v2.BoltApproved`, `v4.BoltOwned`, `v5.ProposalPartsSet`, `v5.PartAnswered` and `v5.BoltUnowned`

### Requirement: The store speaks versions 1, 2, 4 and 5, and a bolt's hold and release name their maker

Rollway SHALL open each store speaking versions 1, 2, 4 and 5, each of which `marks.json` of the pinned copy marks stable, and naming `by` as the maker of `v1.BoltHeld` and `v1.BoltReleased`, as the cloud names them. The store SHALL refuse a commit that holds an event of another version, naming the store, the event and its version, and SHALL hold nothing of that commit.

#### Scenario: A commit of another version

- **WHEN** the store `rollway_local` is given `v1.BoltHeld` and `v3.BoltHeld` in one commit
- **THEN** the commit is refused naming `rollway_local`, `v3.BoltHeld` and version 3, and the store holds neither event

#### Scenario: The makers of the store's events

- **WHEN** the makers that Rollway gives at the opening of its store are read
- **THEN** `v1.BoltHeld` and `v1.BoltReleased` each name `by`, and no other event names a maker, `v2.BoltPolicySet`, `v2.BoltApproved`, `v4.BoltOwned` and each event of version 5 among them

#### Scenario: A policy and an approval in one commit

- **WHEN** the store `rollway_local` is given the first example of `v2.BoltPolicySet` and the first example of `v2.BoltApproved` in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

#### Scenario: A proposal and a bolt's owner in one commit

- **WHEN** the store `rollway_local` is given a `v1.ProposalMade` that makes a bolt, and a `v4.BoltOwned` of that bolt, in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

#### Scenario: A proposal and its parts in one commit

- **WHEN** the store `rollway_local` is given a `v1.ProposalMade` and a `v5.ProposalPartsSet` of that proposal at change 0, in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

### Requirement: Each act of a write is judged at the head of the host's copy before the write commits

Rollway SHALL judge each act of a write by its rules, in the write's order. It SHALL judge each act against the plan and its proposals that the tables of the host's copy hold at its head, as the acts before it in the write leave them. Where the rules refuse an act, the write SHALL commit nothing, and SHALL give the rule, its words and its offer. Where the rules take each act, the write SHALL commit the acts' events in one commit.

#### Scenario: A refused act

- **WHEN** a proposal for `boomdrivedev/rollway` is written, while a proposal that covers `boomdrivedev/rollway` waits in the store
- **THEN** the act is refused under `repository-waits`, and the store holds the events that it held before

#### Scenario: A taken act

- **WHEN** a proposal is written to an empty store
- **THEN** the store holds one `v1.ProposalMade`, and its tables hold the proposal, waiting

#### Scenario: A write whose second act is refused

- **WHEN** a write gives a proposal that makes a bolt, then that bolt's owner set under another repository
- **THEN** the write is refused under `bolt-of-another-repository`, and the store holds the events that it held before

#### Scenario: A proposal and its bolt's owner in one write

- **WHEN** a write gives a proposal that makes a bolt, then that bolt's owner set, to an empty store
- **THEN** the store holds the `v1.ProposalMade` and then the `v4.BoltOwned`, and its tables hold the proposal waiting and the bolt's owner

### Requirement: The tables hold the plan as the rules leave it in the store's order

The store's tables SHALL hold the plan, its proposals with their parts and answers, and each bolt's owner that Rollway's rules leave, judging each event's act in the store's order against what the events before it left. Each event SHALL change them only as its act does, and by what it adds: a proposal's place, point and reasons, an answer's notes, each act's signature, a unit's place and branch, where a unit or a bolt landed, a policy's setter, a bolt owner's branch, and each event's time.

#### Scenario: Read back as written

- **WHEN** a proposal that makes a bolt with two units is made and approved, and one unit is then started and merged
- **THEN** the tables give the bolt open at the head of its repository's line, made by the proposal, the merged unit with its place, branch and revision, the other unit queued, and the proposal approved

#### Scenario: A policy and two approvals read back

- **WHEN** an open bolt is set manual by `member-7f3a`, then approved at one head by `member-7f3a` and at the same head by `member-91c2`
- **THEN** the tables give the bolt manual, set by `member-7f3a` at the policy's time, and both approvals in the store's order, each with its artifact, its approver, its time and its signature

#### Scenario: A unit's run of version 2

- **WHEN** a queued unit is started by a `v2.UnitStarted` and merged by a `v2.UnitMerged`, each with its `seq`
- **THEN** the tables give the unit merged with its place, branch and revision, as the same runs of version 1 give it

#### Scenario: A bolt's owner read back

- **WHEN** a proposal that makes a bolt is made with that bolt's owner from `intent`, the bolt is then owned again from `drive`, and the proposal is approved
- **THEN** the tables give the bolt open, with its newest owner, from `drive`, and the branch and the time of the second `v4.BoltOwned`

#### Scenario: A proposal's parts and answers read back

- **WHEN** a proposal is made with two parts, member A's and member B's, A's part is sent back with notes and then approved, and B's part is approved
- **THEN** the tables give the proposal approved, its parts set with each part's owner, intents, bolts and units, and each part's answers in the store's order, each with its notes, signature and time, and the standing's reader gives each part's newest answer

#### Scenario: A bolt left with no owner read back

- **WHEN** an open bolt owned by member A from `intent` is left with no owner by a `v5.BoltUnowned`
- **THEN** the tables give the bolt with no owner, from `left`, with no intent, and the branch and the time of the `v5.BoltUnowned`

#### Scenario: Any sequence of acts

- **WHEN** any sequence of acts is committed to a store in turn, each whether the rules take it or not
- **THEN** after each event, the plan, the proposals with their parts and answers, and the owners that the tables give equal those that the rules give, judging the same acts in the same order and passing over each act that they refuse

### Requirement: An event that the rules refuse in the store's order is passed over

Where Rollway's rules refuse an event's act against what the events before it in the store's order left, the store SHALL pass the event over. The tables of the plan and its proposals SHALL stay as they were, and `passed_over` SHALL hold the event's number in the store's order, its name, the rule and its words, the client id of the copy that committed it, the proposal, bolt and unit that it names, and the place, the member and the signature that it gives.

#### Scenario: Two hosts propose for one repository

- **WHEN** the store's order holds two `v1.ProposalMade` for `boomdrivedev/rollway`, each made at the same head on its own host
- **THEN** the tables hold the first proposal, waiting, and no row of the second, and `passed_over` holds the second event under `repository-waits`, with the client id of the second host's copy, the second proposal's id and its place

#### Scenario: What an event passed over names

- **WHEN** the store's order holds two `v1.BoltHeld` of one open bolt, each by a member on their own host, and two `v1.ProposalChanged` numbered 1 of one waiting proposal, each signed by a member
- **THEN** `passed_over` holds the second hold under `bolt-held`, with its bolt, its member and no place, and the second change under `change-out-of-order`, with its proposal, its signature and no place, each with the client id of the copy that committed it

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

### Requirement: Rollway names each event by the Rust that weir writes

Rollway's rules and its command line SHALL take each event's name from the Rust that weir writes from the pinned copy, and no expression of their code outside tests SHALL spell an event's name. Each reading of the store that selects events by name SHALL select each event that the rules read as its act, and a test SHALL hold each such selection to the Rust's list of names.

#### Scenario: A unit's landing selects each merge

- **WHEN** the tests read which events of the Rust's list of names the rules read as a unit's merge
- **THEN** they are the events that a unit's landing selects, `v1.UnitMerged` and `v2.UnitMerged`

#### Scenario: The sheet selects each answer

- **WHEN** the tests read which events of the Rust's list of names the rules read as a whole answer, and which as a part's answer
- **THEN** the one is `v1.ProposalAnswered` and the other `v5.PartAnswered`, the events that a proposal's sheet selects
