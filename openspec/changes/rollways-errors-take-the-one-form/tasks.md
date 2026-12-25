# Tasks

Go through "Facts for the builder to check again" in design.md first. Run one
check at a time. A check that runs no test does not pass its task: read the
count. Each test is new unless its task says that it stands. An example in a
text that a person reads names no real project.

## 1. Another program's reason

- [x] 1.1 Add to `crates/rollway/src/programs.rs` the function of design 6, which gives the reason in the JSON that a program printed, from `error.message` first and then each form of today, or none. Add there the unit test `a_reason_in_each_form`: one case for each form, one of an `error` with an unknown `kind` and an unknown member, one with both `error` and `refused`, and one each of an `error` with no `message` and of other JSON, which give none. Check: `sluice exec main -- moon run rollway:test-files -- a_reason_in_each_form`.
- [x] 1.2 Have `refusal` in `crates/rollway/src/flume.rs` take its reason from that function, and keep the whole JSON where it gives none. Extend the test `flumes_refusal_in_its_words`, which stands, with the one form, its `kind` and its `next`, beside today's. Check: `sluice exec main -- moon run rollway:test-files -- flumes_refusal_in_its_words`.
- [x] 1.3 Have `reason` in `crates/rollway/src/commands/ask.rs` take its reason from that function, and keep standard error and then standard output where it gives none. Extend the test `boom_that_does_not_run`, which stands, with the one form. Check: `sluice exec main -- moon run rollway:test-files -- boom_that_does_not_run`.
- [x] 1.4 Extend the test `flumes_refusal_in_its_own_words` of `ask.rs`, which stands, with a launch that Flume refuses in the one form. Check: `sluice exec main -- moon run rollway:test-files -- flumes_refusal_in_its_own_words`.

## 2. The one form

- [x] 2.1 Print each error with `--json` as `error`, by design 1 and 3, in `crates/rollway/src/commands/mod.rs`: `Refused::Rules` as `refused` with `rule` and `offer`, `Refused::Words` as `failed`, and the new `InvalidInput`, `NotFound` and `Ambiguous`, the last two with their `next`. Leave the text without `--json` as it is. Correct the module's comment and the one of `printed`. Change the tests `a_refusal_printed_as_json` and `a_refusal_in_words`, which stand, to the new form, and add `each_error_has_its_kind`, a table of one `Refused` of each kind but `conflict` with its text and its JSON. Check: `sluice exec main -- moon run rollway:test-files -- commands::tests`.
- [x] 2.2 Give a refusal of the rules its `next` by the table of design 4, with a `match` over `Rule` that has no wildcard. Add the unit test `the_commands_that_help_with_each_rule`, over `Rule::ALL`. Check: `sluice exec main -- moon run rollway:test-files -- the_commands_that_help_with_each_rule`.
- [x] 2.3 Add beside `printed` the function that takes the drive that `--drive` named and adds it to each command of Rollway's in `next`, and have `main` print through it, an empty `--drive` taken as none. Add the unit test `the_commands_that_help_name_the_drive`, with a command of Boom's that stays as it is. Check: `sluice exec main -- moon run rollway:test-files -- the_commands_that_help_name_the_drive`.
- [x] 2.4 Print the clashes of a planning run with `--json` as an `error` of kind `conflict`, by design 5, with exit 3. Leave the text and `clashes.json` as they are. Add the unit test `clashes_printed_as_json` to `crates/rollway/src/commands/planning.rs`, over answers that give one new bolt two goals, which reads the committed file too. Check: `sluice exec main -- moon run rollway:test-files -- clashes_printed_as_json`.

## 3. The kind of each error

