# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A command takes its drive from --drive, else ROLLWAY_DRIVE, else local`
- TO: `### Requirement: A command takes the named drive, else its repository's, else the default`

## MODIFIED Requirements

### Requirement: A command takes the named drive, else its repository's, else the default

Each command SHALL read and write the store of the drive that `--drive` names, else that `ROLLWAY_DRIVE` names, each by its id or its name, else the drive that keeps the repository of the folder that the command runs in, else the computer's default drive, an empty value passed over. A drive that is neither a drive's id nor a listed drive's name SHALL refuse the command, naming the drive, before it reads or writes a store.

#### Scenario: The drive from the variable

- **WHEN** a command is given no `--drive`, with `ROLLWAY_DRIVE` set to `d1`, and then with `--drive` empty and `ROLLWAY_DRIVE` unset, in a folder of no repository on a computer whose default drive is `d2`
- **THEN** the first reaches the drive `d1`, and the second the drive `d2`

#### Scenario: A drive of no drive's form

- **WHEN** a command is given `--drive a/b`
- **THEN** it is refused naming `a/b`, and no store is opened

#### Scenario: A folder of a drive's repository

- **WHEN** a command that names no drive runs in a clone of a repository that the drive `d1` keeps, on a computer whose default drive is `d2`
- **THEN** it reaches the drive `d1`

#### Scenario: A repository that no drive keeps

- **WHEN** a command that names no drive runs in a clone of a repository that no listed drive keeps, on a computer whose default drive is `d2`
- **THEN** it reaches the drive `d2`

#### Scenario: A drive by its name

- **WHEN** a command is given `--drive work`, and the one listed drive of that name has the id `d1`
- **THEN** it reaches the drive `d1`

### Requirement: An error names the commands that help on its drive

An error that names a proposal, a bolt, a unit or a part that is not there, that several match, or whose state the rules refuse SHALL give in `next` the command that shows the proposals, the plan or the proposal's sheet, or for the refused start of a unit that waits for planning the one that the unit's line gives. Each entry SHALL be a whole command line with no placeholder, and one of Rollway's SHALL name by its id the drive that `--drive` gave. The text without `--json` SHALL NOT show `next`.

#### Scenario: No such proposal on a named drive

- **WHEN** `rollway --json --drive d1 show ffff` is run, and no proposal's id begins so
- **THEN** `next` is `rollway proposals --all --drive d1` alone

#### Scenario: No such bolt

- **WHEN** a bolt is named that the plan does not hold, with `--json`, no `--drive` and no `ROLLWAY_DRIVE`
- **THEN** `next` is `rollway plan` alone

#### Scenario: A rule about a waiting proposal

- **WHEN** the rules refuse a proposal under `repository-waits`
- **THEN** `next` is `rollway proposals` alone, and the text without `--json` is the text that names the rule and its words, with no command after it

#### Scenario: A drive named by a name of two words

- **WHEN** `rollway --json --drive "My work" show ffff` is run, the drive of that name has the id `d1`, and no proposal's id begins so
- **THEN** `next` is `rollway proposals --all --drive d1` alone

#### Scenario: The start of a unit that waits for planning

- **WHEN** the rules refuse the start of a unit under `unit-waits-for-planning`, with `--json` and no `--drive`
- **THEN** `next` is the whole `rollway ask` of the rules that the unit waits for alone, or `rollway proposals` alone where a proposal waits in the unit's repository

#### Scenario: The start of a unit that waits for planning on a named drive

- **WHEN** the rules refuse the start of a unit under `unit-waits-for-planning` with a `rollway ask` of its own, with `--json --drive d1`
- **THEN** `next` is that `rollway ask` alone, ending in one `--drive d1`, also where a follow prints the refusal of the run that it shows

## ADDED Requirements

### Requirement: A computer's drives are those that its host.toml files list

A command SHALL take its drive from the drives that the computer's own `host.toml` and each account's list: `flume/host.toml` and `flume/accounts/<account id>/host.toml` under `$XDG_CONFIG_HOME`, else under `~/.config`. A drive that none of them lists SHALL refuse the command, naming the drive and each drive that they list, before a store is opened. The same SHALL hold for the drive that a planning run's brief names.

#### Scenario: A drive that no file lists

- **WHEN** a command is given `--drive wrok`, and the files list the drive `d1` named `work` and the drive `d2`
- **THEN** it is refused with an error of kind `not_found` that names `wrok`, `work (d1)` and `d2`, and no store is made

#### Scenario: The drive local on a computer that does not list it

- **WHEN** a command runs with `ROLLWAY_DRIVE` set to `local`, and the files list the drive `d1` alone
- **THEN** it is refused naming `local` and `ROLLWAY_DRIVE`, and no store is opened

#### Scenario: A brief of a drive that no file lists

