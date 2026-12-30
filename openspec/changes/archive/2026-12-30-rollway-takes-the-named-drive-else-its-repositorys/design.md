# Design

## Context

See proposal.md for why. What stands today, all in `crates/rollway-command/src`:

- `drive.rs`: `drive(named, variable)` gives `--drive`, else `ROLLWAY_DRIVE`, else `LOCAL`. `command.rs` calls it in `run`, before any store is made. `local()` and `LOCAL` are used by tests, by `boom.rs` and by `commands/ask.rs`.
- `store/open.rs`: `accounts_folder` forms `flume/accounts/` under `XDG_CONFIG_HOME`, else `~/.config`. Its comment names the departure from `a-hosts-attachment-lies-in-flumes-configuration-folder`.
- `weir-attach`, a dependency already, at the revision that `Cargo.toml` names: `read_host_drives(folder) -> Result<HostDrives, AttachmentError>` reads `<folder>/host.toml` and `<folder>/accounts/*/host.toml`. `HostDrives::take_drive(&DriveAsk { named, variable, repository }) -> Result<TakenDrive, DriveError>` takes the drive. `TakenDrive.from` is `Named`, `Variable`, `Repository` or `Default`. `TakenDrive.kept` is `None` where the tool named an id that no file lists: Weir takes such an id as given, and Rollway's rule refuses it.
- `commands/mod.rs`: `next_command(host, command)` and `command_on(drive, command)` name the drive unless it is `local`. `last_value` does the same for a follow's error. `printed_on(outcome, json, drive)` names what `--drive` gave, as it was typed. `draft.rs` and `commands/bolts.rs` (`drops`) call `command_on` with a drive's id.
- `background.rs` starts a run and the giving of a head as `rollway --drive <id> ...`, so each takes its drive as a named one.
- `commands/planning.rs`: `briefed` makes the store of the drive that the brief names through `Planning::stores`.

## Goals / Non-Goals

**Goals:** Weir alone decides which drive; one place in Rollway asks it; a refusal that a person can act on without a manual.

**Non-Goals:**

- The files do not move to Weir's folder. Flume moves them, and Rollway follows then.
- Rollway writes no `host.toml`. Every write of one goes through Weir (`a-hosts-attachment-lies-in-flumes-configuration-folder@cdb7ec246e1f`), and a person writes theirs by hand.
- On the drive `local`, Rollway still names no drive to `boom`, in `boom.rs`, `commands/ask.rs` and `crates/rules/src/brief.rs`. Boom does not yet take its drive by this rule, and its own default can have another name. `openspec/specs/planning-asks`, `proposal-commands` and `unit-runs` hold that behavior, and none of them changes.
- Which account a store syncs through (`Accounts::naming`) does not change: it picks an account for a drive, not a drive.

## Decisions

