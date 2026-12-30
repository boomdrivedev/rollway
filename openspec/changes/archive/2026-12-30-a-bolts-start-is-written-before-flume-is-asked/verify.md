# Verify

Read at `571a1179`, which holds the bolt's state at `f5898f01`. The checks pass,
the work meets its specs, and no demand is left without a task. The change is
archived with this report.

## The checks

`sluice exec` with the branch of this work's bolt, run once with no command:
passed, 9 tasks, recorded for `571a117`. The gate runs no tests.

So these tests ran by name, through `sluice exec main`, and all passed:

- `rules`, 5 tests: a bolt's start, a place by its launch's id, when a launch made
  its place, the cases of `due` and the cases of the rules.
- `command`, 70 tests: `commands::run::of_bolts` (27), `commands::back` (18),
  `commands::bolts` (9), those of a follow over a bolt (8),
  `stopped_at_each_point_and_started_again`, `a_bolts_start_read_back`,
  `a_second_start_of_a_bolts_try_is_passed_over`, `the_starts_of_bolts`,
  `the_branches_that_the_store_holds`, `a_dropped_bolt_keeps_its_priority`,
  `a_follow_names_an_unread_launch_of_a_bolt_once` and
  `a_goal_that_opens_with_a_title`.

Not run here: the properties of both crates, the tests that run the program, and
the other older tests that tasks 4.4 to 4.6 and 7.6 name.

## OpenSpec

- `openspec instructions apply --json`: 31 of 31 tasks done.
- `openspec validate --strict`: the change is valid.
- `openspec archive`: 15 requirements added, 13 modified and 1 renamed, in four
  specs. The specs keep what the bolt's newest state says of them.

## The specs against the work

Read in the code, with the named tests above. No requirement falls short.

| Spec | What holds it |
|---|---|
| `plan-rules` | `tries::start_bolt` takes one start of an open bolt's next try and refuses each other under the rule that the spec names |
| `drive-store`, the start | `bolts` has `started`, `launch` and `base`; a second start is in `passed_over`; no position moves |
| `drive-store`, the branch | `v1.BoltBranchCreated` is no act; `Runs::branches` gives its launches from the log |
| `unit-runs`, the start | `Plan::start_bolt` writes the start and reads the plan again, and only then is flume asked, by the start's id and branch |
| `unit-runs`, the place | `Places::of_launch` finds it by the id alone; the search by name, kind and time is gone |
| `unit-runs`, the branch | `Plan::record_branch` writes the record once for each launch that made a place, before the launch's end and the bolt's close |
| `unit-runs`, coming back | `Plan::end_bolts` and a refused ask write one end each, and only a member's retry starts the bolt again |
| `unit-runs`, one line | `back::bolts` words it for the pass, the follow and the status; `follow::over` says first that a unit waits for planning or for Boom, and else that its bolt came back |
| `unit-runs`, the second try | `Plan::kept_of_bolt` names a head only where an earlier try made a place |
| `unit-runs`, a stop | the test stops a run before and after each call, in three ways |
| `plan-commands` | `back::launch_of` takes the drop's launch from the plan; `bolts::take_ask_back` refuses where an ask stands and no start does |

One clause has code, and no test of its own was found: a follow ends with exit 1
naming a bolt whose end the plan cannot hold. `follow::over` gives it from
`Bolts::refused`; the test `a_bolts_landing_with_no_commit` holds the pass alone.

## The rules and the artifacts

Each artifact that the brief names opened: the unit by `rollway show`, and both
claims by `boom show`. What was built does what they show, on a drive with no
cloud, which is the part that is Rollway's.

- Each claim that the change cites by a version is accepted at that version.
- The record of a bolt's branch, which
  `a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended@e2c300ed6c28`
  asks in its point 1, is built by tasks 7.1 to 7.7.
- The one part left out, the place of a bolt that leaves the plan, is held by the
  queued unit `a-yes-that-drops-a-bolt-with-a-place-ends-the-place`
  (`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`).
- No departure from a rule was found.
