# Verify

Read at `29ec5bd4`. The checks pass and the work meets its specs. The change is
not archived: one part of an accepted design is left out, and nothing in the
plan holds it.

## Found: a demand that no task carried

**No unit of the plan holds the record of a bolt's branch, `v1.BoltBranchCreated`.**

- `a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended@e2c300ed6c28`,
  point 1, asks it: "Rollway's store records the branch as made once flume's
  store shows the bolt's place." It binds Rollway.
- `proposal.md`, "Left out", and `design.md`, "Non-Goals", leave it out by name.
  The proposal names the claim, and lists that claim among those that the change
  keeps.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`
  asks that the plan hold a unit for each such part before the change lands, or
  that a person agreed to leave it out. It is broken by "a list of parts that
  are out of scope, with no piece of work for one of them".
- `rollway plan` gives no such unit by its name or its words, and the change
  names neither a unit nor a person's agreement. No code writes the event:
  `crates/rollway-command/src/store/materialize.rs` reads it and keeps nothing.

One of three mends it: a task of this change that writes the event, a planned
unit that the proposal names, or a person's agreement that the proposal names.

The other part left out, the place of a bolt that leaves the plan, is held by the
queued unit `a-yes-that-drops-a-bolt-with-a-place-ends-the-place`.

## The checks

`sluice exec bolt/plans-read-better-bolts-end-clean`, run once with no command:
passed, 9 tasks, recorded for `29ec5bd`. They are the format of `root`, `command`
and `rules`, the lint of `command`, `rules` and `rollway`, `nix:typecheck`,
`claude-code:typecheck` and `root:openspec`. The gate runs no tests.

So the tests below ran by name, through `sluice exec main`, and all passed:

- `rules`, 4 tests: a bolt's start, a place by its launch's id, the cases of
  `due` and the cases of the rules.
- `command`, 40 tests: `commands::run::of_bolts`, `commands::bolts`,
  `stopped_at_each_point_and_started_again`, and the new tests of the tables, the
  runs, the follow, the status and the drop.

Not run here: the properties of both crates, the tests that run the program, and
the other older tests that tasks 4.4 to 4.6 name.

## OpenSpec

- `openspec instructions apply --json`: 23 of 23 tasks done.
- `openspec validate --strict`: the change is valid.

## The specs against the work

Read in the code, with the named tests above. No requirement falls short.

| Spec | What holds it |
|---|---|
| `plan-rules` | `tries::start_bolt` takes one start of an open bolt's next try and refuses each other under the rule that the spec names |
| `drive-store` | `bolts` has `started`, `launch` and `base`; a second start is in `passed_over`; no position moves |
| `unit-runs`, the start | `Plan::start_bolt` writes the start, reads the plan again, and only then is flume asked, by the start's id and branch |
| `unit-runs`, the place | `Places::of_launch` finds it by the id alone; the search by name, kind and time is gone |
| `unit-runs`, coming back | `Plan::end_bolts` and a refused ask write one end each, and only a member's retry starts the bolt again |
| `unit-runs`, the second try | `Plan::kept_of_bolt` names a head only where an earlier try made a place |
| `unit-runs`, a stop | the test stops a run before and after each call, in three ways |
| `plan-commands` | `back::bolts` words the one line; `back::launch_of` takes the drop's launch from the plan |

## The rules and the artifacts

Each artifact that the brief names opened: the unit by `rollway show`, and both
claims by `boom show`. What was built does what they show, on a drive with no
cloud, which is the part that is Rollway's.

Beside the demand above, no departure from a rule was found.
