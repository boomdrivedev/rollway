# Design

## Context

See proposal.md, Why. The code at the change's base:

- `schema/v1/` is the cloud's version 1, and `crates/rollway/src/events/`
  is what weir's generator writes from `schema/` (`rollway:schema-generated`).
  `crates/rollway/src/store/mod.rs` gives `SPOKEN = [1]` and names `by` as
  the maker of `v1.BoltHeld` and `v1.BoltReleased` alone. Each event has a
  materializer that judges it with Rollway's rules in the store's order
  (`store/materialize.rs`), and the tables hold what the rules leave
  (`store/tables.rs`).
- `crates/rules`: `Act::from_event` reads the thirteen events of version 1.
  A `Bolt` is open or closed, and held or not. `Rule::ALL` lists 32 rules.
  `generate` makes the act sequences that the property tests run.
- `rollway approve <proposal>` (`commands/answer.rs`) reads the store and
  shuts it, judges the answer, finds the key (`--key`, else the settings),
  refuses a key that is no security key, tells the member what the
  answer takes, signs with `ssh-keygen` through weir-sign, checks the
  signature with weir-sign, and writes `v1.ProposalAnswered`.
- Rollway's settings (`settings.rs`) hold one table, `key`, with `path`
  and `askpass`.
- The published copy: `boomdrivedev/schemas` at
  `746f342eb6280787a40bde870ea908bf1342b129` marks Rollway's versions 1
  and 2 stable. Its `stores/rollway/v1/` is `schema/v1/` byte for byte
  (tree `4d04865a8d18fe63f2abf0e61c7bb9cd4afce503`). Its
  `stores/rollway/v2/` is tree `49c6f806ce702ca447c84268eb0cb6e6df178349`,
  the same tree as boomdrive-cloud's `workers/control-plane/stores/rollway/schema/v2/`
  at `42edf1c72217c1c011c5a24b7425ecf159e495d0`: `BoltApproved`,
  `BoltPolicySet`, `UnitDropped`, `UnitMerged`, `UnitStarted` and
  `shared.schema.json`.
- The cloud's `RollwayStore` takes `v2.BoltPolicySet` (`rollway.plan`) and
  `v2.BoltApproved` (`rollway.answer`) from a host alone, names no maker
  for either, verifies no signature and judges no policy.
- sluice reads approvals through its `Approvals` seam: the member ids
  whose verified approvals of a full commit id the drive's store holds,
  compared exactly with a branch's `approvers`.
- The bolt `a-drive-runs-its-plan-from-rollway`, not landed, changes the
  same files (`store/tables.rs`, `store/materialize.rs`,
  `commands/plan.rs`) for the acts the store passes over. Its spec
  deltas change other requirements than this change's.

## Goals / Non-Goals

**Goals:**

- Rollway records a bolt's policy and each signed approval of one of its
  heads in the gate's words, as the published version 2 defines them.
- The rules judge both against the plan as it stands, on every host, in
  the page and in the cloud alike.
- A member sets a policy, an agent sets one with its place, and an
  approver approves a head, each with one command.

**Non-Goals:**

- Re-checking an approval's signature on a read. The gate that counts an
  approval verifies it against the ledger, and the page writes a
  passkey's `webauthn-sk` signature, which weir-sign at Rollway's pin
  does not read.
- A command that writes `v1.BoltHeld` or `v1.BoltReleased`. None writes
  them now, and the rules keep judging them.

## Decisions

### 1. `schema/v2/` is the published version 2, and the store speaks versions 1 and 2

`schema/v2/` holds the six files of `stores/rollway/v2/` at
`boomdrivedev/schemas` `746f342e`, byte for byte, so its git tree is
`49c6f806ce702ca447c84268eb0cb6e6df178349`. weir's generator, at the
revision that Rollway takes weir at, writes `src/events/` again, now with
`v2.rs`. `SPOKEN` becomes `[1, 2]`, the versions that the published copy
marks stable (`each-tool-offers-only-schema-versions-the-cloud-speaks`).
`MAKERS` does not change: the cloud names no maker for version 2.

Version 2's three unit runs come with it. The rules read each as the same
act as version 1's, and the tables take each as version 1's. Their `seq`
stays in the log, since no reader of Rollway's reads it.

- Not taken: copying only the two bolt events. A version is one folder
  with its own shared definitions, and weir's check reads it whole.
