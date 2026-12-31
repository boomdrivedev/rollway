# Tasks

Rules for every task:

- `<test>` below means `sluice exec main -- moon run command:test-files -- <name>`, and `<rules test>` means `sluice exec main -- moon run rules:test-files -- --test rules <name>`. Run each as written, one `sluice exec` at a time (`every-build-and-test-of-an-agent-counts-in-its-hosts-room@c56ecbfe9ef5`). A test that is red on a busy computer runs once more alone.
- "Decision" means one of `design.md`, which also holds the forms of Flume's answers. Paths are under `crates/rollway-command/src` unless they say otherwise.
- Judge by `cut_off_by` alone: never by the word `lost`, by the time at which the computer started, or by a commit (`rollway-has-a-resident-rollway-host@809eca224870`).
- Rollway's store gets no event of this, and no event, property or schema changes (`a-released-schema-version-only-grows@0255d45b5e20`).
- A test runs on the kit's paused clock, forces its order of events, and never waits on a real one (`code-behaves-correctly-under-load@7802bfe8bd6c`). It reads nothing under the host's home (`a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`).
- A comment says its point in plain words, or names a claim by its name (`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`). A comment that a task makes false changes in that task.
- This repository is public: name no person, computer, client or private repository in code, tests or messages (`public-design-names-no-client@9af78a449ba8`).
- Keep in this file, under its task, each choice that the design did not settle, with its reason (`every-build-keeps-a-task-list-that-says-why@8e610cc96d94`).
- Sign off each commit with `git commit -s`.
- Where a rule and the code disagree, stop short and ask.

## 1. The red tests

- [x] 1.1 Teach the made-up Flume (`World` in `commands/follow.rs`) the forms of decision 6: `Step::CutOff`, the `questions` of `flume store`, `flume retry --answers`, and the knobs. Give it no test of its own (`a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`). Done when `a_place_that_asks` and `a_bolt_sent_back_that_its_fix_mends` still pass, each by <test>.
- [x] 1.2 Beside `a_place_that_asks`, write `a_stage_that_a_restart_cut_off`: one unit's stage is cut off before its first commit and another's after it. Each gets one `flume retry` by the key that `flume store` gives, each says its `goes on` line once and no `waits`, both land, and `support::logged` holds only their starts and landings. Assert the lines as text, so that the test compiles before the code. Done when it runs by <test> and fails because no retry was asked for.
- [x] 1.3 Write `a_retry_whose_answer_no_run_read`, a table of two cases: the follow is stopped between the ask and its answer and started again; and the answer never comes while Flume still shows the question at the next look. In each, Flume took one retry, no second key was named, and the unit lands. Done when it runs by <test> and fails for want of a retry.
- [x] 1.4 Write `two_restarts_within_ten_minutes`: two questions of one stage, 600 seconds apart. Two retries with two keys, two `goes on` lines, and the unit lands. Done when it runs by <test> and fails for want of a retry.
- [x] 1.5 Write `what_no_restart_cut_off`, a table of cases: an agent that asks, one that is `lost` with no `cut_off_by`, one with a value that Rollway does not know, and a cut-off one that somebody holds. None gets a retry with `--answers`. The first three are said as `waits` with the command of today, and the last as `held`. Then, over a cut-off stage that nobody holds, a single `run::run` asks for no retry either. Done when it passes by <test>, now and after group 3: it holds what must not change.

## 2. The decision, and what Flume is asked

- [x] 2.1 Add `crates/rules/src/cut_off.rs` by decision 1 and export it in `lib.rs`. No async runtime, network, git or database (`decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`), and no export to the WebAssembly module. Add `crates/rules/tests/rules/cut_off.rs`, a module of `main.rs`, with one table for each function: a retry of a stage with each of the two values; with none; with a hold; with no stage; another act; and 0, 1 and 2 refusals, and just under and at 30 minutes. Done when `cut_off::` passes by <rules test> and `sluice exec main -- moon run rules:lint` passes.
- [x] 2.2 In `flume.rs`, build decision 2: `Waiting::cut_off_by`, `Place::cut_off`, `question`, `retry` and `RETRY_FOR`. The key is read from Flume's store and never put together (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). Add the retry to `the_limit_of_each_call`: five minutes, with words that name `flume retry`. Add one test, `the_question_of_a_wait`, over an answer of `flume store` with a question of another place, of another stage and of another moment beside the right one: it gives the right key, and none without it. Mend the head comment, which lists the limits. Done when both pass, each by <test>.
  - Choice: `Place::cut_off` gives none where Flume gives no `since`: the question can then not be told from an earlier one of the same stage, so the work waits for the person as today.
  - Choice: `question` gives `Unlaunched` as `retry` does, so that a read that Flume refuses counts as a refusal and one with no answer does not.

