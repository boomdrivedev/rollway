# Tasks

Work in order. Each group is one commit or more. `rules` below is `crates/rules`, and `src` is `crates/rollway-command/src`. Design decisions are named by their numbers.

## 1. The pin and the event

- [ ] 1.1 `devenv.yaml` and `devenv.lock` pin the commit of `boomdrivedev/schemas` that the planner named, and `v1.WorkAttemptAmended` and `unit_amendment` in it have the forms of design 5. Where no commit is named, or a form differs, stop short and say so. Check: `devenv shell -- sh -c 'test -f "$ROLLWAY_PUBLISHED_SCHEMAS/stores/rollway/v1/WorkAttemptAmended.schema.json"'`.
- [ ] 1.2 `rules/src/events/` is what `weir schema gen "$ROLLWAY_PUBLISHED_SCHEMAS/stores/rollway" --rust crates/rules/src/events` writes from that pin. Check: `sluice exec main -- cargo check -p rollway-rules`.
- [ ] 1.3 The event reads as no act, in the rules and in the test's lists of `src/lib.rs`, whose count of names is the pin's. Check: `sluice exec main -- moon run command:test-files -- --lib each_example_reads_as_the_rules_read_it`.
- [ ] 1.4 The store takes the event, also twice and of merged work, its materializer only grows the tree, and `Reading::amendments()` gives each whole in the store's order. Write the test `amendments_are_taken_and_change_no_plan` in `src/store/drive_store.rs`, over both scenarios of `drive-store`. Check: `sluice exec main -- moon run command:test-files -- --lib amendments_are_taken_and_change_no_plan`.

## 2. The rule

- [ ] 2.1 `signer()` of `rules/src/owners.rs` tells apart a signature that does not verify, a key that the ledger does not hold and a ledger that does not say, and `intent_owners` answers as before. Check: `sluice exec main -- moon run rules:test-files -- --test rules owners::`.
- [ ] 2.2 `rules/src/amendments.rs` holds `Given`, `Answer` and `amendments`, by designs 1, 2 and 3, and `amendments_json` reads the two texts and refuses each that does not read, naming it. Check: `sluice exec main -- cargo check -p rollway-rules`.
- [ ] 2.3 The table `rules/tests/amendments/*.json` has a case for each scenario of `amendment-rules` but the last requirement's two, and one for each text that does not read. `rules/tests/rules/amendments.rs` holds each to its snapshot in `each_case_gives_its_answer`. Read each snapshot against its scenario before it is kept. Check: `sluice exec main -- moon run rules:test-files -- --test rules amendments::each_case_gives_its_answer`.
- [ ] 2.4 The test `each_signature_of_a_case_is_made_again` makes each good accept of the table with weir-sign's software keys and compares the bytes. Check: `sluice exec main -- moon run rules:test-files -- --test rules amendments::each_signature_of_a_case_is_made_again`.
- [ ] 2.5 The property test `one_fault_hands_nothing_over` starts from a generated good amendment, then gives it one fault of each check or takes one record away. Check: `sluice exec main -- moon run rules:test-files -- --test rules amendments::one_fault_hands_nothing_over`.
- [ ] 2.6 The property test `what_is_handed_over_is_one_line` holds that each one handed over follows the one before it. Check: `sluice exec main -- moon run rules:test-files -- --test rules amendments::what_is_handed_over_is_one_line`.
- [ ] 2.7 `rules/src/wasm.rs` exports `amendments`, with what its caller proves and that it stops at the first hand-over that is not kept. `rules/tests/wasm/cases.test.mjs` holds the module to the snapshots of 2.3, and to the five reasons. Check: `sluice exec main -- moon run rules:lint`.

## 3. The reads

