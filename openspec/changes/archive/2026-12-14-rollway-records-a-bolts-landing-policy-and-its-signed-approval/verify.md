# Verify: rollway-records-a-bolts-landing-policy-and-its-signed-approval

Verified on `change/rollway-records-a-bolts-landing-policy-and-its-signed-approval` at `96b64da`, against `bolt/rollway-records-landing-policies` at `b5503d5`, 2026-12-14. The branch's merge base with the bolt is `b5503d5`. The work holds. The change is ready to archive.

## The checks

The checks ran once, through sluice, with no command: `sluice exec bolt/rollway-records-landing-policies`. sluice ran the tasks tagged `check-static` that `.config/sluice.toml` requires, for the projects that the head touched since `b5503d5`. All 9 tasks passed: `passed: 9 tasks`, and sluice recorded 9 results under their keys for `96b64da`.

| Task | Outcome |
|---|---|
| `rollway:format`, `rollway:lint`, `rollway:typecheck` | pass |
| `rules:format`, `rules:lint`, `rules:typecheck` | pass, for the machine and for `wasm32-unknown-unknown` |
| `claude-code:typecheck` | pass: `✔ Validation passed`, `skills: rollway:using-rollway` |
| `nix:typecheck` | pass: `nix: typecheck: every case holds` |
| `root:format` (treefmt) | pass |

No gate runs a test, and this stage ran no other check. The scenarios were checked by reading each test and case against the code below. moon's state in this place holds the apply stage's last runs of `rules:test` (`0 fail`, 130 tests of the browser build) and `rollway:schema-generated` (`crates/rollway/src/events is what weir writes from the schema`), each passing.

## OpenSpec

- `openspec instructions apply --change rollway-records-a-bolts-landing-policy-and-its-signed-approval --json`: `state: all_done`, 15 of 15 tasks done: 1.1, 2.1–2.3, 3.1–3.3, 4.1–4.2, 5.1–5.4, 6.1 and 6.2.
- `openspec validate rollway-records-a-bolts-landing-policy-and-its-signed-approval --strict`: `Change 'rollway-records-a-bolts-landing-policy-and-its-signed-approval' is valid`.

## The tasks against the work

| Task | Holds |
|---|---|
| 1.1 Version 2 of the schema | yes: `git rev-parse HEAD:schema/v2` gives `49c6f806ce702ca447c84268eb0cb6e6df178349`, the six files. `crates/rollway/src/events/v2.rs` is weir's, and `rollway:schema-generated` last passed. |
| 2.1 The rules read version 2 | yes: `Act::from_event` reads `v2.BoltPolicySet` as `SetPolicy`, `v2.BoltApproved` as `Approve`, and version 2's three unit runs as version 1's. `Bolt` holds `policy` and `approvals`, `serde(default)` and left out of the text where none. `each_example_reads_as_the_rules_read_it` reads both folders and holds 18 events. |
| 2.2 The judge and the cases | yes: `set_policy` and `approve_head` in `judge.rs`. `BoltManual`, `PolicyUnchanged` and `BoltAuto` end `Rule::ALL` (35). Each refusal names the bolt by id and name. The 13 cases and their snapshots are in `crates/rules/tests/cases/`. |
| 2.3 The generator and the property | yes: `generate.rs` kinds 14 and 15 make policies and approvals, now and then of a closed bolt, and a unit's run is of either version. `a_manual_bolt_stays_manual` is in `crates/rules/tests/properties.rs`. |
| 3.1 The store speaks 1 and 2 | yes: `SPOKEN = [1, 2]`, five materializers of version 2 through `judged`. `a_commit_of_another_version` gives `v3.BoltHeld`. `the_makers_of_the_stores_events` holds that no version 2 event names a maker. `a_policy_and_an_approval_in_one_commit` is added. |
| 3.2 The tables | yes: `bolts` has `policy`, `policy_by`, `policy_at`. `bolt_approvals` is keyed by bolt and store number, with `artifact`, `approver`, `at`, `signature`. `standing` reads each bolt's policy and approvals back. Both named tests are added. |
| 3.3 The store's property | yes: `the_tables_hold_what_the_rules_leave` runs over the new generator, and `a_bolt_set_manual_approved_and_kept_manual` shows it. |
| 4.1 The ledger | yes: `crates/rollway/src/ledger.rs` gives `host`, which fails with `NO_COPY`, and `member`, which names the fingerprint in each refusal. `Host.ledger` is bound to `ledger::host` in `main.rs` and to a table of keys in `support.rs`, empty by default. |
| 4.2 A member beside the key | yes: the case and its snapshot are refused with `unknown field \`member\``, naming `/h/.config/rollway/config.toml`. `settings.rs` is unchanged. |
| 5.1 `rollway bolt policy` | yes: `commands/policy.rs`, with no `--key`, and its 9 tests. |
| 5.2 Two signing steps | yes: `commands/signing.rs` gives `signer` (it finds the key and checks its type) and `signed` (it tells the holder, signs and checks with weir-sign). `answer.rs` calls both in a row. |
| 5.3 `rollway approve --bolt` | yes: `commands/approval.rs` reads, names the bolt, finds the artifact, judges, then calls `signer`, reads the ledger, then calls `signed`, and writes `v2.BoltApproved`. Its 10 tests are added. |
| 5.4 The arguments | yes: `approve_takes_a_proposal_or_a_bolt` in `main.rs` covers the three that parse and six that do not, the four that the task names among them. |
| 6.1 The plan | yes: `drawn` gives the policy (`auto`, `manual` or `the branch's policy`), and `approved` gives the newest approval's artifact with each approver of it, as text and as JSON. `the_plan_as_json` holds both null. `a_manual_bolt_approved_at_its_head` is added. |
| 6.2 The skill | yes: `SKILL.md` gains "How to set a bolt's policy" with `--place`, and `rollway approve --bolt` among the member's acts that an agent never runs, each with its claims. |