## 3. The follow asks and says so

- [x] 3.1 Add the record of decision 4: `What::GoesOn`, its first word and its drawing in color in `commands/record.rs`. Add its rows to `a_record_keeps_its_first_word`, for a restart and for a sign-out. Done when that test passes by <test>.
- [x] 3.2 Build decision 3 in `commands/places.rs` and decision 4 in `read` of `commands/follow.rs`. Each ask runs in a task of its own with its limit, and no look waits for it (`a-call-that-can-wait-never-holds-a-queue@86cf773b3995`). The place is read again before a second ask (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`). `waits`, `changes` and `flume::submit` stay as they are. Mend the head comments of both files. Done when the tests of 1.2, 1.3, 1.4 and 1.5 pass, each by <test>.
  - Choice: an ask that is under way is kept until its answer, also where the place shows no question meanwhile, and only then forgotten: Flume can be at work on that very ask, and ending the call could cut it short again and again.
  - Choice: the place that `changed` gets while the run has the stage started again has no `agent` either: an agent that had not begun can stand as `starting`, which would else read as one at work or as one that the person starts.
- [x] 3.3 Write `a_bolt_and_a_fix_that_a_restart_cut_off`, a table of two cases: a stage in the place of a bolt whose merge was asked for, and the stage of its live fix. Each gets one retry by its key, says `goes on` under the bolt's goal, and the bolt lands. The ask for the merge stays a `flume retry --submission`. Mend what fails. Done when it passes by <test>.
- [x] 3.4 Write `a_retry_that_flume_refuses`, a table of cases: refused once and then taken, with no `waits` said; refused twice and then taken, with one `waits` that holds the question's words, Flume's words and the `flume retry --stage` of today, and then the agent's start (`a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677`); and never answered for 30 minutes, with one `waits` that says so. In each, two asks are at least 30 seconds apart. Done when it passes by <test>.
- [x] 3.5 Write `a_slow_retry_beside_another_unit`: the retry of one unit takes four minutes, and another unit's landing is said before it is answered. In a terminal the live line never says `asks you`. Done when it passes by <test>.
- [x] 3.6 In the tests of `commands/ask.rs`, beside `a_run_that_clashes`, write `a_planning_run_that_a_restart_cut_off`: the wait ends as for a stage that failed, and Flume gets no `retry`. Done when it passes by <test>.

## 4. The plan's reads

- [x] 4.1 In `commands/known.rs`, have a `GoesOn` record end the wait before it and be remembered, by decision 5. Add its cases to `the_last_wait_of_a_place`: a wait and then `GoesOn`, `GoesOn` and then a wait, and `GoesOn` and then an agent at work. Done when that test passes by <test>.
  - Choice: any later record of the place ends that it goes on, as decision 5 says, a commit or a failed read too: only the run's own last word of the place counts.
- [x] 4.2 Build decision 5 in `commands/bolts.rs`, for `place_stands` and `merge_stands`. Work that goes on by itself is no wait on the person, and work that a run left to them is one (`each-wait-names-whom-or-what-it-waits-on@0976537a1238`). Beside `a_unit_whose_agent_asks` in `commands/plan.rs`, write `a_unit_that_a_restart_cut_off`, a table over `rollway plan` and `rollway show`: a follow is at work and has said nothing of it yet, so the unit is `at work` with an empty `asks`; no run is at work, so the plan says that an agent does not go on, and `asks` holds the command; a single pass holds the lock, which is as no run; the follow said `waits` after the question was asked, so it counts; the follow's `waits` is older than the question, so it does not; and Flume gives only the line, after a `GoesOn` record, so it does not. Have the test hold the lock and write the run's file, as `a_slow_flume_shows_what_was_last_known` does. Done when it passes by <test>.
  - Choice: where Flume gives only the line, one that names a hold or a question is not counted as going on: both came after the stage was started again.
- [x] 4.3 Beside it, write `a_fix_that_a_restart_cut_off` over `rollway status` and `rollway plan` while a follow is at work: `status` gives nothing that waits, and the bolt reads `came back, and an agent mends it`. Done when it passes by <test>.

## 5. The crate whole

- [x] 5.1 Format what you changed and run the crate's lint. Done when `sluice exec main -- moon run command:format` and `sluice exec main -- moon run command:lint` pass.
- [x] 5.2 Run the command crate's own tests once, now that the work stands, since no merge into the bolt runs them. Done when `sluice exec main -- moon run command:test` passes, or each test that is red there passes once more alone by <test>.
- [ ] 5.3 Run the rules crate's own tests once, for the same reason. Done when `sluice exec main -- moon run rules:test` passes.
