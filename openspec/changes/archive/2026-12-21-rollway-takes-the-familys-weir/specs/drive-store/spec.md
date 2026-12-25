## MODIFIED Requirements

### Requirement: Each drive's plan is Rollway's store for the drive

Rollway SHALL keep each drive's proposals, bolts, units and chores, with their order and their waits, as events of the store `rollway_<drive>`, in `stores/rollway_<drive>/` of Rollway's data folder, `$XDG_DATA_HOME/rollway`, else `~/.local/share/rollway`, or of its state folder, `$XDG_STATE_HOME/rollway`, else `~/.local/state/rollway`. Rollway SHALL keep none of them on a branch, in a file of its own, in a database of its own, or in Boom.

#### Scenario: The local drive's store

- **WHEN** an act is written to the drive `local`, with Rollway's data folder and state folder in a scratch folder, and no account's `host.toml` names `local`
- **THEN** `stores/rollway_local/` of the data folder holds the store, the state folder holds no store, and the store holds the act's event

#### Scenario: The state folder

- **WHEN** Rollway's state folder is found with `XDG_STATE_HOME` set to `/s`, and then with `XDG_STATE_HOME` unset and `HOME` set to `/h`
- **THEN** the first is `/s/rollway`, and the second is `/h/.local/state/rollway`

#### Scenario: The data folder

- **WHEN** Rollway's data folder is found with `XDG_DATA_HOME` set to `/d`, and then with `XDG_DATA_HOME` unset and `HOME` set to `/h`
- **THEN** the first is `/d/rollway`, and the second is `/h/.local/share/rollway`

### Requirement: The store syncs while an account's host.toml names its drive

The store SHALL have the cloud's backend where an account's `host.toml` names its drive and lists `rollway` among the drive's stores: the first account, in the order of its folder's name under `$XDG_CONFIG_HOME/flume/accounts/`, else `~/.config/flume/accounts/`, whose file reads, names the drive and lists `rollway`. The store SHALL have no backend for a drive that no account's file names with `rollway` among its stores, whatever the drive's id.

#### Scenario: No account names the drive

- **WHEN** the store of a drive is opened, and no account's `host.toml` names the drive
- **THEN** the store has no backend

#### Scenario: Two accounts name the drive

- **WHEN** the accounts `a` and `b` each hold a `host.toml` that names the drive and lists `rollway` among its stores
- **THEN** the store syncs through `a`'s `host.toml`

#### Scenario: A drive whose stores leave out rollway

- **WHEN** an account's `host.toml` names the drive with the stores `timber` alone, and another names it with no stores
- **THEN** the store has no backend

#### Scenario: The drive local takes the same rule

- **WHEN** an account's `host.toml` names the drive `local` and lists `rollway` among its stores
- **THEN** the store of `local` syncs through that `host.toml`

### Requirement: A write waits for its events to reach the cloud

Where the store has a backend, a write SHALL wait for its events to reach the cloud, up to 30 seconds, before it shuts the store. An event not pushed by then SHALL stay on the host's copy, and the write SHALL answer as it would have.

#### Scenario: A write while the cloud does not answer

- **WHEN** an act is written to a drive that an account's `host.toml` names with `rollway` among its stores, and the cloud does not answer
- **THEN** the write takes the act once the wait of 30 seconds ends, and the host's copy holds its event, waiting to be pushed

## ADDED Requirements

### Requirement: A drive's store opens in the folder that holds it

Rollway SHALL open a drive's store in the folder that holds it, its data folder first, then its state folder. A store that neither folder holds SHALL be made in the data folder where it has no backend, and in the state folder where its backend is the cloud's object. Rollway SHALL move no store's folder.

#### Scenario: A synced drive's new store

- **WHEN** an act is written to a drive that an account's `host.toml` names with `rollway` among its stores, and neither folder holds the drive's store
- **THEN** `stores/rollway_<drive>/` of the state folder holds the store, and the data folder holds no store of the drive

#### Scenario: A store that the state folder holds

- **WHEN** the state folder holds a drive's store with an act's event, and no account's `host.toml` names the drive
- **THEN** a read of the drive gives the plan with that act, from the store in the state folder, and the data folder holds no store of the drive

### Requirement: The store's tables name the build that filled them

Rollway SHALL open a drive's store with its build, the revision and the build that `rollway --version` names, so that the store's tables name the build that filled them. Where the tables were filled by another build, they SHALL be built again from the store's events before Rollway reads them.

#### Scenario: The build that an opening gives

- **WHEN** Rollway opens a drive's store
- **THEN** the opening's build is named `revision <revision>, built by <build>`, the words that `rollway --version` prints after `rollway`

#### Scenario: Tables that another build filled

- **WHEN** a drive's store holds acts that one build wrote, and another build opens it
- **THEN** the plan that the second build reads is the plan that the store's events give
