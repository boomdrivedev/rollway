# command-archives Specification

## Purpose
The archives of the `rollway` program that each version carries, one for
each system it runs on: what each holds, how and where it is built, and what
it needs of the machine that runs it.

## Requirements

### Requirement: An archive of rollway for each system

`sh crates/rollway/dist.sh <system>` SHALL build the package
`rollway` with `--release --locked` for the system's target, static
musl for `x86_64-linux` and `aarch64-linux` and `aarch64-apple-darwin`
for `aarch64-darwin`, and pack the one binary `rollway` into
`crates/rollway/dist/rollway-<system>.tar.gz`
(`every-family-tool-has-a-command-line-for-each-system-and-a-site@1c08e84c50cd`).
It SHALL refuse any other system with its usage and exit 2.

#### Scenario: Each system's archive

- **WHEN** `rollway:dist-cases` runs `dist.sh` over the cases `an-x86_64-linux-archive`, `an-aarch64-linux-archive` and `an-aarch64-darwin-archive`, each on a host that `uname` names as that system
- **THEN** each answer holds one cargo command, `cargo zigbuild --release --locked -p rollway --target <target>`, and an archive that holds `rollway` alone, and exits 0

#### Scenario: A system it does not build

- **WHEN** `rollway:dist-cases` runs `dist.sh x86_64-darwin`
- **THEN** its answer is the usage, with no cargo command and no archive, and exits 2

### Requirement: An archive is built on its own system, and a Linux one on a Mac too

`dist.sh` SHALL build the archive for a system on a host of that system, as `uname -s` and `uname -m` name it, and the archive for `x86_64-linux` or `aarch64-linux` on a Mac too, with the same zig and cargo-zigbuild (`the-linux-archives-build-with-zig-from-the-trees-pins@321fa2f62e9e`). On any other host it SHALL fail, naming both systems, before it runs any cargo, and pack nothing.

#### Scenario: A Linux archive on a Mac

- **WHEN** `rollway:dist-cases` runs `dist.sh x86_64-linux` and `dist.sh aarch64-linux` on a host that `uname` names `Darwin arm64`
- **THEN** each answer holds one `cargo zigbuild` command for the system's target and an archive that holds `rollway` alone, and exits 0

#### Scenario: A host of another system

- **WHEN** `rollway:dist-cases` runs `dist.sh x86_64-linux` on a host that `uname` names `Linux aarch64`, and `dist.sh aarch64-darwin` on one it names `Linux x86_64`
- **THEN** each answer names both systems, holds no cargo command and no archive, and exits 1

### Requirement: The archives build with the zig and cargo-zigbuild that .prototools lists

`dist.sh` SHALL build each archive with `cargo zigbuild`, given the zig that `zig env` names, and keep the caches of both tools in the task's target folder. Before it builds, it SHALL fail, running no cargo and packing nothing, unless `.prototools` lists zig and cargo-zigbuild, and the zig and the cargo-zigbuild that `cargo zigbuild` would run, the one in cargo's home before the one on `PATH`, are the listed releases (`the-linux-archives-build-with-zig-from-the-trees-pins@321fa2f62e9e`).

#### Scenario: A tool other than the one listed

- **WHEN** `rollway:dist-cases` runs `dist.sh` over a zig of another release than the one listed, over a cargo-zigbuild in cargo's home of another release, and over a `.prototools` that lists no zig
- **THEN** each answer names what is wrong, holds no cargo command and no archive, and exits 1

### Requirement: Each archive's binary names its tree and needs no library but its system's