- [x] 3.1 Give `named` and `bolt_named` in `commands/mod.rs`, and the two places that find no proposal, `answer.rs:185` and `show.rs:86`, their kinds and their `next` by design 2 and 4. Fix each test that matches these as `Refused::Words`. Add the unit test `a_name_of_none_and_of_several` to `commands/mod.rs`, for a proposal and for a bolt, a bolt of another repository among them. Check: `sluice exec main -- moon run rollway:test-files -- a_name_of_none_and_of_several`.
- [x] 3.2 Give the two errors of `chosen` in `commands/answer.rs` their kinds, with `rollway show` of the proposal's full id as `next`. Fix the test there that matches them as `Refused::Words`. Add the unit test `a_part_of_none_and_of_several`. Check: `sluice exec main -- moon run rollway:test-files -- commands::answer`.
- [x] 3.3 Give the kind `invalid_input` to what `rollway propose`, `rollway bolt policy` and `rollway approve --bolt` were given: `propose.rs:31`, `:34` and `:53`, `policy.rs:41` and `approval.rs:72`. Fix each test that matches these as `Refused::Words`. Add the unit test `what_was_given_does_not_read` to `commands/propose.rs`, for a draft's file that is not there, a draft that is not JSON and a place of no id's form. Check: `sluice exec main -- moon run rollway:test-files -- commands::propose`.
- [x] 3.4 Hold the other two of 3.3 by the unit tests `a_place_of_no_ids_form_is_invalid_input` in `commands/policy.rs` and `an_artifact_of_no_commits_form_is_invalid_input` in `commands/approval.rs`. Check: `sluice exec main -- moon run rollway:test-files -- form_is_invalid_input`.
- [x] 3.5 Give the kind `invalid_input` to a planning run's brief, its `FLUME_PLACE_ID` and its questions' file, at the places of `commands/planning.rs` that design 2 lists. Fix each test that matches these as `Refused::Words`. Add the unit test `a_brief_or_questions_that_do_not_read`, one case for each place. Check: `sluice exec main -- moon run rollway:test-files -- a_brief_or_questions_that_do_not_read`.
- [x] 3.6 Give the errors of `commands/ask.rs` their kinds and their `next` by design 2 and 4. An ask that Boom or Flume refuses, or that one of them does not answer, stays `failed`. Add the unit test `the_kind_of_each_refusal_of_an_ask`, one case for each place, with its `next`. Check: `sluice exec main -- moon run rollway:test-files -- commands::ask`.
- [x] 3.7 Hold that a `rollway run` whose first read Flume refuses is `failed` with Flume's words, by the unit test `a_first_read_refused_is_failed` in `commands/run.rs`, printed with `--json`. Check: `sluice exec main -- moon run rollway:test-files -- a_first_read_refused_is_failed`.

## 4. The built program

- [x] 4.1 Give the drive that is no drive's id the kind `invalid_input` in `main.rs`. Change the refused proposal of `a_proposal_read_back_refused_and_answered_with_no_security_key` in `crates/rollway/tests/binary.rs`, which stands, to the new form. Check: `sluice exec main -- moon run rollway:test-files -- a_proposal_read_back_refused`.
- [x] 4.2 Add the test `errors_of_a_command_line` to `crates/rollway/tests/binary.rs`, and name it in the file's comment: `--json plan --no-such-option` exits 2 with the usage on standard error and nothing on standard output; `--json --drive a/b plan` exits 1 with `invalid_input`; and `--json --drive d1 show ffff` exits 1 with `not_found` and `rollway proposals --all --drive d1`. Check: `sluice exec main -- moon run rollway:test-files -- errors_of_a_command_line`.

## 5. The reference and the skill

- [x] 5.1 Write the section "Errors and exit codes" of `README.md` by design 7, and give the README's sentence on what a refusal holds the new names. Change the section "What a refusal says" of `plugins/claude-code/skills/using-rollway/SKILL.md` to the new form: `kind` first, `rule` and `offer` with `refused` alone, `next`, and what to do for `invalid_input`, `not_found` and `ambiguous`, naming `every-tool-prints-an-error-in-one-json-form` among its claims. Check: `sluice exec main -- moon run claude-code:typecheck`, and ``grep -cE '^\| `(refused|invalid_input|not_found|ambiguous|conflict|failed)` ' README.md``, which gives 6.
