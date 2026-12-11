# Design

## Context

See proposal.md, "Why". The code at the branch's base, and what the family does today:

- `crates/rollway` is a library with an empty `main`. `store::DriveStore` holds a drive's store for one read or one write: `write(&Event)` judges the event's act by the rules at the head of the host's copy and commits it or gives the `Refusal`, and `read()` gives the `Standing` and the rows of `passed_over`. `store::open` names the store, its state folder and the account whose `host.toml` syncs it. The tables keep a proposal's reasons, place, point, notes and signature beside the standing's columns. The events are the generated `events::v1` types, each checked against its version by `Event::input()`.
- `rollway-rules` judges each act and gives `Standing::yes_units(proposal, changes)`, the units that a yes names. Its `View`, the proposal as its changes up to one leave it, is private.
- Version 1's `v1.ProposalAnswered` carries `signature`: an armored SSH signature in the namespace `rollway`, by the member's signing key, over the RFC 8785 canonical JSON of the event's arguments without `signature` (`schema/v1/shared.schema.json`). The cloud's object checks no signature.
- Boom signs a person's act at the machine with `ssh-keygen -Y sign -n boom -f <key>`, the signed part on standard input, and runs the passphrase program of its settings as `SSH_ASKPASS` with `SSH_ASKPASS_REQUIRE=force` (`crates/boom/src/sign.rs`). It registers only a security key, `sk-ssh-ed25519@openssh.com` or `sk-ecdsa-sha2-nistp256@openssh.com`, and checks a signature in its own code with `ssh-key`: the namespace, SHA-512, the key, the signature, and the user-presence flag (`crates/judge/src/sign.rs`; `a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key@29dbbf10f2cc`). Its settings, `$XDG_CONFIG_HOME/boom/config.toml`, name the key and its passphrase program (`boom-keeps-the-persons-key-in-its-own-settings@f39b91a12bda`). Its tests sign in software as a security key does, with the flags that a test chooses (`crates/boom/src/tests/support.rs`).
- boom and timber take their drive from `--drive`, else a variable of their own, else `local` (`boom-takes-its-drive-from-drive-boom-drive-or-local@e388e3fec8b2`, `timber-takes-its-drive-from-drive-timber-drive-or-local@ee0d5ba3f7cf`). millpond and headwater do the same, by decisions that wait in Boom.
- flume gives an agent its place's id, 32 hexadecimal digits, as `store_id` of `flume status <place> --json`.

## Goals / Non-Goals

**Goals:**

- An agent proposes a drive's bolts, units and chores without knowing an id, and reads the plan and its proposals as text or JSON.
- A member reads a proposal as one sheet and answers it, and the member's security key signs the answer with the member present.
- Each answer that Rollway writes carries a signature that a reader checks with OpenSSH alone.
- The commands judge with the same rules as the store's materializers, and refuse before a key is asked where the rules would refuse.

**Non-Goals:**

