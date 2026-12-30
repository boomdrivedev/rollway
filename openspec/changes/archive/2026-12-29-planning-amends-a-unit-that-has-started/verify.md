# Verify

The work meets the change, judged by reading at `3710ea3b`. No check of the gate and no test has run at this head, so those runs are owed.

## Checks

- `sluice exec bolt/rollway-next`: no result. It waited for room on the host when the word came to run no whole gate on this computer, and this stage ended its own run. `#check-static` and `#check-openspec` at this head are owed, Clippy among them.
- `openspec validate planning-amends-a-unit-that-has-started --strict`: valid.
- `openspec instructions apply --change planning-amends-a-unit-that-has-started --json`: `all_done`, 38 of 38 tasks. The tasks whose check is a test are ticked with no run seen by this stage.
- Tests: not run. They run on the Mac Studio on the bolt's newest head. Owed there: `rules:test`, `brief:test`, `command:test` and `plugin:test`.

## The shortfall of the last report is mended

A started unit on a rule's older version and on a claim that the rule supersedes, or on two superseded claims, is now asked of for each of them.

- `behind` in `crates/rules/src/waiting.rs` gives each claim of a unit whose place a rule takes. `waiting`, `due` and the packets take the list from there, and `can_be_superseded`, built on it, says for the find and for the ask when Boom is asked what a rule superseded.
- The question gives the rule once for each version, the amendment has a pair for each, and `rests_on` and the judge both take two pairs with one new version. So the next find asks nothing of the unit, and the rule is planned.
- The tables of the find, of `waiting` and of the ask have these cases, and `every_unit_on_a_rule_is_answered_once` goes over each combination with the state after the answer.

## The requirements, by reading

- `amendment-rules` and `browser-rules`: `rests_on` counts and refuses as the judge does, the property test compares the two, and the module gives the same function.
- `planning-briefs`: a rule waits while a started unit is behind it, two runs at most answer by themselves, and a brief takes and checks `refused_amendments`.
- `planning-runs`: the find reads refusals from the brief alone. The change writes one amendment for each started unit, in a write of its own before `v1.RepositoriesPlanned`, and once. A split, a cancel or a move clashes as `unit-started`, and a unit that changed since the find is left.
- `planning-asks`: the brief of an ask on a drive with no cloud names the refused amendments, one that does not read refuses no ask, and the ask says each amended unit.
- `planning-kind`: version 9 has version 8's statechart, and both prompts say what the spec asks.
