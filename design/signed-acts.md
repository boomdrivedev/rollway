# The signed acts of Rollway's store

Eight events of version 1 are acts that a member signs:
`v1.ProposalChanged`, `v1.ProposalAnswered`, `v1.ProposalPartAnswered`,
`v1.WorkRemoved`, `v1.ElaborationAnswered`, `v1.UnitAdded`, `v1.BoltMoved`
and `v1.BoltApproved`. Each has one form, `rollway-act/1`.

## What every signed act holds

The form is that of
`a-signed-act-links-only-what-is-fixed-when-it-is-signed@79d6c4af8c36`. The
member signs the RFC 8785 JSON of every field but `signature`:

| field | what it holds |
|---|---|
| `format` | `rollway-act/1` |
| `act` | the event's name without its version, so the bytes of one act are never those of another |
| `drive` | the drive whose store takes the act, or `local` |
| what the act is about | its id, and its content hash as the member read it |
| `read_up_to` | how far the member had read the store: the number of the event, and the head of the store's tree there |
| `signers_last_act` | the hash of the member's last act in the store, by any of their keys, or null for their first |
| `at` | when it was signed |

The act never names its own place in the log.

The member is read from the key by the drive's ledger. Where an event has a
field that names the member, the check compares the two, and an act whose
field names another does not count. An act counts by one check: its
signature, its key's time in the ledger, its drive, its content hash, its
head and its member's last act.

An agent changes a proposal and moves a bolt too. Its act is the same event
with its place, and with `signature` and `signers_last_act` null. It names
what it is about by the hash, as a member's does.

## What each act names

| act | what it names, by which hash |
|---|---|
| `ProposalChanged`, `ProposalAnswered` | the proposal, `proposal_hash` of the form `rollway-proposal/1` |
| `ProposalPartAnswered` | the proposal too, and its part, `part_hash` of the form `rollway-part/1` |
| `WorkRemoved` | the work with the units that go with it, `work_hash` of the form `rollway-work/1` |
| `UnitAdded` | the bolt that the unit names, `bolt_hash`: the form `rollway-work/1` with no dependents |
| `BoltMoved` | the bolt that moves, `bolt_hash` |
| `ElaborationAnswered` | the elaboration, `elaboration_hash` of the form `rollway-elaboration/1`, and what a yes starts, `starts` |
| `BoltApproved` | the head, `artifact`, a commit's id, which is its hash |

`v1.UnitAdded` holds the unit whole, so the signature covers its words and
the act needs no second hash of them.

`rollway-rules` makes each hash and checks it, so the command line, the page
and the cloud never make one apart.

## An answer to an elaboration

It holds two digests, since they say two things. `elaboration_hash` says what
the member read, with every answer. It is made of the elaboration's id, its
subject, its intents in the event's order, and its kind as the event names
it, with no version and no repository.

`starts` says what a yes starts: the subject, the intents, the kind with its
source and its version, the repository, the questions with the answers where
the card had any, and the member's note where they wrote one. It is null for a send back and a drop. A yes without
it does not count (`every-answer-to-a-decision-is-a-signed-claim@3a06b4d8f493`).

`crates/rules/tests/starts/cases.json` holds examples of both with their
digests, copied byte for byte from the cloud's table.

## A unit that came back or was started

A unit whose place was dropped comes back, by `v1.WorkAttemptFinished`,
which Rollway's run writes from flume's record of the end. It carries no
signature, since it drops nothing: the unit waits for an answer
(`a-unit-that-came-back-is-tried-again-or-dropped@7f9df7f963fc`).

`v1.WorkRemoved` is the signed act of a member who removes work that came
back or never started. `rollway drop --unit` and `rollway drop --bolt` write
it.

On a drive with no cloud, `rollway drop --unit` also removes a started unit
whose launch flume never confirmed. One write then holds two events: the end
of the launch, `v1.WorkAttemptFinished` with the outcome `canceled`, which
brings the unit back and carries no signature, and right after it the signed
`v1.WorkRemoved`. The key signs once. A unit whose place flume holds needs
`flume drop` first. Where flume makes a place for that launch later, the next
run has flume drop it, and work that landed stands
(`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@fcbe02b90112`).
