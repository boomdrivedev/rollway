# Verify: rollway-takes-the-named-drive-else-its-repositorys

Verified on `change/rollway-takes-the-named-drive-else-its-repositorys` at `29d96205`, 2026-12-30. The gate passes, and the choice of a drive holds. The change is not archived: two demands were carried by no task.

## Found work

### 1. A refusal's words print a command of Rollway's with no drive

The change's own requirement "A printed command names its drive unless the folder gives it" says that each command that a command prints to run next names the drive by its id. Task 3.1 lists the functions and callers that name it. These texts hold a command as fixed words, pass through none of those functions, and no task names them:

| Place | Words |
|---|---|
| `crates/rollway-command/src/commands/mod.rs:593`, `one_waiting` | "no proposal waits: `rollway ask` asks for one" |
| `crates/rollway-command/src/store/drive_store.rs:335`, `has_counted` | "See how things stand with `rollway show`, and then run the command again" |
| `crates/rollway-command/src/not_judged.rs:52`, `refusal` | "`rollway plan` shows the plan meanwhile" |

The first was seen with the program built at this head, on a scratch computer that lists `d1` and `d2`, with `d2` the default, in a folder of no repository:

```console
$ rollway --drive d1 --json approve
{
  "error": {
    "kind": "not_found",
    "message": "no proposal waits: `rollway ask` asks for one",
    "next": [
      "rollway proposals --all --drive d1"
    ]
  }
}
```

`next` names `d1`, and the message beside it does not. A person who runs `rollway ask` as printed reaches `d2`. The other two were read in the code and not run.

The words are older than this change. Without `--drive` they reached `local` before, and they now reach the drive of the folder or the default, which is the fault that the proposal names. The last two are made in the store's code, which holds the drive but not whether the command named it. How they learn that, or whether they stop printing a command, is for the design to say.

`commands/answer.rs:533`, "the next `rollway run` asks again", tells what a later run does and asks nobody to run it. It is not counted here.

### 2. A second copy of the reading of an address, whose rule the change says that it keeps

`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: where two tools' code must answer one question alike, one tool owns the answer, and the other calls it or takes it whole at a named revision. `repository_of` in `crates/rollway-command/src/drive.rs` reads a repository from an address of git's as headwater does, in a copy of Rollway's own. The design says so under its risks, and says that Weir would own it "once it offers one".

The proposal lists that rule among those that the work keeps. It names no departure, and no piece of work holds the move to one owner. The change needs either the owner's code, or the departure named with why and the work that ends it.

## The gate

`sluice exec bolt/units-come-back-builds-return` ran once, with no command after it, and exited 0: "passed: 13 tasks", "recorded 13 results under their keys for 29d9620".

| Project | Tasks that passed |
|---|---|
| `command` | `format`, `lint` |
| `rollway` | `lint` |
| `rules` | `format`, `lint` |
| `brief` | `format`, `lint` |
| `claude-code` | `format`, `lint`, `typecheck` |
| `nix` | `typecheck` |
| `root` | `format`, `openspec` |

The gate runs no test, and none was run here. Below, "test" names a test that was read against its scenario. That it passes rests on the ticked tasks of the apply stage.

## OpenSpec

- `openspec instructions apply --change rollway-takes-the-named-drive-else-its-repositorys --json`: `state` is `all_done`, 13 of 13 tasks.
- `openspec validate rollway-takes-the-named-drive-else-its-repositorys --strict`: "Change 'rollway-takes-the-named-drive-else-its-repositorys' is valid".
- The greps of tasks 2.1, 3.1, 4.1 and 4.2 give what the tasks say.

## Requirements and scenarios

The cases are those of `crates/rollway-command/tests/drives/`, each with its snapshot.

| Requirement | Scenario | Proof | Met |
|---|---|---|---|
| The named drive, else its repository's, else the default | The drive from the variable | cases `the-variable-before-the-repository`, `empty-values-passed-over` | yes |
| | A drive of no drive's form | case `a-drive-of-no-drives-form` | yes |
| | A folder of a drive's repository | `a_command_takes_the_drive_of_its_folder` | yes |
| | A repository that no drive keeps | case `a-repository-that-no-drive-keeps` | yes |
| | A drive by its name | case `a-drive-by-its-name` | yes |
| An error names the commands that help | No such proposal on a named drive | run at this head: `rollway proposals --all --drive d1` alone | yes |
| | No such bolt; a rule about a waiting proposal | `commands::tests` | yes |
| | A drive named by a name of two words | the code: `printed_on` takes the id of the taken drive. No test uses such a name | yes |
| The drives that the files list | A drive that no file lists | case `an-unlisted-drive-beside-listed-ones` | yes |
| | The drive `local` where it is not listed | case `an-unlisted-drive-beside-listed-ones-by-the-variable` | yes |
| | A brief of a drive that no file lists | `a_brief_of_a_drive_that_no_file_lists` | yes |
| The repository that `origin` names | Three forms of an address | `an_address_in_each_form` | yes |
| | A folder that git will not read | `a_git_that_fails` | yes |
| What to write | A computer with no list | case `no-list-and-nothing-named-in-a-repository` | yes |
| | Drives listed, and no default | case `listed-drives-with-no-default-and-no-own-file` | yes |
| | The lines written as given | `the_lines_to_write_give_a_drive` | yes |
| A choice that the files leave open | Two drives keep one repository | case `a-repository-of-two-drives` | yes |
| | A file that does not read | the two cases `…-beside-a-file-that-does-not-read` | yes |
| A printed command names its drive | The drive `local` by its name | `a_printed_command_names_a_named_drive` | no: the three texts of found work 1 name none |
| | A drive that the folder gives | the same test | yes |

## The rules

- `rollway-takes-the-named-drive-else-its-repositorys-else-the-default@40ab3e82399a` and `a-tool-takes-the-named-drive-else-its-repositorys-else-the-default@cd4a7477c082`: kept. The four sources stand in order, and an unlisted drive is refused before a store is made.
- `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`: kept. `take` calls Weir's `read_host_drives` and `take_drive`, and picks no drive itself.
- `a-hosts-attachment-lies-in-flumes-configuration-folder@cdb7ec246e1f`: departed from. The files are read in Flume's folder. The proposal, the design and the comment on `host_folder` name the departure and why, and the brief asks for it.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: broken for the reading of an address, found work 2.
- `a-planning-launch-reads-the-drive-only-through-its-brief@ddf8c56736be`: kept. `of_brief` reads neither the variable nor git.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: kept by the table of cases.
- `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`: kept. Each run of the program in a test has a scratch home.
- The brief's asks: no person, computer or private repository is named in what the change adds.

## Artifacts

The brief names no artifact that shows what the work builds, so none was opened.
