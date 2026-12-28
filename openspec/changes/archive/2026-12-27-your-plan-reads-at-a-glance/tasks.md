# Tasks

Work in order; each group is one commit or more. Each task names the check that
proves it. The tests are written here and run on another computer, on the bolt's
newest head: where a task's check is `command:test-files`, write the named tests,
start no test runner, tick the task as written, and say in your last words that
its tests are owed. A snapshot is written by hand from the drawing and the specs,
and never accepted unread. No file, comment or message names a private
repository, a person or a computer, and no made-up plan is taken from a real one.

## 1. The merge and Weir of today

- [x] 1.1 Take the newest state with `sluice refresh` and merge `bolt/rollway-next`, with no rebase, once it holds the landing of `rollways-two-open-lines-are-one`. Check: `git merge-base --is-ancestor bolt/rollway-next HEAD`.
- [x] 1.2 Add to this change's deltas the three requirements of design 10. Hold each MODIFIED block of the deltas to the merged spec, and carry into it what the merged spec now says and this change does not alter. Check: `sluice exec main -- check-openspec`.
- [x] 1.3 In `Cargo.toml`, put every weir crate at `959b478c4697c192c0923b3e5150c2c28c5e950e`, or a newer commit of Weir's main, add `weir-terminal` there and to `crates/rollway-command/Cargo.toml`, each with its comment, and move `Cargo.lock` and each entry of `nix/packages/git-crates.nix` with them (design 9). Check: `sluice exec main -- moon run nix:typecheck`.
- [x] 1.4 Write `crates/rules/src/events/` again with weir's generator at that revision from the pinned schemas, and make the workspace compile with what Weir now gives. Check: `sluice exec main -- cargo check --workspace --all-targets`.
- [x] 1.5 The license of each new crate is on the list of `deny.toml`. Check: `sluice exec main -- moon run root:licenses`.

## 2. One way to print

