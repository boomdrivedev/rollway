# Verify

The work falls short of one requirement, so the change is not archived.

## Checks

- `sluice exec bolt/rollway-next` at `0527cec5`: no result. It still waited for room on the host when the word came to run no whole gate on this computer, and this stage ended its own run. `#check-static` and `#check-openspec` at this head are owed.
- `openspec validate planning-amends-a-unit-that-has-started --strict`: valid.
- `openspec instructions apply --change planning-amends-a-unit-that-has-started --json`: `all_done`, 35 of 35 tasks.
- Tests: not run. They run on the Mac Studio on the bolt's newest head. Owed there: `rules:test`, `brief:test`, `command:test` and `plugin:test`. The specs were judged by reading the code, the tests and the documents.

## What falls short

### A started unit that names both a rule and a claim that it supersedes keeps the superseded claim

`planning-runs`, "A rule reaches the units on a claim that it supersedes", says that the find SHALL take each unit in work on the superseded claim as one on another version of the rule, and that its question SHALL give the superseded version as `names`. The find does not where the unit names the rule by its own name too:

- `behind` in `crates/rollway-command/src/planning/find.rs` looks at `supersedes` only for a rule that the unit does not name by its own name, and gives one `names` for each rule.
- `may_supersede` there, and `told` in `crates/rollway-command/src/commands/taken.rs`, do not ask Boom of a rule that each unit in work names by its own name.

How it happens: a started unit names `new@1` and `old@1`, and a member accepts `new@2`, which supersedes `old`. The question gives `new@1` alone, so the amendment leaves the attempt on `new@2` and `old@1`. The next find asks nothing of the unit.

`waiting` in `crates/rules/src/waiting.rs` answers otherwise: `others` counts a unit that names a claim of `supersedes`, also where it names the rule at its version. So on a drive whose broker gives `supersedes`, the rule waits again, a second run starts and finds nothing to ask, and the rule is then later until `a-member-asks`, and never planned, while the unit is at work. That breaks two requirements of `planning-briefs`: "What a run leaves and what waits for later are one list", and the scenario "A unit that was amended" of "A rule waits while a started unit is behind it".

The same is left where one unit names two claims that the rule superseded: `behind` gives the first alone.

No test covers either case. In the tables a unit names one claim of the two.

To mend: give a question each version that the rule takes the place of in the unit, its own older one and each superseded one, and ask Boom also of a rule that a unit in work names beside another claim. Add both cases to the tables of the find and of `waiting`, with the state after the amendment.

## What holds, by reading

- The shortfall of the last report is mended: a started unit on a superseded claim is asked of beside another unit that names the rule, in the find and in the ask, and both tests have the case.
- `amendment-rules`, `browser-rules` and `planning-kind`: each requirement and scenario.
- `planning-briefs`: each other requirement and scenario.
- `planning-runs` and `planning-asks`: each other requirement and scenario.
