# Verify report

The work holds. The head that was checked is `8c59aa3c`.

## Checks

- `sluice exec bolt/units-come-back-builds-return`, run once: passed, 16 tasks, recorded for `8c59aa3`. These are the static and the OpenSpec layers. No gate of this repository runs tests.
- `openspec instructions apply --change a-refused-launch-always-gives-its-unit-back --json`: 12 of 12 tasks done.
- `openspec validate a-refused-launch-always-gives-its-unit-back --strict`: valid.
- The tests that prove the scenarios below, run by name with `sluice exec main -- moon run command:test-files -- <name>`: all 10 pass. The command's whole suite did not run.

## Requirements and scenarios

| Requirement | Scenario | Met by |
|---|---|---|
| An end's words are cleaned before they are written | A refusal with a path; a refusal with a secret | `flume::recorded`, called in `Plan::finished`; `two_refusals_one_with_a_path` |
| | An end of flume's store with a path in its reason | the same call; `an_end_with_a_path_in_its_reason` |
| | Any words | the property `any_words_of_flumes_are_taken`, which holds the cut of 4,000 characters too |
| Each refusal of a pass is written by itself | Two refusals, one with a path | the loop in `pass` over `Plan::refused`; `two_refusals_one_with_a_path` |
| | Two refusals, one that the store does not take | `two_refusals_one_that_the_store_does_not_take` |
| A unit that flume does not start stops no other | A bolt whose branch does not stand | `Plan::ask`; `a_bolt_whose_branch_does_not_stand` |
| | A kind that no lock records | `Plan::ask`, `back::units`; `a_kind_that_no_lock_records_and_then_does`, `a_follow_names_a_start_that_flume_does_not_take` |
| | A flume that did not run | `a_flume_that_did_not_run` |
| A unit's launch is never asked for without its id | A flume that gives the ids itself | `Unlaunched::is_refusal`; `the_id_of_a_launch` |
| | A flume that knows no id | `flume::knows_no_option`; `a_flume_that_knows_no_id` |

## Rules

- `a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged`: holds. The brief names version f3cef3380786. Version fcbe02b90112 amends it: a member can also take back a launch that flume never answered for. The brief does not ask for that, and this change builds nothing of it. For a refusal the two versions say the same.
- `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4`: holds. The start is still written before the ask.
- `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`: holds for each unit that came back, in the store and in the answer. See the first item under "Found beside the work".
- `a-unit-that-came-back-is-tried-again-or-dropped@1836fc544649`: holds. After the lock, a pass asks for nothing until a retry.
- `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`: holds. No unit's launch is asked for without its id.
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`: holds. An end that is not written is named, and the next pass asks by the same id.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: holds. weir's cleaner is called, and no pattern is Rollway's own.

No demand of the brief is without a task. The brief names no artifact to open.

## Found beside the work

None of these stops the change.

1. A launch that failed with no refusal leaves the unit started, and the answer's `not_started` gives flume's words uncleaned, as before this change. A secret in them would be repeated, against `no-tool-repeats-a-secret-or-a-private-name`. The design leaves these words out by name, and the brief asks only for the words that are written.
2. The scenario "A pass as JSON" of `unit-runs` says that a refused unit stands in `not_started`. It stands in `came_back`, and did before this change.
3. The bolt moved to `3b5e054` since this branch was cut. A trial merge conflicts in `plugins/claude-code/skills/using-rollway/SKILL.md` alone, where the bolt names `rollway/plan@9` beside the lines on a unit's own kind. The merged text needs `rollway/plan@9` and this change's sentences. The two requirements that this change modifies are the same on the bolt.
