# Verify

Read at 156675020, against `bolt/milestones-in-the-terminal` at 5ea0a352c.

**The change is not archived.** The checks pass and the work meets each scenario of its specs as far as reading shows, but two demands of an accepted rule have no task, no scenario and no code.

## Demands that no task carried

### 1. A target does not name a unit that a member dropped

`a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9` lists as a breach: "a unit that leaves a target when a member drops it, while the target does not name it". `a-target-with-no-work-asks-for-it-once@f0ac15ba6be9`, point 2, says the same: "The target names what was dropped".

- `Standing::work_of` (`crates/rules/src/targets.rs`) filters out each dropped unit, and `Work` does not hold it. So `Known` (`crates/rollway-command/src/commands/milestones.rs`) cannot show it, on the page or in the JSON.
- A target whose one unit was dropped reads "No unit names it", as if there had never been one. A target with a landed and a dropped unit reads as met and says nothing of the dropped one.
- The rows "4: the one unit was dropped" and "8: ... beside a dropped one" in `crates/rules/tests/rules/targets.rs` hold the state alone.
- The state itself is right: a dropped unit does not count.

Needed: a requirement with a scenario, and a task, by which a target names each dropped unit of its claim, as text and as JSON.

### 2. A unit that planning amended does not count at the target's version

The same rule: "A unit that planning amended counts as a unit on the target's version." A unit on an older version also counts where planning answered that its work makes the target's version hold, and a keep is such an answer, kept as an amendment (`a-changed-claim-reaches-work-in-flight-as-an-amendment@4956387d6110`, point 2).

- `work_of` compares the target's version with `unit.claims` alone. `v1.WorkAttemptAmended` is no act, so it never changes the claims of a unit in the plan.
- So for a target on the new version, a started unit that was amended to it reads as `no work planned`, "1 unit is for another version of it". The same unit still reads so after it landed.
- No artifact of the change names amendments.

Needed: a requirement with a scenario, and a task, by which the two commands count such a unit. Only an amendment that stands may count, since anything that writes the store can write one. `planning::started::resting` and `amendments::known` already read a part of this; `started` covers units at work and not the merged ones.

## Checks

- `sluice exec bolt/milestones-in-the-terminal`, run once: passed, 7 tasks: `command:format`, `command:lint`, `rules:format`, `rules:lint`, `rollway:lint`, `root:format`, `root:openspec`. Each result was recorded for this head.
- `openspec instructions apply --change rollway-shows-each-milestone --json`: `all_done`, 16 of 16 tasks.
- `openspec validate rollway-shows-each-milestone --strict`: valid.
- **No test ran.** The lint compiled them. The brief has them run on another computer before the merge into main: `sluice exec main -- moon run rules:test` and `sluice exec main -- moon run command:test`. The snapshots were written by hand and are unproved until then.

## Requirements and scenarios

Read in the code and the tests, and not run. Each scenario of `milestone-commands`, `plan-commands` and `drive-store` has a test that names what it holds, and the code has the branch for it. No requirement was found unmet. The five points of "WHAT BECOMES TRUE" in the brief are built, the second but for the two demands above.

## Parts left out with no planned work

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks for a planned unit for each before the change lands. `proposal.md` names both and found no unit. Whoever plans the bolt has to settle them, and the apply stage cannot:

- who writes that a milestone was reached;
- timber's own answer whether a place holds a landing, through pins too, and whether work can reach the place. With it goes the rule's sentence that a unit whose work can never reach the channel holds nothing back and is named.

## Other findings

- `a-target-with-no-work-asks-for-it-once@f0ac15ba6be9`, point 3: where planning answered that no repository needs work for the claim, "The target shows that reason, and stays not met". Here it reads `no work planned`, "No unit names it", though `work_of` reads the approved reasons. No artifact of the change names this rule or says that the part is left out.
- A target whose channel is at an older version reads `not known`, where the rule's example says that it is not met and waits for stable. The design's decision 3 says why: timber does not say what a version pins. The rule forbids "not met" where no tool can answer, so this stands.
- A member shows by id and not by name and alias. The design's decision 6 names that departure from `a-member-is-named-by-id-in-records-and-by-alias-to-people@c078bd263153`.
- `rollway milestone make <file>` is named to the person and does not exist until the next unit of this bolt.

## Artifacts

The brief names no artifact that shows what the work builds and gives no command to open one, so none was opened. The plain snapshot at 80 columns was read beside the mockup of the design's decision 6, and shows the same lines.
