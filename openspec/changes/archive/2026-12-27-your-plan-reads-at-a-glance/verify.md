# Verify

Verdict: the static checks and the checks of the specs pass, and the work holds
against each requirement, judged by reading the code, the tests and the
documents. No test was run here: the tests are owed.

## Checks

Read at `23f55726`, whose base is `52f8a854`.

- `sluice exec bolt/a-yes-says-and-starts-all-that-it-covers` with no command
  was not run: the person's word for this computer rules that run out. So
  sluice holds no recorded result of this stage.
- In its place, the bolt's two required tags alone, once: `sluice exec
  bolt/a-yes-says-and-starts-all-that-it-covers -- moon run ':#check-static'
  ':#check-openspec' --affected --base
  bolt/a-yes-says-and-starts-all-that-it-covers`. Exit 0, 16 tasks completed, 9
  of them cached: format, lint and typecheck, and `root:openspec`, which says
  that the change archives to specs that pass.
- `openspec instructions apply --change your-plan-reads-at-a-glance --json`: 26
  of 26 tasks done, state `all_done`.
- `openspec validate your-plan-reads-at-a-glance --strict`: valid.
- The search of task 2.6 finds escapes in tests and in the tests' helper alone.
- The bolt's base is an ancestor of the head. `bolt/rollway-next` has moved on
  since task 1.1 merged it, and the change is held to the bolt's base.

## Tests owed

They run on another computer, on the bolt's newest head:

- `command:test`, which holds each test that the tasks name, the snapshots of
  the plan and of the sheets, and the end-to-end tests, whose
  `background.rs` changed.
- `rules:test`, since the generated events changed.

Each test that the tasks name is in the tree. The snapshots are written by
hand, and no run has compared them here.

## Requirements, by reading

| Spec | What meets it |
|---|---|
| `terminal-output` | `command.rs` prints each page through one `weir_terminal::Screen`, and JSON past it. A record is plain words with its word first, and the record that flume is slow begins with `Flume`. The four snapshots hold each state in color and plain, at 80 and at 120 columns |
| `plan-commands`, the page | `commands/plan/glance.rs` gives the counts, a slow flume once below the first line, what waits in the order of the spec, the repositories, each line's mark and note, the order by need, `--done`, the last line and the acts passed over with no id |
| `plan-commands`, a slow flume | `commands/bolts.rs` asks for a place's one line first and for its whole status only where the place can wait for a person. It asks for no other unit after a line with no answer. A question whose words come late still reads `asks you`, with the `flume status` that shows it in the JSON |
| `plan-commands`, the JSON | `as_json` of `commands/plan.rs` gives the bolts, owners, merges, `asks` and `passed_over`, and the plan adds `slow` and `run`. `--done` changes the page alone |
| `plan-commands`, one unit | `commands/unit.rs` finds a unit by its title after the ways of before, refuses several by name and repository, and gives the bolt, the question or the merge queue's words with the whole command, a yes that does not verify, and a slow flume once |
| `plan-commands`, nothing runs | `commands/idle.rs` gives the line in bold, `Nothing` first, and the plan gives it first of what waits |
| `proposal-commands` | `sheet.rs` numbers the units through the sheet, puts `changed`, `moved` or `dropped` before the kind, and marks what is missing. The look wraps the words |
| `unit-runs`, `background-runs` | `commands/follow.rs` and `commands/watch.rs` give the look a live line ten times a second. It says for how long flume is slow, and no record says it there; elsewhere one record does. A window adds the note on Ctrl-C |

## Noted, and no reason to hold the change

Two requirements overlap for one rare state: a manual bolt with no approval of
its head while a fix of it is at work. One says `asks for your yes`, the other
`came back, and an agent mends it` or `asks you`. The code gives the first, so
the plan does not list the fix's question until the yes is given. `rollway show`
of a unit of the bolt gives that question whole. No scenario covers the state.
