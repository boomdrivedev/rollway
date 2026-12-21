## Context

Rollway takes seven weir crates, `weir-resident`, `weir-attach`, `weir-sign`, `weir-instance`, `weir-bounded`, `weir-schema` and `weir-kinds`, at weir's main 86909aa4, and LiveStore's crates at afterthought's livestore-contrib fc59ceea. Weir's main has landed 25 times since. Its head, 2ff550efc6d0582cc4f3f97157f6a1ed9b80500d, is tagged v0.1.1, and it is the first revision that holds `weir-drive-id`. Its workspace still names LiveStore at fc59ceea.

A build of Rollway against 2ff550ef, made in a scratch copy, fails where weir changed these:

| weir file | what changed | where Rollway breaks |
|---|---|---|
| `weir-resident/src/store.rs` | `Opening::new` takes the tool's `Folders` (data and state) and its `Build`, and a `SchemaBuilder` that weir finishes with the build table | `store/open.rs`, `store/tables.rs`, `tests/properties.rs`, `store/materialize.rs` |
| `weir-resident/src/store.rs` | `LOCAL` and `DriveId::is_local` are gone; `DriveId` is `weir-drive-id`'s | `store/open.rs`, `drive.rs`, `store/tables.rs`, `tests/properties.rs` |
| `weir-attach/src/attachment.rs` | a drive's table holds `stores`, and `Attachment::syncs` answers whether a store syncs through the file | `store/open.rs` and its tests |
| `weir-sign/src/check.rs` | `verify` answers a `Touch`, and takes a plain `ssh-ed25519` key's signature | `sign.rs` |

`weir-sign`'s `check_key_type` now takes a plain key too, which compiles and changes Rollway's behaviour unless Rollway checks the `Touch` it answers. `weir-schema`, `weir-instance`, `weir-bounded` and `weir-kinds` compile unchanged.

With each call mended as simply as it compiles, the scratch copy's tests fail only where weir changed behaviour: the signature's table of cases and the refusal of a plain key, in a unit test and in `tests/binary.rs`, and the drive `local`'s backend. The committed events are what weir's generator writes at 2ff550ef, the plugin reads the package of `rollway/plan` through `weir-kinds`, and the property tests of the store hold.

The claims that bind each weir file that Rollway calls:

- `weir-resident`'s `Opening`: `a-tool-opens-its-store-for-a-drive-through-weir-resident@816b9eb228c1`, `a-history-that-only-its-host-holds-lives-in-the-data-folder@f145316728bf`, `a-host-with-no-account-keeps-each-of-its-drives-on-the-host@dbd8356c7faa`, `a-store-of-a-drive-is-named-by-its-store-and-its-drive@9431a33ca0f5`, `a-drive-is-the-same-with-or-without-the-cloud@e152876ba0ce`, `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@af7d6c0dd600`.
- The build table on each store: `a-copy-names-its-build-by-the-default-of-an-empty-build-table@b6f5af0b5944`, `every-copy-of-a-stores-tables-names-the-build-that-filled-them@ccab99c92dd4`, `a-stores-build-is-a-digest-of-the-code-that-fills-its-tables@ea34c670557c`, `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@ba6c7cf445c1`.
- `weir-sign`'s `verify`: `weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@68734275cc7c`, `every-tool-takes-a-passkey-and-both-security-key-types@0f4e7be756d1`, and Rollway's own `a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key@89192d8a37a0`.
- `weir-attach`'s list of a drive's stores: `a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`, `a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it@378d63b8627e`. The version that gave a drive with no `stores` every store, `a-drive-that-gives-no-stores-holds-every-store@eefb06e8a205`, was rejected: a drive with no `stores` holds none.
- `weir-schema`: `each-stores-events-have-one-schema-and-one-generator@2a5befe0d29a`, `a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant@53fa238b6479`, `a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`.
- The pin itself: `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`, `a-tools-flake-takes-each-git-dependency-from-its-lock@e142dc6f1169`, and `rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run@85f44d8e9adb`, whose crate checks a drive's id through `weir-drive-id`.

## Goals / Non-Goals

**Goals:**

- One revision of weir for every weir crate, with Rollway's behaviour kept except where an accepted claim that weir now builds changes it: the store's folder, its sync on a drive's list of stores, the drive `local`'s sync, and the build that its tables name.
- The flake fetches each git crate at the new revision by its tree's hash.

**Non-Goals:**