- [x] 2.1 `Answer` holds a page, `command.rs` prints it through the one `Screen` and JSON past it, and an error goes plain to the standard error (design 1). A helper in `commands/support.rs` renders a page plain at 96 columns, and one writes a colored page with its codes as tags. Tests: `a_long_value_is_one_json_value`, `an_error_holds_no_code`. Check: `sluice exec main -- moon run command:test-files -- command::tests`.
- [x] 2.2 The line that nothing runs is a page in bold with its command, says `units`, and begins with `Nothing` in both looks; the yellow goes. Test: `the_line_that_nothing_runs_has_no_color`. Check: `sluice exec main -- moon run command:test-files -- commands::idle`.
- [x] 2.3 A follow's record is a page whose first word is that of today, in both looks. Test: `a_record_keeps_its_first_word`. Check: `sluice exec main -- moon run command:test-files -- a_record_keeps_its_first_word`.
- [x] 2.4 The last line of a follow, of an ask and of a window is the look's live line, called ten times a second while it waits, with the slow flume and the note on Ctrl-C (design 8). Rollway writes no code of the terminal. Tests: `the_live_line_of_an_agent`, `the_live_line_of_a_window`. Check: `sluice exec main -- moon run command:test-files -- the_live_line`.
- [x] 2.5 A proposal's sheet, its answers, the list of proposals and the acts passed over are pages: units numbered, `changed`, `moved` and `dropped` in the note, what is missing with the mark of what waits, words wrapped by the look (design 7). `under`, `columns`, `Host.width`, `WIDTH` and the `termios` feature are gone. Write the sheet's snapshots anew. Check: `sluice exec main -- moon run command:test-files -- commands::show`.
- [x] 2.6 No color, mark or width of Rollway's own is left. Check: `git grep -nE 'u\{1b\}\[|x1b\[|termios|const WIDTH' -- crates/rollway-command/src` finds nothing but words in tests that hold an escape for the look to take out.

## 3. The plan at a glance

- [x] 3.1 The facts of the page, as one pure function (design 2): the counts, each unit's state and note, a bolt's line once its units have merged, the order under a repository, and the repositories' names. Tests: a table of cases, `each_unit_says_where_it_stands`, `each_ended_bolt_says_where_it_stands`, `the_order_under_a_repository`, `two_repositories_with_one_name`. Check: `sluice exec main -- moon run command:test-files -- commands::plan`.
- [x] 3.2 What waits for the person, as one list with the command of each, on the command's drive, with a start of an id, `--repository` or `--artifact` only where design 2 needs it. Tests: `what_waits_has_one_command_each`, `a_name_of_two_repositories`, `a_fixed_bolts_yes_names_its_head`. Check: `sluice exec main -- moon run command:test-files -- commands::plan`.
- [x] 3.3 `rollway plan` prints the page, the acts passed over in one line each, and nothing left to do where nothing is. The JSON is as it was, held by the tests that compare it today, unchanged. Tests: `the_plan_names_no_id_and_no_stage`, `a_plan_with_nothing_left`. Check: `sluice exec main -- moon run command:test-files -- commands::plan`.
- [x] 3.4 `rollway plan --done` lists the done units, and changes nothing with `--json`. Tests: `the_done_units`, `done_changes_no_json`. Check: `sluice exec main -- moon run command:test-files -- done`.
- [x] 3.5 The four snapshots of the made-up plan of design 11: with color and plain, at 80 and at 120 columns. Hold each beside the drawing, run with the word `list` at the same width. Check: `sluice exec main -- moon run command:test-files -- the_plan_at_a_glance`.

## 4. One unit whole

- [x] 4.1 `rollway show` takes a unit by its title, or by a start of one, after each way of today. Tests: `a_unit_by_its_title`, `a_start_of_two_titles`. Check: `sluice exec main -- moon run command:test-files -- title`.
- [x] 4.2 The text of a unit is a page that gives its bolt's hold, policy, approval and owner, and no id. Its JSON is as it was. Test: `a_unit_gives_its_bolt_whole`. Check: `sluice exec main -- moon run command:test-files -- commands::unit`.
- [x] 4.3 That text gives what the unit's agent or a fix's agent asks, the merge queue's words, why an approval does not verify, and each command whole, split at the spaces outside quotes. It says so where flume is slow (design 5). Tests: `a_unit_gives_the_question_and_its_answer`, `a_unit_gives_a_merge_that_came_back`, `a_command_breaks_outside_its_quotes`. Check: `sluice exec main -- moon run command:test-files -- commands::unit`.
- [x] 4.4 The plugin's skill `using-rollway`, the usage of `plan` and of `show`, and the comments of the modules say what each read now gives, and the skill says to read the plan with `--json`. Check: `sluice exec main -- moon run claude-code:lint`.

## 5. The end

- [x] 5.1 Look once at the person's own plan beside the drawing, on the screen alone. Run the built program on a copy of Rollway's store in a scratch folder, with the store's folder variable set to it, never on the store itself, and remove the copy. Put nothing of it in a file, a test, a comment, a commit or your last words. Mend what differs from the drawing, first in the made-up plan. Check: the print has the drawing's order, marks and edges at the terminal's width.
- [x] 5.2 The format by itself. Check: `devenv shell -- treefmt --fail-on-change`.
- [x] 5.3 Once, after 5.2: the lint, which is the type check too, of each crate that changed. Check: `sluice exec main -- moon run command:lint rules:lint`.
- [x] 5.4 Merge the bolt's base at `52f8a8541554fd1dccf31c228ed0c097081b51bf`, with no rebase. The plan's page, `rollway show`, a follow and a pass take from it a flume that is slow and loses nothing, and the priority of a launch: flume's slowness is said once, what it refuses to say reads `not read`, and each new record is a page. Tests: `a_slow_flume_in_a_terminal`, `a_slow_flume_with_three_units_at_work`, `the_priority_of_each_launch`, `a_priority_beside_a_run`, `a_unit_gives_the_question_and_its_answer`, `each_ended_bolt_says_where_it_stands`, and that of a started unit's question in `commands::plan`. Check: `sluice exec main -- moon run command:test-files -- commands`.
- [x] 5.5 Hold each MODIFIED block of the deltas to the specs of that base. Check: `sluice exec main -- check-openspec`.
- [x] 5.6 The format by itself, then the lint of each crate that the merge changed, once. Check: `devenv shell -- treefmt --fail-on-change`, then `sluice exec main -- moon run command:lint rules:lint`.
