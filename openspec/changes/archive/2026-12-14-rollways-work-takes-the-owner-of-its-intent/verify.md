# Verify

The verify stage's report on `change/rollways-work-takes-the-owner-of-its-intent` at `f588de8`, cut from `bolt/rollways-work-has-one-owner` at `b5503d5`.

## Outcome

The checks pass, OpenSpec takes the change, and the work meets each requirement and scenario of its specs. The change is ready to archive.

## Checks

`sluice exec bolt/rollways-work-has-one-owner`, run once with no command, ran the gate's checks for what the head touches against the bolt. It ran nine tasks and passed all nine: `passed: 9 tasks`, recorded under their keys for `f588de8`. Among them were `rollway:lint`, `rollway:typecheck`, `rules:lint`, `rules:typecheck` (for the machine and for `wasm32-unknown-unknown`), `claude-code:typecheck` (the plugin's strict validation by the pinned Claude Code: `✔ Validation passed`), `nix:typecheck` (`every case holds`) and `root:format` (298 files, 0 changed).

The gate runs no test (`.config/sluice.toml`), and this stage runs no other suite. The tests that each task names as its proof were not run here. Each scenario below was checked by reading its code, its test and the committed snapshot that the test holds the code to.

## OpenSpec

- `openspec instructions apply --change rollways-work-takes-the-owner-of-its-intent --json`: `"state": "all_done"`. The twelve tasks are done, 1.1 to 6.2.
- `openspec validate rollways-work-takes-the-owner-of-its-intent --strict`: `Change 'rollways-work-takes-the-owner-of-its-intent' is valid`.

## Specs against the work

### drive-store

| Scenario | Where it is met |
|---|---|
| A schema changed and its Rust not | `crates/rollway/src/lib.rs`: the test copies `mod.rs`, `v1.rs` and `v4.rs`. `src/events/` gives `VERSIONS` `[1, 4]`, `v4.BoltOwned` in `NAMES`, and `Event::BoltOwned`. |
| Each example reads as Rollway's rules read it | `each_example_reads_as_the_rules_read_it` reads each example of `schema/v1/` and `schema/v4/` and counts fourteen events, with `BoltOwned` read as `Act::OwnBolt`. |
| A commit of another version | `a_commit_of_another_version` is unchanged. `SPOKEN` is `[1, 4]`. |
| The makers of the store's events | `the_makers_of_the_stores_events`: `SPOKEN` `[1, 4]`, and the makers are `v1.BoltHeld` and `v1.BoltReleased`, each by `by`. `v4.BoltOwned` names none. |
| A proposal and a bolt's owner in one commit | `store/tables.rs` `a_proposal_and_a_bolts_owner_in_one_commit`: one commit is logged in order, the proposal waits, the `bolt_owners` row holds the event's branch and time, and nothing is passed over. |
| A refused act / A taken act | `drive_store.rs` holds `a_refused_act` (now `Refused { event: 0, .. }`) and `a_taken_act`. |
| A write whose second act is refused | `a_write_whose_second_act_is_refused`: refused under `bolt-of-another-repository` with `event: 1`, and the store's log is as it was. `write_all` judges each act against the standing at the head once, and commits nothing on the first refusal. |
| A proposal and its bolt's owner in one write | `a_proposal_and_its_bolts_owner_in_one_write`: `v1.ProposalMade` then `v4.BoltOwned`, the proposal waiting, and the owner. |
| Read back as written | The existing test is unchanged. |
| A bolt's owner read back | `a_bolts_owner_read_back`: the newest owner, from `drive`, with the second event's branch and time, after the yes. |
| Any sequence of acts | `tests/properties.rs` compares `standing.owners` with the rules' after each event, and gains the example `a_bolts_owner_set_and_one_refused`. |

`schema/v4/` is `stores/rollway/v4/` of `boomdrivedev/schemas` byte for byte. Its git tree, `fdf8d2878f97d9155f49f6bc3e3ebfdf66b9789d`, equals that folder's tree at `10e6429ca2960a75e21eaf50e53dd457c3670271`, the first commit of that repository that holds the folder, as `32be954` names it. `bolt_owners` is the fourteenth table. Its standing columns are `bolt`, `owner`, `from` and `intent`, quoted in SQL since `from` is an SQL word, and its event columns are `branch` and `at`.

### plan-rules

| Scenario | Where it is met |
|---|---|
| An owner set on a bolt that a waiting proposal makes | Case and snapshot: the owner is taken, from `intent` with the intent. |
| The owner stays once the yes makes the bolt | Case and snapshot: the yes is taken, and the owner of the open bolt is as it was set. |
| A bolt owned again | Case and snapshot: owner `null`, from `drive`, with no intent. |
| An owner set on a closed bolt | Refused under `bolt-not-open`. |
| An owner set on a bolt that no waiting proposal makes | The case's proposal is `sent-back`, and the act is refused under `bolt-not-open`. |
| An owner set under another repository | Refused under `bolt-of-another-repository`. |
| Each owner names a bolt | `tests/properties.rs` `each_owner_names_a_bolt` over the generator's `v4.BoltOwned` (kind 14), and the example `an_owner_names_its_bolt_before_and_after_the_yes`. |

