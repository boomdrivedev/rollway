# Verify

Read at 7ed4b4687, against `bolt/milestones-in-the-terminal`, from 5ea0a352c on.

The checks pass and the work holds, so the change is archived in the commit that holds this report.

## The parts that are left out

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks that a planned unit holds each part before the change lands. The first unit below was read in the plan. The others are named by the answer to this stage's question, and this stage did not see them itself. `proposal.md`, `design.md` and `tasks.md` were mended by that answer after the checks ran, and no code changed.

| Part | Unit |
|---|---|
| Making and changing a milestone | `a-person-makes-and-orders-milestones`, next in this bolt |
| Who writes that a milestone was reached | `a-reached-milestone-is-written-once` |
| timber's own answer whether a place holds a landing, through pins too, and whether work can reach the place | `timber-answers-what-runs-where` of timber, and `rollway-asks-timber-what-runs-where`, which also names a unit whose work never can |
| The ask for work of a target that has none, its offer as one act, and the order of planning | `a-target-with-no-work-asks-for-it-once` |
| The move of a target to its claim's new version | `a-target-moves-to-its-claims-new-version` |

Each answer names planned units alone, and a claim names no plan (`a-claim-or-narrative-describes-the-system-and-names-no-plan`), so no claim is proposed for it (`each-answer-given-to-a-unit-becomes-a-claim-or-a-line-that-says-why-not`).

## Checks

- `sluice exec bolt/milestones-in-the-terminal`, run once: exit 0, "passed: 7 tasks (2 replayed)", "recorded 5 results under their keys for 7ed4b46". They are the format and the lint of `rules` and `command`, `rollway:lint`, `root:format` and `root:openspec`.
- `openspec instructions apply --change rollway-shows-each-milestone --json`: `all_done`, 31 of 31 tasks.
- `openspec validate rollway-shows-each-milestone --strict`: valid.
- **No test ran.** The lint compiled them. The brief has them run on another computer before the merge into main, by `sluice exec main -- moon run rules:test` and `sluice exec main -- moon run command:test`. The ten snapshots were written by hand and are unproved until then.

## What the last report found

- `passed::ON_MILESTONES` is held to the schema's names. `each_example_reads_as_the_rules_read_it` (`crates/rollway-command/src/lib.rs`) compares it with each name that the rules read as `ChangeMilestones`, `EndTarget` or `ReachMilestone`, and `an_act_on_the_milestones` walks the list and spells no name (`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`).
- `the_version_at_a_place` has six cases, two kinds of answer and four of refusal, and compares each with its snapshot. No expected message stands in the test (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`). Each of the six files holds what `version_at` gives for its case, traced by hand.

## Requirements and scenarios

Read in the code and the tests, and not run.

| Spec | Requirements | Found |
|---|---|---|
| `milestone-commands` | 17 added | each has its code, and each scenario a test |
| `plan-commands` | 1 added | the same |
| `drive-store` | 1 modified | the same |

The code is in `crates/rules/src/targets.rs`, `crates/rollway-command/src/commands/milestones.rs`, `amended_to` of `commands/amendments.rs`, `commands/status.rs` and `timber.rs`. The tests are in `crates/rules/tests/rules/targets.rs`, `commands/milestones/tests.rs`, the tests of `amendments.rs` whose names begin with `milestones`, and `the_milestones_with_no_network` in `command.rs`. The five points of "WHAT BECOMES TRUE" in the brief are built.

## The brief's three claims

- `a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`: the list keeps the drive's order, units are found through their claims, and a reached milestone stays reached.
- `a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9`: each state is worked out at the read and nothing is written. Dropped units are named, and amended ones count where the amendment stands. The parts in the table above are left out.
- `a-target-in-words-ends-by-the-word-of-the-member-it-names@896111c2d6d0`: the target names its member, and is met only by that member's word.

No other demand was found that no task carried.

## Departures and other findings

None of these holds the change back.

- A target whose channel is at an older version reads `not known`, where the example of `a-milestones-state-is-worked-out-and-only-its-reaching-is-stored` says that it waits for stable. Decision 3 says why: timber does not say what a version pins, and the rule forbids "not met" where no tool can answer.
- A member shows by id. Decision 6 names that departure from `a-member-is-named-by-id-in-records-and-by-alias-to-people@c078bd263153`.
- `versions` of `timber::Ask` has a default that answers that timber was not asked, and decision 3 draws it with none. A wrapper that forgets to pass the question on then compiles and reads as no answer.
- `rollway milestone make <file>` is named to the person and does not exist until the next unit of this bolt.

## Artifacts

The brief names no artifact that shows what the work builds and gives no command to open one, so none was opened. The plain snapshot at 80 columns was read beside the mockup of decision 6, and shows the same lines.
