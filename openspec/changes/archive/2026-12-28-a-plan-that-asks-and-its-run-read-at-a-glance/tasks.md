Iterate: the tests of this change run on another computer. Write them and run none.

# Tasks

Work in order; each group is one commit or more. A check that names a test looks
that the test stands in its file, and starts no test runner. Tick the task as
written, and say in your last words that its tests are owed. Write each snapshot
by hand from the drawing and the design, and never accept one unread. No file,
comment or message names a private repository, a person or a computer, and no
made-up plan is taken from a real one. `src` below is
`crates/rollway-command/src`.

## 1. A hold is no question

- [x] 1.1 `flume::Place` reads `holds`, and `Place::hold()` gives who, until and reason by the table of design 1; `Line::waits` counts the state `held`. Test: a table of cases, `the_hold_of_a_place`, with a hold on the question, on a stage, on the submission beside a question, and with no `by` and no `words`. Check: `git grep -n 'fn the_hold_of_a_place' -- crates/rollway-command/src/flume.rs`.
- [x] 1.2 `Stands` holds the hold, for a unit, a bolt's merge and a fix, and none of them then counts as waiting for the person. `rollway plan` gives the note, the mark of what is next and two lines of the reason, and an empty `asks` with `--json`. Test: `one_on_hold_beside_one_that_asks`, where one waits for the person, and not two. Check: `git grep -n 'fn one_on_hold_beside_one_that_asks' -- crates/rollway-command/src/commands/plan`.
- [x] 1.3 `rollway show` given a unit says the hold with its whole reason, a held question with no command, and nothing to answer. Test: `a_unit_on_hold_gives_its_reason_whole`. Check: `git grep -n 'fn a_unit_on_hold_gives_its_reason_whole' -- crates/rollway-command/src/commands/unit.rs`.
- [x] 1.4 A follow says a hold once, and again where it changes, with no command and `command` as null in its JSON, and the last value of a run names it as a hold. Test: `a_hold_beside_a_question_in_a_run`. Check: `git grep -n 'fn a_hold_beside_a_question_in_a_run' -- crates/rollway-command/src/commands/follow.rs`.
- [x] 1.5 A question to a role reads `asks <role>` by design 2, in the plan, in `rollway show` and in a run, and does not wait for the person. Tests: `a_question_to_a_role_beside_one_to_nobody`, in the plan and in the run, where one waits for the person, and not two; and `a_unit_that_asks_a_role`. Check: `git grep -c 'fn a_question_to_a_role_beside_one_to_nobody' -- crates/rollway-command/src/commands` names two files.

## 2. The sheet

- [x] 2.1 The made-up plan and its run of design 7, in one module that the tests of the sheet and of the run share. Check: `devenv shell -- cargo fmt --check -p rollway-command`.
- [x] 2.2 The question with its points and why, the repositories by their short names, the bolts with `new bolt` or `open bolt`, and an empty line between units (design 3). Tests: the first lines in `the_sheet_of_a_proposal_across_two_repositories`, and `a_sheet_of_two_repositories_with_one_name`. Check: `git grep -n 'fn a_sheet_of_two_repositories_with_one_name' -- crates/rollway-command/src/commands/show.rs`.
- [x] 2.3 What a unit comes after, by number, or by title where the sheet lacks it. Test: `a_unit_names_what_it_waits_for_by_number`. Check: `git grep -n 'fn a_unit_names_what_it_waits_for_by_number' -- crates/rollway-command/src/commands/show.rs`.
- [x] 2.4 A changed, a moved and a dropped unit by design 3, with two lines of the new words, and the was and now of the words with `--full` alone. Tests: `a_sheet_of_what_the_plan_holds` and `a_sheet_of_changed_words`, written anew. Check: `git grep -n 'was 3' -- crates/rollway-command/src/commands` finds the snapshot.
- [x] 2.5 What goes to main by itself, the intents by their words, and what is missing, none of them cut. Tests: `what_goes_to_main_by_itself`, a table over one, two, six and eleven units, an open bolt, a manual bolt and a unit with no bolt, and `a_sheet_that_cuts_no_missing_thing`, with a long intent too. Check: `git grep -n 'fn what_goes_to_main_by_itself' -- crates/rollway-command/src`.
- [x] 2.6 The sheet's end by design 3, for `show`, `ask`, `propose` and each answer, with a start of the id only where several proposals wait. The proposal's id stands with `--full` alone. Tests: `the_end_of_a_sheet`, a table over shown, approve, send-back, drop, answered and two that wait. Check: `git grep -n 'fn the_end_of_a_sheet' -- crates/rollway-command/src`.
- [x] 2.7 The four snapshots of the made-up sheet, in color and plain, at 80 and at 120 columns, each held beside the drawing, and each other snapshot of a sheet written anew. Test: `the_sheet_at_a_glance`, which also holds that none has an id or a version. Check: `git ls-files '*the-sheet-at-a-glance*'` lists four.

