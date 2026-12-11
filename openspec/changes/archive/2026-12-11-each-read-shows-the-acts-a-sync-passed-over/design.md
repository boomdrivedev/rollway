# Design

## Context

See proposal.md, "Why". The code at the branch's base:

- Each materializer of an event of the plan judges the event's act by Rollway's rules in the store's order (`crates/rollway/src/store/materialize.rs`). Where the rules refuse the act, or cannot read it, the materializer writes one row of `passed_over`: the event's number in the store's order, its name, the rule and its words. The rule of an act that does not read is `unreadable`. This is the proposed decision `rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order@ad3a4a950847`, which the spec `drive-store` holds.
- `tables::passed_over` reads the rows back as `PassedOver`. Only `DriveStore::read()` and the store's tests call it. `rollway plan`, `rollway proposals` and `rollway show` read through `DriveStore::reading`, and none of them reads `passed_over`.
- A materializer gets the event as the log holds it: its name, its arguments, its number, and the client id and session id of the copy that committed it (`livestore_core::Event`). weir-resident keeps one client id, 32 hexadecimal digits, in the file `client-id` of each store's folder, and gives it as `OpenStore::client_id()`. So each host's copy of a drive's store has its own client id. Its session id is one fixed word, and says nothing. The leaf of a store's hash tree names the event's client id and session id as its writer (`a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments@ca58f012e366`).
- Version 1's events name who made them in their arguments. A proposal's making names its place. A change to a proposal and a bolt's move name a member's signature or an agent's place. An answer and a unit added name a member's signature. A bolt's hold and release name the member's id in `by`, with no signature (`a-bolts-hold-and-release-are-entries-with-no-signature@198a30c99a6e`). A unit's start and drop name flume's place. A merge and a close name no maker.
- The sheet names an answer's signer by the SHA-256 fingerprint of the key that its signature carries, by `sign::signing_key` and `sign::fingerprint` (`a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1`).
- LiveStore keeps a store's tables in a state file named by a hash of their shape. A changed table gives a new file, which the opening builds from the store's log, and the opening deletes the old file (`livestore-sqlite`, `open_folder`).

## Goals / Non-Goals

**Goals:**

- A member or an agent who reads the plan or a proposal learns of each act on it that a sync put after another act and the store passed over, and learns who took the act, on which host, and why the rules refused it.
- An agent whose proposal the store never took finds it by its id, and reads why.
- The command line and the page read the same table for the acts passed over (`tables-are-livestores-wherever-they-are-read@52e301df13e9`).

**Non-Goals:**

- A host's name for a client id. Rollway keeps no list of hosts. A read names the copy by its client id, and marks the reading host's own copy.
- A check of the signature of an act passed over. The act changed nothing, and its check needs the event's other arguments, which `passed_over` does not keep. The read names the key that the signature carries.
- An act passed over in the sheet that `rollway propose` answers, or that `rollway approve`, `send-back` and `drop` tell the member. They are writes, and a proposal just made has no act passed over.
- The page and the cloud's planning object.

## Decisions

### 1. `passed_over` keeps the copy, what the event names, and who made it

The row of an event passed over gains seven columns, which the materializer writes from the event as the log holds it:

| Column | Holds |
|---|---|
| `client` | the client id of the copy that committed the event |
| `proposal`, `bolt`, `unit` | the proposal, bolt and unit that the event names, each its id or none |
| `place` | the place that the event names, or none |
| `member` | the member's id that `by` names, or none |
| `signature` | the signature that the event carries, as written, or none |

Each column but `client` takes its value from the event's arguments, where the argument is text, else none. So an event whose arguments the rules cannot read fills each column that it can. The materializer stays deterministic: each copy writes the same row for one event.