- Not taken: a pin of `boomdrivedev/schemas`.
  `rollways-store-builds-from-a-copy-of-the-clouds-schema-until-production-publishes-it@6a251022cdb3`
  says that Rollway pins the published copy once it holds a version. No
  tool of the family pins it yet, and the form of a pin is a design of its
  own. This change takes the published bytes, so a pin changes no file of
  `schema/`. The departure is named here, and the pin is the plan's work.

### 2. The rules hold a bolt's policy and its approvals

`Act::from_event` reads `v2.BoltPolicySet` as `Act::SetPolicy { bolt,
policy }` and `v2.BoltApproved` as `Act::Approve { bolt, artifact,
approver }`. It reads `v2.UnitStarted`, `v2.UnitMerged` and
`v2.UnitDropped` as `StartUnit`, `MergeUnit` and `DropUnit`. A `Bolt`
gains `policy`, none where no event sets it, and `approvals`, each with
its artifact and approver, in the order taken. A standing written without
them reads as none and empty, and a bolt with none writes as before, so
the table of cases and its snapshots keep their text.

The judge, with three new rules at the end of `Rule::ALL`:

| Act | Taken when | Refused under |
|---|---|---|
| `SetPolicy` | the bolt is open, its policy is not manual, and the act changes it | `bolt-not-open`; `bolt-manual` for any policy of a manual bolt; `policy-unchanged` for `auto` on an auto bolt |
| `Approve` | the bolt is open and its policy is not auto | `bolt-not-open`; `bolt-auto` |

A bolt with no policy takes its branch's
(`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0d07577fe5e1`,
item 1). Rollway does not read a branch's policy, so it takes an
approval of such a bolt. No act sets a manual bolt back to `auto` (item
4). The rules judge no signature and no approver: the gate counts an
approval only where the ledger verifies its signature and its approver
is among the gate's approvers
(`every-approval-is-signed-with-its-approvers-passkey@8ba47b4df9b2`).

This is the decision
`rollways-rules-set-a-bolts-policy-and-take-its-approvals-only-while-it-is-open`,
proposed to Boom.

- Not taken: refusing a second approval of one head by one approver. It
  lets nothing more through, the cloud takes it, and every copy keeps
  the same rows.
- Not taken: taking `manual` on a manual bolt with no word. A hold of a
  held bolt is refused, and a refusal here tells the member that the bolt
  already waits.

### 3. The tables hold who set a policy and each approval

`bolts` gains `policy` (`auto`, `manual` or null), `policy_by` and
`policy_at`. A new table, `bolt_approvals`, holds each approval: its
bolt, its number in the store's order, `artifact`, `approver`, `at` and
`signature`. The standing that the tables give is the rules' standing,
so `the_tables_hold_what_the_rules_leave` covers both
(`rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order`).
The generator of act sequences makes policies and approvals of its
bolts, with ids of its own, so the properties of both crates reach them.

### 4. A command names a bolt by its id, or by an open bolt's name

The bolt is the bolt of the plan whose id is given, else the open bolt
whose name is given. Where open bolts of several repositories share the
name, `--repository <owner/name>` chooses one. A name with no bolt, or a
name of several repositories with no `--repository`, is refused in words
that name each repository, before any key is asked. A bolt's name is its
own only among the open bolts of its repository
(`an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository`).

### 5. `rollway bolt policy` writes a policy with no signature

```console
$ rollway bolt policy flume-store-v5 manual
bolt flume-store-v5 of boomdrivedev/flume: policy manual, set by member-7f3a
$ rollway bolt policy flume-store-v5 manual --place 0af7651916cd43dd8448eb211c80319c
rollway: refused under bolt-manual: bolt flume-store-v5 (8a1f…) is manual, and a manual bolt keeps its policy
```

`bolt` is a group of subcommands, with `policy` its one. `by` is the
place of `--place`, 32 lowercase hexadecimal digits, as `rollway propose
--place` takes it, else the member's id of the settings (6). The command
judges the act at the head of the host's copy and writes one
`v2.BoltPolicySet`, as a proposal is written. It asks no key: `manual`
only adds a wait
(`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0d07577fe5e1`,
item 1).

### 6. `rollway approve --bolt` signs as an answer does

```console
$ rollway approve --bolt flume-store-v5
approves bolt flume-store-v5 of boomdrivedev/flume at 4e1f0a29c0de…, where unit store-v5-tables landed; the key SHA256:… signs it now
bolt flume-store-v5 approved at 4e1f0a2, by member-7f3a, signed by SHA256:…
```

