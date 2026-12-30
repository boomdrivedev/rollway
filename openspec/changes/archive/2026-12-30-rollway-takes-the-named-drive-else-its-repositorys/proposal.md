# Proposal

## Why

A command that names no drive reads the drive `local`, whichever repository it runs in. So a person who keeps several drives names one each time, or reads an empty plan. The accepted rule `rollway-takes-the-named-drive-else-its-repositorys-else-the-default@40ab3e82399a` says that Rollway takes the repository's drive, then the computer's default. Weir decides that already, at the revision that Rollway takes, and Rollway doesn't ask it.

## What Changes

- With no `--drive` and no `ROLLWAY_DRIVE`, a command takes the drive that keeps the repository of the folder that it runs in, else the computer's default drive.
- `--drive` and `ROLLWAY_DRIVE` take a drive's name as well as its id.
- **BREAKING** A drive that no `host.toml` of the computer lists is refused before a store is opened, `local` among them. The refusal says which file to write, and the lines that go in it.
- Each command that Rollway prints to run next names its drive, unless the folder or the default gave it, also where the command stands in the words of a refusal. Today it leaves out `local` alone, which would now reach another drive.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `plan-commands`: which drive a command takes, what it refuses and says to write, and when a printed command names its drive.

## The rules that this work keeps

- `rollway-takes-the-named-drive-else-its-repositorys-else-the-default@40ab3e82399a` and `a-tool-takes-the-named-drive-else-its-repositorys-else-the-default@cd4a7477c082`: the four sources in their order, and the refusal of an unlisted drive.
- `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`: Weir reads the files and takes the drive. Rollway gives it four values and refuses what it gives back as unlisted.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: Weir owns the choice of a drive, and flume the reading of a repository from the address of a clone's `origin`. Rollway calls Weir's code, and takes flume's whole at a revision that the copy names, with flume's own cases. It keeps no rule of its own for either.
- `host-toml-lists-every-drive-the-host-keeps@093c6804d7af`: the list is each account's file and the computer's own.
- `a-drive-is-the-same-with-or-without-the-cloud@e152876ba0ce`: `local` is a drive like any other, listed or refused.

One rule is not yet kept: `a-hosts-attachment-lies-in-flumes-configuration-folder@cdb7ec246e1f` puts the files in Weir's folder. Flume still writes them in its own, so Rollway reads them there until Flume moves them. The brief of this work says so, and the code says so already where it finds the accounts.

## Impact

- `crates/rollway-command`: `drive.rs`, `address.rs`, `command.rs`, the commands that print a command to run next, the drive's store and its refusals, a planning run's store, and the tests that run the program.
- `README.md` and the skill `rollway:using-rollway`.
- No event, table, dependency or crate changes.
- A computer whose `host.toml` files don't list `local` is refused on `local` until its person writes the lines that the refusal gives. Its plan stays where it is.
