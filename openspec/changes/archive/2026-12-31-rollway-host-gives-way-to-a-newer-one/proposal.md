# Proposal

## Why

After an update of Rollway, the resident `rollway host` of the older version goes on running your plan until somebody ends it. On a computer where no service starts it, nobody ever does, so approved work stands still after a restart until a person types a command.

## What Changes

- A command of a newer version has an older `rollway host` end, one time, and goes on with the next one. A command of an older version uses the newer resident as it is.
- The older one ends as at a stop. The next one takes the plan up where it stood, and Flume holds one launch of each unit.
- Where no service starts the resident, the first command that changes something starts it, such as your first yes. A read starts none, except in place of an older one that it had end.
- A read that no resident answers says so: that none runs and the next command that changes something starts one, or, beside a service, that the service starts it and none answers now.
- `rollway host --managed` is what the computer's service runs. Such a resident takes the place of one that a command started, unless that one is newer. No command starts one beside a service: it waits for the service's next one where it had the last one end, and else says that none answers.
- A resident that a command started runs under launchd or systemd, outside the window or the agent that woke it, and ends once nothing is due and nobody asked for 10 minutes.
- `rollway host` without `--managed` no longer runs for ever with nothing to do. A service that runs it so has to add the flag.

A yes starts its own run as today. No event, no schema and no rule of the plan changes.

## Capabilities

### New Capabilities

- `resident-reach`: what a command does with the resident that answers it, or with none: when it has one end, starts one, waits for one or goes on by itself, and what it then says.

### Modified Capabilities

- `resident`: it takes an ask to end, knows whether a service keeps it, takes the place of a command's, and ends for being idle where no service keeps it.
- `drive-store`: a command of another build borrows the store only where the resident stays.

## Rules that the work keeps

- `rollway-has-a-resident-rollway-host@809eca224870`: the change builds the rest of its point 1.
- `the-service-manager-starts-each-resident@976f5b94d4e5`: who starts the resident, who gives way to whom, who waits, and what a read says where none answers, as its decision and its consequences say. One departure: with `--json` a read says no line, and `run.resident` is null where the answer has it. Decision 8 of the design says why.
- `an-older-client-never-ends-a-newer-resident@6fc174497d27`: Weir's `reach` decides for the command and Weir's `Run::answer` for the resident, so Rollway compares no versions itself. Each command asks one time.
- `a-resident-that-the-service-manager-runs-belongs-to-the-host@8988bb02fd47`: the service manager starts the resident that a command wakes, with no variable of that command. Where it refuses, the command starts none.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`: a hand-over goes through the resident's one stop, within 12 seconds, and no new wait stands under it.
- `a-resident-writes-why-it-ends@9ad81850ea26`: each new end has Weir's line: the version that takes over, the process that asked, or idle.
- `a-tool-reads-its-version-from-the-package-that-installed-it@aaa7de0c898b`: both ends give the version that the installer wrote, and a build with none ends no resident.
- `a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b`: where no resident comes, the command opens the store by itself, as today.
- `every-copy-of-a-stores-tables-names-the-build-that-filled-them@ccab99c92dd4`: a command of another build still reads none of the resident's tables.
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc` and `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`: a run that a hand-over ends has written its starts first, so the next run asks for the same launch.
- `an-agent-ends-only-the-processes-it-started@0512a79835ee`: no command signals a resident. It asks on the socket.
- `each-process-a-tool-starts-goes-through-weir-residents-child-call@b238a3f99eb0`: `launchctl` and `systemd-run` run through it.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: what a command does next, and whether a resident may rest, are functions of `rollway-rules`.
- `each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`, `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`, `code-behaves-correctly-under-load@7802bfe8bd6c` and `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`: the starter is a seam that a test gives, and no test reaches the computer's own launchd or systemd.
- `a-tools-dependencies-leave-its-license-free@2803a3e46579`: `nix`, which the library now names, is in the lock through Weir, under MIT.

## What this leaves out

One part of `rollway-has-a-resident-rollway-host@809eca224870` stays: its point 7, that a yes starts no process of its own. The unit `a-yes-starts-no-process-of-its-own` of this bolt holds it, as `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks.

## Impact

- `crates/rollway-command`: the resident's start, lock, asks and end; the opening of a store; a new starter; the option `--managed`.
- `crates/rules`: two functions, in the modules `reach` and `rest`.
- `nix`, in `Cargo.lock` already at 0.31.4, becomes a dependency of the library for the user's own home folder.
- `README.md`, `CLAUDE.md` and the skill `using-rollway`.
- The service of a computer has to run `rollway host --managed`. Its definition is in no file of this repository.