- The drive that a command reaches. Rollway keeps `--drive`, else `ROLLWAY_DRIVE`, else `local` (the `plan-commands` spec). This departs, as Rollway's code already does, from `rollway-takes-the-named-drive-else-its-repositorys-else-the-default@40ab3e82399a`, `a-tool-takes-the-named-drive-else-its-repositorys-else-the-default@cd4a7477c082` and `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`. Taking weir-attach's `DriveAsk` changes the drive that each command reaches, and refuses a command on a host whose own `host.toml` names no default drive. That is a change of Rollway's behaviour, which this change keeps, and work of its own.
- The accounts folder. Rollway keeps reading `$XDG_CONFIG_HOME/flume/accounts/`, where flume writes each `host.toml`. This departs from `a-hosts-attachment-lies-in-flumes-configuration-folder@cdb7ec246e1f`, which puts the files under `weir/accounts/` and has weir-attach form the folder. At 2ff550ef weir-attach forms no folder (`drives.rs`: "weir names no folder of a host's: the caller gives it"), so no weir call gives Rollway that folder yet.
- A move of a store from the state folder to the data folder. weir moves no store's folder, and a store that an earlier weir made in the state folder opens there.
- `weir-drive-id` as a dependency of Rollway's own. `DriveId` reaches Rollway through `weir-resident`, as before. The planning brief's crate takes `weir-drive-id` when it is built.
- Any change to `crates/rules`, to the commands' words, or to the schema in `schema/v1/`.

## Decisions

### 1. Every weir crate at 2ff550ef, LiveStore at fc59ceea

`Cargo.toml` names `rev = "2ff550efc6d0582cc4f3f97157f6a1ed9b80500d"` for each of the seven weir crates, and `cargo update` of those seven alone writes `Cargo.lock`. The lock gains `weir-drive-id` and `weir-branch`, which weir's crates take, and `uuid` and `sha1_smol`, which `weir-drive-id` takes. LiveStore's crates stay at fc59ceea, the source and revision that weir's workspace names at 2ff550ef (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`), so one build holds one copy of each.

2ff550ef is the newest revision of weir's main, and the first that holds `weir-drive-id`, which `rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run` needs. The other tools pin older revisions: flume 4c0aac17 (weir v0.1.0), and boom, sluice, timber, headwater, millpond and Boomdrive older still. None holds `weir-drive-id`, so no revision is both theirs and one that holds it.

- Not taken: 4c0aac17, flume's. It holds no `weir-drive-id`.
- Not taken: a revision per crate. Cargo takes two revisions of one git source as two crates, and `weir-resident`'s `DriveId` would not be the one `weir-attach` reads.

### 2. The flake's hashes move with the lock

`nix/packages/git-crates.nix` moves each `weir-*-0.0.0` entry's `rev` to 2ff550ef and its `hash` to the hash of weir's tree there, and gains `weir-branch-0.0.0` and `weir-drive-id-0.0.0`, in the same commit as `Cargo.lock` (`a-tools-flake-takes-each-git-dependency-from-its-lock`). Every weir crate shares one tree, so one hash serves every entry. `nix:typecheck` holds each entry to the lock and each hash to the tree that the devenv shell fetched, and its failure names the command that gives the hash, `nix hash path <tree>`. The LiveStore entries stay.

### 3. The opening gives both folders and Rollway's build

`store::open` gives weir `Folders { data, state }` and Rollway's `Build`, and `materialize::schema()` gives LiveStore's `SchemaBuilder` unbuilt, so that weir adds the table `build` and builds the schema.

- **The data folder** is `$XDG_DATA_HOME/rollway`, else `~/.local/share/rollway`, the layout that `a-history-that-only-its-host-holds-lives-in-the-data-folder` draws for each tool, `~/.local/share/<tool>/stores/<tool>_<drive>/`. That claim binds flume, sluice, timber and weir. `a-tool-opens-its-store-for-a-drive-through-weir-resident@816b9eb228c1` binds the whole system: a tool gives weir both folders, and weir opens a store in the folder that holds it, the data folder first, and makes a new store with no backend in the data folder and a new synced one in the state folder. `DriveStore` takes both folders, and refuses a command whose data folder or state folder neither `XDG_*_HOME` nor `HOME` names, saying which.
  - Not taken: the state folder given as both. It departs from the whole-system claim and keeps a drive's only copy where a clean-up clears it.
