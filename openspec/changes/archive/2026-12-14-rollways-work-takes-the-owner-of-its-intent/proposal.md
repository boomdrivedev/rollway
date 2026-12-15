# Proposal

## Why

An item has one owner or none (`an-item-has-one-owner-or-none`). An intent's owner is the member who made it, a bolt takes the member whom the drive names for new bolts in its repository or else its intent's owner, and a unit takes its bolt's owner (`work-takes-the-owner-of-the-intent-it-comes-from`). Rollway makes every bolt and unit of a drive, and today none of them has an owner. Its brief names no intent's owner, its store records none, and its commands show none. The cloud defines the event that records a bolt's owner, `v4.BoltOwned`, in its change `each-item-shows-its-owner-and-where-it-came-from`, and its page shows each owner that Rollway records. Rollway is the one tool that can set the owner.

## What Changes

- Rollway's store speaks versions 1 and 4 of Rollway's schema. It takes `schema/v4/` from `boomdrivedev/schemas`, byte for byte, with the Rust that weir's generator writes from it.
- A planning run's brief gives each intent's owner, a member or none, and, for each due repository, the member whom the drive names for its new bolts, or none.
- A planning run gives each new bolt that it proposes an owner. The owner is the drive's member for the bolt's repository. Where the drive names none, the owner is the one owner of the intents that the bolt's units serve. Where those intents have no owner, or more than one, the bolt has none. The run writes one `v4.BoltOwned` for the bolt in the same commit as the act that proposes the bolt.
- Rollway's rules judge `v4.BoltOwned`. They take it for an open bolt of the plan, or for a bolt that a waiting proposal makes, of the event's repository. The standing holds each bolt's newest owner, where it came from and its intent.
- The store's tables keep each bolt's owner, with the branch and the time that the event gives.
- A write commits the events of its acts together, judged in order, or commits nothing.
- `rollway plan` and a proposal's sheet show each bolt's owner and where it came from, or that it has no owner, or that Rollway recorded none. Each unit of a bolt shows its bolt's owner.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: the store speaks versions 1 and 4. A write commits the events of its acts in one commit, or nothing. The tables keep each bolt's owner.
- `plan-rules`: the rules judge a bolt's owner set, and the standing holds each bolt's owner.
- `browser-rules`: an act is an event of version 1 or version 4 of Rollway's store.
- `planning-runs`: the brief gives the owners of intents and of new bolts. The run gives each new bolt an owner, and writes the owner with the act that proposes the bolt.
- `plan-commands`: the plan gives each bolt's owner, and each unit its bolt's owner.
- `proposal-commands`: the sheet gives each bolt's owner.

## Impact

- `schema/v4/` and `crates/rollway/src/events/` (generated), and the store's opening at versions 1 and 4.
- `crates/rules`: the act of a bolt's owner, the standing's owners, the table of cases, the property generators, and the WebAssembly cases.
- `crates/rollway`: the brief and its table of cases, the owner choice and the writes of `rollway planning propose`, the store's write of several acts, the tables and their reader, `rollway plan` and the sheet, and their tests.
- `plugins/boomdrive/kinds/plan@1`: no change. The run's prompts do not choose an owner. Code chooses it.
- The cloud: no change. It speaks version 4 and shows each owner from its change `each-item-shows-its-owner-and-where-it-came-from`. A launcher composes the brief's owners. The drive's Defaults page gives the drive's member, and Boom gives each intent's maker.
- Boom: a new version of `a-planning-run-takes-booms-part-of-its-brief-from-its-launch`, and the decision `a-planning-run-gives-each-new-bolt-its-owner-as-it-proposes-it`, each proposed with this change.
