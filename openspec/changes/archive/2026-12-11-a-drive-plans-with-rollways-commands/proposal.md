# Proposal

## Why

Rollway keeps each drive's plan in its own store, and its rules judge each act on it, but the command line has no command: no agent can propose a drive's bolts, units and chores, and no member can answer a proposal. Every OpenSpec change comes from a unit of a proposal that the person approved in Rollway, the yes signed by the member's key and recorded there (`every-change-comes-from-an-approved-plan@ec66a7606065`, `a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1`). A crew drive moves into Rollway when an agent proposes its queued units with Rollway's commands and a member approves them (`a-crew-drive-moves-into-rollway-by-hand@6cbea67bf889`).

## What Changes

- `rollway` gains its commands. Each takes its drive from `--drive`, else `ROLLWAY_DRIVE`, else `local`, as boom, timber, millpond and headwater do, and each prints its answer as text, or as JSON with `--json`.
- `rollway propose` reads an agent's draft, JSON that names each new bolt and each new unit or chore by its name, from a file or standard input. Rollway gives each object its id, finds each open bolt and each wait that the draft names by its name, and writes `v1.ProposalMade` with the agent's place, judged by the rules at the head of the host's copy.
- `rollway proposals` lists the proposals that wait, and `rollway show` draws a proposal as one sheet: a section for each repository, with its bolts by name, new or open, and their units and chores, each unit with its points, its claims by version and its waits, and why the proposal is due (`a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@8c94286cab1f`). Code draws the sheet from the proposal as its changes leave it.
- `rollway plan` gives each repository's line of open bolts, with their units, and its chores.
- `rollway approve`, `rollway send-back` and `rollway drop` answer a waiting proposal. The member's security key signs the answer, by `ssh-keygen` in the namespace `rollway`, over the canonical JSON of the event's other arguments. Rollway checks the signature before it writes `v1.ProposalAnswered`. A yes names each unit that it makes or changes, with the claims that the proposal gives it.
- Rollway's own settings, `$XDG_CONFIG_HOME/rollway/config.toml`, name the member's key and the program that gives its passphrase, as Boom's do. `--key` names another.
- `rollway show` checks the signature of a proposal's answer, read from the store's log, and gives the key that signed it.
- `rollway-rules` gives the proposal as its changes leave it, which the sheet draws. No rule changes.

## Capabilities

### New Capabilities

- `plan-commands`: the command line's common ground: the drive that a command names, its answers as text and as JSON, a refusal's form and exit, and the plan as it stands.
- `proposal-commands`: an agent's proposal from a draft, the proposals that wait, the sheet of one proposal, and how a command names a proposal.
- `member-answers`: a member's answer to a waiting proposal, signed by their security key, the settings that name the key, and the check of an answer's signature.

### Modified Capabilities

None. The rules judge as they do, and the store keeps each event as it does.

## Impact

- `crates/rollway`: `src/main.rs` runs the commands. New modules give the drive, the draft and its resolution, the sheet and the plan's view, the settings, the signature and the answer. `src/store/` gains the reads that the commands need. `tests/` gains three tables of cases with their snapshots, and the tests that run the binary.
- `crates/rules`: one public read, the proposal as its changes leave it.
- `Cargo.toml`: clap, ssh-key, serde_json_canonicalizer, toml, uuid and time, and insta for Rollway's tests.
- `crates/rollway/moon.yml`, `biome.json` and `treefmt.nix`: Biome formats the cases, and treefmt leaves Rollway's snapshots out by name.
- Out of scope: a change to a waiting proposal, by a member or an agent; a unit added to an open bolt, a bolt's hold, release, move and close, and a unit's start, merge and drop; the member that a key names, by the key log of the drive's Account; a passkey's signature made on the page; the planning run.
