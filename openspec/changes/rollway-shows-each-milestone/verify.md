# Verify

Read at a708fce58, against `bolt/milestones-in-the-terminal`, from 5ea0a352c on.

**The change is not archived.** The checks pass, each scenario has its code and its test, and the two demands of the report before this one are built. One demand of an accepted rule has no task and no code, and the tests of one task keep less than the rule that the task names.

## A demand that no task carried

### The selection of the acts on milestones is not held to the schema's list of names

`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`: "A reader or a test that selects events by name holds its selection to the definition's list of names in a test."

- `ON_MILESTONES` (`crates/rollway-command/src/passed.rs:35`) is such a selection. It decides which acts `rollway milestones` gives as passed over, and where `passed::on` says `the milestones`.
- The repository has the test for this: `each_example_reads_as_the_rules_read_it` (`crates/rollway-command/src/lib.rs:101`). It walks `events::NAMES`, and holds `passed::ON_PROPOSALS`, `drive_store::MERGE` and the sheet's two answers each to the names that the rules read as that act. Its comment says that each place which selects events by name is held there. This change does not touch the file, and `ON_MILESTONES` is not in it.
- `an_act_on_the_milestones` in `passed.rs` spells the three names itself, so it holds the list to the test and not to the definition.
- What goes wrong: with a `v2.MilestonesChanged`, `v1::MilestonesChanged::NAME` still compiles. The command would leave out a passed-over act of the new version, and no test would fail.
- No requirement, decision or task names this rule. Decision 5 says to compare the names "as `passed::ON_PROPOSALS` does it", without the test that holds that list.

Needed: a task by which that test holds `ON_MILESTONES` to each name that the rules read as `Act::ChangeMilestones`, `Act::EndTarget` or `Act::ReachMilestone`. The list has to be readable from `lib.rs`, as `ON_PROPOSALS` is.

## Work that falls short of its task

### The table of timber's answers has its expected messages in the code

Task 3.2 names `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`, which asks for "each answer compared as a snapshot". It lists as a breach "an expected error message written into a test's code", and "two cases that prove one kind of refusal with two keys".

- `the_version_at_a_place` (`crates/rollway-command/src/commands/milestones/tests.rs`) is one table, and holds each case that the task lists. Its expected messages are strings in the test.
- Three of its cases prove one refusal, `timber on this computer gives no tag of 0.3.0`.

Needed: the answers of the table as a snapshot, or words in the design that say why this table departs from the rule.

## Checks

- `sluice exec bolt/milestones-in-the-terminal`, run once: passed, 7 tasks, each recorded for a708fce. They are the format and the lint of `rules` and `command`, `rollway:lint`, `root:format` and `root:openspec`.
- `openspec instructions apply --change rollway-shows-each-milestone --json`: `all_done`, 26 of 26 tasks.
- `openspec validate rollway-shows-each-milestone --strict`: valid.
- **No test ran.** The lint compiled them. The brief has them run on another computer before the merge into main, by `sluice exec main -- moon run rules:test` and `sluice exec main -- moon run command:test`. The four snapshots were written by hand and are unproved until then.

## Requirements and scenarios

Read in the code and the tests, and not run.

| Spec | Requirements | Found |
|---|---|---|
| `milestone-commands` | 17 added | each has its code, and each scenario a test |
| `plan-commands` | 1 added | the same |
| `drive-store` | 1 modified | the same |

The two demands of the report at 156675020 are met:

- A target names each unit that a member dropped, as text and as `dropped` in the JSON, whatever its state (`Standing::work_of`, `Known::does_not_count`).
- A unit that planning amended or kept counts at the newer version, where the one judge of the amendments does not refuse it (`amendments::amended_to`, `put_on`). Where nobody can judge it, the target is not known and names the unit.

Planning's reason why a repository needs no work shows too (`a-target-with-no-work-asks-for-it-once@f0ac15ba6be9`, point 3). The five points of "WHAT BECOMES TRUE" in the brief are built.

## Parts left out with no planned work

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks for a planned unit for each part before the change lands, or a person's word to leave it out. `proposal.md` names each part. The plan of the drive `local`, read again with its done units, and with no proposal waiting, holds a unit for the first alone, `a-person-makes-and-orders-milestones`. Whoever plans the bolt has to settle the other four, and the apply stage cannot:

- who writes that a milestone was reached, which the brief leaves out;
- timber's own answer whether a place holds a landing, through pins too, and whether work can reach the place, with the name of a unit whose work never can;
- the ask for work of a target that has none, its offer as one act, and the order of planning;
- the move of a target to its claim's new version.

## Other findings

None of these holds the change back.

- `versions` of `timber::Ask` has a default that answers "timber was not asked for its versions here", and decision 3 draws it with none. A wrapper that forgets to pass the question on then compiles and reads as no answer. The wrappers that are not tests, `OnHost`, `HandedOver` and `Heard`, each have their own.
- A target whose channel is at an older version reads `not known`, where the rule's example says that it waits for stable. Decision 3 says why: timber does not say what a version pins, and the rule forbids "not met" where no tool can answer.
- A member shows by id. Decision 6 names that departure from `a-member-is-named-by-id-in-records-and-by-alias-to-people@c078bd263153`.
- `rollway milestone make <file>` is named to the person and does not exist until the next unit of this bolt.

## Artifacts

The brief names no artifact that shows what the work builds and gives no command to open one, so none was opened. The plain snapshot at 80 columns was read beside the mockup of decision 6, and shows the same lines.