- A change to a waiting proposal, by a member or an agent. A member who wants another proposal sends it back. The change that gives a member each change on the sheet adds the commands and their signatures.
- A unit added to an open bolt, a bolt's hold, release, move and close, and a unit's start, merge and drop. Each is a later command of its own.
- The member that a key names. The drive's Account keeps each member's keys in its key log (`a-members-signing-passkey-is-registered-in-each-accounts-key-log@05d37c8ca596`), and Rollway reads no Account here. The sheet gives the key's fingerprint, and the drive `local` has no Account.
- A passkey's signature made on the page, in OpenSSH's form `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, and a short-lived key certified by a passkey (`a-member-signs-with-a-short-lived-key-on-their-device@fb540b36b83d`, which binds the cloud). The page's change signs and checks those.
- The planning run, and Rollway's MCP server.

## Decisions

### 1. The commands

`src/main.rs` parses the command line with clap and runs one command. Each command is a function of `src/commands/` that takes what it reads from the host: the drive's `DriveStore`, standard input, the variables, the clock, the source of ids and the key's signer. So a unit test runs each command on weir-resident's kit, with a fixed clock, fixed ids and a signer in software, and starts no process.

```text
rollway [--drive <drive>] [--json] propose [--place <id>] [<draft>]
rollway [--drive <drive>] [--json] proposals [--all]
rollway [--drive <drive>] [--json] show <proposal>
rollway [--drive <drive>] [--json] plan
rollway [--drive <drive>] [--json] approve <proposal> [--notes <words>] [--key <path>]
rollway [--drive <drive>] [--json] send-back <proposal> [--notes <words>] [--key <path>]
rollway [--drive <drive>] [--json] drop <proposal> [--notes <words>] [--key <path>]
```

A command prints its answer on standard output and exits 0. A refusal writes nothing, prints why on standard error, or `{"refused": {"rule", "words", "offer"}}` on standard output with `--json`, and exits 1. A refusal by the rules gives the `Refusal` whole: its rule, its words and each change that it offers. clap refuses an argument that it cannot read, and exits 2.

Not taken:
- One `rollway answer <proposal> <approved|sent-back|dropped>`. Three verbs read as the sheet's three buttons, and none of them is typed as a value.
- An MCP server for agents. An agent runs commands with `--json`, as it runs flume's and boom's (`agents-read-work-through-the-tools@9eae7b9d5b05`).

### 2. The drive

A command takes its drive from `--drive`, else `ROLLWAY_DRIVE`, else `local`, each empty value passed over. weir-resident's `DriveId` refuses a drive of no drive's form, naming it, before a store is opened. This is the form that boom and timber take, and that millpond and headwater propose. This change proposes it to Boom as `rollway-takes-its-drive-from-drive-rollway-drive-or-local`.

Not taken: `BOOM_DRIVE`. Each tool names its own variable, so a person or a launcher names one tool's drive apart from another's.

### 3. The draft, and the ids that Rollway gives

An agent writes a draft, which names each object by its name, and never an id:

```json
{
  "reasons": [{ "why": "asked", "link": "the move of the drive from crew" }],
  "bolts": [
    {
      "repository": "boomdrivedev/rollway",
      "name": "a-drive-plans-in-rollway",
      "goal": "A drive plans with Rollway's commands."
    }
  ],
  "units": [
    {
      "repository": "boomdrivedev/rollway",
      "bolt": "a-drive-plans-in-rollway",
      "name": "rollways-commands",
      "kind": "change",
      "words": "An agent proposes, and a member answers.",
      "points": 5,
      "claims": ["a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1"]
    },
    {
      "repository": "boomdrivedev/flume",
      "bolt": null,
      "name": "move-to-the-next-parser",
      "kind": "chore",
      "words": "",
      "points": 1,
      "waits": []
    }
  ]
}
```

`reasons`, a unit's `claims` and a unit's `waits` may be left out, and are then empty. Each other field is needed, and a field that a draft does not hold is refused. `src/draft.rs` resolves a draft against the standing at the head, the count of the store's log, the place, the clock and a source of ids, into the arguments of `v1.ProposalMade`:

- Each new bolt and unit takes an id of 32 lowercase hexadecimal digits from 16 random bytes, by `getrandom` (`schema/v1/shared.schema.json`, `id`).
- A unit's `bolt` names a bolt of the draft in its repository, else an open bolt of the plan in its repository, which the proposal then names with `new: false` and the plan's goal. `null` makes a chore.
- A wait names a unit of the draft in its repository, else a queued or started unit of the plan in its repository. A name of the draft comes first, as the rules refuse a draft's name that a unit in work holds (`an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository@86d4bc4b8f77`, which waits in Boom).
- Each unit is added. `repositories` is each repository of the draft's bolts and units, in the order of their names.
- `place` is `--place`, else null. `point` is how many events the store's log holds at the read. `at` is the clock's moment in RFC 3339 in UTC.

The draft refuses what it cannot resolve: text that is not JSON, a field that it does not hold or lacks, no repository, two bolts or two units of one repository with one name, a bolt or a wait that names nothing, and a place that is not 32 lowercase hexadecimal digits. Then `Event::input()` refuses what the schema refuses, such as a name that is not kebab case or a claim with no version, with weir's words. Then the rules judge the act. Each stage says why in words, and nothing is written.

This change proposes the draft to Boom as `an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name`.

Not taken:
- The agent writes the event's arguments with their ids. It would make each id, read each open bolt's and queued unit's id from the plan, and bind every agent to the event's form.
- A command for each bolt and each unit, staged into a proposal. A proposal is made whole and judged whole, and each later edit is its own call (`each-edit-is-its-own-call@ec064514e5a9`).

### 4. A command reads once and writes once, and holds no store while a key waits

A command reads the drive's store at the head and shuts it: the standing, the count of its log, and the columns and events that it shows. It then resolves, asks, signs and tells with no store open. A command that writes then writes one event through `DriveStore::write`, which opens the store again and judges the act at the new head (`a-rollway-command-opens-its-store-only-to-read-or-write-it`, which waits in Boom). So a member's touch of the key holds no other command, and an act that another host's event made stale is refused at the write as at the read.

`DriveStore` gains one read beside `read()`: a function given the open store, which reads the standing, the count of the store's log, the rows of the proposals' own columns that a sheet shows, and the arguments of an event from the store's log. Each command's read is that function.

### 5. The sheet is drawn by code from the proposal as its changes leave it

`rollway-rules` gives `Standing::proposed(proposal, changes)`: the bolts and units of a proposal as its changes up to `changes` leave them, from its private `View`, beside `yes_units`. `src/sheet.rs` draws the sheet from it and from the plan, as the narrative draws it (`a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@8c94286cab1f`, and the invariant that code computes what a proposal's change shows, at version `ca70ce69652d`):

```text
proposal 3f9c1e0b7a2d4c58a1e6f0b2c4d6e8f0   waiting   2 repositories
made by place d2cc1b95c40d350c9809f8713c480b18, after 41 events
due: asked, the move of the drive from crew

