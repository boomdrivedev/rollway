# Verify

The work holds. Read at `5173a7ec`, against `bolt/your-yes-starts-the-work-and-the-screen-says-what-runs`.

## Checks

`sluice exec bolt/your-yes-starts-the-work-and-the-screen-says-what-runs`, run once with no command after it, exited 0: `passed: 16 tasks`, recorded for `5173a7e`. They are the format, lint and typecheck tasks of the projects that the change touches, `root:licenses` and `root:openspec`.

No test ran in this stage. The repository's gate names none, so that the tests pass rests on the apply stage, which ran them task by task. Below, a test is named for what its code asserts.

## OpenSpec

- `openspec instructions apply --change your-yes-starts-the-work --json`: `all_done`, 23 of 23 tasks.
- `openspec validate your-yes-starts-the-work --strict`: `Change 'your-yes-starts-the-work' is valid`.

## Requirements

Each was read in the code and in the tests that hold its scenarios.

### background-runs

| Requirement | Held by |
|---|---|
| A yes starts the work in the background | `answer.rs` and `approval.rs` call `watch::begun` after the write; `leaves_the_terminal` takes a session. `a_yes_starts_*`, `an_approval_starts_the_run`, `a_closed_window_ends_no_run` |
| One run of a drive makes passes at a time | `Folder::take` in `run.rs` and `follow.rs`. `the_lock_*`, `a_run_at_work_and_a_single_pass`, `a_second_follow_only_watches` |
| A window prints the run's lines | `Screen::says` writes the file, and `watch.rs` prints it. `the_file_of_a_follow`, `a_second_follow_only_watches`, `a_window_of_a_run_that_leaves_work`, `a_window_passes_over_a_line_of_another_version` |
| After a yes the same window shows the work | `Written::goes_on` and `command.rs`'s `window`. `an_approval_then_its_work_*` |
| The end of a window ends the watching alone | `the_last_line_of_a_window_*`. That the run goes on to the landing after Ctrl-C is shown by the lock that stays held, and by the run's own process and session |
| A later window shows the work from the last yes on | `Window::start`. `a_window_opened_after_a_second_yes`, `a_window_of_a_run_started_again` |
| No yes is lost to a run that ends | `follow_for`. `no_yes_is_lost_*`, `a_second_yes_is_the_same_runs` |
| A run that dies loses nothing | `a_killed_run_loses_nothing`, `a_dead_run_*` |
| A run goes on after the computer slept | `Silence` counts tokio's clock, not the time of day. `a_computer_that_slept` |
| A drive with the cloud starts nothing on the host | `a_yes_starts_nothing_beside_the_cloud`, `an_approval_starts_the_run` |

### The modified specs

| Requirement | Held by |
|---|---|
| member-answers: the sheet, what a yes starts, and the line after the touch | `a_yes`, `a_yes_starts_its_pieces`, `a_yes_starts_no_piece_that_waits`, `the_first_yes_of_two_parts` |
| plan-commands: the plan says where nothing runs its work | `nothing_runs_the_plan_*`, for each of its five scenarios |
| unit-runs: a follow goes on until nothing of the plan is left to run | `StoreRead::has_moved` at each look. `a_second_yes_while_a_unit_works`, which also counts the `read` lines, so that the follow's own writes bring no pass |

`README.md` and the skill `using-rollway` say the same as the code.

## Claims

The design names each claim that it departs from, with why. Boom gives `each-process-a-tool-starts-goes-through-weir-residents-child-call` and `nothing-detached` as binding other tools and not Rollway, as the design says.

## Seen, and no shortfall

- After a run that died, `rollway run --follow` beside a single `rollway run` can take the dead run's lines for a run at work. It then says that the run ended before its work was done, and exits 1 with the command that goes on. Nothing is lost, and the same command then works.
- `rollway approve --bolt` on a drive with the cloud says that the bolt can land, and does not name the cloud. It gives no piece its turn, and the scenario of that requirement is an approval of a proposal.
