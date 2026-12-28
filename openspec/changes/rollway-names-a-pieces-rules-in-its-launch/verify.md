# Verify

The work holds, judged by reading. Read at `5b1bb039`, against `bolt/rollway-next`. No check of the gate and no test ran in this stage.

## Checks

`sluice exec bolt/rollway-next` was started once at `5b1bb039`, with no command after it. It waited for room on the host (`waiting: the host is full`) and started no check. It was ended there, exit 143, on boomdrive-ops's word that no test and no whole gate runs on this computer. So it gives no verdict, and none is recorded.

Owed, on the bolt's newest head on the Mac Studio:

- `#check-static` and `#check-openspec`, which the gate requires. The lint of `command` is among them, and it is the type check too.
- The tests of `command`. Those of this change are `the_arguments_of_each_call`, `the_rules_of_a_units_launch`, `the_launch_of_a_bolts_unit`, `the_rules_of_each_launch` and the modules `commands::run::pass` and `commands::run::fails`.

Below, a test is named for what its code asserts, not for a pass seen here.

## OpenSpec

- `openspec instructions apply --change rollway-names-a-pieces-rules-in-its-launch --json`: `all_done`, 6 of 6 tasks.
- `openspec validate rollway-names-a-pieces-rules-in-its-launch --strict`: `Change 'rollway-names-a-pieces-rules-in-its-launch' is valid`.

## Requirement: A unit's launch names the unit's rules

`launch_of` in `run.rs` fills `Launch::rules` from the unit's claims, and `launched` in `flume.rs` gives each as `--rule` and its value, after `--base` and before `--brief`. `launch_of` is the one place that composes a unit's launch, and the second ask with a recipient copies the same `Launch`.

| Scenario | Held by |
|---|---|
| A unit with two claims | `the_rules_of_a_units_launch` holds the order and both claims in the brief; `the_arguments_of_each_call` holds the arguments |
| A claim that a unit holds twice | `launch_of` skips a claim already in the list; `the_rules_of_a_units_launch` gives `[B, A, B]` and expects `[B, A]` |
| A unit with no claim | The empty list gives no argument; `the_rules_of_a_units_launch`, and the plain launch of `the_arguments_of_each_call` |
| A bolt and its units | `bolts.rs` leaves `rules` empty; `the_rules_of_each_launch` reads the arguments of all three launches |

The brief, the store and the WebAssembly module have no change, as the design says. The row of `rollway run` in `README.md` says the same as the code.

## Claims

The work keeps each claim that the design names. No rule that binds Rollway and that the work touches is missing from the design.

## Seen, and no shortfall

- The flume installed on this host, revision `14d68be9`, has no `--rule` in `flume launch --help`. The design names this risk: until flume is updated, a unit with a claim stays queued with flume's words. flume's version goes to a host before this one, or with it.
