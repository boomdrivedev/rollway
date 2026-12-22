# Design

## Context

See proposal.md for why.

**What stands.** Rollway's store speaks version 1 alone (`schema/v1/`, `crates/rollway/src/events/`). No event of version 1 names an owner. A proposal's `bolt` gives an id, a repository, a name, a goal and whether it is new. The rules' standing (`crates/rules/src/plan.rs`) holds the plan, the proposals and the next elaborations. A planning run's brief (`crates/rollway/src/planning/brief.rs`) gives each due repository's reasons and claims, each claim's intents with their states, the due intents and the kinds. It names no owner. `DriveStore::write` judges one act at the head of the host's copy and commits its one event. `rollway planning propose` writes its acts one at a time: the proposal, or each change that joins a waiting proposal, and each elaboration. `rollway plan` and `rollway show` draw bolts and units with no owner.

**The cloud's side.** boomdrive-cloud's change `each-item-shows-its-owner-and-where-it-came-from` adds version 4 of Rollway's schema. Its one event, `v4.BoltOwned`, "A bolt's owner set", needs `rollway.plan`. It requires `bolt`, `repository`, `branch`, `owner` (a member's id, or null for none), `from` (`drive`, `intent` or `plan`), `intent` (the intent whose owner it took, or null) and `at`. The cloud's store judges no owner. Its page takes each bolt's newest owner by repository and branch, and a unit's owner is its bolt's. That change publishes version 4 to `boomdrivedev/schemas` with each apply. It leaves Rollway's half, the choice of an owner and its event, to this change.