`dist.sh` SHALL fail, packing nothing, where the `rollway` it built answers `--version` with a line that does not begin `rollway tree ` and a tree id of 40 hexadecimal digits, where a Linux binary asks for a program interpreter or names a library to load, or shows no header that can be read, or where a macOS binary links a library outside `/usr/lib` and `/System` (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@96349d88f992`).

#### Scenario: A Linux binary that is not static

- **WHEN** `rollway:dist-cases` runs `dist.sh x86_64-linux` over a `rollway` whose `readelf` shows an `INTERP` header, and over one with none that needs `libsqlite3.so.0`
- **THEN** each answer says that `rollway` for `x86_64-linux` is linked dynamically, holds no archive, and exits 1

#### Scenario: A macOS binary that links outside the system

- **WHEN** `rollway:dist-cases` runs `dist.sh aarch64-darwin` over a `rollway` whose `otool` shows a library under `/nix/store` and one under `/opt/homebrew`
- **THEN** its answer names the two libraries, holds no archive, and exits 1

#### Scenario: A binary that names no tree

- **WHEN** `rollway:dist-cases` runs `dist.sh x86_64-linux` over a `rollway` that answers `rollway 0.1.0`, and over one that answers `rollway tree unknown`
- **THEN** each answer names that line, holds no archive, and exits 1

### Requirement: A Mac proves a Linux binary without running it

A Mac runs no Linux binary and has no `readelf`. There `dist.sh` SHALL take the tree from the message that cargo gives of the build script, fail unless the binary holds that tree, and read the binary's headers with `objdump`.

#### Scenario: A Linux binary built on a Mac that does not pass

- **WHEN** `rollway:dist-cases` runs `dist.sh x86_64-linux` on a Mac over a `rollway` that does not hold the tree that cargo gave, over one whose tree is `unknown`, over one whose `objdump` shows an `INTERP` header and a library, and over one whose `objdump` shows no header
- **THEN** each answer says what is wrong, holds no archive, and exits 1

### Requirement: A moon task builds each archive from the component's paths

`rollway:dist-x86_64-linux`, `rollway:dist-aarch64-linux` and `rollway:dist-aarch64-darwin` SHALL each run `dist.sh` for its system, declare `crates/rollway/dist/rollway-<system>.tar.gz` as its one output, and take as inputs the paths of the component `rollway` in `.config/timber.toml` and nothing else, so each landing that makes a version builds that version's archives (`a-bolts-merge-builds-the-same-files-as-a-merge-into-main@5ae057099787`).

#### Scenario: A landing that changes the flake alone

- **WHEN** a landing changes only `flake.lock` and files under `nix/`, which makes a version
- **THEN** the three tasks build the archives again, and the version carries archives that name the landed tree

#### Scenario: A landing of the specs alone

- **WHEN** a landing changes only files under `openspec/`
- **THEN** no version of rollway is made, and the three tasks replay from their cache

### Requirement: The merge gate builds the archives on GitHub's machines

`.config/sluice.toml` SHALL require the three tasks of `main`, once a Sluice that gives moon's plugins their new address runs in GitHub's jobs, and hold them as comments until then, each placed on the pool `forge` alone, on GitHub's runner of its own system. The pool SHALL set its machines up by proto alone, and its checks' job SHALL push each archive's cache entry to timber's store (`a-pool-names-the-setup-of-its-machines@6ba3a963658c`).

#### Scenario: A merge that changes a crate

- **WHEN** a submission to `main` changes a file under `crates/`, and `main` requires the three tasks
- **THEN** GitHub's `ubuntu-24.04`, `ubuntu-24.04-arm` and `macos-15` each build the archive of their system, the other checks run on the hosts, no computer of the team builds one, and the merge lands only where the three pass

### Requirement: A merge into a bolt builds no archive

`.config/sluice.toml` SHALL NOT require the three tasks of a `bolt/*`, since a merge into a bolt waits up to five minutes for them and `main` alone asks for them. This departs from `a-bolts-merge-builds-the-same-files-as-a-merge-into-main@5ae057099787`.

#### Scenario: A merge into a bolt

- **WHEN** a submission to a bolt changes a file under `crates/`
- **THEN** no archive is built, and the merge waits for none
