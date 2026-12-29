# Design

## Context

See `proposal.md` for why. The store of each drive can hold `v1.WorkAttemptAmended`: `unit`, `launch`, `host`, `amendment`, `at`. Its `amendment` is the published `unit_amendment`: `id`, `follows`, `made_by`, `claims` (each `claim` and `replaces` as `<name>@<version>`), `words` and `change`. Anything that writes the store can write one, so the event proves nothing.

What stands today and is used as it is:

- `crates/rules/src/waiting.rs` is the model of a rule that takes `Given` and calls nothing, with a JSON door and a table of cases.
- `crates/rules/src/owners.rs` holds `BoomEntry` and `signer()`, which verifies an entry of Boom's log and takes the member from the ledger.
- `crates/rules/src/tries.rs` gives `launch_id`, the id of each attempt of a unit.
- `crates/rollway-command/src/commands/run.rs` makes the pass, and `follow.rs` says its changes.

Flume's side is settled and built beside this change: `flume amend <place> --amendment <file> --json` takes the whole amendment and answers with the published answer, and gives the same answer for the same id again:

| Answer | With | Meaning |
|---|---|---|
| `kept` | `queued` | the place holds it |
| `refused` | `landed` or `ended` | the place's work is over |
| `not_kept` | `secret_in_words`, `secret_in_change`, `path_in_words`, `path_in_change`, `no_agent`, `follows` or `other` | the fault is the amendment's own: final for that id, and the amendments after it go on |

A fault of the computer, such as a store that is behind or a full disk, is none of the three: Flume then gives its own `refused` object with its words. `flume status <place> --json` gives `amendments`, each whole, in the order kept, also for a place that is over while the host holds it. `flume store --json` gives the same `amendments` with each place, also for one that was removed. Flume's plan of this is its commit `e90a2acead`. Until Flume lands it, each test here reads an example of Flume's answer that is made after that plan, and its name says so.

## Goals / Non-Goals

**Goals:**

- One function that the command line and the cloud's broker both call, with the same answers.
- No amendment reaches an agent where a check fails or cannot be judged.
- A pass that stops anywhere hands no amendment over twice and loses none.
- The same records give the same answer at each look, in a pass and in `rollway status`, also after Flume removed a place.

**Non-Goals:**

- Writing an amendment, or asking planning for a new one after a refusal. A later change does both, and asks this function.
- The broker's use of the module, which the cloud's own change builds. When a drive joins an account, the broker judges none of the amendments that came before: the drive answered them. Rollway writes nothing for that.
- Any act of a person. A person's own amendment goes through Flume.

## Decisions

### 1. The rule is one function over one attempt

`crates/rules/src/amendments.rs` holds `amendments(&Given, Holders) -> Vec<Answer>`, where `Holders` gives the member of a key, as `intent_owners` takes it, so that the command line gives the ledger that it holds. `amendments_json(given, ledger)` is its door for text, whose `ledger` is the one that `judge_event` takes. `Given` is:

| Field | What it holds |
|---|---|
| `attempt.stands` | `no_place`, `open`, `landed` or `ended` |
| `attempt.claims` | the claims of the unit in the plan, `<name>@<version>` |
| `attempt.taken` | each amendment that the place holds, whole, in the order kept |
| `amendments` | each `{ host, amendment }` of the attempt in the store's order |
| `planning_runs` | each `{ place, host }`; `host` is null on a drive with no cloud |
| `versions` | each `{ claim, status, base, supersedes }`, `claim`, `base` and `supersedes` as `<name>@<version>`, the last two null where there is none |
| `accepts` | the entries of Boom's log that accept a claim, as `BoomEntry` |

An answer is `{ amendment_id, answer, reason, words }`, by `browser-rules`. A field that is missing or unknown in `Given` does not read, and names itself. The types of the amendment are the generated ones of the pinned schema.