`approve` takes a proposal, or `--bolt` with `--artifact` and
`--repository`; `--notes` goes with a proposal alone. In order, the
command:

1. reads the store and shuts it, names the bolt (4), and finds the
   artifact: `--artifact`, a full commit id of 40 or 64 lowercase
   hexadecimal digits, else the `revision` of the last `UnitMerged`, of
   either version, of a unit of the bolt in the store's log;
2. reads the member's id from the settings (7);
3. judges `Approve` at the head it read;
4. finds the key, checks its type, tells its holder the bolt, its
   repository and the artifact, has it sign the RFC 8785 JSON of the
   event's arguments without `signature`, and checks the signature with
   weir-sign, with no store open meanwhile;
5. writes `v2.BoltApproved`, which the rules judge again at the head.

Steps 4 and 5 are the answer's code, moved into one function that both
commands call. So an approval is made and checked as an answer is
(`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0d07577fe5e1`,
item 2), and takes what the answer takes when the answer changes.

With no `--artifact`, the head is where the bolt's newest unit landed,
which Rollway's own store holds. Rollway reads no branch, so a commit
that lands on the bolt beside its units, such as a merge from main, is
approved with `--artifact`. This is the decision
`rollway-approves-the-head-its-approver-gives-or-where-the-bolts-newest-unit-landed`,
proposed to Boom.

Departures, each named with why:

- `a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key@89192d8a37a0`,
  points 1 and 2, has a host take a passkey's signature and check the
  key against the host's copy of the ledger. Rollway's answer takes
  neither yet: weir-sign at Rollway's pin reads no `webauthn-sk`
  signature, and no host holds a copy of the ledger. The approval shares
  the answer's code, so the change that brings the answer to that claim
  brings the approval with it. The gate does both checks before it lands
  a bolt (`every-approval-is-signed-with-its-approvers-passkey@8ba47b4df9b2`).
- The narrative `every-promotion-passes-one-gate@2ab2bf277c7c` shows
  `rollway approve --bolt` asking the approver to sign on the drive's
  page. On a host the security key signs
  (`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0d07577fe5e1`,
  item 2). A passkey's signature on the page comes with the page's
  change.

- Not taken: reading the bolt's head from the branch with git. Only
  sluice's host fetches (`sluice-host-alone-fetches-and-only-when-an-act-asks`),
  and a local ref can be any age.
- Not taken: asking sluice for the head. sluice answers for one
  working copy of one repository, and Rollway runs outside any.

### 7. Rollway's settings give the member's id

Each approval names its approver by member id, and sluice compares it
exactly with a gate's `approvers`. Rollway's settings give the id beside
the key that signs. A member's id is one across the Accounts that hold
them, so one id serves each drive of the host.

`settings::read` gives the member's id beside the key, and the table of
cases gains a case for a member's id that is empty, one of 201
characters, and one that is a number, each with its snapshot
(`wrong-input-is-one-table-of-cases-for-each-input`).

The setting's key and values are the person's to settle on its draft
documentation, below (`a-settings-names-are-settled-on-its-draft-documentation@0a38fb85ae53`).
The specs name it "the member's id", and the draft and the tasks name
it `member`, so a name that the review settles changes the draft, the
tasks and the settings' cases alone.

This is a new version of `rollway-keeps-the-members-key-in-its-own-settings`,
proposed to Boom. It names no key. The member's id is no key, so Rollway
still keeps no key, as
`a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key@89192d8a37a0`,
point 3, says.

- Not taken: `--approver` on each approval. The member types their id at
  each approval, and a typo lets nothing land.
- Not taken: the member whose key the ledger holds. No host holds a copy
  of the ledger.
- Not taken: the account's `host.toml`. It names the host and the
  account, and no member.

#### Draft documentation: Rollway's settings

The file is `$XDG_CONFIG_HOME/rollway/config.toml`, else
`~/.config/rollway/config.toml`. No command writes it.

```toml
member = "member-7f3a"
key = { path = "~/.ssh/id_ecdsa_sk", askpass = "~/.local/bin/rollway-askpass" }
```

| Key | Value | Default | What it does |
|---|---|---|---|
| `member` | Your member id, 1 to 200 characters, as your Account names you | none | Names you as the approver of each `rollway approve --bolt`, and as the setter of each `rollway bolt policy` with no `--place`. Each of the two is refused while it is unset. |
| `key.path` | Your security key's private key file, absolute or from `~/` | none | Signs each answer and each approval with no `--key`. |
| `key.askpass` | The program that gives the key's passphrase, absolute or from `~/` | none | Runs as `SSH_ASKPASS`, with `SSH_ASKPASS_REQUIRE=force`. |

