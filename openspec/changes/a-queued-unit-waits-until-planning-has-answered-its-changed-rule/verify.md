# Verification

The work goes back to its apply stage. One demand of a rule has no task, and two format checks fail. Nothing else was found that falls short of the change's specs. The change is not archived.

Read at `5a298d4f`, against `bolt/plans-read-better-bolts-end-clean`.

## Critical

### 1. A demand that no task carried: the two parts left out have no planned work

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks that the plan holds a unit for each part left out before the change lands, or that a person agreed to leave the part out. `proposal.md` names two such parts under "Left out", and says that neither the brief nor the plan of this unit names a unit for them:

- The cloud's broker gives the versions in force to the module (`a-changed-claim-reaches-work-in-flight-as-an-amendment@4956387d6110`). Until then a drive with the cloud starts a queued unit on a replaced rule as before.
- A milestone's target moves to the new version once planning has answered (`a-target-moves-to-its-claims-new-version-once-planning-has-answered@5437484da85b`).

`rollway plan --drive local --json` holds no unit for either, and `rollway proposals --drive local` says that no proposal waits. Plans of other drives were not read. The change needs the name of the unit that holds each part, or a person's word that it is left out.

### 2. The format checks fail

`sluice exec bolt/plans-read-better-bolts-end-clean`, run once: exit 1, `failed: command:format, root:format`. Both name the same cause: rustfmt would lay out these files anew.

- `crates/rollway-command/src/boom.rs`
- `crates/rollway-command/src/commands/amendments.rs`
- `crates/rollway-command/src/commands/follow.rs`
- `crates/rollway-command/src/commands/run.rs`
- `crates/rollway-command/src/commands/taken.rs`
- `crates/rollway-command/src/commands/taken/tests/left_and_later.rs`
- `crates/rollway-command/src/planning/walk.rs`

To mend it, run treefmt over them and commit. Only layout differs. The tasks of group 8 ran the lints and no format check of the crate.

## The checks

The other nine tasks of the run passed: `brief:format`, `brief:lint`, `rules:format`, `rules:lint`, `command:lint`, `rollway:lint`, `claude-code:typecheck`, `nix:typecheck` and `root:openspec`. sluice recorded 11 results for `5a298d4`. No test is in these checks, and this stage ran none. Where a test is named below, it was read against its scenario. `tasks.md` marks each as passed in the apply stage.

While the run waited for room to repeat three lints, this stage opened `devenv shell` for OpenSpec. Its start runs treefmt, which rewrote the seven files above in the place. They were compared with the head, found to differ in layout alone, and restored. The two failures came before that.

## OpenSpec

- `openspec instructions apply --change a-queued-unit-waits-until-planning-has-answered-its-changed-rule --json`: `all_done`, 31 of 31 tasks.
- `openspec validate a-queued-unit-waits-until-planning-has-answered-its-changed-rule --strict`: valid.
- `openspec archive` was not run.

## The requirements

| Requirement | Where the work meets it |
|---|---|
| plan-rules: a unit on a replaced rule waits before its first start | `Standing::replaced`, `waits_for_planning` and `ask_for` in `crates/rules/src/again.rs`, through `waiting::behind`. Test `a_queued_unit_on_a_replaced_rule_has_no_start` covers the four scenarios. |
| plan-rules: no start rests on a version that nothing told of | `not_known` and `is_told`, asked last in both forms of the start. Test `a_start_whose_rule_nothing_told_of`. |
| plan-rules: a standing without the versions is judged as before | `newest` is optional, and `store/tables.rs` leaves it out of the fold. The property `turns_are_the_starts_the_rules_take_outside_held_bolts` holds that no act changes it. No test builds the tables again from a log after an accept: that scenario is met by the fold having no list. |
| browser-rules: the module takes the versions in force | `due_json` and the fourth text of `due`. Eight cases in `tests/due/`, and bun reads the same snapshots. |
| unit-runs: a queued unit starts only on rules in force | `Plan::ask_boom` before anything is due. Test `a_queued_unit_whose_rule_was_replaced_waits`. |
| unit-runs: a pass asks Boom again before it writes a start | `launch` asks after `gathers` and before `start`. Test `an_accept_while_an_earlier_launch_is_made`. |
| unit-runs: a start with Boom away says so | `InForce::silent` ends the calls. Test `a_pass_with_boom_away`. |
| unit-runs: a follow asks Boom again | `waits_for_boom` joins the condition of `AGAIN`. Test `a_follow_while_a_unit_waits_for_boom`, both scenarios. |
| unit-runs: the store is shut during the call | Each call is made outside `reading`. The stand-in opens the store at each call. |
| plan-commands: the lines, `rules_unread`, and what a yes starts | `Known::why_waits`, `rules_unread` in the three JSON objects, and `known` in `start.rs`, `answer.rs` and `approval.rs`. Tests `how_the_plan_shows_a_unit_on_a_replaced_rule` and `a_yes_starts_no_unit_on_a_replaced_rule`. |
| planning-runs: an asked run, and a question for each such unit | `find::newest`, `asked_of_each`, `may_supersede` and `walk::awaited`. The two tests of `whole/queued.rs`. |
| planning-briefs: a caller gives such a unit as `waits-for-planning` | `taken.rs` through `with_newest_in`. Three new cases in `tests/waiting/`. |

## The rules

- `a-changed-claim-reaches-work-in-flight-as-an-amendment`: the brief names `a46d5061b2e4`, which `4956387d6110` replaced. The change follows point 5 of the version in force, and says so.
- `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`: the rule has a tool write the fact as an event first. Rollway writes none here. Decision 7 gives why: the accept is already an event of Boom's store, which Rollway reads right before it acts.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: kept. `behind` is the one comparison.
- `a-planning-launch-reads-the-drive-only-through-its-brief@ddf8c56736be`: kept. The find takes the accepted versions from the brief.
- `no-event-stops-a-stores-tables@f83c9deecc3f`: kept. The list never reaches the fold.
- The brief's ask to name no person, computer or private repository: kept in what the change adds.

The brief names no artifact to open.

## Suggestions

- `design.md` cites `an-intents-state-steers-what-planning-plans@c48eb3f0f9f7`, which `26274a98a650` has replaced. The newer version says what decision 8 builds, so only the citation is out of date.
- The documentation of `waits_for_planning` in `crates/rollway-command/src/commands/amendments.rs` still says "does not start again", though the unit can be one that never started.
