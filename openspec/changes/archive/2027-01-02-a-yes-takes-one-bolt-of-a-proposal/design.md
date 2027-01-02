# Design

## Context

See `proposal.md` for why. What shapes the approach:

- A yes is `v1.ProposalPartAnswered`. It is for one owner's part, and holds `units`, `changes`, `proposal_hash`, `part_hash` and `read_up_to`. The rules refuse it today unless it names every unit of its part and read the proposal's last change.
- `parts.rs` changes the plan at the one answer that leaves every part with a yes or a drop, and the whole proposal then ends. `View::of` replays a proposal's changes over the plan, and every reader of a proposal goes through it.
- Each store's log is judged again from its first event by every new build. An event that an older build took must still be taken, or work that runs falls out of the plan.

## Goals / Non-Goals

**Goals:**

- One function decides what becomes work, and the sheet, the answer and the tables all read its outcome.
- A log that today's Rollway wrote gives a plan that holds all the work that it gave before.
- The cost of an answer does not grow with the number of its bolts.

**Non-Goals:**

- A yes for one unit of a bolt, and a send back or a drop of one bolt. Each stays for a whole part.
- Members' names, which the unit `a-waiting-bolts-owner-shows-by-name` holds, and the cloud's page, which is planned in `boomdrive-cloud` (`proposal.md`, "What this leaves out").
- When planning runs while a proposal waits. `planning-briefs` stands as it is.

## Decisions

### 1. The words

A **share** is a bolt with every unit that the proposal still has in it, or one unit with no bolt. It is a word of the code alone. People read `bolt`, and `unit with no bolt`. A unit that the proposal moves is in the share of the bolt that it moves to. A unit that it drops is in the share of the bolt that it is dropped from.

A bolt that the proposal only makes or renames, with no unit, is no share. It is applied by the yes that ends the proposal, where it still has something to do. A new bolt with no unit is never made, as today.

### 2. Two readings of a proposal

`Proposal` gains `settled: Vec<Settled>`, in the order of the answers, each `{ changes, how, owners, bolts, units, found }`:

- `changes`: the proposal's last change when the answer was taken.
- `how`: `work` or `dropped`.
- `owners`: the parts whose yeses made the work, or the part that was dropped.
- `bolts` and `units`: the ids that left the proposal.
- `found`: those bolts and units of the plan as the answer found them, by `changes::found`.

| Reading | What it holds | Who uses it |
|---|---|---|
| `View::waiting(proposal, plan, n)` | The replay up to change `n`. After change `c` is applied, each `Settled` with `changes == c` takes its bolts and units out. A later change to one of them joins it from the plan again | Every judgement of a change, `set_waits`, `is_empty`, `made_by_waiting`, the sheet, drafts, planning, `proposed` of a proposal that waits |
| `View::whole(proposal, plan, n)` | The replay up to change `n` with nothing taken out. A settled unit or bolt that a change joins is read from the earliest `found` that holds it, and any other from the plan | The hash of the proposal and of a part, and `proposed` of a proposal that ended |

`View::of` goes, so that the compiler shows each caller, and each picks one. `since.rs` and `joining.rs`, which step through the changes themselves, step through one function that takes the settled out at the same places. In `joining.rs` a settled unit or bolt is no longer one that the proposal put in: a draft finds it in the plan.

*Why not take the settled units out of the stored proposal:* the hash would change at each yes, so one member's yes would refuse another's, and an older log's second yes would name a hash that no longer exists.

*Why not a new proposal for the rest:* the repository would be in two, and the id that the person reads would change.

### 3. The hashes stay as they are

`proposal_hash` and `part_hash` keep their forms, `rollway-proposal/1` and `rollway-part/1`, over the whole reading, at a given change. For a proposal of which nothing is settled they are what they are today, byte for byte, and no yes ever changes them. `tests/signed/published.json` stands unchanged.

- A yes is held to both hashes as they were at its own `changes`.
- A drop, a change and a withdrawal are held to the last change, as today. A send back is held to neither.
- A part at change `n` is read from the newest parts set at or before `n`.

`parts_to_set` keeps each settled unit in the parts that the newest set gives it, so the whole reading's parts stay true, and the intents of a unit that is work are still found. `set_parts` takes a named unit that the whole reading holds, and asks that each unit which still waits is named. A set that an older build wrote names both kinds too.

### 4. What a yes is for

`answer_part` reads a yes that names units `U` at change `K`, for the part of owner `O`:

1. The proposal waits, `K` is not past its last change, both hashes hold at `K`, and `read_up_to` is not below the newest send back or drop (`last_no`).
2. Each unit of `U` is one that `O`'s part adds, changes or moves at `K`, with the same claims, else `answer-units-differ`.
3. A unit of `U` that is settled as work and does not wait again is passed over. Where that leaves none, the yes is refused under the new rule `bolt-already-work`.
4. The rest must be whole: of each share that `U` touches, it names every unit that `O`'s part adds, changes or moves there, else `answer-units-differ`, naming the bolt.
5. Where `U` names every such unit of `O`'s part that waited at `K`, the yes is for the whole part. It then also takes each share in which `O` only drops units.
6. Each share of the yes is as it was at `K`, by decision 5, else `proposal-changed-since`, naming the bolt.
7. Where the yes leaves out a share of `O`'s part that a unit of its shares waits for, and `O` has no standing yes for that share, it is refused under the new rule `bolt-left-out`, naming the bolt. All such bolts are named at once.