boomdrivedev/rollway
  bolt a-drive-plans-in-rollway   new
    + rollways-commands   change   5 pts   a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1
    + signed-answers      change   3 pts   waits for rollways-commands
    > key-settings        change   2 pts   moved from: the-drive-page
boomdrivedev/flume
  chores
    + move-to-the-next-parser   chore   1 pt

changes: none
```

`+` marks a unit that the proposal adds, `~` one that it changes, `>` one that it moves, with the bolt that the plan holds it in, and `-` one that it drops. Each claim is given by name and version, which `boom show` opens. The JSON of the sheet holds the same, each object with its id. `rollway plan` draws each repository's line from the plan alone, in the same form.

### 6. The answer

`approve`, `send-back` and `drop` share one function, `src/commands/answer.rs`:

1. It reads the store, and names the proposal by its id or by a prefix that names one proposal.
2. It makes the answer's act: the proposal, the answer, `changes` the proposal's last change, and for a yes `Standing::yes_units` at that change. It judges the act against the standing, and stops at a refusal before any key is asked.
3. It finds the key (decision 8), reads `<key>.pub`, and refuses a key of another type than the two security key types, naming its type.
4. It tells the member on standard error the sheet and what the answer takes, as Boom does before the touch, and makes the arguments without `signature`: `proposal`, `answer`, `changes`, `units`, `notes` and `at`. It gives their RFC 8785 JSON, by `serde_json_canonicalizer`, to the signer.
5. It checks the signature (decision 7), adds it, and writes `v1.ProposalAnswered`.

The answer reads the changes up to the last that the member was told, so a change that arrives after the read is no part of the yes, which makes all that it reads or none (the invariant of a yes that makes all or nothing, at version `b284f98bc693`).

### 7. The signature, as Boom makes and checks a person's

`src/sign.rs` follows Boom's `sign.rs` in the namespace `rollway`:

- The signer is a seam with one method, sign these bytes. Its program is the member's `ssh-keygen`, run as `ssh-keygen -Y sign -n rollway -f <key>` with the bytes on standard input and the signature on standard output. The key's prompt reaches the member on standard error. A test's signer signs in software, as a security key does, with the flags that the test chooses.
- The check takes the signature, the bytes and the public key. It refuses a key of another type, a signature that does not read, one in another namespace, one hashed with another hash than SHA-512, one by another key, one that does not verify, and one whose user-presence flag is unset. It uses `ssh-key` at Boom's version, and reads no file and runs no program.

A reader of the store checks an answer the same way. `rollway show` reads the `v1.ProposalAnswered` whose signature the proposal's row holds from the store's log, and checks the signature over the canonical JSON of its other arguments, by the key that the signature carries. It gives the key's SHA-256 fingerprint, and says that it verifies or why it does not.

Boom owns this design of a person's signature at the machine, and Rollway follows it with its own namespace. One crate that both tools call, with the namespace given, is a change of Boom's, and this change names it in its tasks' follow-up. This change proposes the decision to Boom as `a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key`.

Not taken:
- Any key that `ssh-keygen` signs with. A plain key file signs with no one present, and the yes binds later work.
- A passkey through the page from a terminal. The page's change makes it, and the command line's signature is checked by OpenSSH alone.
- Taking `boom-judge` as a dependency. Its check is fixed to the namespace `boom`, and it takes Boom's tables and schema with it.

### 8. Rollway's settings name the member's key

`src/settings.rs` reads `$XDG_CONFIG_HOME/rollway/config.toml`, else `~/.config/rollway/config.toml`, in Boom's form:

```toml
key = { path = "~/.ssh/id_ecdsa_sk", askpass = "~/.local/bin/rollway-askpass" }
```

Each path is absolute or starts with `~/`, read as `HOME`. No file, or no `key`, names no key. A file that does not read as TOML, a table or field that the file does not hold, and a path of another form are refused, naming the file and the setting. `--key <path>` names a key with no passphrase program, and is taken before the settings. No command writes the file. Rollway never reads the passphrase: `ssh-keygen` runs `askpass` as `SSH_ASKPASS`, with `SSH_ASKPASS_REQUIRE=force`.

This change proposes the decision to Boom as `rollway-keeps-the-members-key-in-its-own-settings`.

Not taken: reading Boom's settings. One tool would read another's file, and a change to Boom's settings would change Rollway's command line. A host's own settings hold their own key the same way, each tool its own file (`what-is-the-hosts-is-set-in-the-hosts-own-settings@51bcf1bcc3e8`).

### 9. The tests

By `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`, each command's logic is proved by unit tests that start no process, and three tests run the binary.

- Three tables of cases, one for each input that a command reads beside its arguments (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`), each case's answer compared with insta as a snapshot:
  - `crates/rollway/tests/drafts/*.json`, read by `tests/drafts.rs`: a standing, the count of the log, a place, and a draft, as JSON or as text. The answer is the arguments of `v1.ProposalMade` with ids from a counter and a fixed moment, or the refusal's words.
  - `crates/rollway/tests/settings/*.json`, read by `tests/settings.rs`: `HOME`, `XDG_CONFIG_HOME` and the file's text, or none. The answer is the key and its passphrase program, or the refusal's words.
  - The unit tests of `src/sign.rs`: a table in Rust, since each case's key is made at random when the test runs (`no-credential-in-the-repository@a349a974ad13`). The answer is `verified`, or the refusal's words, which name no key.
