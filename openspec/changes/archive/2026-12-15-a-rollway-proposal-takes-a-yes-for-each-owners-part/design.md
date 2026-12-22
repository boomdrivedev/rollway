# Design

## Context

See proposal.md for why.

**What stands.** Rollway's store speaks versions 1, 2 and 4 (`schema/`, `crates/rollway/src/events/`). A proposal is one `v1.ProposalMade`, changed by numbered `v1.ProposalChanged`, and answered whole by one signed `v1.ProposalAnswered`. The rules' `View` (`crates/rules/src/proposing.rs`) gives the proposal as its changes up to one leave it, and a yes applies that view to the plan, all or none. A send back and a drop end the proposal and free its repositories. A planning run (`crates/rollway/src/planning/`) writes a new proposal with each new bolt's `v4.BoltOwned` in one write. It joins new work to a waiting proposal as a `new-bolt` change with its owner in one write, then each unit's `add` change in a write of its own. The walk treats each claim that a waiting proposal's added or changed units name as covered, and asks nothing of a queued unit in a repository that a proposal waits on. `rollway approve`, `send-back` and `drop` (`crates/rollway/src/commands/answer.rs`) sign and write `v1.ProposalAnswered`.

**The cloud's side.** boomdrive-cloud's change `a-proposal-takes-a-yes-for-each-owners-part` defined version 5 of Rollway's schema, and `boomdrivedev/schemas` publishes it, marked stable, at `10e6429ca2960a75e21eaf50e53dd457c3670271`, whose `stores/rollway/v5/` is the tree `b66320c8dc0176d10f8ac68a0e9efb71b5436574`. It holds three events:

- `v5.ProposalPartsSet` (`rollway.propose`): a proposal's parts as of one of its changes. Each part has an `owner` (a member's id or null), its `intents`, its `bolts` and its `units`.
- `v5.PartAnswered` (`rollway.answer`): one part's signed answer, named by the part's `owner`, with `answer`, `changes`, `units`, `notes`, `signature` and `at`.
- `v5.BoltUnowned` (`rollway.plan`): a bolt's owner taken because the member left the Account. The cloud's tables read it as the bolt's newest owner, none, from `left`. boomdrive-cloud's change `the-owners-see-one-card-for-a-leavers-open-bolts` added it. Rollway writes it in a change of its own.

The cloud judges no part. It leaves to Rollway the parts' computation, what a part's drop leaves of the proposal, and the plan's change at the last yes.

**What binds this design.** It relies on these accepted claims: `a-proposal-takes-a-yes-for-each-owners-part`, `a-repository-is-in-at-most-one-waiting-proposal`, `work-takes-the-owner-of-the-intent-it-comes-from`, `an-item-has-one-owner-or-none`, `a-bolt-plans-yes-makes-all-or-nothing`, `a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom`, `a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key`, `who-signed-is-read-from-the-key`, `rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone`, `rollways-rules-judge-each-act-against-the-plan-as-it-stands`, `rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order`, `rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun`, `a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model`, `code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes`, `a-planning-launch-reads-the-drive-only-through-its-brief`, `planning-objects-are-fixed-in-code`, `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`, `rollways-store-builds-from-a-copy-of-the-clouds-schema-until-production-publishes-it`, `a-released-schema-version-never-changes`, `each-stores-events-have-one-schema-and-one-generator`, `a-tool-opens-its-store-for-a-drive-through-weir-resident`, `a-rollway-command-opens-its-store-only-to-read-or-write-it`, `each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows`, `a-member-who-leaves-leaves-their-open-work-unowned-on-one-card`, `each-tool-records-the-acts-on-what-it-owns`, `wrong-input-is-one-table-of-cases-for-each-input`, `a-rule-over-every-input-is-one-property-test`, `logic-is-tested-as-units-and-few-tests-run-the-binary` and `a-code-comment-says-its-point-or-names-a-claim`. <!-- boom: allow bolt plan -->

This design makes four decisions that no claim holds, and proposes each to Boom as a decision that binds Rollway, with `a-proposal-takes-a-yes-for-each-owners-part` as its source:

