# Design

## Context

See proposal.md for why. What stands today:

- `crates/rollway-command/src/commands/propose.rs` resolves a draft through `draft.rs` into one `v1.ProposalMade` and its `v1.ProposalPartsSet`. `made` gives them with a trial standing, `written` writes and answers them, and `commands/start.rs` calls both.
- `crates/rollway-command/src/planning/acts.rs` joins a planning run's work to a waiting proposal as `v1.ProposalChanged`, each naming the proposal by its hash as the changes before it leave it (`rollway_rules::signed::made`), and then one `v1.ProposalPartsSet`.
- `DriveStore::write_all` judges a list of events in order at the head and commits all or none.
- A change is a move, a new bolt, a rename, a kind, points, waits, a drop or an add. None changes a unit's words or claims. A drop of a unit that the proposal adds takes it out of the proposal, and its id is then free in it.
- The table `proposal_changes` holds each change with its `place` and its `signature`. The standing that the rules judge holds neither.
- `crates/rules/src/changes.rs` is the one reading of what a proposal changes of the plan, and the sheet draws from it. The sheet says `changed` at a unit's right edge where the proposal changes a unit of the plan.
- A yes to a part leaves out each new bolt that then holds no unit (`without` in `crates/rules/src/parts.rs`), and a proposal that a draft joined always has parts.

## Goals / Non-Goals

**Goals:** one draft, one write; only the events of today; the rules stay the judge of each change.

**Non-Goals:**

- A waiting plan does not end by its proposer's act. A draft that would leave it with no unit is refused.
- A person's `rollway start` does not change: `openspec/specs/unit-starts` has it refused under `repository-waits` while a plan of its repository waits.
- A draft changes no goal of a bolt, no reason of a plan, and no queued unit of the plan.
- The rows of the cloud's copy and the page's drawing of the marks are boomdrive-cloud's, by the unit that "The part that this change leaves out" names. What decides the marks is in `crates/rules`, and the module gives it, by decision 15.

## Decisions

**1. What decides is in `crates/rules`, and the command gives it facts and writes what it answers** (`decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`, `a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`).

- `crates/rules/src/joining.rs`: from a waiting proposal of a standing, who made each change, the drafted bolts, units and names to take out as plain values, the draft's place and one fresh id for each drafted bolt and unit, it gives the changes to make in order, what it left as a member made it, how many units are added, changed and taken out, or why the draft is refused. It reads no clock, makes no id and names no event.
- `crates/rules/src/since.rs`: from a proposal of a standing and the numbers of its signed changes, it gives each unit's mark and the units taken out.
- `crates/rollway-command/src/draft.rs` reads the draft once, splits it, calls the joining, makes each change with `signed::made` over a trial standing, judges it there, and gives every event of the draft with the trial.

Not taken: a module of `rollway-command`, which would put a rule of the tool beside its adapters. The cost is that an edit of either file runs the checks of the crates that depend on the rules, as each rule's edit does.

**2. A draft is split by its repositories, as a planning run's work is** (`a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`, `a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one@f90a005137c9`). The repositories that no waiting proposal covers go into one new proposal, made as today. Those that one covers go to it as changes. Bolts and waits stay within a repository, so no name crosses the split. Every event of the draft is in one `write_all`. Not taken: to refuse a draft that spans two plans, which costs its agent a second draft for no gain.

**3. A name of the draft finds a unit by its name now, else by the name that its proposer gave it** (`an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name@1cbd6c359d74`). For each unit that the proposal adds, or added before a drop, the joining keeps its id, the name it was put in under, who put it in last, and whether a signed change names it. So a unit that a member renamed or dropped is found again, and is not added a second time. A unit that the proposal holds comes before one that was dropped. Bolts that the proposal makes are found the same way. A unit that an agent took out and that a draft gives again comes back under its id. A bolt or a wait in the draft names, in this order, one of the draft, one of the waiting proposal, one of the plan.

**4. A member changed a unit where a signed change names it**: an add, a move, a rename, a kind, points, waits or a drop. The rename of a bolt changes the bolt alone.

**5. The same proposer is the same place, and a draft with no `--place` is the same proposer as another with none.** Sessions such as a drive's planner have no place in Flume, and they are the ones that revise a plan. Rollway can't prove who proposed, and the person sees the mark before they sign. A joining change with no place holds null for its place and its signature, which the schema takes. Not taken: to require a place, which would refuse those sessions; and to let a draft with no place only add.

**6. What the draft gives under a name that is in the proposal:**

| The unit in the waiting plan | What the draft does |
|---|---|
| is as the draft gives it | nothing |
| a member changed or dropped it | it stays, and the answer says so |
| the same proposer put it in last | it is reworded, or taken out |
| another proposer put it in last | the draft is refused, naming the unit |

