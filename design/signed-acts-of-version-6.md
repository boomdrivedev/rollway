# The signed acts of version 6 of Rollway's events

Version 6 holds three events: `v6.BoltApproved`, `v6.ElaborationAnswered`
and `v6.UnitAdded`. Each is an act that a member signs. The release that
writes them is the one from which `v2.BoltApproved`,
`v1.ElaborationAnswered` and `v1.UnitAdded` stop counting where they are
signed after it. Until then these three count by their signature and by
their key alone, since the page writes the second of them.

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

## The three events

**`v6.BoltApproved`** names the bolt by its id, the bolt's repository and
the head commit that it lets through, by its full id. The commit is its
content hash. The repository is a field that the member signs. The check
compares it with the repository of the bolt in the plan, and an event with
no repository is refused by its schema. No reader fills it, or the head,
from `v5.BoltMergeRequested` or from another event that nobody signed.
`approver` is compared with the key's member.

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

## A unit that came back or was started

`v2.UnitDropped` takes a started unit out of the plan today, as
`v1.UnitDropped` did. Rollway's run writes it from flume's record that the
unit's place was dropped, with the unit, the place, the time and the
record's number. It carries no signature, and nothing says which member
dropped the place. The rules take it for a unit that is started, and for no
other.

`v5.WorkRemoved` is the signed act of a member who removes work that came
back or never started. It is of the form `rollway-act/1` already, with the
work's hash. No command writes it, and the rules read it as no act.

## The older events

A store keeps every event that it holds, and an act that counted when it
entered the plan goes on counting, or a plan would lose work that a member
approved. So the release of version 6 fixes, for each store, the number of
the last event at which the three older events count. What fixes that number
is open: a time in an event is its writer's word, and proves nothing.
