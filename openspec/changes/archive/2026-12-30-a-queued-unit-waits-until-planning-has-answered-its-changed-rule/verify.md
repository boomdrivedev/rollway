# Verification

The work holds. The checks pass, each task is done, each requirement of the change's specs is met, and no demand of a rule was found that no task carried. The change is archived with this report.

Read at `4c0fac0c`, against `bolt/plans-read-better-bolts-end-clean`.

## The checks

`sluice exec bolt/plans-read-better-bolts-end-clean`, run once with no command: exit 0, `passed: 11 tasks`, `recorded 11 results under their keys for 4c0fac0`. The tasks are `brief:format`, `brief:lint`, `rules:format`, `rules:lint`, `command:format`, `command:lint`, `rollway:lint`, `claude-code:typecheck`, `nix:typecheck`, `root:format` and `root:openspec`.

No test is in these checks, and this stage ran none. Where a test is named below, it was read against its scenario, and `tasks.md` marks it as passed in the apply stage. Since the head that the last report read, the Rust files changed in layout alone: without spaces, line ends, commas and braces, each of the seven is the same text.

## OpenSpec

Run by the version that the repository pins, 1.14.3.

- `openspec instructions apply --change a-queued-unit-waits-until-planning-has-answered-its-changed-rule --json`: `all_done`, 33 of 33 tasks.
- `openspec validate a-queued-unit-waits-until-planning-has-answered-its-changed-rule --strict`: valid.
- `openspec archive a-queued-unit-waits-until-planning-has-answered-its-changed-rule --yes`: archived as `2026-12-30-a-queued-unit-waits-until-planning-has-answered-its-changed-rule`, 12 requirements added and 4 modified in six specs. It gave one warning that blocks nothing: more than 10 deltas in one change.

## What the last report found

- The two parts left out had no planned work. The answer to the apply stage's question names a unit for each, both in the plan Boomdrive Later, and `proposal.md` gives both under "Left out". This stage did not see the two units itself: the plan of the drive `local` does not hold them, and it found no plan of that name to read on this computer. It rests on the answer.
- Two format checks failed. Both pass now.
- `design.md` cited a replaced version of `an-intents-state-steers-what-planning-plans`. It now cites `26274a98a650`.

## The requirements

| Requirement | Where the work meets it |
|---|---|
| plan-rules: a unit on a replaced rule waits before its first start | `Standing::replaced`, `waits_for_planning` and `ask_for` in `crates/rules/src/again.rs`, through `waiting::behind`. Test `a_queued_unit_on_a_replaced_rule_has_no_start`, over the four scenarios and both forms of the start. |
| plan-rules: no start rests on a version that nothing told of | `not_known` and `is_told`, asked last in both forms of the start. Test `a_start_whose_rule_nothing_told_of`. |
| plan-rules: a standing without the versions is judged as before | `newest` is optional, and `store/tables.rs` leaves it out of the fold. The property `turns_are_the_starts_the_rules_take_outside_held_bolts` holds that no act changes it. No test builds the tables again from a log after an accept: the fold has no list, which meets that scenario. |
| browser-rules: the module takes the versions in force | `due_json` and the fourth text of `due`. The cases of `tests/due/` and `tests/cases/`, whose snapshots bun reads too. |
| unit-runs: a queued unit starts only on rules in force | `Plan::ask_boom` before anything is due. Test `a_queued_unit_whose_rule_was_replaced_waits`. |
| unit-runs: a pass asks Boom again before it writes a start | `launch` asks after `gathers` and before `start`. Test `an_accept_while_an_earlier_launch_is_made`. |
| unit-runs: a start with Boom away says so | `InForce::silent` ends the calls. Test `a_pass_with_boom_away`, over the three scenarios. |
| unit-runs: a follow asks Boom again | `Plan::waits_for_boom` joins the condition of `AGAIN`, and `over` names the unit. Test `a_follow_while_a_unit_waits_for_boom`, both scenarios. |
| unit-runs: the store is shut during the call | Each call is made outside `reading`. The stand-in opens the store at each call. |
| plan-commands: the lines, `rules_unread`, and what a yes starts | `Known::why_waits`, `rules_unread` in the three JSON objects, and `known` in `start.rs`, `answer.rs` and `approval.rs`. Tests `how_the_plan_shows_a_unit_on_a_replaced_rule` and `a_yes_starts_no_unit_on_a_replaced_rule`. `helping` gives `rollway status` for `rule-not-known`. |
| planning-runs: an asked run, and a question for each such unit | `find::newest`, `asked_of_each`, `may_supersede` and `walk::awaited`. The two tests of `whole/queued.rs`, and `an_ask_for_the_rule_of_a_queued_unit`. |
| planning-briefs: a caller gives such a unit as `waits-for-planning` | `taken.rs` through `with_newest_in`. Three new cases in `tests/waiting/`. |

## The rules

- `a-changed-claim-reaches-work-in-flight-as-an-amendment`: the brief names `a46d5061b2e4`, which `4956387d6110` replaced. The change follows point 5 of the version in force, and says so.
- `a-target-moves-to-its-claims-new-version-once-planning-has-answered@5437484da85b`: Rollway keeps no milestone yet, so its part is left out, with its unit named.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: kept, by the answer above.
- `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`: the rule has a tool write the fact as an event first. Rollway writes none here. Decision 7 gives why: the accept is already an event of Boom's store, which Rollway reads right before it acts.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: kept. `behind` is the one comparison.
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238`: kept. The line names planning with its command, or Boom with its words.
- `a-planning-launch-reads-the-drive-only-through-its-brief@ddf8c56736be`: kept. The find takes the accepted versions from the brief.
- `no-event-stops-a-stores-tables@f83c9deecc3f`: kept. The list never reaches the fold.
- The brief's ask to name no person, computer or private repository: kept in what the change adds.

The brief names no artifact that shows what the work builds, so none was opened.

## Suggestion

The documentation of `waits_for_planning` in `crates/rollway-command/src/commands/amendments.rs` still says that a unit "does not start again", though it can be one that never started. No rule asks for more, and nothing a reader of the plan sees is wrong.