**1. `drive.rs` holds one call that asks Weir, and nothing in it picks a drive** (`every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`, `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).

```rust
/// The drive that a command takes, and which of the four gave it.
pub struct Taken { pub drive: DriveId, pub from: DriveFrom }

pub fn take(
    folder: &Path,                 // flume's configuration folder
    named: Option<&str>,
    variable: Option<&str>,
    repository: impl FnOnce() -> Result<Option<String>, Refused>,
) -> Result<Taken, Refused>
```

It passes over an empty `named` or `variable`, calls `repository` only where neither names a drive, reads the list with `read_host_drives`, and calls `take_drive`. It refuses a `TakenDrive` whose `kept` is `None`. It takes its folder and the reading of the repository from its caller, so a test runs it on a scratch folder (`each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`, `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`). `drive()` goes. `LOCAL` and `local()` stay, for Boom's options, for the lines of decision 5 and for tests.

Not taken: the fallback to `local` where no file is there, which headwater keeps for the drive that it asks timber about. Rollway's rule refuses an unlisted drive.

**2. The folder is flume's, from one function.** `store/open.rs` gets `host_folder(xdg_config_home, home)`, which gives `flume/`, and `accounts_folder` is its `accounts/`. The comment on the departure moves there. Weir's `HostFolder` is not used, since it forms `weir/`. With neither variable set, the command is refused as `failed`, naming both.

**3. The repository is read from git, once, only where no drive is named.** `drive.rs` gets `repository(run: &dyn Run) -> Result<Option<String>, Refused>`. It runs `git remote get-url origin` in the current folder with `LC_ALL=C`, through the child call of `Programs`, within `TRY_FOR`, as `boom.rs` runs `boom`.

| git | gives |
|---|---|
| exit 0 | `<owner>/<name>`, or none where the address names no repository of a host |
| exit 2, no such remote | none |
| exit 128 with `not a git repository` | none |
| anything else, no start or no end in time | refused as `failed`: git's words, and to name the drive with `--drive` |

The last row matters: a folder that another user owns fails so, and the default drive in its place would take acts meant for the repository's drive.

The address is read by flume's code (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). flume owns that reading: its `of_origin` gives a clone's address `<owner>/<name>`, by which flume records a place's repository and the host's configuration names one. `crates/rollway-command/src/address.rs` is a copy of it, taken whole from `crates/flume-core/src/address.rs` of `boomdrivedev/flume` at `d99298fa78246e08059862ba26811357af8c24e3`: `SCHEMES`, `of_origin`, `scp_like`, `without_port` and `is_segment`, no line changed, with flume's two tests of them. The file's first comment names the owner, the path and that revision, and says that a change of the reading is made in flume and taken here whole again. flume's `recorded` stays out: it answers what flume's stores hold, which Rollway never asks. `drive.rs` calls `address::of_origin` and reads no address itself.

So a path on the computer, a `file://` URL, and a path of one part or of three or more give no repository. None of them can be the `<owner>/<name>` that a `host.toml` lists. Weir compares names in any case and by a repository's earlier names (`a-repository-keeps-its-drive-through-a-move-on-github@8b5e01f8422a`), so Rollway changes no letter.

Not taken: a dependency on the crate `flume-core`, which is flume's whole engine and brings a second revision of Weir's crates into the build; and headwater's reading, which lowercases the address and takes the last two parts of any path, a folder's too.

**4. Each refusal has the kind that `plan-commands` already defines.**

| Weir gives | kind | words |
|---|---|---|
| `kept: None` | `not_found` | Rollway's, decision 5, with an empty `next` |
| `NotADrive` | `invalid_input` | Weir's, then the listed drives |
| `OneNameTwoDrives`, `TwoDrivesKeep` | `ambiguous` | Weir's, with an empty `next` |
| `NoDefault` | `failed` | Rollway's, decision 5 |
| `DefaultNotKept` | `failed` | Weir's, then the listed drives and the lines of decision 5 |
| `Unread`, or a list that does not read | `failed` | Weir's |

Weir names no flag and no variable. So where `from` is `Variable`, the words also name `ROLLWAY_DRIVE`. A listed drive is written `<name> (<id>)`, or its id alone, as millpond writes it. The words name nothing of a file but drives, repositories and paths (`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`).

**5. What to write is lines that work as they stand.** Weir's own words for `NoDefault` ask for a `default_drive` alone, which Weir then refuses where no file lists that drive. So Rollway gives whole lines, from one function that the test calls too. `own` is `HostDrives::own`, and `own_read` says whether it is there.

| Case | Lines |
|---|---|
| no file lists a drive | `format`, `default_drive = "<id>"`, and `[[drives]]` with `id`, and `repositories` where the folder's repository was read and is of Weir's form |
| drives are listed, the named one is not | `format`, and `[[drives]]` with `id` |
| drives are listed, no default | `format`, and `default_drive` with the first listed id, saying that any of them can stand there |
| the default is a drive that no file lists | `[[drives]]` with the default's id |

`<id>` is the named drive, else `local`. `default_drive` is left out where the file names one already, since TOML takes a key once. `format = "weir-host-drives/1"`, Weir's `OWN_FORMAT`, is given only where the file is not there. Where it is there, the words say that `default_drive` goes above the first table and `[[drives]]` at the end, since the file can hold the computer's name and a tool's own keys. An example, on a computer with no list:

```text
no drive was named, and no host.toml of this computer lists one. Write /home/member/.config/flume/host.toml:

format = "weir-host-drives/1"
default_drive = "local"

[[drives]]
id = "local"
repositories = ["example/crew"]
```

`local` is the id to offer because it is the drive that Rollway and the family's other tools took until now, so a plan that a person has already lies there, and a drive keeps its id for life (`a-drive-keeps-the-id-it-was-made-with-for-life@1e0c9793abe5`). No command of the family makes a drive yet. Not taken: to look in Rollway's data folder for stores and offer their ids, which would make a second list of drives.

**6. A printed command names the drive unless the folder gave it.** `Taken::named` gives the taken drive where `from` is `Named` or `Variable`, else none. The drive's store holds that value, and it alone: `DriveStore::of_host` takes the `Taken`, so no store of the program is made without it, a builder `naming(Option<DriveId>)` beside `by_ledger` sets it for a test, and `DriveStore::named()` gives it. `Host` has no field for it, so the commands and the store can't differ. `next_command`, `command_on`, `last_value`, `drops` and the draft's refusal take that value and never compare an id with `local`. `command_on` leaves a command that names a drive already as it is: a follow prints the refusal of the run that it shows, whose `next` the run's last value gave with its drive. `printed_on` gets the same value, so an error's `next` holds the id and not the typed name, which can hold a space. So `run` in `command.rs` hands the taken drive back beside its outcome, and none where the drive was refused. A person in a repository's folder reads `rollway approve`; an agent whose place sets `ROLLWAY_DRIVE` reads `rollway approve --drive <id>`, which runs in any folder. A run in the background is started with `--drive`, so what it writes names the drive.

Three refusals hold a command inside their words, and each forms it with `command_on` too:

| Words | Made in | Takes the value from |
|---|---|---|
| no proposal waits: `rollway ask` asks for one | `one_waiting`, `commands/mod.rs` | its callers in `answer.rs` and `show.rs`, as an argument |
| See how things stand with `rollway show` | `has_counted`, `store/drive_store.rs` | the store that writes, as an argument |
| `rollway plan` shows the plan meanwhile | `refusal`, `not_judged.rs` | `Reading`, which holds it beside its drive |

The words stay as they are but for the option, so `--drive d1` gives "See how things stand with `rollway show --drive d1`". The spec `member-answers` asks for `rollway show` there, so the store can't leave its command out. The store holds the value because its refusals are plain text by the time that a command gets them, and nothing may search a text for a command to change. "The next `rollway run` asks again", in `answer.rs`, tells what a later run does and asks nobody to run it, so it stays.

Not taken: to name the drive always, which puts a long id in each line that a person reads.

**7. A planning run's step refuses an unlisted drive too.** `Planning::stores` gives a `Result<DriveStore, Refused>`. In `command.rs` it asks `drive::of_brief`, which calls `take` with the brief's drive as the named one and gives the `Taken`. So the step's store holds the drive as a named one, and a command in its refusals names it (decision 6). The drive still comes from the brief alone (`a-planning-launch-reads-the-drive-only-through-its-brief@ddf8c56736be`): neither `ROLLWAY_DRIVE` nor git is read. The brief names an id, so where Weir gives another drive by that name, the step is refused.

**8. Tests** (`logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`). The choice and its refusals are one table of cases (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`), and git's answers are unit tests on a stand-in for `Run`. One test runs the program, for what only a process has: its folder, its variables and a real git. The tests that run the program today name no drive, or `local` or `d1`, on a computer with no list. Each gets a list in its scratch folder.

## Risks / Trade-offs

- [A computer that uses `local` with no list is refused at its first command with this version] → The refusal gives the lines, and the plan stays in its store. The brief asks for exactly this.
- [An approval starts a run and a giving of the head, each of which reads the list again, and the file can change in between] → Each is refused in its own record, and the next run takes up the work, as after any start that fails.
- [A read of git before each command that names no drive] → One short local call; an agent's place names its drive and pays nothing.
- [flume changes its reading, and the copy stays at its revision] → The copy names the revision and passes flume's cases of it, as the rule allows, and a later change takes the file whole again.
- [headwater, sluice, timber, boom and millpond each read an address in code of their own] → Rollway adds no reading to theirs. Which of them take flume's is for their own work.
