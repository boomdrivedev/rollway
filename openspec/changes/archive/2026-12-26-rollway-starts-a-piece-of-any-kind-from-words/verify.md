# Verification

Verified at b10317e7, against `bolt/rollway-starts-any-piece-from-words` at 89420ea8.

**Outcome: the checks pass and the work meets each requirement.**

## The gate

`sluice exec bolt/rollway-starts-any-piece-from-words`, run once with no command after it: exit 0, `passed: 11 tasks (4 replayed)`, `recorded 7 results under their keys for b10317e`. Sluice itself ran `command:lint` again inside that run, since it held no recorded result for it, and it passed. The gate holds the static layer and the specs. It runs no test. The three archives were left out, since they run only on GitHub's runners.

## OpenSpec

- `openspec instructions apply --change rollway-starts-a-piece-of-any-kind-from-words --json`: `all_done`, 14 of 14 tasks done.
- `openspec validate rollway-starts-a-piece-of-any-kind-from-words --strict`: the change is valid.

## The requirements

Each was read against the code and the tests named here, and is met. The tests were read and not run in this stage.

| Spec | Requirement | Code | Tests |
|---|---|---|---|
| piece-starts | One command starts a piece from words | `start`, `open_bolt` and `name_of` in `start.rs` | `a_piece_with_no_bolt`, `a_piece_in_a_bolt_by_name_and_by_id`, `the_same_words_twice`, `a_name_from_words` |
| piece-starts | A start passes the kind on as it was typed | `start`, which reads no list of kinds | `a_kind_goes_to_flume_as_typed`, `a_kind_that_flume_refuses` |
| piece-starts | One touch of the key is the whole yes | `Judged` in `answer.rs`, `made` in `propose.rs`, and one `write_all` after the signature | `one_touch_and_no_sheet`, `a_key_that_does_not_sign`, each of which reads the store while the key signs |
| piece-starts | A start that cannot stand is refused before the key is asked | `start`, which judges before it asks for a signer | `a_start_that_cannot_stand`, `a_closed_bolt_by_its_id` |
| piece-starts | A signed piece starts at once and is followed | `start`, then `follow`; `main` in `command.rs` prints one object to a line | `from_words_to_the_landing`, `a_follow_that_the_person_stops`, `a_drive_with_the_cloud` |
| piece-starts | In a session with a place a start only proposes | `Session::of` and `proposed` in `start.rs` | `a_session_with_a_place_only_proposes`, `whose_session_it_is`, `an_agents_start_only_proposes` |
| plan-commands | The plan's pieces with no bolt, and their owner | `with_no_bolt` in `plan.rs`, field `no_bolt` | `two_open_bolts_and_a_piece_with_no_bolt` |
| proposal-commands | The draft, the sheet and a moved unit | `draft.rs`, `sheet.rs`, field `no_bolt` | the tests of `propose.rs` and `show.rs`, with the sheet's snapshot |
| unit-runs | The order and the base of a launch | `turns.rs`, `due.rs` and `base` in `records.rs` | `two_bolts_and_a_piece_with_no_bolt`, `the_launch_of_a_piece_with_no_bolt`, `a_start_with_no_bolt_holds_flumes_base` |
| drive-store, plan-rules, proposal-rules | The word alone; no behavior changes | comments and words of refusals | none of their own |

The three searches of tasks 2.1, 2.3 and 2.4 for the word chore print nothing. No reader of the old JSON name `chores` is left in `crates`, `plugins`, `nix` or the README.

## The bolt's merge

`answer` in `answer.rs` signs through `Judged`, writes, and then ends the place of the planning run whose proposal is answered, as the bolt's requirement "An answered proposal's planning run waits on nobody" asks. No requirement that this change modifies was altered by the bolt since the change was cut.

## The design

The code follows decisions 1 to 7. The store is read and shut before the key is asked, and no event changes. The seven claims that the design cites were read in Boom, and each is accepted.

## What was not run, and what is open

- No test ran in this stage. The tasks record the apply stage's runs of them.
- No test holds the line `moved from: no bolt` of a unit moved out of no bolt.
- No command was run against the real flume or a security key.
- Sluice says that the branch would conflict with `main` at 6f2bce2, in the two `Cargo.toml` of the root and of `crates/rollway-command`, `answer.rs`, `plan.rs`, `propose.rs`, `show.rs`, `support.rs`, `sheet.rs`, the sheet's snapshot and `openspec/specs/member-answers/spec.md`. The branch merges into its bolt with no conflict, so this is for the bolt's merge into `main`.