It takes a whole attempt and not one amendment, since `follows` depends on the order, on what was taken, and on an earlier one that waits. A function of one amendment would leave that order to each of its two callers, which is a rule of its own in two places. (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`, `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database`)

The answer is a function of the records alone: it takes no time and no earlier answer. Where several records could give the words, such as two entries that accept one version, the choice goes by the records' own text and never by their place in a list.

Its caller hands over in the order of the answers, and stops at the first that is not kept, since the answers after it count on it. Where the answer was `not_kept`, the caller leaves that amendment out, adds what was kept to `taken`, and asks the function again for the rest. One that follows the amendment left out is then refused with `follows`, which is what the published answer says of it too.

### 2. The order of the checks

For each amendment whose id is neither taken nor seen before:

1. `landed` or `ended`, from `attempt.stands`.
2. `made_by`: a run of `planning_runs` has its `made_by` and its `host`.
3. Behind one that waits: wait for that one, by its id.
4. `follows`: the id last taken.
5. `claims`: each pair by decision 3. A pair that refuses stands before a pair that waits.
6. `no_place`: wait for the place.

A check that needs no record from outside comes first, so nothing forged holds back a good amendment. Only an amendment of a real planning run can wait. Behind it the later ones wait, because an amendment that follows a waiting one is right, and refusing it would send planning to answer again for nothing.

### 3. The claims

The unit rests on a set of versions: `attempt.claims`, and then for each amendment taken, each `replaces` out and each `claim` in. One that is handed over moves the set for those after it.

For each pair, in this order:

- `replaces` is in the set, and no pair before it in the amendment took it. Else refuse.
- `claim` differs from `replaces`. Else refuse.
- `versions` holds `claim`. None, or `proposed`: wait. `accepted`: go on. `rejected`, `withdrawn` or `superseded`: refuse. Any other word: wait, naming it.
- A walk from `claim` over `base` and `supersedes` reaches `replaces`. A version that `versions` lacks: wait. The end of each line, or a version met twice: refuse.
- An entry of `accepts` that Boom counts, whose signed text has `act` as `accepted`, a person as `actor`, and this version, either as `name` and `version` or in the list `versions`. None: wait. One whose `signer()` gives a member: pass. Else, where the ledger is not complete and a signature verifies: wait, with its words. Else refuse.

`status`, `base` and `supersedes` come from Boom's own judge, which each caller asks. The rule judges no claim's state itself (`booms-judge-is-one-crate-that-the-page-runs-as-webassembly`). It does check the signature again, because the drive's ledger says whose key it is (`who-signed-is-read-from-the-key`). A key that was revoked after the accept still counts, as `owners.rs` counts it.

`signer()` gives none for three different things today. It is split so that a caller can tell a signature that does not verify, a key that the ledger does not hold, and a ledger that does not say. `intent_owners` keeps its answers.

### 4. The module

`wasm.rs` exports `amendments(given, ledger)`, with the documentation that `browser-rules` asks for. It also says that the caller stops at the first hand-over that is not kept, and asks again without an amendment that was answered `not_kept`. The cases are `crates/rules/tests/amendments/*.json`, each `{ "given", "ledger" }`. Their accepts are signed by weir-sign's Ed25519 keys made in software, whose signatures come out the same each time, and a test makes those signatures again and compares, so no case holds one that nobody can make. Snapshots hold the answers, and `cases.test.mjs` holds the module to them (`rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun`, `wrong-input-is-one-table-of-cases-for-each-input`). The requirement of every input is a property test (`a-rule-over-every-input-is-one-property-test`).

### 5. The pin and the store

`devenv.yaml` and `devenv.lock` pin `boomdrivedev/schemas` at `71788b416dbaaf8f914010c6dc53aec1f5ee1799`, and `crates/rules/src/events/` is written by `weir schema gen` from it, never by hand (`a-tool-builds-each-schema-only-from-its-pinned-set`). Its `stores/rollway/` is the cloud's at `6acc6b3e36`, byte for byte.

The event is no act: `Act::from_event` answers `NoAct`, and its materializer only grows the tree, as `v1.WorkAttemptStarted`'s does. `Reading::amendments()` gives the events in the store's order, selected by the generated name (`a-reader-names-each-event-by-its-stores-generated-definition`).

### 6. The attempt, from the plan

A unit's attempts are its tries, and the current one has the number tries + 1. `launch_id(drive, Unit, unit, n)` names each. The event's `launch` is matched to one of them:

| The launch is of | `stands` |
|---|---|
| the current attempt of a unit that is started, whose place has no end in Flume's records | `open` |
| the current attempt of a unit that is queued | `no_place` |
| the current attempt of a merged unit, or a place whose end in Flume's records is `landed` | `landed` |
| an earlier attempt, a unit that came back or was dropped, or a place with another end | `ended` |
| no attempt of a unit of the plan | `ended`, with words that say so |

The end is read from Flume's records of launches and ends, which keep it after the place is removed, so `landed` and `ended` never depend on the place. The place of an attempt is the one that the store's `v1.UnitStarted` or its earlier runs name. The answer of `flume status` counts only where its `store_id` is that place, since a later attempt's place has the same name.

### 7. One look, for a pass and for the status

`looked(host, …)` in `src/commands/amendments.rs` gives each amendment that is not taken with its answer, and hands nothing over. The pass calls it after the read that records the launches, and `rollway status` calls it on a drive with no cloud. So the two cannot differ. With the store shut:

1. Read the amendments, the plan's units and the ledger in one opening of the store. With no amendment, stop here.
2. Read Flume's records from their start, where this pass has not. That gives the planning runs: each place whose kind is `rollway/plan` at any version, live or ended, with `host` null. An event with a host then matches none.
3. For each attempt with an amendment, ask `flume status` for its place. Its `amendments` are `taken`. Where an attempt is over and Flume holds its place no more, or holds a later one under its name, take the `amendments` of the place with its id from `flume store --json`, read once a look at the most. That store keeps each place after its removal (`flumes-store-keeps-each-place-after-its-document-goes`). An attempt that never had a place took none.
4. For an attempt that is not over, with an amendment of a planning run that is not taken, read Boom: `boom show <name> --json` for the versions of each claim named, and, where `replaces` is of another claim, `boom show <name>@<version> --json` for what each version of the line supersedes, on to that claim. `boom log --json` is read once a look at the most. Where a read for an amendment fails, that amendment is judged with no version at all, since another read can have given a version without what it supersedes, which the rules would take for a line that is not there. So it is refused only for what no version changes, such as a `replaces` that the unit does not rest on, and else waits with the words of the read, and the later ones wait for it.
5. Judge.

The pass alone then hands over, in the order of the answers. At a `not_kept` it judges the rest of the attempt again from the records that it holds, by decision 1. At any other answer but `kept` it hands over no more of that attempt.

`flume amend` is never asked for an attempt that is over: its place's name can be a later attempt's by then, and the end is known. The amendment is written to a file of `tempfile`, as the brief of an ask is, and Flume's answer is read from its JSON, whatever its exit code. `status` before each hand-over is what `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated` asks, and Flume's same answer for the same id covers a hand-over whose answer was lost. No store is open in steps 2 to 5 or in the hand-over (`a-rollway-command-opens-its-store-only-to-read-or-write-it`). All of it goes through the host's `Run`, so each test gives a stand-in (`each-command-runs-through-a-library-call-that-takes-its-outside-services`).

The look comes last in the pass, so that a slow read of Boom holds back no launch, and so that a unit started in this pass gets its amendment in it.

### 8. What a pass says

`Pass` gains the list `amendments`, by `unit-runs`. The words of a wait name what it waits for: the place, the accept of a version, an earlier amendment by its id, or what did not read (`each-wait-names-whom-or-what-it-waits-on`).

A refusal is in no store. The next pass judges the amendment again, and while no record changed it gives the same refusal. A refused amendment is never handed over later, but its reason can change: once a later amendment was kept, one that came before it is refused with `follows`. The change that writes amendments asks the same function. `README.md` and the skill say so.

An amendment that Flume answers `not_kept` has the answer `not_kept` in the pass, with Flume's reason. No store of the drive keeps that answer either, and Flume works it out anew each time, so the next pass asks again and gets the same one. `rollway status` asks Flume to keep nothing, so it cannot know the answer, and gives such an amendment as `due`.

`rollway status --json` gives `amendments` by `plan-commands`. Its `reason` is the published word, by the rules' own `Reason`, which the JSON of a pass uses too. `due` is what the rules answer with `hand_over` and no pass has handed over yet. With the cloud the list is null, since the broker answers and Rollway does not say what it did.

`follow.rs` gains four changes, `amended`, `amendment_waits`, `amendment_refused` and `amendment_not_kept`, and `Told` keeps the last answer by the amendment's id. A follow keeps the ids of the attempts that are over once it has read them, and asks Flume for them no more. Where an amendment waits, a follow makes the next pass a minute after the last at the latest, since an accept in Boom moves neither Flume's records nor Rollway's store (`each-wait-names-whom-or-what-it-waits-on`).

### Rules relied on

- `a-changed-claim-reaches-work-in-flight-as-an-amendment@a46d5061b2e4`: the checks, the wait and the refusal.
- `an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session@fdd50c0e9a80`: Flume gives it to the agent, so Rollway hands it over and does no more.
- `each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one@de93cc00a47b`: an amendment that no agent of a finished run has is Flume's to give, by the one retry of the newest session that ran an agent. The place then waits on its caller, and a pass gives that wait as it gives any other. Rollway makes no retry for an amendment.
- `each-drive-has-one-broker-that-hands-its-work-to-its-machines`: a drive with the cloud is the broker's, and `rollway run` stays refused there.
- `news-from-outside-wakes-a-tool-and-decides-nothing`: the event starts a look, and the records decide.
- `a-gate-check-fails-what-it-cannot-read`: what does not read never passes.

The design departs from none of them, and proposes no claim: each choice here serves this change alone.

### Alternatives considered

- **An event of each refusal in Rollway's store.** Not taken: the published set has none for a drive with no cloud, and the function gives the same refusal again.
- **`amendments` read from Rollway's store as taken.** Not taken: the store holds what was written, and only Flume holds what a place took.
- **An amendment of a removed place left out of the answer.** Not taken: a refusal that vanishes with the place reads as one that was taken.
- **A check of `made_by` by the plan's own asks.** Not taken: a planning run can start by itself, and Flume's records hold each one.

## Risks / Trade-offs

- [An amendment whose accept never arrives holds back the later ones of its attempt] → Each pass names it and what it waits for. `rollway status` names it too. Only a planning run of the drive can write one that waits.
- [The log of Boom is several megabytes, and a refused amendment of an open attempt has it read in each pass] → It is read once a pass at the most, only for an attempt that is not over and an amendment that a planning run made, and in a pass after the launches.
- [Each pass of a single `rollway run` names again each refusal of work that is over, and asks Flume for its place] → That is what is asked for: a refusal stays answered. The reads happen only where the store holds an amendment of such work, `flume store` once a look, and a follow asks once for each attempt.
- [An amendment that Flume does not keep is `due` in `rollway status`, and each pass asks Flume for it again] → The pass says `not_kept` with the reason, a follow says it once, and the ask writes nothing in Flume. A record of it needs an event that the published set lacks.
- [`flume store` does not give a place's `amendments`] → The amendment of a removed place waits, with words that say so, and is neither refused nor passed over. Flume's change must give them.
- [Flume's answers here are examples made after its plan] → The tests' names say so, and a caller reads any other answer as none, so an amendment then waits.
- [An older Flume has no `amendments`] → The amendment waits, with words that name Flume.

## Migration Plan

Flume's side and this one can land in either order. Nothing writes the event yet, so a landing changes no drive's behavior until the writer's change lands. A return to the build before it opens a store that holds the event, but that build's heads end before the event, as for any name that it does not know.