| Event | `proposal` | `bolt` | `unit` | `place` | `member` | `signature` |
|---|---|---|---|---|---|---|
| `v1.ProposalMade` | `proposal` | | | `place` | | |
| `v1.ProposalChanged` | `proposal` | | | `place` | | `signature` |
| `v1.ProposalAnswered` | `proposal` | | | | | `signature` |
| `v1.UnitAdded` | | `unit.bolt` | `unit.id` | | | `signature` |
| `v1.BoltMoved` | | `bolt` | | `place` | | `signature` |
| `v1.BoltHeld`, `v1.BoltReleased` | | `bolt` | | | `by` | |
| `v1.BoltClosed` | | `bolt` | | | | |
| `v1.UnitStarted`, `v1.UnitDropped` | | | `unit` | `place` | | |
| `v1.UnitMerged` | | | `unit` | | | |

`PassedOver` gains the same fields, and `tables::passed_over` reads them back in the store's order. This adds columns to the row that `rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order` gives, and keeps its rule: the tables of the plan stay as they were, and a materializer never fails on a refusal.

Not taken:
- A read of the store's log for each row, by its number, at the time of the read. The page reads tables, not the log (`tables-are-livestores-wherever-they-are-read`), and the materializer already holds the event.
- The key's fingerprint in the table. Every copy would parse an SSH signature in its materializer, the page among them. The table keeps the signature as `proposals.signature` and `proposal_changes.signature` keep theirs, and the read finds its key as the sheet finds an answer's.
- The event's session id. weir-resident gives each copy one fixed session, so it names nothing that the client id does not.

### 2. A read gives the copy's own client id

`Reading` gains `passed_over()`, the rows in the store's order, and `client()`, the client id of the copy that it reads, from `OpenStore::client_id()`. A read marks an act passed over as this host's where its `client` is the reading copy's.

### 3. One form of an act passed over

`src/passed.rs` draws an act passed over, and a section of them, as text and as JSON, for each read. Given the plan, it names a bolt and a unit by the name that the plan holds, else by its id. A proposal is named by its id.

```text
passed over
  4   v1.BoltHeld   bolt a-drive-plans-in-rollway   by member m2   on host 9f86d081884c7d659a2feaa0c55ad015
      bolt-held: bolt 0b0000000000000000000000000000b1 (a-drive-plans-in-rollway) is held
  6   v1.ProposalChanged   proposal 0a0000000000000000000000000000a1   by key SHA256:Pq9i4vJ2…   on this host
      change-out-of-order: change 1 to proposal 0a0000000000000000000000000000a1 is not one past its last change, 1
```

- The first line gives the event's number and name, what it is on, who took it, and its host. What it is on is each of `proposal <id>`, `bolt <name>` and `unit <name>` that the event names, joined by `, `, else `nothing named`.
- Who took it is each of `by place <id>`, `by member <id>` and `by key <fingerprint>` that the event gives, joined by `, `, else `by no one named`. A signature that names no key gives `by a signature that names no key`.
- The host is `on this host`, else `on host <client id>`.
- The second line gives the rule and its words.

```json
{
  "number": 4,
  "event": "v1.BoltHeld",
  "proposal": null,
  "bolt": "0b0000000000000000000000000000b1",
  "unit": null,
  "place": null,
  "member": "m2",
  "key": null,
  "client": "9f86d081884c7d659a2feaa0c55ad015",
  "this_host": false,
  "rule": "bolt-held",
  "words": "bolt 0b0000000000000000000000000000b1 (a-drive-plans-in-rollway) is held"
}
```

A read's text gives the section after a blank line, and only where it holds an act. A read's JSON always gives `passed_over`, an empty list where it holds none.

Not taken: each act under the bolt, unit or proposal that it is on. An act passed over is often on what the read does not draw: a closed bolt, a unit never added, a proposal never taken. One section in the store's order shows each one, and its numbers give the order that the sync left.

### 4. Which acts each read gives

An act is on a proposal where its event is `v1.ProposalMade`, `v1.ProposalChanged` or `v1.ProposalAnswered`, and on a bolt or a unit where it is any other event.

