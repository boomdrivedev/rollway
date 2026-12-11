## MODIFIED Requirements

### Requirement: An event that the rules refuse in the store's order is passed over

Where Rollway's rules refuse an event's act against what the events before it in the store's order left, the store SHALL pass the event over. The tables of the plan and its proposals SHALL stay as they were, and `passed_over` SHALL hold the event's number in the store's order, its name, the rule and its words, the client id of the copy that committed it, the proposal, bolt and unit that it names, and the place, the member and the signature that it gives.

#### Scenario: Two hosts propose for one repository

- **WHEN** the store's order holds two `v1.ProposalMade` for `boomdrivedev/rollway`, each made at the same head on its own host
- **THEN** the tables hold the first proposal, waiting, and no row of the second, and `passed_over` holds the second event under `repository-waits`, with the client id of the second host's copy, the second proposal's id and its place

#### Scenario: What an event passed over names

- **WHEN** the store's order holds two `v1.BoltHeld` of one open bolt, each by a member on their own host, and two `v1.ProposalChanged` numbered 1 of one waiting proposal, each signed by a member
- **THEN** `passed_over` holds the second hold under `bolt-held`, with its bolt, its member and no place, and the second change under `change-out-of-order`, with its proposal, its signature and no place, each with the client id of the copy that committed it