- `a-unit-is-in-the-part-of-each-owner-of-its-intents` (decision 2).
- `a-parts-answer-stands-while-its-part-is-as-the-answer-read-it` (decisions 5 and 6).
- `a-dropped-parts-work-stays-out-of-the-plan` (decision 7).
- `a-planning-run-places-a-sent-back-parts-new-units-again` (decision 10).

Each waits for the person's accept in Boom.

## Goals / Non-Goals

**Goals:**

- Each proposal that a planning run or an agent's draft makes carries its parts, one for each owner, in an event that the cloud speaks.
- Each part takes its own signed answer from any member with access, and the plan changes once every part has a yes, all or none.
- A send back of one part keeps the proposal and the other parts' yeses, and the next planning run amends the sent-back part.

**Non-Goals:**

- Writing `v5.BoltUnowned`. Rollway judges it and shows it, so that a store that holds one reads as the cloud reads it. Reading the host's copy of the ledger for a member who left, and writing the event, is its own change.
- A member's change to a waiting proposal through a command. No command writes one. The rules still judge a change by any writer, and a unit that it joins is in the part of no owner (decision 4).
- The proposal's card on the page and its owners' names. The page draws no proposal.
- Launching a planning run for a sent-back part. A launcher gives the part's repositories as due, with the reason `proposal-back`, as it gives a sent-back proposal.
- Version 3 of the schema. Another bolt of Rollway takes it.

## Decisions

### 1. Rollway takes version 5 from the published copy and speaks versions 1, 2, 4 and 5

`schema/v5/` holds `BoltUnowned.schema.json`, `PartAnswered.schema.json`, `ProposalPartsSet.schema.json` and `shared.schema.json` of `stores/rollway/v5/` of `boomdrivedev/schemas`, byte for byte, at `10e6429ca2960a75e21eaf50e53dd457c3670271`, the first commit of that repository that holds them. The commit that takes them names that commit and the tree `b66320c8dc0176d10f8ac68a0e9efb71b5436574`. `crates/rollway/src/events/` is what weir's generator writes from `schema/` at the weir that `Cargo.lock` pins: `v5.rs`, and `mod.rs` with `VERSIONS` `[1, 2, 4, 5]` and an `Event` for each of version 5's events. The store opens speaking versions 1, 2, 4 and 5, and names no maker for any event of version 5, as the cloud names none.

Alternatives: version 5's two part events alone. A copy of a version is the published folder byte for byte (`each-stores-events-have-one-schema-and-one-generator`), and a store that speaks version 5 takes each of its events.

### 2. Code puts each unit in the part of each owner of its intents

`crates/rollway/src/planning/` gives each unit of a proposal its parts, from the brief:

1. A unit's intents are the intents that the brief gives for each claim that the unit names, in its repository, in the order of the unit's claims and of the brief.
2. A unit is in the part of each owner of those intents. A unit whose intents have no owner, or that has no intent in the brief, is in the part of no owner.
3. A part's intents are each intent of its units that has the part's owner or no owner, each once.
4. A part's bolts are each bolt that one of its units is in, as the proposal leaves it.
5. The parts are in the order of their owners' ids, the part of no owner last. Each part's bolts and units are in the order of their ids.

| A unit's intents | Its parts |
|---|---|
| Sam's | Sam's |
| Sam's and one with no owner | Sam's |
| Sam's and Ada's | Sam's and Ada's |
| one with no owner, or none | the part of no owner |

Where the run joins work to a waiting proposal, each unit that the proposal's newest parts set names keeps the parts that it names. Each other unit of the proposal takes its parts from the brief, as a new unit does. So a part that an earlier run set stays as it was unless the run's own work changes it.

An agent's draft names no intent, so `rollway propose` gives its proposal one part of no owner, which holds every unit and every bolt that holds a unit.

No model chooses a part. A part follows from the claims that each unit names (`a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model`).

Alternatives:

- A unit of two owners' intents in the part of no owner, as a bolt of two owners' intents has no owner. Each owner would then see none of that unit as theirs, and any member could approve it in one touch for both.
- The rules compute the parts. A proposed unit names claims and no intent, and the rules know no intent's owner.

