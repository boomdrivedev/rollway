# Verify

Head `39442617`, against `bolt/your-plan-outlives-a-restart` at `8964d3bd`. The checks pass. The work falls short in two places, so the change is not archived.

## Checks

- `sluice exec bolt/your-plan-outlives-a-restart`, run once: exit 0, `passed: 10 tasks`, recorded for `3944261`. It holds format, lint, types, licenses and specs. The bolt requires no tests, so this run held none, and this stage ran none. The tests that the tasks name rest on the apply stage's ticks.
- `openspec instructions apply --change a-yes-starts-no-process-of-its-own --json`: 29 of 29 tasks complete, `all_done`.
- `openspec validate a-yes-starts-no-process-of-its-own --strict`: valid.
- The text searches of tasks 4.4, 7.1 and 7.2 give what the tasks say.

## Found work

### 1. A window says nothing after 30 seconds while something holds the lock

**An approval says where no run has read it** in `specs/background-runs/spec.md`: "Where no run has read the yes within 30 seconds, an approval SHALL say, in a window too, that none has said yet that it read it".

`seen` in `crates/rollway-command/src/commands/watch.rs` sets `free_since` anew at each look at which the lock is held. So a window counts its 30 seconds from when the lock was last held, and not from the yes. Beside a `rollway run` whose pass takes a minute, or a run at work that does not read the yes, it says nothing for as long as the lock is held. `proved`, the answer with no window, counts from the start and keeps the requirement.

Decision 3 of `design.md` asks for what the code does, so the spec and the design disagree. `a_yes_that_no_run_reads` tests the window with a free lock alone. Make the two agree: either the window counts from the yes, or the requirement says that a window counts from when the lock was last held. Test a window beside a held lock.

### 2. Comments still say that a command starts the run

Point 7 of `rollway-has-a-resident-rollway-host@809eca224870` is that a yes starts no process of its own, and `a-code-comment-says-its-point-or-names-a-claim@78105795d12c` asks a comment to say its point. These say the opposite of the code. Task 4.4 names the heads of `background.rs`, `follow.rs`, `watch.rs` and `command.rs` alone.

- `commands/answer.rs`, the head: "it starts the drive's run in the background".
- `commands/answer.rs`, on `answer`: "An approval of the proposal starts the drive's run in the background".
- `commands/approval.rs`, the head: "it then starts the drive's run in the background".
- `commands/start.rs`, the head: "it starts the drive's run in the background".
- `commands/back.rs`, the head: "each then starts the drive's run in the background".
- `commands/run.rs`, the head: "`rollway run --follow`, in `super::follow`, makes this same pass again and again". Only the resident's run does.
- `commands/watch.rs`, the head: "opens no store". `follow` in the same file opens it.
- `resident/idle.rs`, on `an_agent_at_work_for_an_hour`: a run "that a yes started".

## Requirements

Read against the code and the tests that hold them. But for the finding above, each is met.

| Spec | Held by |
|---|---|
| `background-runs` | `Follows::of` and `Written` write no run; `watch::follow` and `shows::next` only read; `a_persons_follow_*`, `an_answer_and_its_resident`, `a_closed_window_ends_no_run`, `a_killed_run_loses_nothing` |
| `resident` | `Looked::Outlived` and `Hosting::frees`; `a_yes_that_outlived_a_run`, `a_lock_that_another_holds`, `a_yes_between_two_residents`, `a_yes_beside_the_resident_makes_one_launch` |
| `resident-reach` | `Way::wakes`; the `wakes_*` tests, `a_first_yes_starts_the_resident` with `run --follow` as the fifth read |
| `member-answers` | `a_drop_that_approves_starts_no_run`, `a_yes_starts_its_units` |
| `plan-commands` | `Idle::tell`, `Idle::json` and the glance give `rollway host`, with no `--drive` |
| `unit-starts` | `a_run_that_does_not_start`, with a resident and with none |
| `unit-runs` | `follow_for_host` stays the one run that makes passes; `a_refused_drop_while_the_resident_runs` |

## Rules and artifacts

- What the brief says goes is gone: `background::begin`, `--for-yes`, and the words of an answer whose run did not start.
- No demand of the brief or of the rules is without a task, but for the comments of finding 2, which are the apply stage's to mend.
- The brief names no artifact that shows what the work builds, so none was opened.
