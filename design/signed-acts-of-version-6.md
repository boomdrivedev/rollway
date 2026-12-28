# The signed acts of version 6 of Rollway's events

Version 6 holds two events: `v6.ElaborationAnswered` and `v6.UnitAdded`.
Each is an act that a member signs, and each goes in with whatever writes it,
and not before. `v1.ElaborationAnswered` and `v1.UnitAdded`, which they
follow, do not count: they name neither their drive nor what their member
read, and nothing writes either, in Rollway or in the cloud.

## What every signed act holds

Each act is of the one form, `rollway-act/1`
(`a-signed-act-links-only-what-is-fixed-when-it-is-signed@79d6c4af8c36`),
which `v5.ProposalAnswered` and `v5.ProposalPartAnswered` have. The member
signs the RFC 8785 JSON of every field but `signature`:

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
field names another does not count. An act counts by the check that the
answers of version 5 have: its signature, its key's time in the ledger, its
drive, its content hash, its head and its member's last act.

## The two events

**`v6.ElaborationAnswered`** names the elaboration by its id, its hash as
the member read it, the answer and the notes. The hash is over the
elaboration's id, its intent by its version and the kind that runs it, in a
form of its own, `rollway-elaboration/1`. An answer whose hash is not that
of the elaboration that waits does not count.

**`v6.UnitAdded`** names the bolt by its id and holds the unit whole, with
the hash of the unit's words. The bolt is a field of the act and equals the
unit's own `bolt`. The check makes the hash again from the unit's words.

`rollway-rules` makes each of the hashes and checks them, beside those of a
proposal and of a part, so the command line, the page and the cloud never
make one apart.

## The approval of a bolt

Version 6 has no signed form for the approval of a bolt. An approval lets one
head commit of a bolt land, and sluice records it, signed, as it does every
approval; Rollway keeps the bolt's policy alone
(`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@01b91199dedd`).
`v2.BoltApproved` counts as it does today, by its signature and its key.

## A unit that came back or was started

A unit whose place was dropped comes back, by `v5.WorkAttemptFinished`,
which Rollway's run writes from flume's record of the end. It carries no
signature, since it drops nothing: the unit waits for an answer
(`a-unit-that-came-back-is-tried-again-or-dropped@7f9df7f963fc`). No command
writes `v1.UnitDropped` or `v2.UnitDropped`. Where a store holds one, the
rules take it for a unit that is started, and for no other.

`v5.WorkRemoved` is the signed act of a member who removes work that came
back or never started. It is of the form `rollway-act/1` already, with the
work's hash. `rollway drop --unit` and `rollway drop --bolt` write it, and it
counts by the check that the answers of version 5 have.

## The older events

A store keeps every event that it holds. The rules pass over each
`v1.ElaborationAnswered` and each `v1.UnitAdded` with the reason, as they pass
over `v1.ProposalAnswered` and `v5.PartAnswered`, and none of them stops the
store. No plan loses work by it, since no store took either event from a
writer.
