# Verify

Head `7adfa1fd`, against `bolt/your-plan-outlives-a-restart` at `8964d3bd`. The checks pass and the work holds, so the change is archived.

## Checks

- `sluice exec bolt/your-plan-outlives-a-restart`, run once: exit 0, `passed: 10 tasks (5 replayed)`, recorded for `7adfa1f`. It holds format, lint, types, licenses and specs. The bolt requires no tests, so this run held none, and this stage ran none. That the named tests pass rests on the apply stage's ticks. This stage read them, and did not run them.
- `openspec instructions apply --change a-yes-starts-no-process-of-its-own --json`: 31 of 31 tasks complete, `all_done`.
- `openspec validate a-yes-starts-no-process-of-its-own --strict`: valid.
- The text searches of tasks 4.4, 4.7, 7.1 and 7.2 give what the tasks say.

## The two findings of the verify before this one

- A window now counts its 30 seconds from its start, whatever holds the lock meanwhile (`seen` in `commands/watch.rs`). The requirement, decision 3 and the code agree, and `a_window_beside_a_held_lock` holds both cases of a lock that is held for a minute.
- The comments that said that a command starts the run now say that the resident alone does (task 4.7).

## Requirements

Read against the code and the tests that hold them. Each is met.

| Spec | Held by |
|---|---|
| `background-runs` | `Follows::of` and `Written` start no run; `watch::follow` and `shows::next` only read; `a_persons_follow_*`, `an_answer_and_its_resident`, `a_window_beside_a_held_lock`, `a_closed_window_ends_no_run`, `a_killed_run_loses_nothing` |
| `resident` | `Looked::Outlived` and `Hosting::frees`; `a_yes_that_outlived_a_run`, `a_lock_that_another_holds`, `a_lock_that_another_holds_at_a_stop`, `a_yes_between_two_residents`, `a_yes_beside_the_resident_makes_one_launch` |
| `resident-reach` | `Way::wakes`; the `wakes_*` tests, `a_first_yes_starts_the_resident` with `run --follow` as the fifth read |
| `member-answers` | `a_drop_that_approves_starts_no_run`, `a_yes_looks_for_the_resident_once_the_proposal_is_approved` |
| `plan-commands` | `Idle::tell`, `Idle::json` and the glance give `rollway host`, with no `--drive`; `nothing_runs_on_a_named_drive` |
| `unit-starts` | `a_run_that_does_not_start`, with a resident and with none |
| `unit-runs` | `follow_for_host` is the one run that makes passes; the refused drop's words in `commands/back.rs` |

The requirements of these specs that the change leaves alone still hold beside it.

## Rules and artifacts

- What the brief says goes is gone: `background::begin`, `--for-yes`, and the words of an answer whose run did not start.
- No demand of the brief or of the rules is without a task.
- The brief names no artifact that shows what the work builds, so none was opened.

## Suggestion, which holds nothing back

`a_closed_window_ends_no_run` in `tests/end_to_end/background.rs` sleeps 2 seconds before it sends SIGINT, so that the window hears it. The head of `tasks.md` asks a test to force the order of events, and never by a wait of some length. The window begins to hear a Ctrl-C right after it prints its first lines, with nothing awaited between, so the 2 seconds are a wide margin. The rule `code-behaves-correctly-under-load@7802bfe8bd6c` names no such wait as a breach, and `a_persons_follow_that_is_stopped` holds the same scenario on a paused clock. To hear the signal before the first line is printed would let the sleep go.