| Read | The acts passed over that it gives |
|---|---|
| `rollway plan` | each act on a bolt or a unit |
| `rollway proposals` | each act on a proposal whose proposal waits, names no proposal of the standing, or is none |
| `rollway proposals --all` | each act on a proposal |
| `rollway show <proposal>` | each act on a proposal whose proposal is the one shown |

A proposal that an act passed over names and the standing does not hold is a proposal that the store never took, such as the later of two proposals made at once for one repository (`a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`).

Not taken: a command of its own, `rollway passed-over`. A member who reads the plan or a proposal learns of each act passed over on it with no command to know of.

### 5. `rollway show` of a proposal that the store never took

`commands::named` takes, beside the standing, the ids of the proposals that the store never took. `rollway show` gives them, and every other command gives none, so an answer still names only a proposal of the standing. A prefix that names one of each is refused naming both, as a prefix of two proposals is.

```text
proposal 0a0000000000000000000000000000a2   passed over, never taken

passed over
  2   v1.ProposalMade   proposal 0a0000000000000000000000000000a2   by place 0af7651916cd43dd8448eb211c80319c   on host 9f86d081884c7d659a2feaa0c55ad015
      repository-waits: …
```

Its JSON is `{"proposal": <id>, "state": "passed-over", "passed_over": [...]}`, and the command exits 0.

### 6. The sheet takes the acts passed over on it

`sheet::drawn` takes the acts passed over on the proposal and the reading copy's client id, and gives them at the end of the sheet, after its changes and its answer, and as `passed_over` of its JSON. `rollway show` gives them. `rollway propose`, `approve`, `send-back` and `drop` give none.

### 7. Tests

Each scenario is a unit test on weir-resident's kit (`logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`). A test puts two hosts' events in one log as a sync leaves them: it shuts the store, writes another client id into the file `client-id` of the store's folder (`weir_resident::store::CLIENT_ID`), and opens the store again, so the next events carry that client id. The property of the store, that after each event of any sequence the tables give what the rules alone give, holds the new columns too, its expected rows carrying the store's client id and what each event's arguments name (`a-rule-over-every-input-is-one-property-test@e907c4f925b9`). No test runs the binary: the reads print through the same `printed` that the binary's tests prove.

### The claims

This design rests on `rollway-the-familys-planning-tool@3a151fcc3bf6`, `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`, `a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1`, `a-bolts-hold-and-release-are-entries-with-no-signature@198a30c99a6e`, `tables-are-livestores-wherever-they-are-read@52e301df13e9`, `a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments@ca58f012e366`, `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`, `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`, `a-rule-over-every-input-is-one-property-test@e907c4f925b9` and `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`. `boom query --path rollway:<file>` gives no context for the files that it touches, so each claim of the repository binds them.

It extends the proposed decision `rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order@ad3a4a950847`, which gives the row of `passed_over` its number, name, rule and words, with the columns of decision 1. Its statement holds as written.

`a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5` shows a push that a store's object refuses, by its event and its reason and never an argument. An act passed over is no refused push: the object took its event, and the rules passed it over in the store's order. A read gives the arguments that name who took it, as the sheet gives a proposal's place and an answer's key.

This design proposes its decisions 1 to 6 to Boom as the decision `each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows`, which waits for a person's accept.

## Risks / Trade-offs

- [A client id says nothing to a person.] → The read marks the reading host's own copy, and the client id names one copy exactly. A host's name for its copies is the cloud's to give.
- [A signature that another key forged names that key's member.] → The act changed nothing, and the read says only which key the signature carries. The sheet of an answer still checks its signature.
- [A changed table builds each copy's tables again from its log at its next opening.] → LiveStore does it with no step by hand. A drive's log holds hundreds of events, and each read opens the store once.

## Migration Plan

None by hand. A store that a later `rollway` opens finds a new shape of its tables, and LiveStore builds them from the store's log, the rows of `passed_over` with their new columns among them. Rolled back, the older `rollway` builds its own tables again in the same way.
