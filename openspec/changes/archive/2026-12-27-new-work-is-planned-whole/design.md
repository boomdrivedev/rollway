# Design

The claims that it builds: `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets`, `a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model`, `code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes`, `a-claim-becomes-any-number-of-units-and-a-unit-makes-any-number-of-claims-hold`, `a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none` and `a-changed-claim-reaches-work-in-flight-as-an-amendment`.

## The run

```text
walk ──0── plan ─────────────────── propose ── done
  ├──5── answer ─────────────────── propose
  ├──6── answer-first ── plan ───── propose
  └──7───────────────────────────── propose
                       propose ──4── plan
                       propose ──3── settle ── propose
```

| Stage | What runs | What it leaves in `.rollway-planning/` |
|---|---|---|
| `walk` | `rollway planning find` | `given.md`, `found.json`, `questions.json` |
| `answer`, `answer-first` | a session on haiku | `answers.json` |
| `plan` | a session on opus | `plan.json` |
| `propose` | `rollway planning change` | `planned.json` and `proposed.json`, or `refused.json`, or `clashes.json` |
| `settle` | a session on opus | `settled.json` |

The kind reads each way as `stage.exit`. The walk exits 0 where new work alone is due, 5 where planned work alone changed, 6 for both and 7 for neither. `propose` exits 4 where it refuses the session's file and 3 where the packets' answers clash. Each goes back once: a second refusal, or a second clash, exits 1, which no transition reads, so the place waits on its caller. Flume counts one bound for a stage, so `propose` has `max_send_backs` 2 and code holds each of the two to one.

Where both kinds of work are due, the packets are answered first, so the session reads what becomes of the planned pieces before it adds to their bolts. One proposal holds both.

## What the session is given

`given.md` holds, the most stable first: the drive's constitution and its context map, each other repository's open bolts in a line, the whole plan of each due repository, then the due rules, each whole with its narratives and, for a changed rule, the lines that differ from each version that a piece was planned on. A bolt that a waiting proposal makes is there as an open one. Where Boom has no constitution or no map, the file says so. Where Boom doesn't give a due rule whole, the run stops and names it.

The walk marks an open bolt with a piece that names a new rule or a rule that rests on a due one, or that shares a path or a drawn context with a due one. Each marked bolt needs an answer in the session's file.

## The packets

A packet is the questions of one bolt: for each queued piece on another version of a due rule, what becomes of it. Each question gives the lines that differ. A started piece, and a piece where a proposal waits, stay on the version that they were planned on, and the run says so.

A change crosses a context's edge where its rule binds two contexts or more, or where it changed under pieces of two repositories. Boom's contexts and Rollway's repositories are all that code can tell an edge by. Such a question clashes until the larger model has settled it.

A split or a cancel of a packet's answer is an act in the proposal, which a member answers. A split or a cancel that the new work's session proposes for a bolt is said to the member on the sheet, and changes nothing.

## What the session writes

`plan.json` has two parts. `work` holds the pieces with their outcomes, rules, paths and waits, each new rule that an open piece makes hold already, each that needs no work with why, and what a rule lacks. `plan` holds the new bolts, the bolt of each piece with a reason, and an answer for each bolt that the new work touches.

## What code refuses

- a new rule with no piece and no reason, or with two answers
- a piece whose words are only its rules' statements said again, or are over 400 characters
- a marked bolt with no answer, or an answer that the file contradicts
- a wait on a piece of another bolt that has not merged
- a new piece in a bolt whose pieces have all merged, since its merge is asked for then
- a new piece that brings back one that a member dropped from the waiting proposal
- two bolts that touch one path, unless `beside` says why it does no harm

A piece is one or two short sentences, as the prompts ask, and at most 400 characters, which is the run's own bound. Code counts them: a new piece over it goes back to the session with the count, and a packet's answer over it clashes.

Rollway's rules then judge each act, as for each other version. Code judges the new work alone first, so a refusal goes to the session that wrote it, and then both together.

A piece of a waiting proposal has no act that changes its rules. Where a new rule is named on one, code drops it and adds it again with a new id, and keeps each wait on it.

## Bounds

- A started piece can't be named on a new rule. The sheet says that it makes the rule hold, and a later run asks again until it merges.
- The store holds no paths of a piece. Code compares the paths of the new pieces, those that the file gives for an answered bolt, and those that a bolt's branch has changed.
- The reasons live in the run's files. The sheet shows them while the place stands.
- A kind can't declare that it needs no tool shell, so version 3 declares nothing about it.