Step 3 is what keeps an older log whole. There, a member could say yes at change 0, which was passed over since a change came first, and again at change 1. The first now counts for the bolts that the change left alone, and the second must still bring the rest. It is also the case of two members who approve one bolt at the same time.

### 5. When a yes for a share stands

`Proposal` gains `yeses: Vec<ShareYes>`, each `{ owner, share, hash }`. The hash is a SHA-256 of RFC 8785 JSON over the share as the yes read it: the bolt's id, name and goal and whether it is new, its units by `units_of`, the owners of each unit, and the places in milestones that its units' claims are offered. It is kept in the standing and never signed or shown.

- A yes stands while its share has that hash in the waiting reading. So a change to any unit of the bolt, to its name, or new work in it, takes the yes away, whoever's unit it is. The reasons why a claim needs no work are not in it.
- A part's send back takes away every `ShareYes`. Settled work stays.
- A part's drop settles each waiting unit of the part as `dropped`. It takes away each yes that did not stand, and each for a share that held a unit of both the dropped part and the yes's own part. Every other yes stays, with its hash taken again over its share as the drop leaves it.
- A drop is refused where a unit that stays waits for one that it takes out, under `wait-unknown`, as today.

`PartAnswer` stays the part's newest answer. A yes that leaves a share of its part waiting keeps the part's standing send back beside it, since the planner still has to answer that. So `answers` can hold two for one owner: a send back, and a later yes.

The state of a part while the proposal waits: `approved` where each of its shares has a standing yes of its owner, else `sent-back` where its send back stands, else `waiting`. A part with nothing left that waits is no part. Once the proposal ended, a part is `approved` where any of its work became work, else `dropped`, also where the drop was of another part that held the same units.

### 6. When a share becomes work

After a yes or a drop is taken:

1. The ready shares are those with a standing yes of each owner that has a unit in them.
2. Take out of them each share with a unit that waits for a unit in a share that is not ready, until none is left to take out. Such a bolt stays approved, and says for which bolt it waits.
3. Build one view of the ready shares, with the places of their units' claims and no reasons, and `check` and `apply` it once. Where `check` refuses, the answer is refused and nothing changes.
4. Record one `Settled` of `work`.
5. Where no unit waits any more, the proposal ends: `approved` where any `Settled` is `work`, else `dropped`. Where it ends approved, step 3 also takes the bolts that it only renames. Its `found` is the union of the `found` of each `Settled`.

The answer that ends a proposal as approved must have read its last change, else `proposal-changed-since`. Only a change that touches no unit can be unread there, such as a changed reason, and nobody's yes may make that stand unread.

`drop_empty` already spares a bolt into which a waiting proposal puts work. It runs over each bolt that any `Settled` of the proposal took a unit out of, so a bolt spared once is dropped later, when nothing more comes.

Milestones: `take_offer` gets `Offered::of_units` of the units that become work. The waiting reading then holds no place of a claim that settled work names, and no new milestone that the drive holds already.

`closes` runs the answer on a copy and compares, for every answer. The special path for a yes beside a part that waits goes.

```mermaid
stateDiagram-v2
    [*] --> Waits: proposed
    Waits --> Approved: each of its owners has a yes
    Approved --> Waits: a change to it, or a send back
    Approved --> Work: no bolt that it waits for still waits
    Waits --> Dropped: each part with a unit in it is dropped
    Work --> [*]
    Dropped --> [*]
```

`Approved` and `Work` are one step for a bolt that waits for no other.

### 7. The readers of an approved proposal

Each of these asks today whether the proposal's state is approved, and must ask of the unit instead. One method, `Proposal::made_work(unit)`, answers it. It reads `settled`, and falls back to the state for a standing that an older build wrote.

- `written.rs`: a note of a yes is for the units that the yes named, and a note of a send back for the units that waited in the part at that moment. `Note` gains `units`, and none means the whole part, as in an older text.
- `brief.rs`: the intents of a unit's part.
- `order.rs`: the order of the repositories.
- `taken.rs` and `planned_to`: a unit that a yes dropped from the plan.
- `starts.rs`: which units that start are the yes's own. It reads them from the standing before the yes.

`reasons_that_stand` keeps the state: reasons stand once the proposal ended approved.

### 8. The command

`--only <bolt>` is repeatable on `approve`, and conflicts with `--bolt`. `send-back` and `drop` do not take it.