The rows are read from the top. A wait of the draft on a unit that a member dropped is refused, naming both. So is `take_out` of a name that is no unit that the waiting plan adds, a name in both `units` and `take_out`, and a bolt of the draft that is in the waiting plan with another goal. Each is `invalid_input`, names what it refuses by name and repository alone, and is a case of the one table of drafts (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`).

**7. A reworded unit is dropped and added again under its id, in the one write.** The id keeps the unit's part, its row in the sheet and each wait on it. One way serves every field. Not taken: a change of its own for points, kind and waits, which would be a second way beside the one that words need; and a new id, as a planning run gives, which would lose what the id keeps. The order of the changes, so that the rules take each:

1. each new bolt;
2. for each unit that stays and waits for a reworded one, its waits without it;
3. each drop, a unit that waits before the one that it waits for;
4. each add, new or reworded, a unit that is waited for before the one that waits;
5. the waits of step 2 as they were.

A unit that stays and waits for one that is taken out makes the rules refuse the draft under `unit-waited-for`, with their offer. A refusal by the rules keeps its kind `refused`, its rule and its offer (`every-tool-prints-an-error-in-one-json-form@964c1dff6018`). New ids are given in the draft's order, bolts and then units, so the sheet keeps that order whatever the order of the adds.

**8. The parts** (`a-proposal-takes-a-yes-for-each-owners-part@3be53ae37375`). A unit that the newest parts set names keeps its parts, and each other is in the part of no owner, since a draft names no intent. `parts` in `planning/acts.rs` does that over a brief's intents. Its walk over the units moves to `crates/rules/src/parts.rs`, with the intents of a unit and their owners given by the caller, and both callers use it.

**9. The last unit.** Where a draft takes out units and the trial leaves a joined proposal with none, the command is refused as `invalid_input` before the write: the plan has nothing else in it, so change that unit, or a member turns the plan down with `rollway drop <id>`, on the command's drive (`next_command`). The command stands in the message and not in `next`, since `next` is for the agent that reads the error and a drop is a member's act.

**10. The marks are the difference that agents' changes leave.** `ProposalColumns` gains, for each change, its number, its place and whether it is signed. The changes are read as runs of unsigned ones, each run ended by a signed change. A run's difference is each unit as the run found it against as it left it; a unit that the proposal does not touch counts as the plan holds it.

- `added`: the proposal adds the unit now, did not hold it as made, and an unsigned change added it.
- `changed`: any other unit of the proposal that a run left other than it found it, a drop of a unit of the plan too.
- taken out: a unit that a run took out of the proposal and that is not in it now.

A planning run adds a unit again under a new id. So where a run takes out a unit and adds one of its repository and name, the two are one unit, which is `changed` if the proposal held the old one as made and else `added`, and it is not named as taken out. A wait that is taken off and put back in one run leaves no difference, so it gives no mark.

The marks stand on lines of their own, `Added to this plan later.` and `Changed in this plan later.` under a unit's title, and `Taken out of this plan later: <title>.` at the end of its repository's section. The right edge already says `changed` of a unit of the plan, which is another fact. Only a waiting proposal's sheet has them; in the JSON of an answered one `since_made` is null and `taken_out` is empty. A new bolt that a taken-out unit leaves empty is not drawn.

`a-repository-is-in-at-most-one-waiting-proposal@f536db58d647` asks that what joined be marked. Among its consequences it speaks of what came in since the member opened the sheet. Rollway does not know when a person last looked, so the mark says what came in since the plan was made.

**11. An agent's start joins as a draft does.** `rollway start` in a session with a place makes a draft of one unit and only proposes it, so it takes the same call as `rollway propose`, and its answer keeps `next` with the `rollway approve` of the proposal that it made or joined. A person's start keeps `propose::made`, which refuses a waiting repository before any key is asked.

**12. Reasons.** A change holds none, so a waiting plan keeps its own, and the skill says so.

**13. A yes that crosses a draft** needs no code: the answer names the proposal by the hash that the member read, and the write judges it at the head. A test holds it.

**14. The kinds of what a draft gives** (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@f3cef3380786`). Before the one write, `lands::check` reads from the draft's events each unit of a new proposal and each that joins or is reworded in a waiting one, for `rollway propose` and an agent's start alike. A unit that the draft leaves as it stands, or as a member made it, gives no event, so flume is not asked of it.

**15. The module gives the marks to the cloud's copy** (`a-stores-materializers-write-what-a-view-reads@1ae076e20c17`, `rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun@b8f4430da74a`). A materializer calls `since_made` once for each event that it folds, beside `proposed` and `part_standings`, and writes what it gives as rows. The page reads the rows and runs no rule.

