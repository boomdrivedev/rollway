# Proposal

## Why

Two hosts can each take an act at their own head, and the sync then puts one after the other. Where Rollway's rules refuse the later act in the store's order, the store passes its event over, and `passed_over` keeps its number, name, rule and words. No command reads that table, so a member or an agent whose act was passed over never learns of it. An agent that made a proposal on one host sees it gone after a sync, and no read says why. A repository is in at most one waiting proposal (`a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`), so two proposals made at once on two hosts for one repository leave one of them never taken. A member's yes is signed and recorded in Rollway (`a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1`), so a yes that the store passed over must show whose key signed it. The narrative `rollway-the-familys-planning-tool@3a151fcc3bf6` holds both.

## What Changes

- `passed_over` keeps, beside each event's number, name, rule and words, the client id of the host's copy that committed the event, the proposal, bolt and unit that it names, and who made it: the place, the member or the signature that the event gives. The materializer that passes an event over writes them, from the event as the log holds it.
- Each read gives each act passed over on what it shows: its number and event, what it is on, who took it, on which host, the rule and its words, as text and in `--json`. The host is the client id of the copy that took the act, marked where it is this host's own copy. A signed act names the SHA-256 fingerprint of the key that its signature carries.
- `rollway plan` gives, after the repositories, the acts passed over on bolts and units.
- `rollway proposals` gives, after the list, the acts passed over on the proposals that it lists, and each proposal made and never taken. With `--all`, it gives every act passed over on a proposal.
- `rollway show` gives, after a proposal's changes, the acts passed over on that proposal. It takes the id, or a prefix, of a proposal made and never taken, and answers its acts passed over, the proposal marked passed over.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: `passed_over` keeps the copy that committed each event, what it names, and who made it.
- `plan-commands`: each read gives an act passed over in one form, and the plan gives the acts passed over on bolts and units.
- `proposal-commands`: the list of proposals and the sheet give the acts passed over on proposals, a proposal made and never taken among them, and `rollway show` names such a proposal.

## Impact

- `crates/rollway/src/store/`: `passed_over` gains its columns, which the materializer writes from the event and the reader gives back. A read gives the copy's own client id. A store opened after the change builds its tables again from its log, as LiveStore does when a table changes.
- `crates/rollway/src/commands/` and `src/sheet.rs`: the plan, the list of proposals and the sheet draw the acts passed over, and `rollway show` names a proposal never taken.
- `crates/rollway/tests/properties.rs`: the property of the store holds the new columns too.
- No change to `crates/rules`, to the store's events, or to `schema/`.
- Out of scope: the page, the cloud's planning object, and a host's name for a client id. The sheet that `rollway propose` answers and that `rollway approve`, `send-back` and `drop` tell the member stays as it is.
