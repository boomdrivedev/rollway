# Verify: rollways-rules-judge-each-change-to-a-plan

Verified on `change/rollways-rules-judge-each-change-to-a-plan` at `b603210`, 2026-12-11. The work holds. The change is ready to archive.

## The whole checks

The whole checks ran once, through sluice, as CLAUDE.md names them: `sluice exec main -- moon run :#check-fast`. Every task tagged `check-static` is also tagged `check-fast`, so this one run covers the gate's layer and the tests. All 11 tasks passed.

| Task | Outcome |
|---|---|
| `root:format` (treefmt) | pass: 142 files, 0 changed |
| `root:specs` | pass: no spec under `openspec/specs` yet |
| `root:changes` | pass: 1 open change, valid under `--strict`, archives to specs that validate |
| `rules:format` (rustfmt, Biome) | pass: Biome checked 107 files, no fixes |
| `rules:lint` (clippy for the machine and for wasm32, Biome lint) | pass |
| `rules:typecheck` (the machine and wasm32) | pass |
| `rules:test` | pass: `cases` 1 test (106 cases), `properties` 6 tests, and bun 108 tests (106 cases and 2 tests), 0 failures |
| `rollway:format`, `rollway:lint`, `rollway:typecheck` | pass |
| `rollway:test` | pass: 0 tests |

moon logged warnings that it could not write the shared cache and the outputs archive from sluice's sandbox. These are warnings about caching. No task failed because of them.

## OpenSpec

- `openspec instructions apply --change rollways-rules-judge-each-change-to-a-plan --json`: `state: all_done`. All 9 tasks are done: 1.1, 1.2, 2.1 to 2.6 and 3.1.
- `openspec validate rollways-rules-judge-each-change-to-a-plan --strict`: `Change 'rollways-rules-judge-each-change-to-a-plan' is valid`.

## Requirements and scenarios

Each scenario is proved by a case in `crates/rules/tests/cases/`, whose insta snapshot holds the verdict, or by a property in `crates/rules/tests/properties.rs`. The snapshots were read against each scenario's THEN clause.

### plan-rules

| Scenario | Proof | Holds |
|---|---|---|
| A refused act changes nothing | property `a_refused_act_changes_nothing`, example `a_hold_of_a_held_bolt_changes_nothing` | yes: `judge` works on a copy and keeps it only when the act is taken |
| A taken act gives what it leaves | `a-bolt-held` | yes: the bolt changes from `held: false` to `true`, and nothing else changes |
| Any sequence of taken acts | property `the_plan_keeps_its_shape` (`out_of_shape` checks each property the requirement names), example `a_bolt_worked_and_closed_keeps_its_shape` | yes |
| A unit added to an open bolt | `a-unit-added-to-an-open-bolt` | yes: taken while a waiting proposal covers `boomdrivedev/rollway`, and the unit is queued |
| A unit added to a closed bolt | `a-unit-added-to-a-closed-bolt` | yes: `bolt-not-open` |
| A unit added to a bolt of another repository | `a-unit-added-to-a-bolt-of-another-repository` | yes: `bolt-of-another-repository` |
| A bolt moved after another | `a-bolt-moved-after-another` | yes: the line changes from 1, 2, 3 to 1, 3, 2 |
| A bolt moved after a bolt of another repository | `a-bolt-moved-after-a-bolt-of-another-repository` | yes: `bolt-of-another-repository` |
| A held bolt held again | `a-held-bolt-held-again` | yes: `bolt-held` |
| A bolt with a queued unit | `a-bolt-with-a-queued-unit-closed` | yes: `bolt-has-work` |
| A held bolt closed | `a-held-bolt-closed` | yes: `bolt-held` |
| A unit whose wait has not merged | `a-unit-whose-wait-has-not-merged` | yes: `wait-not-merged` |
| A queued unit merged | `a-queued-unit-merged` | yes: `unit-not-started` |
| A unit added under a queued unit's name | `a-unit-added-under-a-queued-units-name` | yes: `name-taken` |
| A name that a merged unit had | `a-unit-added-under-a-merged-units-name` | yes: taken |
| Points off the scale | `a-unit-added-with-4-points`, `a-unit-added-with-0-points` | yes: each is refused under `points-off-scale` |

### proposal-rules