- `since_made(standing, signed)` takes two JSON texts. The standing does not hold who made a change, so `signed` gives it: a list of `{ "proposal", "signed" }`, the numbers of the proposal's changes that carry a member's signature. The caller has them from the events that it folds.
- It gives a list with one entry for each proposal, in the standing's order: `{ "proposal", "changes", "marks", "taken_out", "emptied_bolts" }`. `marks` is an object of `added` or `changed` by the unit's id. `taken_out` holds each unit whole, as it was before it went, since a reader needs its words for its title. `emptied_bolts` holds the id of each new bolt that taken-out units left empty. For an answered proposal the three are empty.
- A waiting proposal that has changes and that `signed` does not name is refused with words that name its id. Read as if nobody had signed, a member's change would get a mark.
- Which bolts are emptied is decided in `sheet.rs` today. It moves to `since.rs` as `Since::emptied_bolts`, and the sheet calls it, so the sheet and the page have one owner of it (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).
- One table of cases, `crates/rules/tests/since/`, holds both builds: the machine's build writes each snapshot, and bun holds the module to it.

Not taken: marks in the entries of `proposed`, which would need who signed from each of its callers; and the signature in the standing, which would change the text that every caller keeps.

## The part that this change leaves out

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks that a planned unit hold each part left out before the change lands. There is one part, of the claim `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`:

- **Unit:** `the-page-marks-what-joined-a-waiting-plan`, in `boomdrivedev/boomdrive-cloud`.
- **What it does:** the materializer of Rollway's store calls `since_made` once for each event and keeps the marks, the units taken out and the emptied bolts as rows. The page draws from those rows, in the words of the command line's sheet: `Added to this plan later.`, `Changed in this plan later.` and `Taken out of this plan later: <title>.`
- **What binds it:** `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`, `a-stores-materializers-write-what-a-view-reads@1ae076e20c17` and `what-a-person-does-on-a-page-is-proved-in-a-browser@55d3c88face1`.
- **What it waits for:** a version of Rollway whose module has `since_made`.
- **Until it is done:** a person who answers on the page sees the units that joined, with no mark.

The unit is planned: it stands under that name in the plan that covers boomdrive-cloud, which on 29 December 2026 is the list `boomdrive-next/later.txt` of the family's planner. This repository's own plan covers Rollway alone, so `rollway plan` here does not show it.

## Rules that bind the work

Beside those named above:

- `rollways-rules-judge-each-act-against-the-plan-as-it-stands@482e68584145`: the joining decides which changes to ask for, and `judge` alone takes or refuses each.
- `a-member-shapes-a-waiting-proposal-before-answering-it@1d88a172b504`: a joining gives no change that undoes a signed one.
- `a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1`: a yes is for what its member read, and a draft writes no signature.
- `an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository@8942e39c9aa8`: a new unit under a taken name is refused under `name-taken`.
- `a-rollway-command-opens-its-store-only-to-read-or-write-it@87276305dbab`: the read ends before the draft is resolved, and the write opens the store again.
- `each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3` and `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`: tests run the rules by themselves, then the command in its own process on fakes; the one test of the program is an existing one.
- `a-rule-over-every-input-is-one-property-test@e907c4f925b9`: that a joining keeps what a member changed holds for every draft, so it is one property.
- `names-use-the-domains-terms@16a574f08fa9`: a unit, a bolt, a proposal and a place keep those words in code, JSON and texts.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: a comment gives its point in plain words or a claim's name, never this change.
- `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b` and `public-design-names-no-client@9af78a449ba8`: a refusal gives names and never a unit's words, and no test or text names a person, a computer or a private repository.
- `each-tracked-file-has-a-formatter@7bd720a7a6c1`: Biome formats the new folder of cases, as it does the other tables.
- `every-build-and-test-of-an-agent-counts-in-its-hosts-room@c56ecbfe9ef5`: each check runs through `sluice exec`.

The design departs from none of these claims, and proposes none: what it decides is this command's own.

## Risks / Trade-offs

- [A plan grows while the person reads it] → the marks show what came in, and a yes to the older read is refused and says to read it again.
- [A reword is two changes or more in the full sheet's list] → the short sheet gives one mark, and the list stays the record.
- [Two drafts join at once] → the second names a hash that is no longer the proposal's, so it is refused whole, and its agent proposes again.
- [A reword of an approved part's unit] → that part waits again, as after any change to it.
- [A draft joins a part that was sent back] → the part is other than the member read, so it waits for them again with the marks.
- [Any session with no place can reword a unit of another one] → the sheet marks it, and the person signs what they read.
- [The marks read the proposal once for each change] → a proposal has tens of changes, and only a sheet that is drawn reads them.
