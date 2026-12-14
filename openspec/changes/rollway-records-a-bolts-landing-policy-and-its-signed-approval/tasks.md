# Tasks

Work in the place on `change/rollway-records-a-bolts-landing-policy-and-its-signed-approval`,
cut from `bolt/rollway-records-landing-policies`. Every command runs
inside the devenv shell, as each check names it. A test that a task
names is new unless the task says it exists, and its name is the one
that the check runs.

## 1. Version 2 of the schema

- [ ] 1.1 Copy the six files of `stores/rollway/v2/` at `boomdrivedev/schemas` `746f342eb6280787a40bde870ea908bf1342b129` into `schema/v2/` byte for byte, so that `git rev-parse HEAD:schema/v2` gives `49c6f806ce702ca447c84268eb0cb6e6df178349` once committed, and write `crates/rollway/src/events/` again with weir's generator at the revision that `Cargo.toml` takes weir at, `weir schema gen schema --rust crates/rollway/src/events`, so that it holds `v2.rs` and the crate's library builds (design 1). Check: `devenv shell -- moon run rollway:schema-generated`.

## 2. The rules

- [ ] 2.1 In `crates/rules`, read `v2.BoltPolicySet` as `Act::SetPolicy` and `v2.BoltApproved` as `Act::Approve`, and `v2.UnitStarted`, `v2.UnitMerged` and `v2.UnitDropped` as version 1's runs; give `Bolt` its `policy` and its `approvals`, none and empty where a standing's text leaves them out, and left out of the text where none (design 2). Change the existing `each_example_reads_as_the_rules_read_it` in `crates/rollway/src/lib.rs` to read each example of `schema/v1/` and `schema/v2/`, eighteen events, version 2's unit runs as version 1's acts, `v2.BoltPolicySet` as `SetPolicy` and `v2.BoltApproved` as `Approve`. Check: `devenv shell -- moon run rollway:test-files -- each_example_reads_as_the_rules_read_it`.
- [ ] 2.2 Judge `SetPolicy` and `Approve` as design 2's table gives, with `bolt-manual`, `policy-unchanged` and `bolt-auto` at the end of `Rule::ALL`, each refusal's words naming the bolt by id and name. Add to `crates/rules/tests/cases/` one case, with its snapshot, for each scenario of plan-rules' two policy and approval requirements and for "A start of each version": `a-bolt-set-manual`, `a-manual-bolt-set-back-to-auto`, `an-auto-bolt-set-auto-again`, `a-policy-of-a-closed-bolt`, `a-manual-bolt-approved`, `two-approvers-of-one-head`, `a-bolt-that-no-policy-names-approved`, `an-auto-bolt-approved`, `a-closed-bolt-approved`, `a-start-of-version-1` and `a-start-of-version-2`, the last two with equal answers, and `an-approval-with-its-signature-and-its-time` and `an-approval-without-its-signature-and-its-time`, with equal answers (browser-rules). Check: `devenv shell -- moon run rules:test`.
- [ ] 2.3 Have `generate::sequences()` make `v2.BoltPolicySet` and `v2.BoltApproved` of its bolts, and add the property `a_manual_bolt_stays_manual` to `crates/rules/tests/properties.rs`: after each taken act, each bolt that a taken act set manual is manual. The existing properties hold over the new acts. Check: `devenv shell -- moon run rules:test-files -- --test properties`.

## 3. The store

- [ ] 3.1 Set `SPOKEN` to `[1, 2]` and give each of version 2's five events a materializer that judges it as the others do (design 1). Change the existing `a_commit_of_another_version` to give `v1.BoltHeld` and `v3.BoltHeld`, refused naming `v3.BoltHeld` and version 3, and `the_makers_of_the_stores_events` to hold that no event of version 2 names a maker, and add `a_policy_and_an_approval_in_one_commit`, each in `store/tables.rs`. Check: `devenv shell -- moon run rollway:test-files -- store::tables`.
- [ ] 3.2 Give `bolts` the columns `policy`, `policy_by` and `policy_at`, and add the table `bolt_approvals`, with each approval's bolt, its number in the store's order, `artifact`, `approver`, `at` and `signature`; the standing that the tables give holds each bolt's policy and approvals (design 3). Add `a_policy_and_two_approvals_read_back` and `a_unit_run_of_version_2` to `store/tables.rs`. Check: `devenv shell -- moon run rollway:test-files -- store::tables`.
- [ ] 3.3 Hold the existing `the_tables_hold_what_the_rules_leave` of `crates/rollway/tests/properties.rs` over the sequences that now make policies and approvals. Check: `devenv shell -- moon run rollway:test-files -- --test properties`.

