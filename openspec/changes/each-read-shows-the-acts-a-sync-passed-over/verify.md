# Verify: each-read-shows-the-acts-a-sync-passed-over

Verified on `change/each-read-shows-the-acts-a-sync-passed-over` at `a906e6a`, 2026-12-11. The work holds. The change is ready to archive.

## The whole checks

The whole checks ran once, through sluice, as CLAUDE.md names them: `sluice exec main -- moon run :#check-fast`. Every task tagged `check-static` is also tagged `check-fast`. So this one run covers the gate's layer, the tests, `rollway:schema-generated` and `root:changes`, which the tasks' workflow follow-up names. All 12 tasks passed, exit 0. The 3 static tasks of `rules` replayed from moon's cache, because this change does not touch `crates/rules`.

| Task | Outcome |
|---|---|
| `root:format` (treefmt) | pass: 199 files, 0 changed |
| `root:specs` | pass: 7 specs valid under `--strict` |
| `root:changes` | pass: 1 open change, valid under `--strict`, archives to specs that validate |
| `rules:format`, `rules:lint`, `rules:typecheck` | pass (replayed from the cache) |
| `rules:test` | pass: unit tests 3, `cases` 1, `properties` 6, and bun 108 tests, 0 failures |
| `rollway:format` (rustfmt, Biome) | pass: Biome checked 28 files, no fixes |
| `rollway:lint`, `rollway:typecheck` | pass |
| `rollway:schema-generated` | pass: `src/events` is what weir writes from the schema |
| `rollway:test` | pass: unit tests 72, `binary` 1, `drafts` 1, `settings` 1, `properties` 2, 0 failures |

moon logged warnings that it could not write the shared cache and the outputs archive from sluice's sandbox, and that it had no network to install dependencies. These warnings are about caching. No task failed because of them.

## OpenSpec

- `openspec instructions apply --change each-read-shows-the-acts-a-sync-passed-over --json`: `state: all_done`. All 7 tasks are done: 1.1, 1.2, 2.1 and 3.1 to 3.4.
- `openspec validate each-read-shows-the-acts-a-sync-passed-over --strict`: `Change 'each-read-shows-the-acts-a-sync-passed-over' is valid`.

## Requirements and scenarios

A named test proves each scenario, and `rollway:test` above ran each of these tests. The tests run on weir-resident's kit. Each test puts another host's act in the log under another client id, as design.md, decision 7, gives it. I read each test against the THEN clause of its scenario.

### drive-store

| Scenario | Proof | Holds |
|---|---|---|
| Two hosts propose for one repository | `store::tables::tests::two_hosts_propose_for_one_repository` | yes: the tables hold the first proposal, waiting, and no row of the second in `proposals`, `proposal_bolts`, `proposal_units` or `proposal_reasons`. `passed_over` holds event 2 under `repository-waits`, with `OTHER`'s client id, the second proposal's id and its place |
| What an event passed over names | `store::tables::tests::what_an_event_passed_over_names` | yes: the second hold (6) is under `bolt-held` with its bolt, `m2`, no place and `OTHER`'s client id. The second change (7) is under `change-out-of-order` with its proposal, its signature, no place and this copy's client id |

The materializer (`store/materialize.rs`, `named_at`) writes each column from the event's arguments as the table of design.md, decision 1, gives it, where the argument is text. `what_an_event_that_does_not_read_names` shows an unreadable `v1.UnitAdded` filling each text column, and an unknown event filling none. `tests/properties.rs` holds the property over the new columns: its expected row carries the store's client id and what the arguments name, read by the test's own pointers. `store::drive_store::tests::a_read_of_the_acts_passed_over` shows `Reading::passed_over()` giving the row, and `Reading::client()` equal to the store folder's `client-id`.

### plan-commands

| Scenario | Proof | Holds |
|---|---|---|
| A hold passed over that another host took | `commands::plan::tests::a_hold_passed_over_that_another_host_took` | yes: the text gives, after the repositories, `4   v1.BoltHeld   bolt the-bolt   by member m2   on host <OTHER>` and `bolt-held:` with its words. The JSON's `passed_over` gives the same with `this_host: false` |
| A signed act passed over names its key | `commands::show::tests::a_signed_act_passed_over_names_its_key` | yes: `--json show` gives the change with `key` equal to the SHA-256 fingerprint of the software signer's key, `place` and `member` null, and `this_host: true`. The text names `by key <fingerprint>   on this host` |
| A hold and a proposal passed over | `commands::plan::tests::a_hold_and_a_proposal_passed_over` | yes: the plan's `passed_over` holds the hold alone, which names `bolt the-bolt`. The text names neither `v1.ProposalMade` nor the proposal that the store never took |
| No act passed over | `commands::plan::tests::no_act_passed_over` | yes: the text has no `passed over` and ends at the last unit. The JSON's `passed_over` is `[]` |

`the_plan_as_json` and `two_open_bolts_and_a_chore` still pass, with `passed_over: []` in the JSON. `src/passed.rs` draws each act in the one form of design.md, decision 3. Its 7 unit tests show an act by a member on another host, by a place, signed by a key, with a signature that names no key, with no maker, and on a bolt that the plan does not hold, and a section of them.

### proposal-commands

| Scenario | Proof | Holds |
|---|---|---|
| A proposal made on two hosts | `commands::proposals::tests::a_proposal_made_on_two_hosts` | yes: the list gives the first proposal, waiting. Under `passed over`, it gives the second's making with `by place <place>`, `on host <OTHER>` and `repository-waits` with its words, in text and in JSON |
| An answer passed over on an answered proposal | `commands::proposals::tests::an_answer_passed_over_on_an_answered_proposal` | yes: the list gives `no proposal waits` and `passed_over: []`. The list with `--all` gives answer 3 under `proposal-not-waiting` from `OTHER` |
| Two changes numbered 1 | `commands::show::tests::two_changes_numbered_1` | yes: the sheet's changes hold the first change alone. After the changes, the sheet gives change 3 under `change-out-of-order` with `on host <OTHER>` and `this_host: false` |
| The proposal of two that the store never took | `commands::show::tests::the_proposal_of_two_that_the_store_never_took` | yes: `show` of a 31-digit prefix exits 0 with empty standard error. It gives `proposal <id>   passed over, never taken` and the making under `repository-waits` with its place and `OTHER`'s client id. Its JSON is `{"proposal", "state": "passed-over", "passed_over"}` |
| A prefix of two proposals | `commands::show::tests::a_prefix_of_two_proposals` | yes: refused naming the prefix and both ids. A prefix of one names that proposal, and a prefix of none is refused naming it |
| A prefix of a proposal held and one never taken | `commands::show::tests::a_prefix_of_a_proposal_held_and_one_never_taken` | yes: refused naming the prefix, both ids and `names 2 proposals`. `answer` of the proposal that the store never took is refused as naming no proposal, so only `rollway show` gives such proposals to `named` |

`rollway propose` and the answers give the sheet no acts passed over (`&[]`), as design.md, decision 6, gives it. Their tests still pass.

## Claims

The code's comments name the proposed decision `each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows`. Boom holds it at `1a346a0e0ed1`, proposed. No version is accepted, and it waits for the person's accept in Boom. The verify stage made no decision of its own.
