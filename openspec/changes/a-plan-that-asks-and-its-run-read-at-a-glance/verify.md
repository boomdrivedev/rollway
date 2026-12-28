# Verification

The work meets the change's specs, judged by reading its code, its tests, its
snapshots and its documents at `a24ba127`. No check and no test has a verdict
from this stage; those that are owed stand below.

## The checks

**Not run.** `sluice exec bolt/a-yes-says-and-starts-all-that-it-covers` was
started once and waited for room on a full host. It was ended there by the
operator's word that no whole gate and no test runs on this computer; sluice
said `stopped: nothing ran`.

Owed, on the Mac Studio on the bolt's newest head:

- the gate of the branch, `#check-static` and `#check-openspec`;
- the tests of `crates/rollway-command`, all of them: the change rewrites many,
  and its snapshots are written by hand and no test has compared them;
- the look at a real plan and a real run of task 4.2: the commit that ticks it
  says that the look was at made-up ones, and leaves the real ones until this is
  on the bolt.

## OpenSpec

- `openspec instructions apply --change a-plan-that-asks-and-its-run-read-at-a-glance --json`:
  `all_done`, 26 of 26 tasks.
- `openspec validate a-plan-that-asks-and-its-run-read-at-a-glance --strict`: valid.

## The specs, by reading

| spec | outcome |
|---|---|
| `plan-commands` | met: `Place::hold` and `Place::addressee` are the one reading, and the plan, the unit's text and the run take it; neither a hold nor a question to a role counts among what waits for the person |
| `proposal-commands` | met: the question with its points and why, numbers, short names, notes, what goes to main, the uncut parts and the end |
| `unit-runs` | met: titles, the heading, the failed checks asked of sluice once, the hold, the role, the try and the live line |
| `background-runs` | met: `shown` is in the file, taken out with `--json`, and a line without it uses the unit's name |
| `planning-asks` | met: one heading, and no stage in a terminal with color |
| `terminal-output` | met: a plain record starts with its first word and wraps at the look's width, which the specs, the README, the comments and `the_run_at_a_glance` say alike |

Each test that the tasks name stands in its file, and each of the eight
at-a-glance snapshots is there. The plain ones of the run hold no line past 80
and 96 columns, as `the_run_at_a_glance` asks.
