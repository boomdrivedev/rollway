# Verify

Read at 2e07b62c4, against `bolt/milestones-in-the-terminal`, from 4154de8d3 on.

**The work holds, and the change is archived with this report.** The checks pass, each task is done and each requirement has its code. No test ran on this computer, as the brief asks.

## What the last report found

- **The page after the touch gave a reached milestone no count of targets**, where the spec asked for one: mended by task 6.5. The requirement "The member reads what stands after the touch" now says what the page does: each open milestone with how many targets it has, and each reached one as reached. `list` in `milestone/after.rs`, the snapshot `after-it-plain-at-80` and decision 8 agree with it. The JSON gives the count of both, as its scenario says.

## Demands that no task carried

None was found.

## Checks

- `sluice exec bolt/milestones-in-the-terminal`, run once at 2e07b62c4: exit 0, "passed: 12 tasks (11 replayed)", "recorded 1 result under its key for 2e07b62". They are the format and the lint of `rules`, `command` and `brief`, `rollway:lint`, `root:format`, `nix:typecheck`, and the format, the lint and the type check of `claude-code`.
- `root:openspec` is not among those 12. OpenSpec's own answers are the next two lines, and the archive checks the spec that it writes.
- `openspec instructions apply --change a-person-makes-and-orders-milestones --json`: 20 of 20 tasks complete.
- `openspec validate a-person-makes-and-orders-milestones --strict`: valid.
- **No test ran.** The lint compiled them. They are run on another computer before the merge into main, by `sluice exec main -- moon run rules:test` and `sluice exec main -- moon run command:test`. Each snapshot was written by hand and is unproved until then.
- The bolt moved on from 4154de8d3 to 050b395d5. That was not merged in here. A trial merge by `git merge-tree` has no conflict, and no check ran on its result.

## Requirements and scenarios

Read in the code and the tests, and not run. Each requirement has its code, and each scenario has a test.

- What is asked and what it changes: `crates/rules/src/changing.rs`, with `crates/rules/tests/rules/changing.rs`.
- The file: `crates/rollway-command/src/milestone_file.rs`, with `tests/rollway/milestones.rs` and its table.
- The five commands, the page before the touch and the one after it: `commands/milestone.rs`, `milestone/told.rs` and `milestone/after.rs`, with `milestone/tests.rs`.
- What Boom and timber say: `boom.rs` and `timber.rs`, with their tests.
- The command line: `command.rs`, with `milestone_takes_its_arguments`.

The five points of "WHAT BECOMES TRUE" in the brief are built, and its three red tests stand as `two_milestones_by_one_touch`, `each_refusal_comes_before_the_touch` and `a_target_in_words_ends_by_its_member`. No file under `crates/rules/src/events/`, no case under `crates/rules/tests/cases/` and no pin changed.

## The brief's three claims

- `a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`: the file takes the form that the rule draws, several changes take one signature, and no unit and no bolt is named. Its point 5 is built for the command alone.
- `a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9`: no command marks a target of a claim, and the page after the touch gives no state of a target.
- `a-target-in-words-ends-by-the-word-of-the-member-it-names@896111c2d6d0`: another member's key is refused before it is told anything, with the member that the target names.

## The parts that are left out

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: `proposal.md` names each part and the planned work that holds it. This stage did not see those units itself: what `rollway plan` and `rollway proposals --all` give for the drive `local` on this computer holds none of the five names. The rule asks that they are planned before the change lands.

## Other findings

None of these holds the change back.

- The comments above `list` in `milestone/after.rs` and above `after_it_the_milestones_as_they_stand` in `milestone/tests.rs` still say that each milestone is shown with how many targets it has. A reached one is shown as reached.
- In the file's table, `a-missing-key` and `a-place-with-no-repository` are both refused as a key that is lacking, and `a-drop-beside-another-key` and `two-keys-that-exclude-each-other` both as two keys that exclude each other. `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` counts two cases that prove one kind with two keys as a breach. Decision 11 counts each `Err` of the reader as a kind, and each of the four goes through its own branch, so they are left.
- The page after the touch has the milestones at the margin, where the mockup of decision 8 sets them in by two. The line for the touch reads `waits for you`, where the mockup of decision 7 has `waits`. Both come from the shared parts of the terminal.
- A member shows by id, a departure from `a-member-is-named-by-id-in-records-and-by-alias-to-people@c078bd263153` that decision 10 names.

## Artifacts

The brief names no artifact that shows what the work builds and gives no command to open one, so none was opened. The form of the file was held against the drawing in `a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`, and both of its targets read.
