# Verify: a-drive-plans-with-rollways-commands

Verified on `change/a-drive-plans-with-rollways-commands` at `dea7124`, 2026-12-11. The work holds. The change is ready to archive.

## The whole checks

The whole checks ran once, through sluice, as CLAUDE.md names them: `sluice exec main -- moon run :#check-fast`. Every task tagged `check-static` is also tagged `check-fast`, so this one run covers the gate's layer, the tests, `rollway:schema-generated` and `root:changes`, which the tasks' workflow follow-up names. All 12 tasks passed, exit 0.

| Task | Outcome |
|---|---|
| `root:format` (treefmt) | pass: 197 files, 0 changed |
| `root:specs` | pass: 4 specs valid under `--strict` |
| `root:changes` | pass: 1 open change, valid under `--strict`, archives to specs that validate |
| `rules:format` (rustfmt, Biome) | pass: Biome checked 107 files, no fixes |
| `rules:lint` (clippy for the machine and for wasm32, Biome lint) | pass |
| `rules:typecheck` (the machine and wasm32) | pass |
| `rules:test` | pass: unit tests 3, `cases` 1, `properties` 6, and bun 108 tests, 0 failures |
| `rollway:format` (rustfmt, Biome) | pass: Biome checked 28 files, no fixes |
| `rollway:lint`, `rollway:typecheck` | pass |
| `rollway:schema-generated` | pass: `src/events` is what weir writes from the schema |
| `rollway:test` | pass: unit tests 53, `binary` 1, `drafts` 1 (16 cases), `settings` 1 (12 cases), `properties` 2, 0 failures |

moon logged warnings that it could not write the shared cache and the outputs archive from sluice's sandbox, and that it had no network to install dependencies. These are warnings about caching. No task failed because of them.

## OpenSpec

- `openspec instructions apply --change a-drive-plans-with-rollways-commands --json`: `state: all_done`. All 14 tasks are done: 1.1, 2.1 to 2.5, 3.1 to 3.3, 4.1, 4.2, 5.1, 5.2 and 6.1.
- `openspec validate a-drive-plans-with-rollways-commands --strict`: `Change 'a-drive-plans-with-rollways-commands' is valid`.

## Requirements and scenarios

Each scenario is proved by a named test, run in `rollway:test` above. The tests of the commands run on weir-resident's kit. Each test was read against its scenario's THEN clause.

### plan-commands

| Scenario | Proof | Holds |
|---|---|---|
| The drive from the variable | `drive::tests::the_drive_from_the_variable` | yes: `ROLLWAY_DRIVE=d1` reaches `d1`, and an empty `--drive` with the variable unset reaches `local` |
| A drive of no drive's form | `drive::tests::a_drive_of_no_drives_form` | yes: `a/b` is refused naming it, with no `DriveId`; `main.rs` resolves the drive before it makes a `DriveStore` |
| The plan as JSON | `commands::plan::tests::the_plan_as_json` | yes: exit 0, empty standard error, one JSON value that names the bolt |
| A proposal that the rules refuse | `commands::propose::tests::a_proposal_that_the_rules_refuse`; `tests/binary.rs` | yes: exit 1, `refused.rule` is `repository-waits`, the words name the waiting proposal, and the log holds one `v1.ProposalMade` |
| Two open bolts and a chore | `commands::plan::tests::two_open_bolts_and_a_chore` | yes: A, then B marked `held`, in the order of the line, not of the ids, each with its units, and the chore under `chores` |

The common ground of the requirements: a refusal is printed as text on standard error, or as `{"refused": {"rule", "words", "offer"}}` on standard output with `--json`, with exit 1 (`commands::tests::a_refusal_printed_as_text`, `a_refusal_printed_as_json`, `a_refusal_in_words`). An answer is printed both ways with exit 0 (`an_answer_printed_both_ways`).

### proposal-commands