## 4. The member's id

- [ ] 4.1 Have `settings::read` give the member's id of the key `member`, a string of 1 to 200 characters, beside the key, refusing an empty one, one of 201 characters and one that is not a string, naming the file and `member`; write the module's opening comment as design 7's draft documentation gives the file. Add the cases `a-member-with-a-key`, `a-member-that-is-empty`, `a-member-of-201-characters` and `a-member-that-is-a-number`, with their snapshots, to `crates/rollway/tests/settings/`, and keep each case of the table answering as its snapshot. Check: `devenv shell -- moon run rollway:test-files -- --test settings`.

## 5. The commands

- [ ] 5.1 Add `rollway bolt policy <bolt> <auto|manual>` with `--place` and `--repository`, in `crates/rollway/src/commands/policy.rs`, naming the bolt as design 4 gives and writing one `v2.BoltPolicySet` as design 5 gives, its answer as text and as JSON. Add its unit tests, one for each scenario of landing-policies' requirements on a policy and on naming a bolt: `a_member_sets_a_bolt_manual`, `an_agent_sets_a_bolts_policy_with_its_place`, `a_manual_bolt_set_back_to_auto`, `no_place_and_no_member`, `a_place_of_no_places_form`, `a_name_that_two_repositories_share`, `the_repository_given` and `a_bolt_by_its_id`. Check: `devenv shell -- moon run rollway:test-files -- commands::policy`.
- [ ] 5.2 Move the answer's finding of the key, its type check, the words to the key's holder, the signature and weir-sign's check out of `commands/answer.rs` into one function that the answer calls, with the words as its argument, so that the approval calls it too (design 6). Check: `devenv shell -- moon run rollway:test-files -- commands::answer`.
- [ ] 5.3 Add `rollway approve --bolt <bolt>` with `--artifact`, `--repository` and `--key`, in `crates/rollway/src/commands/approval.rs`, in the order design 6 gives, through the function of 5.2, and writing one `v2.BoltApproved`; in `main.rs`, `approve` takes a proposal or `--bolt`, `--artifact` and `--repository` only with `--bolt`, and `--notes` only with a proposal. Add its unit tests, one for each scenario of landing-policies' requirements on an approval and its signature: `a_manual_bolt_approved_at_a_head`, `the_head_where_the_newest_unit_landed`, `no_head_known`, `a_short_commit_id`, `an_approval_of_an_auto_bolt`, `no_member`, `the_bytes_that_are_signed`, `a_key_that_is_no_security_key` and `a_signature_with_no_user_presence_flag`. Check: `devenv shell -- moon run rollway:test-files -- commands::approval`.
- [ ] 5.4 Add a unit test of `main.rs`'s arguments, `approve_takes_a_proposal_or_a_bolt`: `approve <proposal> --notes`, `approve --bolt <bolt> --artifact <commit>` and `bolt policy <bolt> manual --place <place>` parse, and `approve <proposal> --bolt <bolt>`, `approve --artifact <commit>` and `approve --bolt <bolt> --notes <notes>` do not. Check: `devenv shell -- moon run rollway:test-files -- approve_takes_a_proposal_or_a_bolt`.

## 6. The plan and the skill

- [ ] 6.1 Have `rollway plan` give each open bolt's policy, `auto`, `manual` or its branch's, and its newest approval's artifact with each approver of it, as text and as JSON (design 8). Change the existing `the_plan_as_json` to hold `policy` and `approved` null for a bolt with neither, and add `a_manual_bolt_approved_at_its_head`, both in `commands/plan.rs`. Check: `devenv shell -- moon run rollway:test-files -- commands::plan`.
- [ ] 6.2 Write in `plugins/claude-code/skills/using-rollway/SKILL.md` how an agent sets a bolt's policy with `rollway bolt policy <bolt> <policy> --place <place id>`, and, among the acts that are a member's, `rollway approve --bolt`, signed by the member's key, which an agent never runs, each naming the claims it rests on (design 9). Check: `devenv shell -- moon run claude-code:typecheck`.

## Workflow follow-up

- The person reviews the draft documentation of the member's setting
  (design 7) before task 4.1 builds it. A key that the review settles in
  place of `member` changes the draft, tasks 4.1, 5.1 and 5.3, and the
  settings' cases.
- The verify stage runs `sluice exec bolt/rollway-records-landing-policies`
  once, after every task.