### 8. The plan gives each bolt's policy and its approved artifact

```console
$ rollway plan
boomdrivedev/flume
  bolt flume-store-v5   open   manual   approved at 4e1f0a2 by member-7f3a, member-91c2
  bolt flume-docs       open   the branch's policy
```

Its JSON gives each bolt `policy`, `"auto"`, `"manual"` or null, and
`approved`, null or `{"artifact": <full id>, "approvers": [{"approver",
"at"}]}`: the artifact of the bolt's newest approval, with each approval
of that artifact in the store's order. A head that an approval names is
the one that lands
(`an-approval-lets-through-only-the-artifact-it-names@65f106971a42`), so
the plan shows the newest.

### 9. The skill teaches a bolt's policy and its approval

`using-rollway` says that an agent sets a bolt's policy with `rollway
bolt policy <bolt> <policy> --place <place id>`, that `manual` only adds
a wait, and that `rollway approve --bolt` is a member's act, signed by
the member's key, which an agent never runs
(`rollways-plugin-teaches-an-agent-to-use-rollway-with-one-skill`).

## Claims

The design rests on
`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0d07577fe5e1`,
`a-stores-gate-records-use-the-gates-words@af2c8eac28d3`,
`every-approval-is-signed-with-its-approvers-passkey@8ba47b4df9b2`,
`an-approval-lets-through-only-the-artifact-it-names@65f106971a42`,
`a-members-signing-passkey-is-registered-in-each-accounts-key-log@b47319455807`
(the newest accepted version; the brief names `167e9329d9f5`, which it
replaced), `every-tools-policy-spells-a-gate-with-require-policy-and-approvers@cbc088199b9d`,
`a-landing-is-never-a-persons-act@8915e4e81ed3`,
`no-gate-lets-an-artifact-through-by-its-name@06df38f3542e`,
`a-released-schema-version-never-changes@8d7857bc2a2e`,
`each-stores-events-have-one-schema-and-one-generator@fdb635162496`,
`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@fb8b3b331320`,
`rollways-rules-judge-each-act-against-the-plan-as-it-stands@482e68584145`,
`rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order@ad3a4a950847`,
`rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun@b8f4430da74a`,
`a-rollway-command-opens-its-store-only-to-read-or-write-it@e272fd0fa0b3`,
`rollway-keeps-the-members-key-in-its-own-settings@c54c8f31fad5`,
`every-tool-takes-a-passkey-and-both-security-key-types@0f4e7be756d1`,
`every-agent-on-a-host-runs-as-its-persons-user@c6c894cece54`,
`names-use-the-domains-terms@2a24f1484f0d`,
`a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` and
`logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`.

`every-tool-takes-a-passkey-and-both-security-key-types@0f4e7be756d1`
has Rollway take a passkey's signature. The approval takes the answer's
two security key types, for the reason that decision 6 gives.

## Risks / Trade-offs

- [The member's id in the settings is not the member's] → The gate
  counts an approval only where the ledger holds its key for the
  approver it names, so the bolt waits.
- [The newest unit's revision is no longer the bolt's head] → The
  approval lets through that commit alone, and sluice waits for an
  approval of the new head. The approver gives `--artifact`, and the
  command tells them where the head came from before the touch.
- [`by` is the host's word] → Any agent on the host can set a bolt
  `manual` in the member's name. `manual` only adds a wait, and no act
  sets it back.
- [The bolt `a-drive-runs-its-plan-from-rollway` changes the same
  files] → The two touch different requirements. The later of the two
  to reach the bolt's branch takes the other in, and gives
  `passed_over` the bolt that a policy or an approval names.
- [A host on an older Rollway pulls a version 2 event] → Its store
  speaks version 1 alone. The set carries one release of Rollway to
  each host of a drive.

## Migration Plan

Nothing moves. No log holds a version 2 event of Rollway's, since no
build writes one. The cloud already takes both events from a host.
Rolling back leaves any version 2 event in the log, which an older build
does not speak.

## Size

About 1,100 changed lines beside the generated Rust and the copied
schema: about 250 in the rules and their cases, 200 in the store, 450 in
the two commands and the shared signing, 100 in the settings, the plan
and the skill, and the rest in tests.
