# Verify

The work falls short of one requirement, so the change is not archived.

## Checks

- `sluice exec bolt/rollway-next` at `74f4306c`: passed, 15 tasks.
- `openspec validate planning-amends-a-unit-that-has-started --strict`: valid.
- `openspec instructions apply --change planning-amends-a-unit-that-has-started --json`: `all_done`, 33 of 33 tasks.
- Tests: not run in this stage. The gate requires none, and they run on the Mac Studio on the bolt's newest head. Owed there: `rules:test`, `brief:test`, `command:test` and `plugin:test`. The specs were judged by reading the code, the tests and the documents.

## What falls short

### A started unit on a superseded claim is missed where another unit names the rule

`planning-runs`, "A rule reaches the units on a claim that it supersedes", says that the find SHALL take each unit in work on the superseded claim as one on another version of the rule. The find does so only where no unit in work names the rule by its own name:

- `may_supersede` in `crates/rollway-command/src/planning/find.rs` leaves out each rule that a queued or started unit of the repository names. Boom is then not asked what the rule superseded, and `behind` finds no unit on the older claim.
- `told` in `crates/rollway-command/src/commands/taken.rs` has the same condition, `is_named`. The ask can then say that the claim is planned already, against `planning-asks`, "A claim that a started unit is behind is not planned already".

How it happens: a rule supersedes a claim that one started and one queued unit name. A run amends the started unit, and its proposal moves the queued one to the rule. The amendment is refused. At the next ask the queued unit names the rule, so the find leaves the rule out and asks nothing of the started unit. Its agent goes on building to the old claim. This also breaks "A refused amendment" of "The find takes a started unit as its amendments leave it".

The function `waiting` says that such a rule waits, so on a drive with the cloud a run is started that finds nothing to ask.

Decision 3 of `design.md` states the narrower condition, and the spec does not. No test covers it: `how_a_started_unit_sorts_a_rule` has a unit beside one on the due version only for an older version of the same name, and it gives `supersedes` by hand, past `may_supersede`.

To mend: ask Boom of each planned rule of a repository where a unit in work does not name the rule, whatever another unit names, in the find and in `told`; say the same in decision 3; and add the case, through `may_supersede`, to the tests of the find and of the ask.

## What holds, by reading

- `amendment-rules` and `browser-rules`: each requirement and scenario.
- `planning-briefs`: each requirement and scenario of the function `waiting` and of `refused_amendments`.
- `planning-kind`: each requirement and scenario. Both prompts say what the text never holds, and `settle.md` names `flume needs`.
- `planning-runs`: each other requirement and scenario.
- `planning-asks`: each other requirement and scenario.