`judge.rs` `own_bolt` takes an owner for an open bolt of the plan, or for a bolt that a waiting proposal makes as its last change leaves it. It replaces the owner that the bolt had before. `Standing.owners` is ordered by bolt and is left out of the text when it is empty, so the cases written before this change read as they did. The act's comment names `work-takes-the-owner-of-the-intent-it-comes-from`.

### browser-rules

| Scenario | Where it is met |
|---|---|
| A change with its signature and its time | The earlier cases and snapshots are unchanged. |
| A bolt's owner with another branch and time | The two cases differ in `branch` and `at`, and their snapshots are equal past their headers. |
| The module judges a bolt's owner | `crates/rules/tests/wasm/cases.test.mjs` reads every case of `tests/cases/` with `readdirSync`, the owners' cases among them, against the machine's snapshots. |

### planning-runs

| Scenario | Where it is met |
|---|---|
| A brief with its owners | `briefs/a-brief-with-its-owners.json` and its snapshot. |
| An owner in another form | `an-intents-owner-of-another-form` (`""`) and `a-repository-with-no-owner-field`, with `an-intent-with-no-owner-field` and `a-repositorys-owner-of-another-form`. Each refusal names its field, as `repositories[0].claims[0].intents[0].owner`. `briefed` reads the brief before it makes a store, so a refusal exits 1 and opens no store, as for the other refusals of a brief. |
| The drive's member | `answers/the-drives-member.json`: owner A from `drive`, with no intent, though the intent's owner is B. |
| The owner of the bolt's intents | `the-owner-of-the-bolts-intents.json`: an intent with no owner and B's intent give B from `intent`, naming B's intent. |
| Intents of two owners | `intents-of-two-owners.json`: no owner, from `intent`, with no intent. |
| A claim that serves no intent | `a-claim-that-serves-no-intent.json`: no owner, from `intent`, with no intent. |
| A proposal with a new bolt | `commands/planning.rs` `a_run_that_proposes`: `v1.ProposalMade` then `v4.BoltOwned` in one `write_all`, on `bolt/acts-are-signed`, with both named in `proposed.json`. |
| A new bolt that joins a waiting proposal | `a_new_bolt_that_joins_a_waiting_proposal`: change 2 (`new-bolt`) and its `v4.BoltOwned` in one write, then change 3, the `add`. |
| A unit in an open bolt | `a-settled-answer-in-place-of-a-clashing-one` and `each-answer-about-a-queued-unit` put units in the open bolt `b…01` and write no `v4.BoltOwned`. `acts.rs` writes owners only for `work.bolts`, which are the new bolts. |

`planning/acts.rs` `owner` follows decision 3. `commands/planning.rs` `writes` groups each act with the `v4.BoltOwned` events that follow it, so that a proposal or a `new-bolt` change is one write with its owners. `tests/binary.rs`'s brief holds the repository's owner.

### plan-commands

| Scenario | Where it is met |
|---|---|
| A bolt that a member owns | `commands/plan.rs` `a_bolt_that_a_member_owns`: the bolt and each of its two units give `{member, from: intent, intent}`. |
| A bolt with no owner and a bolt with none recorded | `a_bolt_with_no_owner_and_a_bolt_with_none_recorded`: `owner: none, as the drive's choice for …` and `owner: not recorded`, and in JSON `{member: null, from: drive}` and `null`. |

Each chore gives `"owner": null`. The `rollway plan` row of `plugins/claude-code/skills/using-rollway/SKILL.md` says that the plan gives each bolt's owner.

### proposal-commands

| Scenario | Where it is met |
|---|---|
| A new bolt and an open bolt | `commands/show.rs` `a_new_bolt_and_an_open_bolt`: the new bolt is owned by A as the drive's member for its repository, and the open bolt gives `owner: not recorded`, in text and in JSON. |

## Notes

- The three claims that this change proposes in Boom are all proposed, and none is accepted yet. They are the decision `a-planning-run-gives-each-new-bolt-its-owner-as-it-proposes-it` (`3ab36902d87e`), and new versions of `a-planning-run-takes-booms-part-of-its-brief-from-its-launch` (`051f6ddd7650`) and `a-planning-launch-reads-the-drive-only-through-its-brief` (`0e1a10334223`). Each waits for the person's accept, as the tasks' follow-up says.
- `051f6ddd7650` amends `fa7401d5b1bb`, but the accepted version of `a-planning-run-takes-booms-part-of-its-brief-from-its-launch` is `e351e82b0532`. Boom calls `0e1a10334223`'s source out of date for this reason. Whoever accepts the claim must reconcile it with `e351e82b0532` in Boom. It does not change what this change's specs require of the code.
