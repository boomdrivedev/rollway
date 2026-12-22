# Proposal

## Why

A repository is in at most one waiting proposal, so two members' work on one repository is in one proposal (`a-repository-is-in-at-most-one-waiting-proposal`). That proposal has one part for each owner of the intents its work comes from. Each part takes its own yes from any member with access, and the plan changes once every part has a yes (`a-proposal-takes-a-yes-for-each-owners-part`). Today Rollway answers a proposal whole: one `v1.ProposalAnswered` approves all of it, and a send back ends it. The cloud has defined and published version 5 of Rollway's schema, whose `v5.ProposalPartsSet` records a proposal's parts and whose `v5.PartAnswered` records one part's signed answer. Rollway's half is to compute the parts, judge each part's answer and change the plan at the last yes.

## What Changes

- Rollway's store speaks versions 1, 2, 4 and 5 of Rollway's schema. It takes `schema/v5/` from `boomdrivedev/schemas`, byte for byte, with the Rust that weir's generator writes from it.
- A planning run puts each unit of a proposal in the part of the owner of each intent it comes from, by code, from the brief's owners of intents. A unit whose intents have no owner is in the part of no owner. A bolt is in each part that has a unit in it. The run writes the proposal's parts with each act that makes the proposal or joins work to it. `rollway propose` writes one part of no owner with the proposal of a draft.
- Rollway's rules judge a parts set and each part's answer. A part's newest answer stands while the part is as that answer read it. The plan changes, all or none, at the answer that leaves every part with a yes or a drop that stands. A part's send back leaves the proposal waiting and keeps the yes of each other part. A part's drop keeps its work out of the plan. A proposal with no parts set has one part of no owner. **BREAKING**: the rules refuse a whole `v1.ProposalAnswered` on a proposal whose parts are set or whose part was answered.
- A planning run asks again where each claim of a sent-back part's new units goes, with the send back's notes, and puts its answer in the waiting proposal in their place.
- `rollway approve`, `rollway send-back` and `rollway drop` answer one part, named with `--part` where the proposal has several. Each writes one signed `v5.PartAnswered`.
- `rollway proposals` gives each waiting proposal's parts and where each stands. A proposal's sheet gives each part, its owner, intents, bolts and units, and its answer with the key that signed it and whether its signature verifies.
- The rules judge `v5.BoltUnowned` as the bolt's newest owner, none, because its owner left. `rollway plan` and the sheet say so.
- The store's tables keep each parts set and each part's answer.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: the store speaks versions 1, 2, 4 and 5. The tables keep each proposal's parts and each part's answer.
- `browser-rules`: an act is an event of version 1, 2, 4 or 5 of Rollway's store.
- `proposal-rules`: a proposal's parts, each part's answer, the plan's change at the last yes, a part's send back and drop, and a whole answer refused on a proposal with parts.
- `plan-rules`: a bolt left with no owner because its owner left.
- `planning-runs`: the run gives each unit its parts and writes them with the act that makes or joins the work, and places a sent-back part's work again.
- `member-answers`: an answer is one part's, named by its owner, and the sheet checks each part's answer.
- `proposal-commands`: a draft's proposal has one part, the list gives each proposal's parts, and the sheet gives each part.
- `plan-commands`: the plan gives a bolt left with no owner because its owner left.

## Impact

- `schema/v5/` and `crates/rollway/src/events/` (generated), and the store's opening at versions 1, 2, 4 and 5.
- `crates/rules`: the acts of a parts set, a part's answer and a bolt left with no owner, the standing's parts and answers, the judge, the table of cases, the property generators, and the WebAssembly cases.
- `crates/rollway`: the parts' choice and the writes of `rollway planning propose`, the walk's questions of a sent-back part, `rollway propose`'s parts, the answer commands, the tables and their reader, `rollway proposals`, the sheet and `rollway plan`, and their tests.
- `plugins/claude-code/skills/using-rollway/SKILL.md` and `README.md`: the answer of one part.
- The cloud: no change. It speaks version 5 and publishes it from its change `a-proposal-takes-a-yes-for-each-owners-part`. A launcher gives a repository with a sent-back part as due, with the reason `proposal-back`.
- Boom: the decisions that this design makes, each proposed with this change.
