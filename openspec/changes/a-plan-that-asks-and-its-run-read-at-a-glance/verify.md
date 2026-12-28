# Verification

The work falls short in one requirement, so the change is not archived. The
rest was judged by reading the code, its tests, its snapshots and its documents
at `59e02f3a`.

## The checks

**Not run.** `sluice exec bolt/a-yes-says-and-starts-all-that-it-covers` was
started once and waited for room on a full host. It was ended there by the
operator's word that no whole gate and no test runs on this computer; sluice
said `stopped: nothing ran`. No check has a verdict from this stage.

Owed, on the Mac Studio on the bolt's newest head:

- the gate of the branch, `#check-static` and `#check-openspec`;
- the tests of `crates/rollway-command`, all of them: the change rewrites many,
  and its tasks have the snapshots written by hand and no test run;
- the look at a real plan and a real run of task 4.2: the commit that ticks it
  says that the look was at made-up ones, and leaves the real ones until this is
  on the bolt.

## OpenSpec

- `openspec instructions apply --change a-plan-that-asks-and-its-run-read-at-a-glance --json`:
  `all_done`, 25 of 25 tasks.
- `openspec validate a-plan-that-asks-and-its-run-read-at-a-glance --strict`: valid.
- `openspec archive`: not run, by the finding below.

## Found: a plain record is not always one line

`terminal-output`, "A record keeps its first word": each record in the plain look
"SHALL be one line that starts with its first word". `unit-runs`, "A made-up
run": "in the plain one each line starts with the first word of its record".

`Change::plain` (`crates/rollway-command/src/commands/record.rs`) makes one part
of a page, and `weir-terminal` wraps that part at the look's width, which is at
most 96 columns and is 96 where the output is no terminal. So a longer record
takes two lines or more in a pipe, and the later ones start with other words. The
change's own snapshot `the-run-at-a-glance-plain-at-120` has four such records:

- `propose`, whose second line is `bread-names-its-flour`;
- `sent back`, whose second line is `no host took it; why: sluice wait 7`;
- `waits`, asked, whose second line is the `flume retry` command;
- `waits`, on hold, whose second line is `gets no new crates before Monday. ...`.

A program that reads a run by its lines takes each of these for a record. No test
holds it: `the_run_at_a_glance` looks at the first word of each page, not of each
line. Records wrapped before this change too, but its specs now promise one line.

The apply stage can settle it in one of two ways: print a plain record past the
width, which also needs the standing requirement "Every text is in the family's
one look" to except it, or make the two texts say that a record is one part that
the look wraps at its width, with its first word at its start. The proposal, the
README and the comment on `screen` in `command.rs` say one line too.

## The specs, by reading

| spec | outcome |
|---|---|
| `plan-commands` | met: `Place::hold` and `Place::addressee` are the one reading, and the plan, the unit's text and the run take it |
| `proposal-commands` | met: the question, numbers, short names, notes, what goes to main, the uncut parts and the end |
| `unit-runs` | met, but for the scenario "A made-up run" above |
| `background-runs` | met: `shown` is in the file, taken out with `--json`, and a line without it uses the unit's name |
| `planning-asks` | met: one heading, and no stage in a terminal with color |
| `terminal-output` | "A record keeps its first word" is not met, as above |

Each test that the tasks name stands in its file, and each of the eight
at-a-glance snapshots is there.
