# Proposal

## Why

When a computer restarts in the middle of an agent's work, Flume keeps the unit's place and waits for a retry, since it runs no agent for a lost stage by itself. So approved work stands still until the person types a `flume retry`. Flume now says in the place's question when a restart or a sign-out caused it, so Rollway can give that retry itself.

## What Changes

On a drive with no cloud, while `rollway run --follow` or a run in the background is at work:

- Where the question of a unit's place has `cut_off_by`, the run asks Flume for the retry of that stage, by the key of the question. The same goes for the place of a bolt whose merge was asked for, and for a live fix of a bolt.
- One stop gives one retry. An ask with no answer is made again by the same key, which Flume takes once. A second restart makes a new question, with a retry of its own.
- The run says one line under the unit's title: `goes on: the computer was restarted while its agent worked`. After a sign-out it says `goes on: you signed out while its agent worked`.
- `rollway plan`, `rollway show` and `rollway status` don't count such work among what waits for the person while a run is at work.
- Where Flume refuses the retry twice in a row, or the question still stands after 30 minutes, the work waits for the person as today, with why.

What stays: a question with no `cut_off_by` waits as today, whatever its reason. So does one that somebody holds, the question of a planning run, and all that an older Flume gives. A single `rollway run` retries nothing. Rollway's store gets no event, and neither its schema nor a form of Flume's changes. The records of a run gain one value of `change`, `goes_on`, which a window of another version passes over.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `unit-runs`: a follow asks for the retry of a stage that a restart or a sign-out cut off, and says so.
- `plan-commands`: work that a run takes up again by itself does not wait for the person.
- `terminal-output`: a record can start with `goes on`.

## Impact

- `crates/rules`: a new module `src/cut_off.rs`, which says which question Rollway answers itself and when it is left to the person. No verdict and no export of the WebAssembly module changes.
- `crates/rollway-command`: `src/flume.rs`, `src/commands/places.rs`, `follow.rs`, `record.rs`, `known.rs` and `bolts.rs`, with the made-up Flume of the tests.
- Flume: a version that gives `cut_off_by`. Versions up to 0.73.0 don't, and with them all is as today.
- No dependency, option, event or schema changes.

## Rules

- `rollway-has-a-resident-rollway-host@809eca224870`, point 6: the retry names the question, so one stop gives one retry, and Rollway gives it as the place's caller. The code is in the follow, whose work the resident does; the unit `rollway-host-goes-on-with-your-plan` builds the resident.
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238`: work that goes on by itself is not shown as a wait on the person, and once it does wait on them, it says so with the command.
- `a-lost-stage-waits-for-its-caller@efffc70a5ac7`: Flume starts nothing by itself. Rollway, the caller, asks.
- `each-wait-of-a-place-on-its-caller-is-one-question@288cbc33acd4`: each stop is one question with one key, and the ask names it.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: Flume alone makes the key and says what cut the agent off. Rollway reads both.
- `a-call-that-can-wait-never-holds-a-queue@86cf773b3995`: each ask runs in a task of its own, with a limit, and holds back no look.
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`: the place is read again before a second ask, and a repeat by the same key changes nothing.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: the decision is a function of `crates/rules`.
- `a-unit-that-came-back-is-tried-again-or-dropped@1836fc544649`: no unit that came back is touched. This is a retry of a stage inside a live place.
- `a-released-schema-version-only-grows@0255d45b5e20`: no event, property or schema changes.