### 3. The run writes the parts with the act that makes or joins the work

A planning run writes each proposal's `v5.ProposalPartsSet` in the same write as the act that makes the proposal or joins work to it:

- A new proposal: `v1.ProposalMade`, each new bolt's `v4.BoltOwned`, then the parts set at change 0.
- New work that joins a waiting proposal: each drop of a sent-back part's unit (decision 10), each `new-bolt` change with its bolt's `v4.BoltOwned`, each unit's `add` change, then the parts set at the last of those changes. The run writes all of one proposal's joined work in one write, and so no longer writes each unit's change in a write of its own.

`rollway propose` writes `v1.ProposalMade` and its parts set at change 0 in one write. Each parts set's `at` is the time of its act. `.rollway-planning/proposed.json` names each parts set that the run wrote. Where the store refuses a write, the run stops and commits the clashes, as it does for any act.

Alternatives: the parts set in a write after the changes. A run that ends between them leaves work whose part the newest set does not give, and a reader would show it in the part of no owner.

### 4. The rules judge a parts set, and give each part as a change leaves it

`v5.ProposalPartsSet` is the act `SetParts`. The rules read `proposal`, `change` and each part's `owner`, `bolts` and `units`. They read each part's `intents` and judge none, since they know no intent's owner. They take the set where the proposal is made and waits, and refuse it under `parts-differ` unless:

- `change` is the proposal's last change;
- each part has its own owner, names each bolt and unit once, and holds a unit;
- each unit that the proposal, as that change leaves it, touches is in a part, and each unit that a part names is one that it touches;
- each part's bolts are each bolt that its units are in, and no other.

The standing's proposal gains `parts`: each set that the rules took, one for each change, in the order of the changes. A set at a change that a set already has replaces it.

The parts of a proposal as its change M leaves it are those of its newest set at or before M. Each unit that the proposal touches at M and that no part names is in the part of no owner. So a proposal with no set has one part of no owner, which holds all its work, and a unit that a member's change joins is in the part of no owner. A part's content at M is its owner, each of its units as the proposal at M leaves it (what the proposal does to it, its bolt, name, kind, words, points, claims and waits), and each bolt that one of its units is in, with its name, goal and whether it is new. A part with no unit at M is no part. A bolt that holds no unit of the proposal is in no part.

Alternatives: the rules take the set's `bolts` as given. A member's move after the set would leave a part's bolts out of date. The rules hold the set's bolts to its units, and then read each part's bolts from its units.

### 5. Each part takes its own signed answer, and its newest answer stands while the part is as it read it

`v5.PartAnswered` is the act `AnswerPart`. The rules read `proposal`, `owner`, `answer`, `changes` and `units`. They refuse it under `proposal-unknown`, `proposal-not-waiting` and `change-unknown` as they refuse a whole answer, and under the new rule `part-unknown` where the proposal, as its change `changes` leaves it, has no part of `owner`. A yes names each unit of the part that the proposal then adds, changes or moves, with the claims that it gives it, and a send back or a drop names none, else `answer-units-differ`.

A taken answer replaces the part's answer before it. The standing's proposal gains `answers`: each part's newest answer, `{ "owner", "answer", "changes" }`, in the order that the rules took them. A part's answer read at change M stands at change K while the part's content at K is its content at M. A part's state at the proposal's last change is:

| The part's newest answer | It stands | State |
|---|---|---|
| none | | `waiting` |
| a yes | yes | `approved` |
| a send back | yes | `sent-back`, which waits on the planner |
| a drop | yes | `dropped` |
| any | no | `waiting` |

A member may answer a part again while the proposal waits. Each answer is signed, so the newest one is that member's act, and the log keeps each one.

Alternatives:

- Take the first of two answers of one part, as the cloud's design reads Rollway's rules. A member who finds a fault after their yes could not send the part back, and a send back that the planner leaves as it was would hold the part with no way out.
- A yes that stands only at the change it read. Each new work of another owner would undo every other part's yes, against "each part that the planner leaves as it was keeps its yes".

