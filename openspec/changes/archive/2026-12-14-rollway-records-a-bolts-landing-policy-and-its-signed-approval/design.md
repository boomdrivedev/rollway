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
  and `askpass`, and refuse any setting that they do not hold.
- `Host` (`commands/mod.rs`) gives a command what it reads beside its
  arguments: the store, the clock, the source of ids and the signer of
  a key, which `commands/support.rs` gives a unit test.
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
  whose approvals of a full commit id the drive's store holds, each
  verified against the host's copy of the account's ledger, and counts
  those of members on the gate's teams
  (`a-gate-counts-an-approval-only-from-its-teams@57c8d11f9248`).
- No tool of the family keeps a host's copy of the account's ledger
  yet. The account's ledger is the cloud's, in a schema that
  `boomdrivedev/schemas` does not publish yet
  (`timbers-ledger-is-one-object-for-each-account@244e23dbf25e`).
  timber's change `timber-lists-adds-and-revokes-every-key-of-every-principal`,
  in work, keeps a local trust domain's ledger in timber's own store,
  and names its principals by digest. sluice's `Approvals` seam names
  the host's copy, and no reader of it.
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
--place` takes it, else the member whom the host's copy of the ledger
holds the key of Rollway's settings for (7). The command judges the act
at the head of the host's copy of the store and writes one
`v2.BoltPolicySet`, as a proposal is written. No key signs it: `manual`
only adds a wait
(`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0d07577fe5e1`,
item 1). So it takes no `--key`: a key that an option names on an act
that no key signs is a person's word for who they are
(`who-signed-is-read-from-the-key@8f5b7f6df2db`).

### 6. `rollway approve --bolt` signs as an answer does

```console
$ rollway approve --bolt flume-store-v5
approves bolt flume-store-v5 of boomdrivedev/flume at 4e1f0a29c0de…, where unit store-v5-tables landed, as member-7f3a; the key SHA256:… signs it now
bolt flume-store-v5 approved at 4e1f0a2, by member-7f3a, signed by SHA256:…
```

`approve` takes a proposal, or `--bolt` with `--artifact` and
`--repository`; `--notes` goes with a proposal alone. In order, the
command:

1. reads the store and shuts it, names the bolt (4), and finds the
   artifact: `--artifact`, a full commit id of 40 or 64 lowercase
   hexadecimal digits, else the `revision` of the last `UnitMerged`, of
   either version, of a unit of the bolt in the store's log;
2. judges `Approve` at the head it read;
3. finds the key, `--key` else the settings', and checks its type;
4. reads the member whom the host's copy of the ledger holds the key
   for, the approval's `approver` (7);
5. tells the key's holder the bolt, its repository, the artifact and
   the member, has the key sign the RFC 8785 JSON of the event's
   arguments without `signature`, and checks the signature with
   weir-sign, with no store open meanwhile;
6. writes `v2.BoltApproved`, which the rules judge again at the head.

Step 3 is the answer's code, moved into one function, and step 5 the
answer's code, moved into another; the answer calls the two in a row,
and the approval reads the ledger between them. So an approval is made
and checked as an answer is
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
  signature, and no host holds a copy of the ledger. The approval reads
  the ledger for its approver (7), and shares the rest with the answer,
  so the change that brings the answer to that claim brings the
  approval with it. The gate verifies each approval against the ledger
  before it lands a bolt
  (`every-approval-is-signed-with-its-approvers-passkey@8ba47b4df9b2`).
- `rollway-keeps-the-members-key-in-its-own-settings@4396454e2f57`,
  point 5, refuses a command whose key the ledger holds for no member.
  The answer to a proposal names no member, and still reads no ledger:
  while no host holds a copy, a read would refuse every answer on every
  host. Its key's check against the ledger comes with point 2 above.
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

### 7. Rollway reads the member from the key, through the host's copy of the ledger

An approval names its approver by member id, and a policy that no place
sets names its setter by member id
(`a-stores-gate-records-use-the-gates-words@20787b37e249`, point 4).
Rollway reads that member from the key: the member whom the host's copy
of the account's ledger holds the key for
(`rollway-keeps-the-members-key-in-its-own-settings@4396454e2f57`,
points 4 and 5; `who-signed-is-read-from-the-key@8f5b7f6df2db`).
Rollway's settings name the key alone, as they do now, and refuse a
setting that names a person as they refuse any setting they do not
hold. `settings.rs` does not change, and its table of cases gains
`a-member-beside-the-key`, which holds that refusal.

`Host` gains `ledger`, the reader of the host's copy, beside `keys` and
`clock`. Given a key's public half, it answers the member id that the
copy holds the key for, none where the copy holds it for no member, and
fails, saying why, where the host has no copy to read. The approval
reads it for the key that signs, after the key's type check and before
its holder is told anything (6). `rollway bolt policy` with no `--place`
reads it for the key of Rollway's settings, and signs nothing (5).
Where the copy holds the key for no member, the command is refused
naming the key's fingerprint, and no key is asked to sign. Where the
settings name no key and no `--place` is given, `rollway bolt policy` is
refused naming `--place`, the settings' `key` and the settings file.

No tool keeps a host's copy of the account's ledger yet (Context). So
the host's reader, `ledger::host` in `crates/rollway/src/ledger.rs`,
fails with the words "this host holds no copy of its account's ledger",
and on a host an approval, and a policy that no place sets, are refused
with them before any touch. The claim accepts this: a host with no copy
of the ledger signs no approval. An agent sets a policy with its place
meanwhile. The change that gives a host its copy changes that one
function. Each command's unit tests give `ledger` a table of keys and
their members, in `commands/support.rs`, as they give `keys` keys made in
software, and one test runs the host's reader.

```console
$ rollway approve --bolt flume-store-v5
rollway: this host holds no copy of its account's ledger, so it reads no member for the key SHA256:…; no approval is signed
$ rollway bolt policy flume-store-v5 manual
rollway: this host holds no copy of its account's ledger, so it reads no member for the key SHA256:…; give --place to set the policy as a place
```

- Not taken: reading timber's local trust domain's ledger. Its store is
  timber's, and it names each principal by digest, not by member id.
- Not taken: holding `rollway approve --bolt` until a host keeps a copy.
  Every step but the reader is the same either way, and the reader is
  one function.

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
`a-stores-gate-records-use-the-gates-words@20787b37e249` (the newest
accepted version; the brief names `af2c8eac28d3`, which it replaced;
both record an approval with its artifact, its approver, its time and
its signature),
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
`rollway-keeps-the-members-key-in-its-own-settings@4396454e2f57`,
`who-signed-is-read-from-the-key@8f5b7f6df2db`,
`timbers-ledger-is-one-object-for-each-account@244e23dbf25e`,
`a-gate-counts-an-approval-only-from-its-teams@57c8d11f9248`,
`every-tool-takes-a-passkey-and-both-security-key-types@0f4e7be756d1`,
`every-agent-on-a-host-runs-as-its-persons-user@c6c894cece54`,
`names-use-the-domains-terms@2a24f1484f0d`,
`a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` and
`logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`.

`every-tool-takes-a-passkey-and-both-security-key-types@0f4e7be756d1`
has Rollway take a passkey's signature. The approval takes the answer's
two security key types, for the reason that decision 6 gives.

## Risks / Trade-offs

- [No host keeps a copy of the account's ledger yet] → `rollway approve
  --bolt`, and `rollway bolt policy` with no `--place`, are refused on
  every host until one does, as the claim accepts. An agent sets a
  policy with its place meanwhile, and the rules, the store and the plan
  take each approval that the store's log holds.
- [The newest unit's revision is no longer the bolt's head] → The
  approval lets through that commit alone, and sluice waits for an
  approval of the new head. The approver gives `--artifact`, and the
  command tells them where the head came from before the touch.
- [`by` is the host's word] → Any agent on the host that reads the
  member's settings can set a bolt `manual` in the member's name. `manual` only adds a wait, and no act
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

About 1,050 changed lines beside the generated Rust and the copied
schema: about 250 in the rules and their cases, 200 in the store, 450 in
the two commands and the shared signing, 50 in the ledger's reader and
`Host`, 100 in the plan and the skill, and the rest in tests.