| Scenario | Proof | Holds |
|---|---|---|
| A draft across two repositories | `commands::propose::tests::a_draft_across_two_repositories` | yes: one `v1.ProposalMade` covers `boomdrivedev/flume` and `boomdrivedev/rollway`, the bolt is new, its two units are in it, the chore is in no bolt, each is `add`, and the answer names the id and its sheet |
| A unit for an open bolt | `drafts` case `a-unit-for-an-open-bolt` | yes: the snapshot names bolt `aaaa…` with `new: false` and its goal from the plan, and the unit is `add` in it |
| A wait by name | `drafts` case `a-wait-by-name` | yes: `unit-b` waits for `unit-a`'s new id, and `unit-c` waits for the queued unit `cccc…` |
| A place and a point | `commands::propose::tests::a_place_and_a_point` | yes: `place` is the id given, and `point` is 3 after three events |
| A bolt that names nothing | `commands::propose::tests::a_bolt_that_names_nothing` | yes: the words name `unit key-settings`, `the-drive-page` and the repository, and the log is empty |
| Each kind of refusal | `drafts::each_case_answers_as_its_snapshot`, 16 cases | yes: a draft that is not JSON, a field that a draft does not hold, a field that it lacks, no repository, two bolts or two units of one name, a bolt or a wait that names nothing and a place of another form each have a case. Further cases cover a name held by a unit in work, a name that is not kebab-case and points off the scale. The cases that resolve are a new bolt, an open bolt, a chore and a wait by name |
| A proposal answered and one that waits | `commands::proposals::tests::a_proposal_answered_and_one_that_waits` | yes: the list gives the waiting one alone, with its repositories, its counts and why it is due. `--all` gives both, the approved one marked `approved` |
| A prefix of two proposals | `commands::show::tests::a_prefix_of_two_proposals` | yes: refused naming the prefix and both ids. A prefix of one names that proposal, and a prefix of none is refused naming it |
| The sheet of a proposal across two repositories | `commands::show::tests::the_sheet_of_a_proposal_across_two_repositories` | yes: a section for each repository, the bolt marked `new` with both units, `waits for rollways-commands`, and the chore under `chores` |
| A unit moved by a change | `commands::show::tests::a_unit_moved_by_a_change` | yes: the unit stands under `bolt-b` marked `>` (`does: move`), with `moved from: bolt-a` |

The sheet draws from `Standing::proposed` of `rollway-rules`, which `proposing::tests::proposed_gives_a_unit_moved_to_a_new_bolt_there`, `proposed_leaves_out_a_change_past_the_one_read` and `proposed_gives_none_for_an_unknown_id` prove (task 1.1).

### member-answers

| Scenario | Proof | Holds |
|---|---|---|
| A yes | `commands::answer::tests::a_yes` | yes: one `v1.ProposalAnswered`, `approved`, `changes: 0`, notes `Yes.`, the bolt open and its two units queued, one signature made, and the member told on standard error |
| A proposal sent back | `commands::answer::tests::a_proposal_sent_back` | yes: `sent-back`, `units: []`, and the plan as it stood |
| A yes after a change | `commands::answer::tests::a_yes_after_a_change` | yes: `changes: 1`, both units named, each with its claim by version, and the changed points in the plan |
| An answer to an answered proposal | `commands::answer::tests::an_answer_to_an_answered_proposal` | yes: `proposal-not-waiting`, no key asked, no signature, and the log as it was |
| The bytes that are signed | `commands::answer::tests::the_bytes_that_are_signed`; `sign::tests::the_bytes_that_an_answer_signs` | yes: the signature is in the namespace `rollway` and verifies by the key over `serde_json_canonicalizer`'s JSON of the arguments without `signature` |
| The key and its passphrase program from the settings | `commands::answer::tests::the_key_and_its_passphrase_program_from_the_settings`; `sign::tests::the_command_of_ssh_keygens_signer` | yes: the key `/h/.ssh/id_ecdsa_sk` with `/bin/askpass` is asked, and `ssh-keygen`'s command carries `SSH_ASKPASS=/bin/askpass` and `SSH_ASKPASS_REQUIRE=force` |
| No key | `commands::answer::tests::no_key` | yes: the words name `--key` and `/h/.config/rollway/config.toml`, and nothing is written |
| Each kind of refusal of the settings | `settings::each_case_answers_as_its_snapshot`, 12 cases | yes: a key with and without its passphrase program, no file, no `key`, and one case for each refusal |
| A key that is no security key | `commands::answer::tests::a_key_that_is_no_security_key`; `tests/binary.rs` | yes: refused naming `ssh-ed25519` before any signature is made, and nothing is written. The built binary refuses it with exit 1, and the proposal still waits |
| A signature with no user-presence flag | `commands::answer::tests::a_signature_with_no_user_presence_flag` | yes: refused with "does not show its member present", and nothing is written |
| Each kind of refusal of a signature | `sign::tests::each_case_answers_as_its_snapshot`, 9 cases | yes: one that verifies, and refusals for `ssh-ed25519`, `ecdsa-sha2-nistp256`, a signature that does not read, another namespace, SHA-256, another key, other bytes and no user-presence flag |
| An answer that verifies | `commands::show::tests::an_answer_that_verifies` | yes: `approved`, the changes read, the notes, the key's fingerprint and `the signature verifies` |
| An answer that does not verify | `commands::show::tests::an_answer_that_does_not_verify` | yes: `dropped`, the fingerprint, `verifies: false`, and why: "its signature does not verify" |

`answer.rs` opens the store once to read, shuts it, and runs the signer with no store open. It then writes through `DriveStore::write`, which judges the act again at the head. This meets "Rollway SHALL hold no store while the key waits for its touch".

## Outside the change

Boom holds the four decisions of the design, proposed and waiting for the person's accept: `rollway-takes-its-drive-from-drive-rollway-drive-or-local`, `an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name`, `a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key` and `rollway-keeps-the-members-key-in-its-own-settings`. The tasks name one more piece of work, a crate of signatures that Boom and Rollway both call. That work is Boom's to change. None of these hold back this archive.
