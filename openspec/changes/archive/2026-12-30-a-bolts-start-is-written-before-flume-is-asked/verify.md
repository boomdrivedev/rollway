# Verify

Read at `2f0a78e6`. The checks pass, the work meets its specs, and no demand is
left without a task. The change is archived with this report.

## The checks

`sluice exec` with the branch of this work's bolt, run once with no command:
passed, 9 tasks, recorded for `2f0a78e`. The gate runs no tests.

So these tests ran by name, through `sluice exec main`, and all passed:

- `rules`, 5 tests: a bolt's start, a place by its launch's id, when a launch made
  its place, the cases of `due` and the cases of the rules.
- `command`, 64 tests: `commands::run::of_bolts`, `commands::bolts`,
  `commands::back`, `stopped_at_each_point_and_started_again`, the new tests of
  the tables and of `Runs`, and those of a follow over a bolt.

Not run here: the properties of both crates, the tests that run the program, and
the other older tests that tasks 4.4 to 4.6 and 7.6 name.

## OpenSpec

- `openspec instructions apply --json`: 30 of 30 tasks done.
- `openspec validate --strict`: the change is valid.
- `openspec archive`: 15 requirements added, 13 modified and 1 renamed, in four
  specs.

## The specs against the work

Read in the code, with the named tests above. No requirement falls short.

| Spec | What holds it |
|---|---|
| `plan-rules` | `tries::start_bolt` takes one start of an open bolt's next try and refuses each other under the rule that the spec names |
| `drive-store`, the start | `bolts` has `started`, `launch` and `base`; a second start is in `passed_over`; no position moves |
| `drive-store`, the branch | `v1.BoltBranchCreated` is no act; `Runs::branches` gives its launches from the log |
| `unit-runs`, the start | `Plan::start_bolt` writes the start, reads the plan again, and only then is flume asked, by the start's id and branch |
| `unit-runs`, the place | `Places::of_launch` finds it by the id alone; the search by name, kind and time is gone |
| `unit-runs`, the branch | `Plan::record_branch` writes the record once for each launch that made a place, before the launch's end and the bolt's close |
| `unit-runs`, coming back | `Plan::end_bolts` and a refused ask write one end each, and only a member's retry starts the bolt again |
| `unit-runs`, the second try | `Plan::kept_of_bolt` names a head only where an earlier try made a place |
| `unit-runs`, a stop | the test stops a run before and after each call, in three ways |
| `plan-commands` | `back::bolts` words the one line; `back::launch_of` takes the drop's launch from the plan |

One clause has code, and no test of its own was found: a follow ends with exit 1
naming a bolt whose end the plan cannot hold. `follow::over` gives it from
`Bolts::refused`; the test `a_bolts_landing_with_no_commit` holds the pass alone.

## The rules and the artifacts

Each artifact that the brief names opened: the unit by `rollway show`, and both
claims by `boom show`. What was built does what they show, on a drive with no
cloud, which is the part that is Rollway's.

- The record of a bolt's branch, which
  `a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended@e2c300ed6c28`
  asks in its point 1, is built by tasks 7.1 to 7.7.
- The one part left out, the place of a bolt that leaves the plan, is held by the
  queued unit `a-yes-that-drops-a-bolt-with-a-place-ends-the-place`
  (`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`).
- No departure from a rule was found.

## For the landing

The bolt has moved to `679c51c0` since this branch was cut, and a merge of the two
conflicts. The checks above read this branch alone, not the merge.

- In code: `bolts.rs`, `follow.rs`, `plan.rs`, `status.rs` and `unit.rs` of
  `crates/rollway-command/src/commands`, and `crates/rules/tests/rules/tries.rs`.
- In `openspec/specs/unit-runs/spec.md`, "A launch gives the title that its work
  lands under" changed on both sides. The merged text keeps the bolt's words, "the
  title of the bolt's goal", and its scenario "A goal that opens with a title". It
  leaves out the last sentence, on the `flume launch` of a dropped place, which
  this change took away.
- At the end of the specs `plan-commands`, `plan-rules` and `unit-runs`, both sides
  added or changed requirements at one place. The merged text keeps those of both,
  and "The start of a bolt's try names its launch and its number" in this change's
  words.