**What binds this design.** It relies on these accepted claims: `work-takes-the-owner-of-the-intent-it-comes-from`, `an-item-has-one-owner-or-none`, `rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone`, `planning-objects-are-fixed-in-code`, `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`, `rollways-store-builds-from-a-copy-of-the-clouds-schema-until-production-publishes-it`, `a-released-schema-version-never-changes`, `each-stores-events-have-one-schema-and-one-generator`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`, `a-tool-opens-its-store-for-a-drive-through-weir-resident`, `a-rollway-command-opens-its-store-only-to-read-or-write-it`, `rollways-rules-judge-each-act-against-the-plan-as-it-stands`, `rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order`, `rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun`, `tables-are-livestores-wherever-they-are-read`, `each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows`, `a-planning-launch-reads-the-drive-only-through-its-brief`, `a-planning-run-takes-booms-part-of-its-brief-from-its-launch`, `a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model`, `boom-keeps-each-intent`, `everything-done-for-an-intent-names-it-by-version`, `each-tool-records-the-acts-on-what-it-owns`, `wrong-input-is-one-table-of-cases-for-each-input`, `a-rule-over-every-input-is-one-property-test`, `logic-is-tested-as-units-and-few-tests-run-the-binary` and `a-code-comment-says-its-point-or-names-a-claim`.

The brief gains the drive's member for each repository's new bolts. That member is the drive's setting and not Boom's part. So this design proposes new versions of `a-planning-launch-reads-the-drive-only-through-its-brief` and `a-planning-run-takes-booms-part-of-its-brief-from-its-launch`, which name the owners that the brief gives. It also proposes the decision `a-planning-run-gives-each-new-bolt-its-owner-as-it-proposes-it` (decisions 3 and 4). Each claim waits for the person's accept in Boom.

## Goals / Non-Goals

**Goals:**

- Each new bolt that a planning run proposes has an owner, a member or none, with where it came from, in an event that the cloud speaks.
- Rollway's rules, tables and commands hold and show each bolt's owner, and each unit's owner as its bolt's.

**Non-Goals:**

- A chore's owner. Version 4 records the owner of a bolt alone, and a unit takes its bolt's owner. A chore has no bolt, so Rollway records no owner for it until the cloud defines an event for a unit's own owner. The cloud's page draws no owner for a chore.
- The owner of a proposal and of a next elaboration, and a proposal's part for each owner (`a-proposal-takes-a-yes-for-each-owners-part`). No event of the cloud's schema records them. Each is its own change once the cloud defines the event.
- `from` `plan`: an owner that a proposal names, or that the answerer of a proposal chooses, and the assign move. Each needs a change to a waiting proposal or a member's act that no version of the schema holds yet.
- An agent's draft (`rollway propose`) and a member's new bolt. A draft names no intent and no owner, so Rollway records no owner for its bolts. Their owners come with the hand-on.
- Composing the brief's owners. A launcher writes them: the drive's Defaults page gives the drive's member for each repository (`a-drives-defaults-page-sets-the-owner-of-each-repositorys-new-bolts`), and Boom gives each intent's maker. Rollway reads them from the brief alone.
- Versions 2 and 3 of the schema. Other bolts of Rollway take them.

## Decisions

### 1. Rollway takes version 4 from the published copy and speaks versions 1 and 4

`schema/v4/` holds `BoltOwned.schema.json` and `shared.schema.json` of `stores/rollway/v4/` of `boomdrivedev/schemas`, byte for byte, at the first commit of that repository that holds them. The commit that takes them names that commit and the folder's git tree. `crates/rollway/src/events/` is what weir's generator writes from `schema/` at the revision of weir that `Cargo.lock` pins: `v4.rs`, and `mod.rs` with `VERSIONS` `[1, 4]` and `Event::BoltOwned`. `rollway:schema-generated` holds the Rust to the folder. The store opens speaking versions 1 and 4, and names no maker for `v4.BoltOwned`, as the cloud names none.

Version 1 stays the copy of the cloud's folder that it is. The bolt that takes version 2 from the published copy moves version 1 to the published copy too.

Alternatives:

- A copy of the cloud's folder from its change's branch. Version 4 can change until the cloud lands it, and `rollways-store-builds-from-a-copy-of-the-clouds-schema-until-production-publishes-it` has Rollway take a version from the published copy once that copy holds it.
- Versions 2 and 3 with version 4. They are other bolts' work, and this change reads none of their events.

### 2. The brief gives each intent's owner and the drive's member for each repository

Each intent that a claim serves gains `owner`, and each due repository gains `owner`. Each `owner` is a member's id, text of 1 to 200 characters as version 4's `owner` holds it, or null for none. Each must be present, as `place` must, so a launcher says "none" in so many words. A due intent, whose next elaboration is due, gains no owner, since no event records an elaboration's owner.

```json
{
  "repository": "boomdrivedev/rollway",
  "owner": "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40",
  "reasons": [{ "why": "not-holding", "link": "work-takes-the-owner-of-the-intent-it-comes-from@fd426f46fa1a" }],
  "claims": [
    {
      "claim": "work-takes-the-owner-of-the-intent-it-comes-from@fd426f46fa1a",
      "statement": "An intent's owner is the member who made it. …",
      "held": false,
      "intents": [
        { "intent": "rollways-work-has-one-owner@3c1d9e0a7b52", "state": "in-progress", "owner": "mbr-7a2c6e1b-8d40-4e8b-9f3d-0b6f4d2e5c1a" }
      ]
    }
  ]
}
```

The brief's table of cases gains a case for each new refusal: an intent's owner of another form, a repository's owner of another form, an intent with no `owner`, and a repository with no `owner`. Each names its field, as `repositories[0].claims[0].intents[0].owner`. The cases that read give the owners in their snapshots.

Alternatives:

- `owner` left out to mean none. A launcher that forgot the field would make every bolt unowned with no word of why.
- Rollway reads Boom's intents and the drive's settings itself. `a-planning-launch-reads-the-drive-only-through-its-brief` keeps the run to its brief and Rollway's store.

### 3. Code chooses each new bolt's owner

A new bolt is one that the proposal makes, either in its `bolts` with `new`, or by a `new-bolt` change. For each, `crates/rollway/src/planning/` gives the owner from the brief and the proposal as the answers leave it:

1. Where the bolt's due repository names a member, the owner is that member, from `drive`, with no intent.
2. Otherwise Rollway takes the intents that the bolt's units serve. It reads the units of the bolt in the proposal's order, each unit's claims in its order, and each claim's intents in the brief's order. A claim that the brief does not give adds no intent. Where the intents that have an owner have one owner between them, the bolt takes that owner, from `intent`, and names the first intent that has that owner.
3. Otherwise the bolt has no owner, from `intent`, with no intent.

| The drive's member | The intents' owners | Owner | `from` | `intent` |
|---|---|---|---|---|
| Ada | Sam | Ada | `drive` | null |
| none | Sam, none | Sam | `intent` | Sam's intent |
| none | Sam, Ada | none | `intent` | null |
| none | none, or no intent | none | `intent` | null |

No model chooses the owner. The answers decide where each unit goes, and the owner follows from where the units went (`a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model`).

Alternatives:

- Where two owners' intents meet in one bolt, the first intent's owner. That hands one member's work to another member with no member's act, while an unowned bolt is everyone's (`an-item-has-one-owner-or-none`) and any member can take it on.
- The small model names each bolt's owner in its answers. An owner is the outcome of a rule, and a model's answer can differ from run to run.

### 4. The run writes a new bolt's owner with the act that proposes the bolt

`rollway planning propose` writes `v1.ProposalMade`, then one `v4.BoltOwned` for each new bolt in the proposal's order of bolts, in one write. For new work that joins a waiting proposal, it writes each `new-bolt` change with that bolt's `v4.BoltOwned` in one write, and then each unit's change, as it does now. Each owner names the bolt's id, its repository, the branch `bolt/<name>`, its owner, `from`, `intent`, and as `at` the time of the act that proposes the bolt. `bolt/<name>` is the branch of the bolt's place in flume, from which sluice lands its units. `.rollway-planning/proposed.json` names each event that the run wrote, its owners among them. Where the store refuses a write, the run stops and commits the clashes, as it does for any act.

A yes makes the bolt with the id that the proposal gave it, so the owner stands once the bolt is made, and `rollway answer` writes nothing more.

Alternatives:

- `rollway answer` writes the owner when the yes makes the bolt. The yes has no brief, so it knows neither the intents' owners nor the drive's member.
- An owner field in a proposal's `bolt`. Version 1 holds none, and the cloud chose an event of the bolt over a new `ProposalMade`, since a bolt's owner also changes after its yes.

### 5. The rules judge a bolt's owner, and the standing holds it

`v4.BoltOwned` is the act `OwnBolt`. The rules read `bolt`, `repository`, `owner`, `from` and `intent`, and judge the event alike whatever its `branch` and `at`. They take it where the bolt is an open bolt of the plan, or a bolt that a waiting proposal makes, as made or by a change. They refuse it under `bolt-not-open` where the bolt is neither, and under `bolt-of-another-repository` where the bolt's repository is not the event's. A taken owner replaces the bolt's owner before it. The rules check no member, as the cloud checks none. No rule is added.

The standing gains `owners`: one `{ "bolt", "owner", "from", "intent" }` for each bolt with an owner set, in the order of the bolts' ids. A standing that holds none leaves `owners` out of its text, and a standing written without it reads as holding none, as `elaborations` does. So each case and snapshot written before this change reads as it did. The yes changes no owner: an owner is the bolt's by its id, before and after the bolt is made.

`crates/rules/src/generate.rs` generates `v4.BoltOwned` over the generated bolts, open, closed and proposed, so that most are taken. `crates/rules/tests/properties.rs` gains the property that each owner of the standing names a bolt of the plan or a bolt that a proposal makes. The table of cases gains a case for each of the `plan-rules` scenarios, and a case that judges the same owner with two branches and times. The WebAssembly module judges each case in bun as it does now.

Alternatives:

- An `owner` field of the plan's `Bolt`. A bolt that a waiting proposal makes has an owner before the plan holds the bolt.
- Owners kept beside the rules, in a table that the materializer writes straight from the event. The store's order would then have two judges (`rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order`).

### 6. A write commits its acts together, or nothing

`DriveStore` gains a write of several events, and `write` is that write with one event. It reads the standing at the head once, judges each event's act in order against the standing that the acts before it leave, and refuses with the first refusal, committing nothing. Where it takes each, it commits every event in one `commit` and waits once for the push. The planning run's write of an act becomes a write of the events of one group: the proposal and its owners, or a `new-bolt` change and its owner.

Alternatives: two commits, the act and then its owner. A run that ends between them leaves a proposed bolt that Rollway recorded no owner for.

### 7. The tables keep each bolt's owner

The store gains a fourteenth table, `bolt_owners`. Its standing columns are `bolt` (the key), `owner` (nullable), `from` and `intent` (nullable), which the standing's reader reads back. Its event columns are `branch` and `at`, which only `v4.BoltOwned` sets. `v4.BoltOwned` is materialized as every act is: judged against what the events before it left, its row written where it is taken, and the event passed over where it is refused. `crates/rollway/tests/properties.rs` compares the owners as well as the plan and the proposals.

### 8. `rollway plan` and the sheet show each bolt's owner

In JSON, each bolt that `rollway plan` gives gains `owner`. It is null where the standing holds no owner of the bolt. Otherwise it is `{ "member", "from", "intent" }`, where `member` is the owner's id or null for none. Each unit of a bolt gains its bolt's `owner`, and each chore `"owner": null`. `rollway show` gives each bolt of the sheet the same `owner`.

In text, a line under each bolt's goal gives its owner:

| Owner | `from` | Line |
|---|---|---|
| a member | `drive` | `owner: <member>, the drive's member for <repository>` |
| a member | `intent` | `owner: <member>, the owner of <intent>` |
| a member | `plan` | `owner: <member>, named by the plan` |
| none | `drive` | `owner: none, as the drive's choice for <repository>` |
| none | `intent` | `owner: none, as its intents have no one owner` |
| none | `plan` | `owner: none, as the plan named none` |
| not recorded | | `owner: not recorded` |

