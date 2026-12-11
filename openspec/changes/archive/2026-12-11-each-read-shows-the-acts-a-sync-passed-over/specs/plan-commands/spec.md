## ADDED Requirements

### Requirement: A read gives each act passed over with who took it, on which host, its rule and its words

Where a read gives an act that the store passed over, it SHALL give, in the store's order, the event's number and name, the proposal, bolt and unit that it is on, who took it, the client id of the copy that took it and whether that copy is this host's own, the rule and its words, as text and as `passed_over` of its JSON. Who took it SHALL be the place, the member, or the SHA-256 fingerprint of the key that the signature carries, as the event gives them.

#### Scenario: A hold passed over that another host took

- **WHEN** `rollway plan` is run, and then `rollway --json plan`, on a store whose order holds two `v1.BoltHeld` of one open bolt, the second by the member `m2`, committed by another host's copy
- **THEN** the text gives the second hold's number, `v1.BoltHeld`, the bolt by its name, the member `m2`, the other copy's client id, `bolt-held` and its words, and the JSON's `passed_over` gives the same, marked as no act of this host

#### Scenario: A signed act passed over names its key

- **WHEN** `rollway --json show` is run for a waiting proposal whose second `v1.ProposalChanged` numbered 1 the store passed over, signed by a member's key on this host
- **THEN** its `passed_over` gives that change with the SHA-256 fingerprint of the key that its signature carries, no place and no member, marked as an act of this host

### Requirement: The plan gives the acts passed over on bolts and units

`rollway plan` SHALL give, after the repositories, each act that the store passed over that is on no proposal: each event but `v1.ProposalMade`, `v1.ProposalChanged` and `v1.ProposalAnswered`, in the store's order. It SHALL name each bolt and unit by its name where the plan holds it, else by its id. Where the store passed over no such act, it SHALL give none, and its JSON's `passed_over` SHALL be empty.

#### Scenario: A hold and a proposal passed over

- **WHEN** the store passed over a `v1.BoltHeld` of an open bolt and a `v1.ProposalMade`, and the plan is read
- **THEN** the plan gives the hold among its acts passed over, naming the bolt by its name, and gives nothing of the proposal

#### Scenario: No act passed over

- **WHEN** the plan is read, with `--json`, from a store that passed over no event
- **THEN** the text gives no act passed over, and the JSON's `passed_over` is empty
