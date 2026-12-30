# Proposal

## Why

A member accepts a new version of a rule while a unit that names the old one is queued. Nothing holds the unit back, so its agent builds on words that no longer bind. `a-changed-claim-reaches-work-in-flight-as-an-amendment@4956387d6110` says that a unit which waits to start does so only once planning has answered for each rule of it that was replaced. A unit that came back after an amendment waits so already. One that no amendment touched does not, since the rules are told of no rule's version.

The unit's brief names that claim at `a46d5061b2e4`, which `4956387d6110` has replaced. Point 5 of the version in force asks for what the brief asks for, so this change follows it.

## What Changes

- A host can give Rollway's rules which version is in force in the place of each version that a queued unit names, as Boom says it. The rules then refuse the start of a unit with a replaced one, under `unit-waits-for-planning`, whether or not the unit was tried before. A rule of another name that superseded it counts as its newer version.
- Where the host gives that list and it says nothing of a version that the unit names, the rules refuse the start under a rule of its own, `rule-not-known`. They never guess.
- The browser's module takes the same list, in `due` as a fourth text and in the standing for `judge` and `judge_event`.
- `rollway run` asks Boom before it starts anything, and again right before it writes each start. With Boom away, a unit that names a rule does not start, and its line says so with Boom's words. A unit that names none starts.
- `rollway plan`, `status`, `show`, `retry`, `run`, a follow, and each command that says what a yes starts, read the unit so. `waits for planning: a rule of it changed` stays the line, with the `rollway ask` that has planning answer.
- A planning run asks what becomes of each queued unit on a replaced version, also where another unit names the due one. Without that the unit would wait for an answer that no run gives.

Planning's answer is a proposal, as it is now, so the unit starts once a member's yes has put it on the version in force, also with the same words.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `plan-rules`: the rules refuse the start of a unit on a replaced version, and of one whose rules nothing tells of.
- `browser-rules`: the module takes the versions in force.
- `unit-runs`: a pass asks Boom before it starts a unit, and says where Boom does not answer.
- `plan-commands`: the plan's lines and JSON say which unit waits for planning or for Boom.
- `planning-runs`: a queued unit on a replaced version has its own question.
- `planning-briefs`: a caller gives such a unit as one that waits for planning.

## Impact

- `crates/rules`: `again.rs`, `plan.rs`, `judge.rs`, `tries.rs`, `turns.rs`, `verdict.rs`, `json.rs`, `wasm.rs` and their tables of cases.
- `crates/brief`: the documentation of `waiting` in `wasm.rs`.
- `crates/rollway-command`: `boom.rs`, `commands/` (`amendments.rs`, `run.rs`, `follow.rs`, `status.rs`, `plan.rs`, `plan/glance.rs`, `unit.rs`, `start.rs`, `answer.rs`, `approval.rs`, `back.rs`, `idle.rs`, `taken.rs`, `planning.rs`), `planning/walk.rs`, `planning/find.rs`, and the tests' stand-ins for Boom.
- `README.md` and the skill `using-rollway`.
- No event and no published schema changes.

## Rules that the work keeps

| Rule | What the work does to keep it |
|---|---|
| `a-changed-claim-reaches-work-in-flight-as-an-amendment@4956387d6110` | Point 5 is built for a unit that never started. |
| `a-target-moves-to-its-claims-new-version-once-planning-has-answered@5437484da85b` | "Planning has answered" is read from the plan: the unit names no replaced version. |
| `only-an-accepted-version-binds-work@51a7940397b6` | Only a version that Boom gives as accepted counts as in force. |
| `a-rule-two-tools-apply-has-one-owner@9141538ac2c2` | One function of the rules says which version is behind, for the command line, the module and planning. |
| `each-wait-names-whom-or-what-it-waits-on@0976537a1238` | The line says that the unit waits for planning, or for Boom, with why. |
| `a-figure-a-tool-cannot-measure-is-absent-with-its-reason@dcc7ca47e4d6` | A version that Boom did not give is said as not known, never as unchanged. |
| `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2` | The accept is a signed event of the drive's own Boom store, and Rollway reads it there before each start. Decision 7 of the design says why Rollway writes no copy. |
| `no-event-stops-a-stores-tables@f83c9deecc3f` | The list never reaches the fold of a store's log, so a start that was written stays taken. |
| `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4` | The check comes before the start is written, and a started unit is never held back by it. |

## Left out

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks that the plan holds a unit for each of these before the change lands, or that a person agreed to leave the part out.

| Part | Its rule | Until it is built | Its unit |
|---|---|---|---|
| The cloud's broker gives the versions in force to the module, in its own repository. | `a-changed-claim-reaches-work-in-flight-as-an-amendment@4956387d6110`, point 5 | A drive with the cloud starts a queued unit on a replaced rule, as it does now. | `the-broker-starts-no-queued-unit-on-a-replaced-rule`, of the cloud's repository, in the plan Boomdrive Later. The broker gives the newest accepted versions, and starts no queued unit whose rule planning has yet to answer. |
| A milestone's target moves to the new version once planning has answered. | `a-target-moves-to-its-claims-new-version-once-planning-has-answered@5437484da85b` | Rollway keeps no milestone, so no target stands on an older version. | `a-milestones-target-moves-to-its-rules-new-version`, of this repository, in the plan Boomdrive Later. It comes after `rollway-keeps-each-milestone`, a unit of the plan that crew keeps. |
