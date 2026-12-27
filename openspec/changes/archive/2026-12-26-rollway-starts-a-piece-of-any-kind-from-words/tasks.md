# Tasks

Run one `sluice exec` at a time. A test that is red on a busy computer runs
once more alone. A check that runs no test does not pass its task: read the
count. Run neither `#check-static` nor `#check-openspec` nor an archive: the
merge queue runs them.

## 1. Start a piece

- [x] 1.1 In `crates/rollway-command/src/commands/propose.rs` and `answer.rs`, take out the two shared makings of design 2: a proposal's two events with the standing that they leave, and the signed arguments of a part's yes over a standing. `rollway propose` and `rollway approve` call them and answer as before. Check: `sluice exec main -- moon run command:test-files -- commands::answer`, then the same with `commands::propose`.
- [x] 1.2 Add `crates/rollway-command/src/commands/start.rs` with the draft of one unit, the name of design 3, the judging before the key, the one line told, the one signature and the one write, by design 1 to 3. Unit tests there, on `SoftKeys`: `a_piece_with_no_bolt`, `a_piece_in_a_bolt_by_name_and_by_id`, `the_same_words_twice`, `one_touch_and_no_sheet`, `a_key_that_does_not_sign`, `a_start_that_cannot_stand` and `a_name_from_words`, a table with words of no ASCII letter and long words. Check: `sluice exec main -- moon run command:test-files -- commands::start`.
- [x] 1.3 Follow the piece once it is written, by design 4, and stop after the write on a drive that syncs. Unit tests there, on the `World` of `follow.rs`: `from_words_to_the_landing`, `a_kind_goes_to_flume_as_typed`, `a_kind_that_flume_refuses`, `a_follow_that_the_person_stops` and `a_drive_with_the_cloud`. Check: `sluice exec main -- moon run command:test-files -- commands::start`.
- [x] 1.4 In a session with a place, propose alone, by design 5, with the sheet and the `rollway approve` of the proposal on its drive. Unit test there: `a_session_with_a_place_only_proposes`, with no key at hand, once with an id and once without. Check: `sluice exec main -- moon run command:test-files -- a_session_with_a_place_only_proposes`.
- [x] 1.5 Add the command `start` to `crates/rollway-command/src/command.rs`, with `--bolt`, `--key` and `--place`, the variables `FLUME_PLACE_ID` and `FLUME_PLACE`, and one JSON value to a line. Add the unit test `start_takes_a_kind_a_repository_and_words`. Check: `sluice exec main -- moon run command:test-files -- start_takes_a_kind_a_repository_and_words`.
- [x] 1.6 Add the test `an_agents_start_only_proposes` to `crates/rollway-command/tests/end_to_end/binary.rs`: the built program with `FLUME_PLACE` set and a stand-in `flume` that keeps its calls exits 0, `rollway proposals` then gives the waiting proposal, and Flume was asked nothing. Take `FLUME_PLACE` out of the environment of that file's other runs. Check: `sluice exec main -- moon run command:test-files -- an_agents_start_only_proposes`.
- [x] 1.7 Give `rollway start` its row and a paragraph in `README.md`, and in `plugins/claude-code/skills/using-rollway/SKILL.md` say that a start is a person's act and that in an agent's session it only proposes. Check: `grep -c 'rollway start' README.md plugins/claude-code/skills/using-rollway/SKILL.md`, which gives 1 or more for each, and `sluice exec main -- moon run claude-code:typecheck`.
- [x] 1.8 Take in the bolt at 89420ea8: in `crates/rollway-command/src/commands/answer.rs`, an answer signs through `Judged` and then ends the place of the planning run whose proposal it answers. Check: `sluice exec main -- moon run command:test-files -- commands::answer`, then the same with `commands::planned` and with `commands::start`, then `sluice exec main -- moon run command:lint`.

## 2. A piece with no bolt

- [x] 2.1 Change the word in `crates/rules/src`, outside `events/`, by design 7: comments and the words of refusals. Update each snapshot that holds those words. Check: `grep -rnwiE 'chores?' crates/rules/src --include='*.rs' --exclude-dir=events` prints nothing, then `sluice exec main -- moon run rules:test-files -- --test rules cases::`.
- [x] 2.2 Change the screens and the JSON of `plan.rs` and `sheet.rs` in `crates/rollway-command/src` to `no bolt` and `no_bolt`, with their tests and the snapshot of the sheet. Check: `sluice exec main -- moon run command:test-files -- commands::plan`, then the same with `commands::show` and with `commands::propose`.
- [x] 2.3 Change the word in the rest of `crates/rollway-command/src`, by design 7: comments, help, refusals, `Placement::Chore` and the test helper `chore`. In a comment or a help text Flume's kind is written `` `chore` ``. Leave `KINDS` in `ask.rs`, and say in its comment that it is the default of an ask alone. Check: ``grep -rnwiE 'chores?' crates/rollway-command/src --include='*.rs' | grep -vE '"chore|chore--|flume/chore|`chore`|chore\('`` prints nothing, then `sluice exec main -- moon run command:test-files -- --test rollway answers::`.
- [x] 2.4 Change the word in `README.md` and in the skill and `.claude-plugin/plugin.json` of `plugins/claude-code`, where it is not Flume's kind, and give the skill the field `no_bolt` where it names the JSON. Check: ``grep -rnwiE 'chores?' README.md plugins/claude-code | grep -vE '"chore"|flume/chore|`chore`'`` prints nothing, then `sluice exec main -- moon run claude-code:typecheck`.
- [x] 2.5 In the Purpose of `openspec/specs/drive-store/spec.md`, which no delta reaches, say "bolts and pieces" in place of "bolts, units and chores". Check: `sluice exec main -- openspec validate drive-store --type spec --strict`.

## 3. Format

- [x] 3.1 Format what the change touched with `cargo fmt -p rollway-command -p rollway-rules`, and lint the crate that gained code. Check: `sluice exec main -- moon run command:lint`.