- **WHEN** a planning run's step is given a brief of the drive `d9`, which no file lists
- **THEN** it is refused naming `d9`, and no store is made

### Requirement: The repository of a folder is the one that its origin names

The repository of a command's folder SHALL be the path of the address of git's remote `origin` there, `<owner>/<name>`, without `.git`, in any case of its letters. A folder of no git repository, with no `origin`, or whose `origin` names no host or has a path of other than two parts, SHALL be of no repository. Where git doesn't run or fails in another way, the command SHALL be refused with git's words, saying to name the drive. A command that names a drive SHALL ask git nothing.

#### Scenario: Three forms of an address

- **WHEN** the `origin` of a folder is `git@github.com:Example/Crew.git`, `https://github.com/example/crew` or `ssh://git@github.com/example/crew.git`, and the drive `d1` keeps `example/crew`
- **THEN** a command that names no drive reaches `d1` in each

#### Scenario: An address that names no repository of a host

- **WHEN** the `origin` of a folder is `/srv/git/example/crew.git` or `https://git.example.org/group/example/crew.git`, the drive `d1` keeps `example/crew`, and the default drive is `d2`
- **THEN** a command that names no drive reaches `d2` in each

#### Scenario: A folder that git will not read

- **WHEN** a command that names no drive runs in a folder where git fails because another user owns it
- **THEN** it is refused with git's words and `--drive`, and no store is opened

### Requirement: A refusal for want of a drive says what to write

Where no file lists the named drive, or no drive is named and no default stands, the refusal SHALL name the computer's own `host.toml` by its path and give the lines to write there, whole and with no placeholder. Once they are written there, the same command SHALL take a drive. Where no file lists a drive and none was named, the lines SHALL list the drive `local`, with the folder's repository where there is one, and make it the default.

#### Scenario: A computer with no list

- **WHEN** a command that names no drive runs in a clone of `example/crew` on a computer with no `host.toml`
- **THEN** the refusal names the path of `flume/host.toml` and gives its format, `default_drive = "local"`, and a drive `local` that keeps `example/crew`

#### Scenario: Drives listed, and no default

- **WHEN** a command that names no drive runs in a folder of no repository, and an account's file lists the drives `d1` and `d2` with no `host.toml` of the computer's own
- **THEN** the refusal names both drives, and gives the file's format and `default_drive = "d1"`, saying that any of them can stand there

#### Scenario: The lines written as the refusal gives them

- **WHEN** the lines of any refusal that gives some are written where it says, and the same command runs again
- **THEN** it takes a drive

### Requirement: A choice of drive that the files leave open is refused

A command that names no drive SHALL be refused where two listed drives keep its repository, and a command that names a drive by a name SHALL be refused where two listed drives have it, each with an error of kind `ambiguous` that names both by their ids. Where a `host.toml` does not read and no file that reads gives the drive, the command SHALL be refused naming that file and why.

#### Scenario: Two drives keep one repository

- **WHEN** a command that names no drive runs in a clone of a repository that the drives `d1` and `d2` both keep
- **THEN** it is refused naming the repository, `d1` and `d2`, and no store is opened

#### Scenario: A file that does not read

- **WHEN** an account's `host.toml` is not TOML, another file lists `d1`, and a command is given `--drive d1` and then `--drive d3`
- **THEN** the first reaches `d1`, and the second is refused naming the file that does not read

### Requirement: A printed command names its drive unless the folder gives it

Each command of Rollway's that a command prints to run next, also inside the words of a refusal, SHALL name the drive by its id with `--drive`, except where the command took its drive from its folder's repository or from the computer's default, which the next command takes too. No drive's id SHALL be an exception. A planning run's step SHALL name the drive of its brief so.

#### Scenario: The drive local by its name

- **WHEN** a command given `--drive local`, or run with `ROLLWAY_DRIVE` set to `local`, prints a command to run next
- **THEN** the printed command ends with `--drive local`

#### Scenario: A drive that the folder gives

- **WHEN** a command that names no drive takes the drive `d1` from its folder's repository, and prints a command to run next
- **THEN** the printed command names no drive

#### Scenario: No proposal waits on a named drive

- **WHEN** `rollway --drive d1 approve` is run, and no proposal waits on `d1`
- **THEN** the refusal says that `rollway ask --drive d1` asks for one

#### Scenario: An answer passed over on a named drive

- **WHEN** a member approves a proposal with `--drive d1`, and a change of the proposal reaches the cloud before the answer does
- **THEN** the refusal says to see how things stand with `rollway show --drive d1`

#### Scenario: An act that cannot be judged on a named drive

- **WHEN** the store of `d1` holds a yes that cannot be judged, and a command that writes is given `--drive d1`, or a planning run's step is given a brief of `d1`
- **THEN** the refusal says that `rollway plan --drive d1` shows the plan meanwhile
