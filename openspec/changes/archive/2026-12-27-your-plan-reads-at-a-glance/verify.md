# Verify

Verdict: the checks pass and the work holds against each requirement, judged by
reading the code, the tests and the documents. No test of the crates was run
here: the tests are owed.

## Checks

- `sluice exec bolt/a-yes-says-and-starts-all-that-it-covers`, run once at
  `dbead329`: exit 0, `passed: 16 tasks`, 16 results recorded. It ran the
  static checks, lint among them, and no test of the crates.
- `openspec instructions apply --change your-plan-reads-at-a-glance --json`: 23
  of 23 tasks done, state `all_done`.
- `openspec validate your-plan-reads-at-a-glance --strict`: valid.
- Each requirement that the deltas modify or remove stands in the merged specs
  under the same name.
- `bolt/rollway-next` is an ancestor of the head. The search of task 2.6 finds
  escapes in tests and in the tests' helper alone.

## Tests owed

They run on another computer, on the bolt's newest head: `command:test-files`
whole, which holds each test that the tasks name and the snapshots, the tests of
`rules`, whose generated events changed, and the end-to-end test
`a_killed_run_loses_nothing`, whose assertions changed. Each test that the tasks
name is in the tree.

## Requirements, by reading

| Spec | What meets it |
|---|---|
| `terminal-output` | `command.rs` prints each page through one `weir_terminal::Screen`, and JSON past it. The width, the marks, the plain words, `NO_COLOR` and `dumb` are the look's own (`look.rs`, `style.rs`). A follow's record is plain words with its word first. The four snapshots hold each state in color and plain, at 80 and at 120 columns |
| `plan-commands`, the page | `commands/plan/glance.rs` finds the counts, what waits in the order of the spec, the repositories, each line's mark and note, the order by need, `--done`, the end line and the acts passed over with no id. Its tests hold a table of cases for units and for ended bolts |
| `plan-commands`, the JSON | `as_json` of `commands/plan.rs` gives the bolts, owners, merges, `asks`, `passed_over` and `run`, and `--done` changes the page alone |
| `plan-commands`, one unit | `commands/unit.rs` finds a unit by its title after the ways of before, refuses several by name and repository, and gives the bolt, the question or the merge queue's words with the whole command, a yes that does not verify, and a slow flume |
| `plan-commands`, nothing runs | `commands/idle.rs` gives the line in bold, `Nothing` first, and the plan gives it first of what waits |
| `proposal-commands` | `sheet.rs` numbers the units through the sheet, puts `changed`, `moved` or `dropped` before the kind, and marks what is missing. The look wraps the words, and the sheet's snapshots show it |
| `unit-runs`, `background-runs` | `commands/follow.rs` and `commands/watch.rs` give the look a live line ten times a second, with the slow flume, how many more agents run, and in a window the note on Ctrl-C |

## Noted, and no reason to hold the change

Two requirements overlap for one rare state: a bolt set to `manual`, or whose
head moved, with no approval of its head while a fix of it is at work. One says
`asks for your yes`, the other `came back, and an agent mends it` or `asks you`.
The code gives the first, so the plan does not list the fix's question until
the yes is given. `rollway show` of a unit of the bolt gives that question whole. No
scenario covers the state.