- [ ] 3.1 `src/flume.rs` reads `amendments` of a place's status, each whole and in order, and tells none from a status that lacks the field. Write the test `the_amendments_of_a_place`, a table over none, two and a status without the field. Check: `sluice exec main -- moon run command:test-files -- --lib the_amendments_of_a_place`.
- [ ] 3.2 `flume::amend` gives the whole amendment in a file by design 7, and reads `kept` with `queued`, `refused` with its reason, and any other answer as words. Write the test `each_answer_to_an_amendment`, which also holds that the file's JSON equals the event's `amendment`, and add the call to `the_arguments_of_each_call`. Check: `sluice exec main -- moon run command:test-files -- --lib each_answer_to_an_amendment`.
- [ ] 3.3 The arguments of `flume amend` are those of the design, word for word. Check: `sluice exec main -- moon run command:test-files -- --lib the_arguments_of_each_call`.
- [ ] 3.4 `src/boom.rs` gives the versions of a claim with `status`, `base` and `supersedes`, on to another claim that a version supersedes, and the entries of the log that accept a claim, by design 7. Write the test `the_versions_from_one_claim_to_another`. Check: `sluice exec main -- moon run command:test-files -- --lib the_versions_from_one_claim_to_another`.
- [ ] 3.5 `rules/src/records.rs` gives each planning run of the records, live or ended. Write the test `the_planning_runs_of_the_records` beside its other tests. Check: `sluice exec main -- moon run rules:test-files -- the_planning_runs_of_the_records`.

## 4. The pass

- [ ] 4.1 A new module `src/commands/amendments.rs` matches each event to its attempt by the table of design 6. Write the test `how_the_attempt_of_a_launch_stands`, one case for each row, and one of a later attempt's place under the same name. Check: `sluice exec main -- moon run command:test-files -- --lib how_the_attempt_of_a_launch_stands`.
- [ ] 4.2 A pass judges and hands over by design 7, with the store shut, and an amendment that Flume holds is left alone. Write the tests `an_amendment_is_handed_over_once` and `no_amendment_reads_nothing_more` in that module. Check: `sluice exec main -- moon run command:test-files -- --lib an_amendment_is_handed_over_once`.
- [ ] 4.3 The planning run comes from Flume's records from their start, whatever the pass's position. Write the test `who_made_an_amendment`, a table over a run that ended before the last pass, the unit's own place, none, and an event with a host. Check: `sluice exec main -- moon run command:test-files -- --lib who_made_an_amendment`.
- [ ] 4.4 Flume's answers and what does not read come out as `unit-runs` says, and the rest of the pass goes on. Write the test `what_stops_an_amendment`, a table over `queued`, `landed`, no answer to the first of two, no answer of Boom, a ledger that does not read, a status without `amendments`, and ended work whose place is gone. Check: `sluice exec main -- moon run command:test-files -- --lib what_stops_an_amendment`.
- [ ] 4.5 The answer of `rollway run` gives `amendments` as text and as JSON, and a next pass gives the same refusal and writes no event. Write the test `the_amendments_of_a_pass`, and add the empty list to each snapshot of a pass's JSON. Check: `sluice exec main -- moon run command:test-files -- --lib the_amendments_of_a_pass`.
- [ ] 4.6 Another opening of the store reads the plan while Boom or Flume works for an amendment. Write the test `the_store_is_shut_while_an_amendment_is_read_and_handed_over`. Check: `sluice exec main -- moon run command:test-files -- --lib the_store_is_shut_while_an_amendment_is_read_and_handed_over`.
- [ ] 4.7 A follow says each answer once by the amendment's id, and asks for an attempt that is over once, by design 8. Write the test `a_follow_says_an_amendment_once`, over both scenarios of its requirement. Check: `sluice exec main -- moon run command:test-files -- --lib a_follow_says_an_amendment_once`.
- [ ] 4.8 The crate has no lint and no type error. Check: `sluice exec main -- moon run command:lint`.

## 5. The guide

- [ ] 5.1 `README.md` and the skill `using-rollway` say what a pass does with an amendment, each reason of a refusal, what one waits for, the list `amendments` of the JSON, and that a drive with no cloud keeps no record of a refusal: each pass judges it again and gives it in its answer. Check: `devenv shell -- treefmt --fail-on-change README.md plugins/claude-code/skills/using-rollway/SKILL.md`.
