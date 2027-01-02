# Verify

Read at a8df7915f, against `bolt/milestones-in-the-terminal`, from 4154de8d3 on.

**The change is not archived.** The checks pass and the two tables of cases that the last report asked for are there. One requirement of the change's own spec is not met to the letter, and the archive would write it into the standing specs.

## What falls short

### The page after the touch gives a reached milestone no count of targets

The requirement "The member reads what stands after the touch" of `specs/milestone-changes/spec.md` says: "give the milestones as the store then holds them: the open ones in their order, then the reached ones, each with how many targets it has".

`list` in `crates/rollway-command/src/commands/milestone/after.rs` gives the count for an open milestone alone. For a reached one it gives the word `reached` and no count. The snapshot `after-it-plain-at-80` and the mockup of decision 8 in `design.md` have it so too: `the-plan-is-kept    reached`. The JSON has the count for both.

So the spec and the design differ, and the code follows the design. Either one mends it:

- The sentence of the spec says what the page does: each open one with how many targets it has, and each reached one as reached. The sentence on the JSON stays. This changes no code, no snapshot and no mockup, and is the smaller one.
- The page gives the count of a reached one too, with the snapshot and the mockup.

## What the last report found

- **The file's table of cases** (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`): mended by task 3.4. Each of the eight kinds has its case, in nine files, and each snapshot has the words of its branch.
- **timber's answer about a policy** (the same rule): mended by task 3.5. `declared_answers_as_its_snapshot` has nine cases, a list that is not there among them, and no expected message of it stands in the code.

## Demands that no task carried

None was found.

## Checks

- `sluice exec bolt/milestones-in-the-terminal`, run once: exit 0, "passed: 12 tasks (8 replayed)", "recorded 4 results under their keys for a8df791". They are the format and the lint of `rules`, `command` and `brief`, `rollway:lint`, `root:format`, `nix:typecheck`, and the format, the lint and the type check of `claude-code`.
- `root:openspec` is not among those 12, so `check-openspec` is not proved here beyond the next two lines. Task 6.3 is ticked for it.
- `openspec instructions apply --change a-person-makes-and-orders-milestones --json`: 19 of 19 tasks complete.
- `openspec validate a-person-makes-and-orders-milestones --strict`: valid.
- **No test ran.** The lint compiled them. The brief has them run on another computer before the merge into main, by `sluice exec main -- moon run rules:test` and `sluice exec main -- moon run command:test`. Each snapshot was written by hand and is unproved until then.
- The bolt moved on from 4154de8d3 to 050b395d5. That was not merged in here. A trial merge by `git merge-tree` has no conflict, and no check ran on its result.

## Requirements and scenarios

Read in the code and the tests, and not run. The spec adds requirements alone. Each has its code but for the sentence above, and each scenario has a test.

- What is asked and what it changes: `crates/rules/src/changing.rs`, with `crates/rules/tests/rules/changing.rs`.
- The file: `crates/rollway-command/src/milestone_file.rs`, with `tests/rollway/milestones.rs` and its table.
- The five commands, the page before the touch and the one after it: `commands/milestone.rs`, `milestone/told.rs` and `milestone/after.rs`, with `milestone/tests.rs`.
- What Boom and timber say: `boom.rs` and `timber.rs`, with their tests.
- The command line: `command.rs`, with `milestone_takes_its_arguments`.

The five points of "WHAT BECOMES TRUE" in the brief are built, and its three red tests stand as `two_milestones_by_one_touch`, `each_refusal_comes_before_the_touch` and `a_target_in_words_ends_by_its_member`. No file under `crates/rules/src/events/` and no case under `crates/rules/tests/cases/` changed.

## The brief's three claims

- `a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`: the file takes the form that the rule draws, several changes take one signature, and no unit and no bolt is named. Its point 5 is built for the command alone.
- `a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9`: no command marks a target of a claim, and the page after the touch gives no state of a target.
- `a-target-in-words-ends-by-the-word-of-the-member-it-names@896111c2d6d0`: another member's key is refused before it is told anything, with the member that the target names.

## The parts that are left out

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: `proposal.md` names each part and the planned work that holds it, by the answer that an earlier verify stage got. This stage did not see those units itself: the plan and the proposals of the drive `local` on this computer hold none of the five names.

## Other findings

None of these holds the change back.

- In the file's table, `a-missing-key` and `a-place-with-no-repository` are both refused as a key that is lacking, and `a-drop-beside-another-key` and `two-keys-that-exclude-each-other` both as two keys that exclude each other. The rule counts two cases that prove one kind with two keys as a breach. Decision 11 counts each `Err` of the reader as a kind, and each of the four goes through its own branch, so they are left.
- The page after the touch has the milestones at the margin, where the mockup of decision 8 sets them in by two. The line for the touch reads `waits for you`, where the mockup of decision 7 has `waits`. Both come from the shared parts of the terminal.
- A member shows by id, a departure from `a-member-is-named-by-id-in-records-and-by-alias-to-people@c078bd263153` that decision 10 names.

## Artifacts

The brief names no artifact that shows what the work builds and gives no command to open one, so none was opened. The form of the file was held against the drawing in `a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`, and both of its targets read.