## Requirements and scenarios

### landing-policies

| Scenario | Proof | Holds |
|---|---|---|
| A member sets a bolt manual | `policy::a_member_sets_a_bolt_manual`: one `v2.BoltPolicySet`, `manual`, by `member-7f3a`, the standing holds the bolt manual, `keys.signatures() == 0` | yes |
| An agent sets a bolt's policy with its place | `an_agent_sets_a_bolts_policy_with_its_place`: `by` is the place, and the host's ledger panics if read | yes |
| A manual bolt set back to auto | `a_manual_bolt_set_back_to_auto`: `Rule::BoltManual`, log unchanged | yes |
| No place and no key | `no_place_and_no_key`: the words name `--place`, `key.path` and `/h/.config/rollway/config.toml`, log unchanged | yes |
| A place of no place's form | `a_place_of_no_places_form`: names `"p1"`, log unchanged; `is_id` is checked before anything else | yes |
| A name that two repositories share | `a_name_that_two_repositories_share`: names `the-bolt` and both repositories, log unchanged; `bolt_named` refuses before any key or write | yes |
| The repository given | `the_repository_given`: one policy of `0xb2`, sluice's bolt | yes |
| A bolt by its id | `a_bolt_by_its_id` | yes |
| A manual bolt approved at a head | `approval::a_manual_bolt_approved_at_a_head`: artifact, approver `member-7f3a`, the standing's approvals; the plan's drawing of approvals is `plan::a_manual_bolt_approved_at_its_head` | yes |
| The head where the newest unit landed | `the_head_where_the_newest_unit_landed`: the second unit's revision, merged by `v2.UnitMerged`; `Reading::landed` takes the last taken merge in the store's order | yes |
| No head known | `no_head_known`: names `--artifact`, `keys.asked()` empty, log unchanged | yes |
| A short commit id | `a_short_commit_id`: names `"4e1f0a2"` and `40 or 64 lowercase hexadecimal digits`, no key asked | yes |
| An approval of an auto bolt | `an_approval_of_an_auto_bolt`: `Rule::BoltAuto`, no key asked, log unchanged | yes |
| The bytes that are signed | `the_bytes_that_are_signed`: the signature's namespace is `rollway` and it verifies over the RFC 8785 JSON without `signature`; the holder was told the name, repository, artifact and member | yes |
| A key that is no security key | `a_key_that_is_no_security_key`: names `ssh-ed25519`, no signature made | yes |
| A signature with no user-presence flag | `a_signature_with_no_user_presence_flag`: `does not show its person present`, log unchanged | yes |
| A key that the ledger holds for no member | `a_key_the_ledger_holds_for_no_member`: names the fingerprint, no signature, log unchanged | yes |
| A policy set with a key that the ledger holds for no member | `policy::a_policy_set_with_a_key_the_ledger_holds_for_no_member` | yes |
| A host with no copy of the ledger | `a_host_with_no_copy_of_the_ledger`, with `ledger::host`: says so, no signature, log unchanged | yes |
| Settings that name a member | `tests/settings/a-member-beside-the-key.json` and its snapshot | yes |

### plan-rules