- **The build** is `Build::new(env!("ROLLWAY_REVISION"), env!("ROLLWAY_BUILD"))`, the two parts of the words that `rollway --version` prints after `rollway`, which `build.rs` gives (`a-stores-build-is-a-digest-of-the-code-that-fills-its-tables`: for a host tool, its root tree and its build). `store::open` takes the build from its caller, so a test opens one store with two builds. `DriveStore` gives `open::build()`.

### 4. A store syncs where a drive's stores list `rollway`

`Accounts::naming` keeps its order, the accounts' folders by name, and takes the first whose `host.toml` reads and, by weir-attach's `Attachment::syncs("rollway", <drive>)`, names the drive and lists `rollway` among its stores (`a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`). weir-resident asks the same `syncs` of the file that it is given, and gives no backend where it is false, so Rollway's choice of file must ask it too: a file chosen for naming the drive alone would open the store with no backend where another account's file lists `rollway`. Two accounts never hold one drive (`a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it`), so the order decides nothing on a real host.

- Not taken: `weir_attach::read_host_drives` over flume's configuration folder. It reads `flume/host.toml` as the host's own file, and gives each drive under its first account alone.

### 5. The drive `local` has no rule of its own

weir no longer names `local`, and gives every drive's store its backend by one rule (`a-drive-is-the-same-with-or-without-the-cloud`; `a-rule-two-tools-apply-has-one-owner`). Rollway names `local` itself, in `drive.rs`, as the drive that a command reaches where it names none, and drops its check that `local` never syncs. The store of `local` syncs where an account's `host.toml` names `local` and lists `rollway`, as any drive's does. The cloud takes a drive only with the id that the drive's key gives (`a-drive-keeps-the-id-it-was-made-with-for-life`), so no account's file names `local`.

- Not taken: Rollway's own check that `local` never syncs. It keeps a second answer to whether a store syncs, which weir owns.

### 6. A signature counts only where a touch made it

`sign::check_key_type` takes a key only where weir-sign's `check_key_type` answers `Touch::Yes`. It refuses every other key, a plain key that weir-sign takes with `Touch::No` and a key of a type that weir-sign refuses, in the words that weir-sign gave at 86909aa4: `a key of type <type> signs without showing its person present; a person's act takes sk-ssh-ed25519@openssh.com or sk-ecdsa-sha2-nistp256@openssh.com`. `sign::verify` runs that check on the key first, then weir-sign's `verify`, and refuses a `Touch::No` that it answers. So an answer refuses a plain key before the signing program runs, the sheet's check refuses a plain key's signature, and each snapshot of the signature's table of cases stands. weir-sign's own words for a key of another type now offer `ssh-ed25519`, which Rollway refuses, so they would send a member to a key that Rollway does not take. weir-sign's other refusals keep their words at 2ff550ef.

`a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key` asks the user-presence flag, which a plain key's signature never carries. A passkey's signature, which weir-sign now verifies with `Touch::Yes`, counts (`every-tool-takes-a-passkey-and-both-security-key-types`).

- Not taken: `Touch` passed over. Rollway would write an answer that no touch signed.
- Not taken: weir-sign's words for a key of another type. They name `ssh-ed25519` among the keys that sign.

### 7. The generated events stay what weir writes

`weir-schema` at 2ff550ef writes `src/events/` from `schema/v1/` byte for byte as the tree holds it, so neither changes. `rollway:schema-generated` holds them to each other at the new revision (`each-stores-events-have-one-schema-and-one-generator`).

## Risks / Trade-offs

- [A host's existing stores lie in the state folder] → weir opens each where it lies, and the drive-store spec's scenario of a store that the state folder holds proves it. Moving them is work of its own.
- [The first opening by a new build fills the tables again from the store's events] → the cost is one read of the log per store, once per build. The property test of the tables against the rules alone covers the rebuilt plan.
- [The bolt `rollway-plans-a-drive-with-no-cloud` lags main by 188 landings, and main's code takes weir at 86909aa4 too] → the bolt's take of main meets this change in `Cargo.toml`, `Cargo.lock`, `nix/packages/git-crates.nix` and the store's opening, and its fix adapts main's newer code by these decisions.
- [weir's main moves past 2ff550ef before the change lands] → the pin names 2ff550ef, and `Cargo.lock` holds it, so nothing moves until a change moves it.

## Migration Plan

None on a host. A drive's new store with no backend is made under `~/.local/share/rollway/stores/`, and each store already under `~/.local/state/rollway/stores/` opens there. The verify stage runs main's whole gate under `sluice exec` once every task is done.
