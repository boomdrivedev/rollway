# Verification

Verified at a7bfc5d6, against `bolt/rollway-prints-each-error-in-one-form` at b12e0f7d.

**Outcome: the checks pass and the work meets each requirement.**

## The gate

`sluice exec bolt/rollway-prints-each-error-in-one-form`, run once with no command after it: exit 0, `passed: 9 tasks (9 replayed)`, `recorded already under their keys for a7bfc5d`. Each result was replayed from an earlier run on the same inputs. The tasks are `rollway`'s format, lint, typecheck and test, `claude-code`'s typecheck and test, `nix:typecheck`, `root:format` and `root:openspec`. The run did not include `root:commits`.

## OpenSpec

- `openspec instructions apply --change rollways-errors-take-the-one-form --json`: `all_done`, 18 of 18 tasks done.
- `openspec validate rollways-errors-take-the-one-form --strict`: the change is valid.

## The requirements

Each was read against the code and its tests, and is met. Each test named here passes in the gate's output.

| Spec | Requirement | Evidence |
|---|---|---|
| plan-commands | A refusal writes nothing and exits 1 | `a_proposal_that_the_rules_refuse`, `a_proposal_read_back_refused_and_answered_with_no_security_key` |
| plan-commands | With --json an error is one object named error | `a_refusal_printed_as_json`, `a_refusal_in_words`, `each_error_has_its_kind` |
| plan-commands | The kind of an error says what went wrong | `what_was_given_does_not_read`, `a_place_of_no_ids_form_is_invalid_input`, `an_artifact_of_no_commits_form_is_invalid_input`, `a_brief_or_questions_that_do_not_read`, `a_name_of_none_and_of_several`, `a_part_of_none_and_of_several`, `the_kind_of_each_refusal_of_an_ask`, `a_first_read_refused_is_failed`, `errors_of_a_command_line` |
| plan-commands | An error names the commands that help on its drive | `the_commands_that_help_with_each_rule`, over each rule, `the_commands_that_help_name_the_drive`, `errors_of_a_command_line` |
| plan-commands | A command line that does not read prints its usage as text | `errors_of_a_command_line` |
| planning-runs | Clashes with --json are an error of kind conflict | `clashes_printed_as_json`, `a_clash_committed` |
| planning-asks | An ask reads a program's reason in each form that it prints | `a_reason_in_each_form`, `boom_that_does_not_run`, `flumes_refusal_in_its_own_words` |
| unit-runs | A pass reads flume's reason in each form that flume prints | `a_reason_in_each_form`, `flumes_refusal_in_its_words`, `a_bolt_whose_branch_does_not_stand` |

The places left as `Refused::Words`, so `failed`, were read against the table of design 2, and none belongs to another kind. The README lists the six kinds and the four exit codes, and the skill `using-rollway` shows the new form.

## What was not run

- No test runs a whole pass on a launch that flume refuses in the one form. `flumes_refusal_in_its_words` holds its words, and `a_bolt_whose_branch_does_not_stand` holds, with today's form, that the unit stays queued with those words as why. Both go through the one function `refusal`.
- No command was run against the real flume or boom.