### 6. The plan changes at the answer that leaves every part with a yes or a drop that stands

A yes or a drop that reads change K changes the plan where every part of the proposal at K then has a yes or a drop that stands at K, this answer among them:

- Where each part is dropped, the proposal ends dropped, and the plan stands as it stood.
- Otherwise the rules check the proposal as K leaves it, without the work of the dropped parts (decision 7), against the plan as it stands, as a whole yes is checked. Where it applies, they apply it, and the proposal is approved. Where it does not, they refuse the answer under the check's rule, and change nothing (`a-bolt-plans-yes-makes-all-or-nothing`). <!-- boom: allow bolt plan -->

A yes or a drop that leaves a part waiting or sent back changes no plan and checks no plan. Once the proposal is answered, each repository that it covered is free for a new proposal, as for a whole answer.

```text
proposal P, parts set at change 0: Ada's (bolt A, units a1 a2), Amy's (bolt B, unit b1)
change 1: new work for Amy, unit b2 in bolt B; parts set at change 1
  Ada  yes at 0 -> stands at 1 (Ada's part unchanged)
  Amy  yes at 1 -> every part has a yes at 1 -> the plan changes as change 1 leaves P
```

Alternatives: every part's yes checks the plan. A yes that changes nothing would be refused for another part's unit that started, before the member whose part it is had answered.

### 7. A part's drop keeps its work out of the plan

A dropped part's units are left out of the change to the plan: a unit that it adds is not made, and a unit of the plan that it changes, moves or drops stays as the plan holds it. A unit that is in a dropped part and in another part is left out too. The plan change makes a new bolt only where it holds a unit that the change adds or moves into it, so a new bolt of a dropped part alone is not made. Where a unit that stays waits for a unit that is left out, the check refuses the answer, and the member reads why.

Alternatives:

- A part's drop ends the whole proposal. One member would drop another member's work in one touch, which the decision refuses for a yes.
- A part's drop returns the proposal to the planner, as a send back does. The member's answer would mean the same as a send back.

### 8. A whole answer is refused on a proposal with parts

The rules take `v1.ProposalAnswered` as before on a proposal that holds no parts set and no part's answer. On any other proposal they refuse it under the new rule `proposal-has-parts`. Rollway's commands write `v5.PartAnswered` alone. A proposal made before this change has one part of no owner, so its one part's yes approves it whole, as a whole yes does.

The rules list grows from 35 to 38: `parts-differ`, `part-unknown` and `proposal-has-parts`.

### 9. A bolt left with no owner

`v5.BoltUnowned` is the act `UnownBolt`. The rules read `bolt`, `repository` and `member`, and judge it as an owner set to none: taken where the bolt is open in the plan or a waiting proposal makes it, refused under `bolt-not-open` or `bolt-of-another-repository` otherwise. The standing's owner of the bolt becomes `{ "owner": null, "from": "left", "intent": null }`, as the cloud's tables write it. `rollway plan` and the sheet give it as `owner: none, as its owner left the account`, and in JSON as `{ "member": null, "from": "left", "intent": null }`.

### 10. A planning run places a sent-back part's new units again

A sent-back part waits on the planner. The walk treats a unit that a waiting proposal adds and that is in a sent-back part as covering no claim. Each claim that only such units covered asks a `place` question, as a claim with no unit does. The question's `back` gives, for each sent-back part whose unit named the claim, the part's owner, the names of those units and the send back's notes, which the run reads from the store's tables.

For each such claim that the answers place, the run drops each unit of a sent-back part that the proposal adds and that names the claim, each unit that waits on another first. It then joins the answer's work and the parts set, in the write of decision 3. The part's content changes, so its send back no longer stands, and the part waits on a member. A unit that changes a queued unit of the plan stays as it is, since the walk asks nothing of a queued unit in a repository that a proposal waits on.

Alternatives: the run sends the whole proposal back and proposes anew. Its units would take new ids, so no part could keep its yes.

### 11. The answer commands answer one part

