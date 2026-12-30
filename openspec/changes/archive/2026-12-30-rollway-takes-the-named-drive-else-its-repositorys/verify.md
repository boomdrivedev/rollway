# Verify: rollway-takes-the-named-drive-else-its-repositorys

Verified on `change/rollway-takes-the-named-drive-else-its-repositorys` at `23eaf594`, 2026-12-30, with the base taken in. The gate passes, each requirement and scenario is met, and no demand is left without a task. The change is archived with this report.

## The gate

`sluice exec bolt/units-come-back-builds-return` ran once, with no command after it, and exited 0: "passed: 13 tasks", "recorded 13 results under their keys for 23eaf59". Among them is `root:openspec`: "1 open, each valid under openspec validate --strict and archiving to specs that pass it".

The gate runs no test, and this stage ran none. Below, "test" and "case" name a test that was read against its scenario. That it passes rests on the ticked tasks of the apply stage. "Run" means that the program, built at this head, was run by hand on a scratch computer.

## OpenSpec

- `openspec instructions apply --change rollway-takes-the-named-drive-else-its-repositorys --json`: `state` is `all_done`, 20 of 20 tasks.
- `openspec validate rollway-takes-the-named-drive-else-its-repositorys --strict`: "Change 'rollway-takes-the-named-drive-else-its-repositorys' is valid".
- The greps of tasks 2.1, 3.1, 4.1, 4.2, 5.2, 5.3 and 5.5 give what the tasks say.

## Requirements and scenarios

The cases are those of `crates/rollway-command/tests/drives/`, each with its snapshot.

| Requirement | Scenario | Proof | Met |
|---|---|---|---|
| The named drive, else its repository's, else the default | The drive from the variable | cases `the-variable-before-the-repository`, `empty-values-passed-over` | yes |
| | A drive of no drive's form | case `a-drive-of-no-drives-form`; run | yes |
| | A folder of a drive's repository | test `a_command_takes_the_drive_of_its_folder`; run | yes |
| | A repository that no drive keeps | case `a-repository-that-no-drive-keeps` | yes |
| | A drive by its name | case `a-drive-by-its-name` | yes |
| An error names the commands that help | No such proposal on a named drive | test `the_commands_that_help_name_the_drive` | yes |
| | No such bolt; a rule about a waiting proposal | `commands::tests` | yes |
| | The start of a unit that waits for planning | test `a_refusals_own_command_names_the_drive_once`, with no drive named, holds that `next` is the `rollway ask` alone; which of the two commands `next` holds is the base's behavior, which this change leaves as it is | yes |
| | The same on a named drive | the same test: one `--drive d1`, also once read again from a run's last value | yes |
| | A drive named by a name of two words | run: `--drive "My work"` gives `rollway proposals --all --drive d1` alone. No test uses such a name | yes |
| The drives that the files list | A drive that no file lists | case `an-unlisted-drive-beside-listed-ones`; run | yes |
| | The drive `local` where it is not listed | case `an-unlisted-drive-beside-listed-ones-by-the-variable`; run | yes |
| | A brief of a drive that no file lists | test `a_brief_of_a_drive_that_no_file_lists` | yes |
| The repository that `origin` names | Three forms of an address | test `an_address_in_each_form` | yes |
| | An address that names no repository of a host | the same test; run with the address of three parts, which made the store of `d2` | yes |
| | A folder that git will not read | test `a_git_that_fails` | yes |
| What to write | A computer with no list | case `no-list-and-nothing-named-in-a-repository`; run | yes |
| | Drives listed, and no default | case `listed-drives-with-no-default-and-no-own-file` | yes |
| | The lines written as given | test `the_lines_to_write_give_a_drive` | yes |
| A choice that the files leave open | Two drives keep one repository | case `a-repository-of-two-drives` | yes |
| | A file that does not read | the two cases `…-beside-a-file-that-does-not-read` | yes |
| A printed command names its drive | The drive `local` by its name | test `a_printed_command_names_a_named_drive` | yes |
| | A drive that the folder gives | the same test; run in a clone that `d1` keeps: `rollway ask` and `rollway proposals --all` with no option | yes |
| | No proposal waits on a named drive | test `no_proposal_waits_on_a_named_drive`; run by `--drive` and by `ROLLWAY_DRIVE` | yes |
| | An answer passed over on a named drive | test `an_answer_that_another_event_came_before` | yes |
| | An act that cannot be judged on a named drive | tests `the_words_of_the_acts`, `a_store_with_a_yes_that_nothing_judges`; a step's store takes its drive from `drive::of_brief` as a named one | yes |

Each other command of Rollway's that the code prints was followed to `next_command` or `command_on`. The brief of a launch, in `crates/rules/src/brief.rs`, names its drive always, as `unit-runs` asks.

## The rules

- `rollway-takes-the-named-drive-else-its-repositorys-else-the-default@40ab3e82399a` and `a-tool-takes-the-named-drive-else-its-repositorys-else-the-default@cd4a7477c082`: kept. The four sources stand in order, an empty value is passed over, and an unlisted drive is refused before a store is made.
- `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`: kept. `take` calls Weir's `read_host_drives` and `take_drive`, and picks no drive itself.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: kept. `address.rs` was compared with flume's file at `d99298fa78246e08059862ba26811357af8c24e3`: it differs in the first comment, in `recorded` with its test, and in the tests' `use`, as the design says. It names its owner, path and revision, and holds flume's cases.
- `a-hosts-attachment-lies-in-flumes-configuration-folder@cdb7ec246e1f`: departed from. The files are read in Flume's folder. The proposal, the design and the comment on `host_folder` name the departure and why, and the approved brief sets it: "The list stays in Flume's folder until Flume moves it to Weir's". Rollway follows once Flume has moved them.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: kept by a person's agreement. The part left out is that move. No unit of the plan holds it, and the member's approved proposal `01a2c4c4caa8d6854d6ff1d77287aacc` holds the words that leave the list in Flume's folder. The departure was there before this change.
- `a-planning-launch-reads-the-drive-only-through-its-brief@ddf8c56736be`: kept. `of_brief` reads neither the variable nor git.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: kept by the table of cases.
- `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`: kept. Each run of the program in a test has a scratch home with a list of its own.
- The brief's asks: what the change adds names no person, computer or private repository.

No demand of a rule or of the brief was found that no task carried.

## Artifacts

The brief names no artifact that shows what the work builds, so none was opened.