| Scenario | Proof | Holds |
|---|---|---|
| A repository in a waiting proposal | `a-proposal-for-a-repository-in-a-waiting-proposal` | yes: `repository-waits` |
| One proposal across two repositories | `one-proposal-across-two-repositories` | yes: taken, and the proposal waits covering both repositories |
| A unit of a repository that the proposal does not cover | `a-proposal-whose-unit-is-of-a-repository-it-does-not-cover` | yes: `repository-not-covered` |
| A unit in a bolt of another repository | `a-proposal-whose-unit-is-in-a-bolt-of-another-repository` | yes: `bolt-of-another-repository` |
| An open bolt that has closed | `a-proposal-that-adds-a-unit-to-a-bolt-that-has-closed` | yes: `bolt-not-open` |
| A started unit changed | `a-proposal-that-changes-a-started-unit` | yes: `unit-not-queued` |
| A unit that waits across bolts | `a-proposal-whose-unit-waits-across-bolts` | yes: `wait-across-bolts` |
| Two units that wait for each other | `a-proposal-whose-two-units-wait-for-each-other` | yes: `waits-circle` |
| A change out of order | `a-change-out-of-order` | yes: change 4 after 2 changes is refused under `change-out-of-order` |
| A change to an answered proposal | `a-change-to-an-answered-proposal` | yes: `proposal-not-waiting` |
| A queued unit that the proposal did not touch | `a-queued-unit-that-the-proposal-did-not-touch` | yes: taken, and the proposal records change 1, the new points of that unit |
| A move to a bolt of another repository | `a-move-to-a-bolt-of-another-repository` | yes: `bolt-of-another-repository`, and the offer is empty |
| A move that leaves a wait behind | `a-move-that-leaves-a-wait-behind` (also `a-move-that-leaves-two-waits-behind`) | yes: `wait-across-bolts`, and the offer is the move of A to the new bolt |
| An offer taken | property `an_offer_made_in_order_is_taken`, example `a_move_that_leaves_a_wait_behind_offers_its_wait` | yes |
| No offer where none can help | `no-offer-where-none-can-help` | yes: `wait-across-bolts`, and the offer is empty |
| A rename to a taken name | `a-rename-to-a-taken-name` | yes: `name-taken` |
| A kind changed | `a-kind-changed` | yes: taken. The change holds only the kind, so the unit's wait on unit 1 stays |
| A wait that closes a circle | `a-wait-that-closes-a-circle` | yes: `waits-circle` |
| A drop of a unit that another waits for | `a-drop-of-a-unit-that-another-waits-for` | yes: `unit-waited-for`, and the offer is the drop of B |
| New work after a member's change | `new-work-after-a-members-change` | yes: taken, and the proposal holds change 1 (the member's) and change 2 (the new unit) |
| New work for a repository that the proposal does not cover | `new-work-for-a-repository-that-the-proposal-does-not-cover` | yes: `repository-not-covered` |
| A yes after a unit that it moves has started | `a-yes-after-a-unit-that-it-moves-has-started` | yes: `unit-not-queued`, and the refusal leaves the standing as it was |
| A yes taken | `a-yes-taken` | yes: the new bolt is open at the end of the line, its 2 units are queued in it, the moved unit is queued in open bolt 1, and the proposal is approved |
| A yes that read two changes of three | `a-yes-that-read-two-changes-of-three` | yes: the plan has the points and the name from changes 1 and 2, and keeps kind `change`, not change 3's `spike` |
| A yes with a wait left across bolts | `a-yes-with-a-wait-left-across-bolts` | yes: `wait-across-bolts` |
| A yes that names another claim | `a-yes-that-names-another-claim` | yes: `answer-units-differ` |
| A proposal sent back | `a-proposal-sent-back` and `a-proposal-made-for-a-repository-of-a-proposal-sent-back` | yes: both are taken. The send back changes only the proposal's state, and the plan stays as it was |
| An answer past the last change | `an-answer-past-the-last-change` | yes: `change-unknown` |

### browser-rules

| Scenario | Proof | Holds |
|---|---|---|
| The module judges an act | bun: `the module takes the hold of an open bolt, and gives the bolt held` | yes |
| A change with its signature and its time | `a-change-with-its-signature-and-its-time` and `a-change-without-its-signature-and-its-time` | yes: the two snapshot bodies are equal, byte for byte |
| An elaboration's event | `an-elaborations-event`, and bun: `the module throws an Error for an elaboration's event` | yes: "the event v1.ElaborationProposed is no act on the plan or a proposal" |
| Each case in both builds | bun: `the module answers each case as the machine's build does` | yes: all 106 cases pass against the release module |

### Coverage of the rules

Each of the 28 rules of design.md, decision 5, refuses at least one case. Each of the 11 acts, each `act` of a change, the yes, the send back and the drop has a taken case. Text that cannot be read has 4 cases: not JSON, no arguments, a missing field in the act, and a missing field in the standing.

## Outside this check

The design proposed four claims to Boom, and each is still proposed with no version accepted: `rollways-rules-judge-each-act-against-the-plan-as-it-stands` (482e68584145), `rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun` (3ea461afc1f3), `an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository` (86d4bc4b8f77) and `a-units-points-are-a-fibonacci-number-from-1-to-89` (5590a5516669). Each waits for the person's accept in Boom, as tasks.md expects. They do not block the archive.