## 3. The run

- [x] 3.1 `Shown` beside `Change`, with the title from the plan, and the two drawings of each record by the table of design 4; the plain first word stays. Tests: `a_record_keeps_its_first_word`, a table over each record in both looks, `a_change_as_json`, unchanged, and each test of the crate that compares a record's text, in the new words. Check: `git grep -n 'struct Shown' -- crates/rollway-command/src`.
- [x] 3.2 A title line where the unit changes, and the time where it does. Test: `two_units_in_turn`. Check: `git grep -n 'fn two_units_in_turn' -- crates/rollway-command/src/commands/follow.rs`.
- [x] 3.3 What an agent does, by its stage, with what it was given, from when it began, and which try mends a failure. Tests: each `an_agents_…` test of `follow.rs` in the new words, and `the_try_that_mends`, with a number and with none. Check: `git grep -n 'fn the_try_that_mends' -- crates/rollway-command/src/commands/follow.rs`.
- [x] 3.4 `sluice::failed`, asked once for each failed submission in the task that reads the place, and the lines of its checks by design 5. Tests: `the_checks_that_failed`, a table over `not_run`, `failed_by`, neither, a conflict and an answer that lacks the field, and `a_sluice_that_does_not_answer`. Check: `git grep -n 'fn the_checks_that_failed' -- crates/rollway-command/src/sluice.rs`.
- [x] 3.5 The heading of a run and the live line by design 4, with no stage and no name. Tests: `the_heading_of_a_run`, `the_live_line_of_an_agent`, `the_last_line_of_several_agents`, with one that asks and one on hold. Check: `git grep -n 'fn the_heading_of_a_run' -- crates/rollway-command/src/commands/follow.rs`.
- [x] 3.6 The run's file holds `shown`; a window draws its text from it, prints no `shown` with `--json`, and names a unit of an older line by its name. Tests: `a_window_prints_no_shown_as_json`, `a_window_passes_over_a_line_of_another_version` and `the_live_line_of_a_window`. Check: `git grep -n 'fn a_window_prints_no_shown_as_json' -- crates/rollway-command/src/commands/watch.rs`.
- [x] 3.7 An ask that waits, in a terminal under `Your plan is being made`, with no stage, and plain as it was. Test: `an_ask_in_a_terminal`. Check: `git grep -n 'fn an_ask_in_a_terminal' -- crates/rollway-command/src/commands/ask.rs`.
- [x] 3.8 The four snapshots of the made-up run, in color and plain, at 80 and at 120 columns, each held beside the drawing. Test: `the_run_at_a_glance`, which also holds that the one in color names no stage outside a command. Check: `git ls-files '*the-run-at-a-glance*'` lists four.

## 4. The end

- [x] 4.1 `README.md`, the usage of `show`, `approve` and `run`, the comments of the modules, and the skill `using-rollway` say what each read gives, a hold among it, and the skill says to read a run with `--json`. Check: `devenv shell -- treefmt --fail-on-change README.md plugins/claude-code/skills/using-rollway/SKILL.md`.
- [x] 4.2 Look once at a real plan's sheet and at a real run beside the drawing, on the screen alone. Build the program with `sluice exec main -- cargo build -p rollway`. Show the sheet from a copy of Rollway's store in a scratch folder, with the store's folder variable set to it, and remove the copy. Watch a run only while one is at work, which makes no pass, and leave with Ctrl-C; never follow the copy, which would start work. Put nothing of either in a file, a test, a comment, a commit or your last words. Mend what differs, first in the made-up plan. Check: both have the drawing's order, marks and edges at the terminal's width.
- [x] 4.3 The format by itself. Check: `devenv shell -- treefmt --fail-on-change`.
- [x] 4.4 Once, after 4.3: the lint, which is the type check too, of the crate that changed. Check: `sluice exec main -- moon run command:lint`.
- [x] 4.5 The specs and this change's deltas. Check: `sluice exec main -- check-openspec`.
- [x] 4.6 The specs, the proposal, the design, `README.md` and the comments of `record.rs`, `command.rs` and `follow.rs` say that a plain record is one part, which the look wraps at its width, with its first word at its start. Test: `the_run_at_a_glance` holds at 80 and at 120 columns that each record starts with its word and that no line passes the look's width. Check: `devenv shell -- treefmt --fail-on-change`, then `sluice exec main -- moon run command:lint`, then `sluice exec main -- check-openspec`.