- The signer in software is `src/sign.rs`'s, for the crate's unit tests alone. The commands' unit tests, in `src/commands/`, run each command on weir-resident's kit with it.
- `tests/binary.rs` runs the built `rollway` with a scratch `HOME`, `XDG_STATE_HOME` and `XDG_CONFIG_HOME`: a draft proposed on standard input, then read with `show` and `proposals`; a proposal that the rules refuse, with `--json`; and an approve whose `--key` names an `ssh-ed25519` key made in the test.

Biome formats the cases' JSON, as it formats the rules' cases: `biome.json` and `treefmt.nix` take `crates/rollway/tests/drafts/` and `crates/rollway/tests/settings/`, and `rollway:format` runs `biome format` on them. treefmt leaves `crates/rollway/tests/snapshots/*.snap` and `crates/rollway/src/snapshots/*.snap` out by name, as insta writes them.

### 10. The dependencies

The workspace's `Cargo.toml` adds, at Boom's versions where Boom takes them: clap `4.6.8` with `derive`; ssh-key `0.6.7` with `ed25519` and `p256`; serde_json_canonicalizer `=0.4.1`; toml `1`; time `0.3` with `formatting`; getrandom `0.3`. `crates/rollway` takes them, and insta, ed25519-dalek and p256 for its tests' signer in software, each at the version that ssh-key takes so that one build holds one copy.

## Risks / Trade-offs

- [The sheet names a key, and no member] → The Account's key log names the member in a later change. The sheet gives the fingerprint, which a member compares with their own key's.
- [An agent that runs `rollway approve` reaches the member's key from the settings] → The key asks for its touch, the answer is told before the touch, and Rollway refuses a signature with no user-presence flag. Boom has the same trade-off.
- [A key's touch can take a while, and the plan can move meanwhile] → No store is held during the touch, and the write judges the act again at the new head.
- [A draft's names resolve against the host's copy at the read, which can be stale on an attached host] → The write judges the act again. A stale bolt or wait is refused by the rules there, and the agent proposes again.
- [Two tools hold one design of a person's signature] → Rollway's follows Boom's in its own namespace, and the follow-up moves both into one crate that each calls.