`rollway approve <proposal>`, `send-back` and `drop` take `--part <member>`, or `--part none` for the part of no owner. Where the proposal at its last change has one part, they answer it with no `--part`. Where it has several, a command with no `--part`, or with one that names no part, is refused naming each part's owner, before any key is asked. The yes names the part's units at the last change, with their claims. The command judges the answer, tells the member what it takes, has the key sign, checks the signature, and writes one `v5.PartAnswered`, through the same steps as a whole answer.

The words before the touch name the part, the changes read, how many units it makes or changes, and whether the plan changes with this answer or which parts then still wait. The answer names the part, its state, and the proposal's state. In JSON it gives the event's arguments, the key's fingerprint and the proposal's `state`.

### 12. The list and the sheet give each part

`rollway proposals` gives each proposal's parts, each with its owner and its state. In text the line reads `parts: <member> approved, <member> waiting, no owner sent back`. In JSON each proposal gains `parts`, each `{ "owner", "state" }`.

`rollway show` gives a part section after the repositories: each part of the proposal at its last change, or at the change that its last answer read once it is answered. Each part gives its owner, its intents, its bolts and units by name, its state, and its newest answer: what it answered, the changes that it read, whether it stands, its notes, the SHA-256 fingerprint of the key that signed it, and whether its signature verifies, read from the store's log and checked as Rollway checks an answer before a write. In JSON each proposal's sheet gains `parts`, each `{ "owner", "intents", "bolts", "units", "state", "answer" }`, with `answer` null for a part with none. A proposal that a whole `v1.ProposalAnswered` answered draws as before.

### 13. The tables keep each parts set and each part's answer

The store gains two tables:

- `proposal_parts`: `proposal`, `change` and `position` (the key), `owner` (nullable), `intents`, `bolts` and `units` (JSON), and the event's `at`. A set at a change replaces that change's rows.
- `part_answers`: `proposal` and `number` (the key, the answer's place among the proposal's part answers in the store's order), `owner` (nullable), `answer`, `changes`, and the event's `notes`, `signature` and `at`.

The standing's reader reads `parts` and `answers` back from them: each part's newest answer, in the order that the rules took them. `v5.BoltUnowned` writes `bolt_owners` as `v4.BoltOwned` does, with `from` `left`.

### Size

Estimated from the nearest code on this branch, tests included and generated code left out:

| Part | Lines |
|---|---|
| `schema/v5/` and the store's opening | 20 |
| The three acts, the standing's parts and answers, the judge and the plan change | 520 |
| Generators, properties and cases (about 24 case files) | 520 |
| The parts' choice, the run's writes and the walk's `back`, with their cases | 480 |
| `rollway propose`'s parts | 40 |
| The answer commands, with tests | 260 |
| The two tables, their reader and tests | 240 |
| `rollway proposals`, the sheet and `rollway plan`, with tests | 320 |
| **Total** | **about 2,400** |

## Risks / Trade-offs

- [A proposal with several owners waits for several yeses.] → Any member with access answers any part, so an owner who is away holds nothing up.
- [A unit of two owners' intents needs both their yeses.] → It is both their work. Either can approve their own part, and any member can answer the other.
- [A completing answer is refused when the proposal no longer applies, so the last member cannot record their yes.] → The refusal names the rule and the unit. The member sends the part back, and the planner amends the proposal.
- [Two bolts of Rollway each change which versions the store speaks.] → The bolt that lands second takes main and speaks every version of both. The `drive-store` requirements that each changes are reconciled in that merge.
- [A sent-back part's changes to queued units are not placed again.] → They stay in the part, which waits on a member once the planner changes it. A member drops the part to keep them out of the plan.
- [A new bolt with no unit left after a drop is not made, which a whole yes still makes.] → A whole answer reads only proposals made before this change. A planning run makes no empty bolt.

## Migration Plan

LiveStore builds the store's tables again from its log when the store's schema changes, so `proposal_parts` and `part_answers` fill from the log at the first opening. A store with no event of version 5 holds no part, and each waiting proposal has one part of no owner. A host on a Rollway that speaks no version 5 refuses a store whose log holds an event of version 5 until it updates. Rollway is the only writer of each event.