A unit's text row carries no owner, since its bolt's line above it gives the owner. Rollway names a member by their id, since it reads no member's name.

### Size

Estimated from the nearest code on this branch, tests included and generated code left out:

| Part | Lines |
|---|---|
| `schema/v4/` and the store's opening at versions 1 and 4 | 20 |
| The act, the standing's owners and the judge | 120 |
| Generators, property and cases (14 case files) | 260 |
| The brief's owners and their cases (5 case files, snapshots) | 120 |
| The owner's choice and the run's writes, with tests | 260 |
| The store's write of several events, with tests | 90 |
| The table `bolt_owners`, its reader and tests | 150 |
| `rollway plan` and the sheet, with tests | 160 |
| **Total** | **about 1,180** |

## Risks / Trade-offs

- [Version 4 is published only once the cloud's change lands and its staging applies it.] → Task 1.1 takes it from the published copy. Until that copy holds `stores/rollway/v4/`, no later task can pass, and the apply stage stops at task 1.1.
- [Two bolts of Rollway each change which versions the store speaks.] → The bolt that lands second takes main and speaks every version of both. The `drive-store` requirements that each changes are reconciled in that merge.
- [The brief names a member who cannot see the drive.] → Rollway takes the member that the brief gives, and checks no grant, as the cloud's store checks none. The launcher composes the brief from the drive's grants and Boom's intents.
- [A bolt that is renamed once its owner is recorded keeps the old branch in its owner's event.] → No command of Rollway renames a bolt. A rename on the page is the page's to record again.
- [A sent-back proposal leaves the owners of bolts that were never made.] → The rules and the page read an owner only through a bolt of the plan or of a proposal. The page draws only the bolts that flume runs.

## Migration Plan

LiveStore builds a store's tables again from its log when the store's schema changes, so `bolt_owners` fills from the log at the first opening, and a store with no `v4.BoltOwned` holds no owner. A host on a Rollway that speaks version 1 alone refuses a store whose log holds `v4.BoltOwned` until it updates. Rollway is the only writer of the event.
