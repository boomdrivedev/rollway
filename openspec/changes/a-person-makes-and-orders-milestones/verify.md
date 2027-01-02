# Verify

Read at 58e824234, against `bolt/milestones-in-the-terminal`, from 4154de8d3 on.

**The change is not archived.** The checks that ran pass, and each scenario has its code and its test. One thing is open: a demand of an accepted rule on the tests that no task carried whole.

## A demand that no task carried

### The table of the file's cases lacks kinds of refusal

`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: "Each input that a tool reads has one test that reads a table of cases, one case for each kind of refusal, each answer compared as a snapshot."

Task 3.1 names the rule and then lists eight refusals, and each of those has its case or its test. `crates/rollway-command/src/milestone_file.rs` refuses in eight more ways, and no case of `crates/rollway-command/tests/milestones/` reaches them:

| Refusal | Where |
|---|---|
| a text that is empty | `shows` |
| a text with space at an end, which the spec names too | `shows` |
| a value that is no text, such as `says = 3` | `Entry::text` |
| `milestones`, `changes` or `targets` that is no list | `Entry::entries`, `Entry::targets` |
| a target that is no table | `Entry::targets` |
| a target with neither `claim` nor `words` | `target` |
| an `on` that is not `<component>/<place>` | `on` |
| a target of a claim that says nowhere where its work must run | `on` |

Needed: a case and its snapshot for each.

### The answers of timber about a policy have their expected messages in the code

The same rule lists as a breach "an expected error message written into a test's code". `declared_says_why_there_is_no_answer` (`crates/rollway-command/src/timber.rs:1490`) is a table of what timber's `status` answers, with three messages as strings. Task 3.3 asks for these tests and names no such rule. No test reaches `timber's answer gives no channels` of `declared_in` (`commands/milestone.rs`).

Needed: the answers as snapshots, with a case for a list that timber's answer lacks, or words in the design that say why this table departs from the rule. The older tests beside it in `timber.rs` are written the same way and are not this change's.

## The parts that are left out

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks that a planned unit holds each part before the change lands. The answer to this stage's question names what holds the first four, and `proposal.md` was mended by it after the checks ran. This stage did not see those units itself: the plan of the drive `local` shows none of them.

| Part | Who holds it |
|---|---|
| A milestone's page | Planned in boomdrive-cloud |
| An agent's proposal of a change, and a proposal's line for a milestone | `a-proposal-says-which-milestone-it-serves` of Rollway. Its card on the page is planned in boomdrive-cloud |
| How a milestone orders the work that starts | `a-bolts-first-milestone-orders-its-launches` of Rollway |
| A member shown by name and alias | `a-waiting-bolts-owner-shows-by-name` of Rollway |
| The ask for work of a target that has none | `a-target-with-no-work-asks-for-it-once` of Rollway, as the answer to the verify stage of `rollway-shows-each-milestone` named it |

The answer names planned units alone, and a claim names no plan (`a-claim-or-narrative-describes-the-system-and-names-no-plan`), so no claim is proposed for it (`each-answer-given-to-a-unit-becomes-a-claim-or-a-line-that-says-why-not`).

## Checks

- `sluice exec bolt/milestones-in-the-terminal`, run once: exit 0, "passed: 12 tasks", "recorded 12 results under their keys for 58e8242". They are the format and the lint of `rules`, `command` and `brief`, `rollway:lint`, `root:format`, `nix:typecheck`, and the format, the lint and the type check of `claude-code`.
- `root:openspec` is not among those 12, though the change writes under `openspec/`. This stage ran no check of its own choosing, so `check-openspec` is not proved here beyond the next two lines. Task 6.3 is ticked for it.
- `openspec instructions apply --change a-person-makes-and-orders-milestones --json`: 17 of 17 tasks complete.
- `openspec validate a-person-makes-and-orders-milestones --strict`: valid.
- **No test ran.** The lint compiled them. The brief has them run on another computer before the merge into main, by `sluice exec main -- moon run rules:test` and `sluice exec main -- moon run command:test`. Each snapshot was written by hand and is unproved until then.
- The bolt moved on from 4154de8d3 to 050b395d5 while this work was built. That was not merged in here.

## Requirements and scenarios

Read in the code and the tests, and not run. `milestone-changes` adds its requirements alone. Each has its code, and each scenario a test.

- What is asked and what it changes: `crates/rules/src/changing.rs`, with `crates/rules/tests/rules/changing.rs`.
- The file: `crates/rollway-command/src/milestone_file.rs`, with `tests/rollway/milestones.rs` and its table.
- The five commands, the page before the touch and the one after it: `commands/milestone.rs`, `milestone/told.rs` and `milestone/after.rs`, with `milestone/tests.rs`.
- What Boom and timber say: `boom.rs` and `timber.rs`, with their tests.
- The command line: `command.rs`, with `milestone_takes_its_arguments`.

The five points of "WHAT BECOMES TRUE" in the brief are built, and its three red tests stand as `two_milestones_by_one_touch`, `each_refusal_comes_before_the_touch` and `a_target_in_words_ends_by_its_member`. No file under `crates/rules/src/events/` and no case under `crates/rules/tests/cases/` changed.

## The brief's three claims

- `a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`: the file takes the form that the rule draws, several changes take one signature, and no unit and no bolt is named. Its point 5 is built for the command alone, as the table above says.
- `a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9`: no command marks a target of a claim, and the page after the touch gives a count of targets and no state of one.
- `a-target-in-words-ends-by-the-word-of-the-member-it-names@896111c2d6d0`: the end is checked at the store's head before the key is told anything, and another member's key is refused with the member that the target names.

## Other findings

None of these holds the change back.

- The snapshot of the page after the touch has the milestones at the margin, where the mockup of decision 8 sets them in by two. The line for the touch reads `waits for you`, where the mockup of decision 7 has `waits`. Both come from the shared parts of the terminal, and no rule asks for the mockup's form.
- A member shows by id, a departure that decision 10 names.

## Artifacts

The brief names no artifact that shows what the work builds and gives no command to open one, so none was opened. The form of the file was held against the drawing in `a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`, and both of its targets read.
