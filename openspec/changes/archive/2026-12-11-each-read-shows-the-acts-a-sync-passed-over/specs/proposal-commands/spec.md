## ADDED Requirements

### Requirement: The list of proposals gives the acts passed over on proposals

`rollway proposals` SHALL give, after the proposals that it lists, each act on a proposal that the store passed over, a `v1.ProposalMade`, `v1.ProposalChanged` or `v1.ProposalAnswered`, whose proposal waits or is one that the store never took, in the store's order. Given `--all`, it SHALL give each act on a proposal that the store passed over.

#### Scenario: A proposal made on two hosts

- **WHEN** the store's order holds two `v1.ProposalMade` for `boomdrivedev/rollway`, the second made by a place on another host, and the proposals are listed
- **THEN** the list gives the first proposal, waiting, and gives the second's making among its acts passed over, with its place, the other copy's client id, `repository-waits` and its words

#### Scenario: An answer passed over on an answered proposal

- **WHEN** the store passed over a second `v1.ProposalAnswered` of an approved proposal, and the proposals are listed, then listed with `--all`
- **THEN** the first list gives no act passed over, and the second gives that answer under `proposal-not-waiting`

### Requirement: The sheet gives the acts passed over on its proposal

`rollway show` SHALL give, after a proposal's changes, each act that the store passed over that names the proposal, in the store's order.

#### Scenario: Two changes numbered 1

- **WHEN** a waiting proposal's two `v1.ProposalChanged` numbered 1 are in the store's order, each from its own host, and the proposal is shown
- **THEN** the sheet gives the first among its changes, and the second among its acts passed over under `change-out-of-order`, with the client id of the copy that took it

### Requirement: A proposal that the store never took is shown by its acts passed over

`rollway show` SHALL take the id, or a prefix of it, of a proposal that an act passed over names and the store does not hold. It SHALL answer the proposal marked passed over, with each act passed over that names it, and SHALL exit 0.

#### Scenario: The proposal of two that the store never took

- **WHEN** the store's order holds two `v1.ProposalMade` for `boomdrivedev/rollway`, each made on its own host, and the second is shown by a prefix of its id
- **THEN** it exits 0, and gives the second proposal marked passed over, with its making under `repository-waits`, its place and the client id of the copy that took it

## MODIFIED Requirements

### Requirement: A command names a proposal by its id or a prefix of it

A command that names a proposal SHALL take its id, or a prefix of the id that names one proposal of the drive. For `rollway show`, the proposals of the drive SHALL include each proposal that an act passed over names and the store does not hold. A command SHALL refuse a prefix that names no proposal, or several, naming the prefix and each proposal that it names, before it asks for a key or writes anything.

#### Scenario: A prefix of two proposals

- **WHEN** a proposal is named by a prefix that two proposals' ids share
- **THEN** the command is refused naming the prefix and both ids

#### Scenario: A prefix of a proposal held and one never taken

- **WHEN** `rollway show` is given a prefix that a waiting proposal's id and the id of a proposal that the store never took share
- **THEN** it is refused naming the prefix and both ids