- **Finding the bolt.** `Standing::waiting_bolts(proposal)` in the rules gives the list of decision 9. The name is the bolt's name as the proposal leaves it now. Where two repositories have it, the command is refused and gives each as `<owner>/<name>:<bolt>`, which `--only` takes too. An unknown name is refused as `not_found`, with every name that waits. A name that is work already is refused with that.
- **A bolt with no unit to name.** It is refused, saying that `rollway approve` takes it with all the rest.
- **All the units, and not all the bolts.** Where the named bolts hold every unit that a yes names, and the part has a bolt that only drops units, the signed answer would be one for the whole. The command is refused before a key is asked, names that bolt, and gives `rollway approve`.
- **Parts.** With `--part`, each named bolt must be in that part. Without it, a bolt that is in one part alone is answered for that part. Where a named bolt is in several, the command is refused, naming the owners.
- **Several parts.** One signed answer for each, in the order of the parts. The second names the first as its signer's last act, by `act_hash`. Each is judged before the first key is asked. All are signed first and then written by one `write_all`, so either each stands or none does. The line that asks for a touch says which of how many it is.

*Why not one signature for both:* the published event holds one `owner`.

### 9. What a person reads

The sheet of a waiting proposal gains a list under its question, for each repository in the proposal's order:

```text
shop: 4 bolts wait
  checkout-takes-gift-cards   3 units
  orders-can-be-split         2 units   after checkout-takes-gift-cards
  a-cart-lasts-a-week         4 units   mbr-0b6f's
  prices-show-their-tax       1 + 1     mbr-7e2a's and mbr-0b6f's
  1 unit with no bolt         a yes to the whole takes it
```

- The ids above are cut for this page. The list gives an owner by the whole id, as the sheet does now. A bolt in the part of no owner alone has no owner's column.
- A bolt that one owner has approved says whose yes it still waits for. A bolt with no unit to name says that a yes to the whole takes it.
- Where some of the proposal is work, a line says `2 bolts of this plan are work already.`
- The sections below stand as they are, over what still waits. Each has the bolt's title with its name whole on the line under it, which no line breaks.
- The sheet's end gives `Only some of it: rollway approve --only <bolt>` under the yes, where two bolts or more wait.
- Before a yes with `--only`, the sheet draws those bolts alone, its question counts their units, and a line says how many bolts stay and wait.

The JSON gains `bolts_waiting`, a list of `{ bolt, repository, name, units, after, owners: [{ owner, units, approved }], takes_only }`, `no_bolt_waiting`, a count, and `bolts_work`, a list of `{ bolt, repository, name }`.

The answer's first line is `Approved, signed at 3:51 PM. checkout-takes-gift-cards is work now. 3 bolts wait. 3 units start now.` With four bolts or more it gives their number. Its JSON gains `bolts` and `bolts_waiting`, and where several parts were answered `answers`, each with its event's arguments.

What follows a yes (the resident, the run's window, `See it:`, the earlier units) turns on whether the answer made work, where it turned on the proposal's state.

The bolts are made up. `sluice exec main -- moon run command:test-files -- --lib commands::show::tests` holds the real ones in snapshots.

### 10. Speed

A judged yes replays the changes a fixed number of times: once for each reading at `K` and at the last change, whatever the number of bolts. Shares are grouped in one pass over the units, and looked up by id in a map. The gate's test counts replays, since a limit in seconds fails on a busy host. The figure in seconds is taken once with the release build, by a test that no gate runs, and stands in the report of the build with the host's load. The bound of 5 seconds for each command is this change's own reading of "in seconds".

### The decision's eight points

| Point | Where |
|---|---|
| 1. A yes names its bolts | Decisions 4 and 8 |
| 2. A unit is in the part of each owner | Stands. `parts_to_set` keeps it |
| 3. A bolt becomes work in one step, the others wait | Decisions 2 and 6 |
| 4. A bolt left out that a unit waits for | Decision 4, step 7 |
| 5. Any member answers any part, the card names the owner | Stands. Decision 9 gives the owner |
| 6. A yes stands for its bolts as they were read | Decision 4, steps 1 and 6, and decision 5 |
| 7. A send back | Decision 5 |
| 8. A drop, and the end | Decisions 5 and 6 |

## Risks / Trade-offs

- [An older log of two parts gives work earlier than it did: the first yes now makes its own bolts work] → The second yes still brings the rest, since its hashes hold. Task 1.1 writes such a log with the code of today, before anything changes, and task 3.6 reads it.
- [A change to another owner's unit in a shared bolt now takes a yes away, where it did not] → It follows point 6 of the decision, "exactly as its member read them". In an older log a later yes that relied on it leaves the bolt waiting, and a member approves it once more. Rollway's own drafts make one part of no owner, where this cannot happen.
- [Another computer with an older Rollway passes over a yes for some bolts] → Its plan lacks that work until it is updated, and it starts nothing that it should not. Its tables are built again at the update.
- [A rule that changes while the proposal waits for weeks is later until the proposal ends, by `planning-briefs`] → Nothing here changes that. A member's `rollway ask` plans it at once.
- [A draft given again after its bolt became work is refused under `name-taken`, as it is after any yes] → The words name the bolt of the plan.
- [A partial yes can fail where the whole would pass, as when a unit moves away from one that waits for it in a bolt that is left out] → The refusal is the judge's, all or none, and a yes that names both bolts passes.

## Migration Plan

The tables are built again from each store's events by the new build. Nothing is moved by hand. Going back to an older build reads the same log, and passes over each yes that named only some bolts.
