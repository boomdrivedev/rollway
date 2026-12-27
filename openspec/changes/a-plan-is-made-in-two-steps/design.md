# Design

The claims that it builds: `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets`, `a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model`, `code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes`, `a-unit-in-the-plan-is-a-short-outcome-and-holds-no-brief`, `a-claim-becomes-any-number-of-units-and-a-unit-makes-any-number-of-claims-hold`, `a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none` and `a-changed-claim-reaches-work-in-flight-as-an-amendment`.

## The run

```text
walk ──0── work ── check ── plan ── propose ── done
  │         └──refused──┘     └──refused──┘
  ├──5── answer ── packets ── done
  │                   └── clash ── plan
  ├──6── plan
  └──7── propose
```

| Stage | What runs | What it leaves in `.rollway-planning/` |
|---|---|---|
| `walk` | `rollway planning find` | `given.md`, `found.json`, `questions.json` |
| `work` | a session on opus | `work.json` |
| `check` | `rollway planning pieces` | `pieces.json`, or `refused.json` |
| `plan` | a session of its own on opus | `plan.json` |
| `propose` | `rollway planning change` | `planned.json` and `proposed.json`, or `refused.json` |
| `answer` | a session on haiku | `answers.json` |
| `packets` | `rollway planning propose` | `proposed.json`, or `clashes.json` |

The walk's exit says which way the run goes, and the kind reads it as `stage.exit`: 0 new work is due, 5 changed work alone, 6 changed work that a packet can't answer, 7 nothing for a model. Each refusal goes back once, with its words, to the session that wrote the file. A second one leaves the place waiting on its caller.

## What the sessions are given

`given.md` holds, the most stable first: the drive's constitution and its context map, each other repository's open bolts in a line, the whole plan of each due repository, then the due rules, each whole with its narratives and, for a changed rule, the lines that differ from each version that a piece was planned on. A bolt that a waiting proposal makes is there as an open one. Where Boom has no constitution or no map, the file says so. Where Boom doesn't give a due rule whole, the run stops and names it.

The walk marks a bolt that covers a due rule, that holds a rule which rests on one, or that shares a path or a drawn context with one. Each marked bolt needs an answer of keep, amend, split or cancel.

A packet is for one queued piece on an older version of a rule. A started piece, a piece of a waiting proposal, and a rule that touches pieces of two repositories or binds two contexts go to `plan`.

## What the sessions write

`work.json` cuts the work and names no bolt: the pieces with their rules, paths and needs, each rule that an open piece makes hold already, each that needs no work with why, and what a rule lacks. `plan.json` changes the plan: new bolts, new pieces each in a bolt with a reason, changes to pieces that wait, rules named on open pieces, and an answer for each marked bolt.

## What code refuses

- a due rule with no piece and no reason, or a marked bolt with no answer
- a piece of more than 400 characters
- a wait on a piece of another bolt that has not merged, and a need of the work that the plan drops
- a new piece in a bolt whose pieces have all merged, since its merge is asked for then
- a change to a piece that has started
- a change that undoes one made to a waiting proposal
- two bolts that touch one path, unless `beside` says why it does no harm

Rollway's rules then judge each act, as for each other version.

A piece of a waiting proposal has no act that changes its words or its rules. Code drops it and adds it again with a new id, and keeps each wait on it.

## Bounds

- A started piece can't be named on a new rule. The sheet says that it makes the rule hold, and a later run asks again until it merges.
- The store holds no paths of a piece. Code compares the paths of the new pieces, those that the plan gives for an answered bolt, and those that a bolt's branch has changed.
- The reasons live in the run's files. The sheet shows them while the place stands.
- A kind can't declare that it needs no tool shell, so version 3 declares nothing about it.