| Scenario | Proof | Holds |
|---|---|---|
| A bolt set manual | case `a-bolt-set-manual`: an open bolt with no policy; the snapshot holds it `manual` and the rest as it stood | yes |
| A manual bolt set back to auto | case `a-manual-bolt-set-back-to-auto`: `bolt-manual` | yes |
| An auto bolt set auto again | case `an-auto-bolt-set-auto-again`: `policy-unchanged` | yes |
| A policy of a closed bolt | case `a-policy-of-a-closed-bolt`: `bolt-not-open` | yes |
| A manual bolt stays manual | property `a_manual_bolt_stays_manual`, over sequences with policies of open and closed bolts | yes |
| A manual bolt approved | case `a-manual-bolt-approved` | yes |
| Two approvers of one head | case `two-approvers-of-one-head`: the bolt holds `member-7f3a`'s approval, `member-91c2`'s is judged, and the snapshot holds both in that order | yes |
| A bolt that no policy names approved | case `a-bolt-that-no-policy-names-approved` | yes |
| An auto bolt approved | case `an-auto-bolt-approved`: `bolt-auto` | yes |
| A closed bolt approved | case `a-closed-bolt-approved`: `bolt-not-open` | yes |
| A start of each version | cases `a-start-of-version-1` and `a-start-of-version-2` (with `seq`): the snapshots past their headers are equal | yes |

### drive-store

| Scenario | Proof | Holds |
|---|---|---|
| A schema changed and its Rust not | `rollway:schema-generated`, unchanged by this change | yes |
| Each example reads as Rollway's rules read it | `each_example_reads_as_the_rules_read_it`: 18 events, version 2's runs equal to version 1's acts | yes |
| A commit of another version | `a_commit_of_another_version`: `v1.BoltHeld` with `v3.BoltHeld`, refused naming `rollway_local`, `v3.BoltHeld`, `version 3` | yes |
| The makers of the store's events | `the_makers_of_the_stores_events`: `SPOKEN == [1, 2]`, and none of the five version 2 events names a maker | yes |
| A policy and an approval in one commit | `a_policy_and_an_approval_in_one_commit`, the first example of each | yes |
| Read back as written | the existing test, unchanged | yes |
| A policy and two approvals read back | `a_policy_and_two_approvals_read_back`: `policy`, `policy_by`, `policy_at`, two rows in the store's order, each with its artifact, approver, time and signature, and the standing equals the rules' | yes |
| A unit's run of version 2 | `a_unit_run_of_version_2`: the unit rows of version 1 and version 2 runs are equal | yes |
| Any sequence of acts | `the_tables_hold_what_the_rules_leave`, over the generator with policies, approvals and runs of either version | yes |

### browser-rules

| Scenario | Proof | Holds |
|---|---|---|
| A change with its signature and its time | the existing cases, unchanged | yes |
| An approval with its signature and its time | cases `an-approval-with-its-signature-and-its-time` and `an-approval-without-its-signature-and-its-time`, of a manual bolt: the snapshots past their headers are equal, and each takes the approval | yes |

### plan-commands

| Scenario | Proof | Holds |
|---|---|---|
| Two open bolts and a chore | `two_open_bolts_and_a_chore`, each bolt now under `the branch's policy` | yes |
| A manual bolt approved at its head | `a_manual_bolt_approved_at_its_head`: text `manual   approved at 4e1f0a2 by member-7f3a, member-91c2` and B under `the branch's policy`; JSON `policy` `manual`, `approved` with the full artifact and both approvers, B's both null | yes |

### claude-plugin

| Scenario | Proof | Holds |
|---|---|---|
| The skill at its path | `claude-code:test`, whose test file this change does not touch; the skill stays at `skills/using-rollway/SKILL.md` | yes |
| The skill read by Claude Code | `claude-code:typecheck` passed in the run above | yes |

The requirement's words hold. The skill teaches `rollway bolt policy … --place`, and it lists `rollway approve --bolt` among a member's acts, signed by their security key, which an agent never runs.

## Notes for the landing

- **Two decisions wait on a member.** The code cites two decisions that are proposed in Boom with no accepted version. `rollway-approves-the-head-its-approver-gives-or-where-the-bolts-newest-unit-landed` is cited in `commands/approval.rs`. `rollways-rules-set-a-bolts-policy-and-take-its-approvals-only-while-it-is-open` is cited in `judge.rs`. Every other claim that the change's files cite has an accepted version.
- **The plugin directory's notes.** Claude Code's validation prints the plugin directory's checks, which do not change its result: `README_MISSING` and `ICON_MISSING`. The spec asks for neither.
