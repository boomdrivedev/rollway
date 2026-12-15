# Verify: a-rollway-proposal-takes-a-yes-for-each-owners-part

Verified at `abd225f` on `change/a-rollway-proposal-takes-a-yes-for-each-owners-part`, against `bolt/rollways-work-has-one-owner`.

## Verdict

The checks pass, every task is done, the change validates, and the work meets each requirement and scenario of its specs. The change is archived.

## The gate's checks

`sluice exec bolt/rollways-work-has-one-owner`, run once against `d3e403e`: `passed: 9 tasks (4 replayed)`.

| task | outcome |
|---|---|
| `claude-code:typecheck` | passed |
| `nix:typecheck` | passed |
| `root:format` | passed |
| `rollway:format` | passed |
| `rollway:lint` | passed |
| `rollway:typecheck` | passed |
| `rules:format` | passed |
| `rules:lint` | passed |
| `rules:typecheck` | passed |

`claude-code:typecheck` prints the plugin directory's notes that the plugin has no `README.md` in its folder and no icon. They do not change its result, `✔ Validation passed`.

## OpenSpec

- `openspec validate a-rollway-proposal-takes-a-yes-for-each-owners-part --strict`: `Change 'a-rollway-proposal-takes-a-yes-for-each-owners-part' is valid`.
- `openspec instructions apply --change a-rollway-proposal-takes-a-yes-for-each-owners-part --json`: `state` is `all_done`, and each of the 21 tasks is marked done.

## The tests that prove the scenarios

No gate runs a test, so this stage ran the tests that the tasks name, as the projects' own tasks, once:
`devenv shell -- sluice exec main -- moon run rollway:schema-generated rules:test rollway:test`. Each passed.

| task | outcome |
|---|---|
| `rollway:schema-generated` | passed |
| `rules:test`, the machine's build | 18 tests passed: the table of cases, the properties and the unit tests |
| `rules:test`, the WebAssembly module in bun | 167 passed, 0 failed |
| `rollway:test` | 121 tests passed, 0 failed |

## The work against the specs

Each scenario has the test or case that its task names, and each holds what the scenario's THEN says.

- **proposal-rules.** The table of cases holds a case of each scenario. Each refused case names the rule that its scenario names: `parts-differ` for "A set that follows an earlier change", "A unit in no part", "A part's bolts that its units are not in" and "Two parts of one owner"; `part-unknown` for "A part that the proposal does not have"; `answer-units-differ` for "A yes that names another part's unit"; `change-unknown` for "An answer past the last change"; `unit-not-queued` for "A last yes after a unit has started"; `wait-unknown` for "A unit that waits for a dropped part's unit"; `proposal-has-parts` for "A whole yes of a proposal with parts"; and `repository-waits` for the new proposal of "One part sent back". Each taken case gives the standing that its scenario names: "The first of two yeses" and "A yes whose other part changed" leave the plan and the proposal waiting; "The last yes" and "One part dropped and one approved" approve the proposal, the second with neither B's bolt nor B's unit in the plan; "Each part dropped" ends the proposal dropped with the plan as it stood; "A second answer of one part" gives A's part sent back; "A unit that a change joins" takes an answer of the part of no owner; and "A proposal with no parts set" changes the plan as a whole yes would.
- **plan-rules.** "An open bolt whose owner left" gives the bolt's owner none, from `left`, with no intent. "A closed bolt whose owner left" is refused under `bolt-not-open`, and "A bolt left with no owner under another repository" under `bolt-of-another-repository`. `crates/rules/tests/properties.rs` holds the property of each approved or dropped proposal's parts, and the properties hold with version 5's acts.
- **browser-rules.** The two cases of one `v5.PartAnswered` with other `notes`, `signature` and `at` give equal snapshots. `crates/rules/tests/wasm/cases.test.mjs` judges a yes of one of two parts and gives the part's yes with the plan as it stood.
- **drive-store.** `rollway:schema-generated` passes. `each_example_reads_as_the_rules_read_it`, `a_commit_of_another_version`, `the_makers_of_the_stores_events`, `a_proposal_and_its_parts_in_one_commit`, `a_proposals_parts_and_answers_read_back`, `a_bolt_left_with_no_owner_read_back` and `crates/rollway/tests/properties.rs` pass.
- **planning-runs.** The answers' cases `units-of-two-owners-in-one-bolt`, `a-unit-of-two-owners-intents`, `a-unit-of-no-owner`, `earlier-units-keep-their-parts` and `a-sent-back-part-placed-again` match their snapshots. `the_walk_asks_again_with_the_notes`, `a_run_that_proposes`, `a_new_bolt_that_joins_a_waiting_proposal` and `a_planning_run_end_to_end` pass. `a_sent_back_part_placed_again` holds the drop, the new unit in the open bolt and the parts set in one write, and gives A's part waiting.
- **member-answers.** `no_part_named_of_two` is refused naming both owners and `--part`, asks no key and writes nothing. `the_part_of_no_owner` writes one `v5.PartAnswered` whose `owner` is null. `the_first_yes_of_two_parts` says that the proposal waits on the other part and leaves the plan as it stood. `a_yes`, `a_proposal_sent_back`, `a_yes_after_a_change`, `an_answer_to_an_answered_proposal`, `the_bytes_that_are_signed`, `an_answer_that_verifies`, `an_answer_that_does_not_verify` and `approve_takes_a_proposal_or_a_bolt` pass.
- **proposal-commands.** `a_draft_across_two_repositories` writes the proposal and its one part of no owner in one commit. `a_proposal_of_two_parts` gives `parts: A approved, B sent back` in text and the states `approved` and `sent-back` in JSON. `a_proposal_of_two_parts_and_a_bolt_in_both` and `an_answer_that_no_longer_stands` give each part with its state, and the yes at change 0 as no longer standing.
- **plan-commands.** `a_bolt_whose_owner_left` gives `owner: none, as its owner left the account` in text, and `{ "member": null, "from": "left", "intent": null }` in JSON for the bolt and its unit.
- **Task 7.4.** `plugins/claude-code/skills/using-rollway/SKILL.md` and the root `README.md` say that each answer is one part's, named with `--part <member>` or `--part none`, and that the list and the sheet give the parts.
