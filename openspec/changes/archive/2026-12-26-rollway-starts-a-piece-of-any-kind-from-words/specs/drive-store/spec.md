# Spec Delta

## MODIFIED Requirements

### Requirement: Each drive's plan is Rollway's store for the drive

Rollway SHALL keep each drive's proposals, bolts and pieces, with no bolt or in one, with their order and their waits, as events of the store `rollway_<drive>`, in `stores/rollway_<drive>/` of Rollway's data folder, `$XDG_DATA_HOME/rollway`, else `~/.local/share/rollway`, or of its state folder, `$XDG_STATE_HOME/rollway`, else `~/.local/state/rollway`. Rollway SHALL keep none of them on a branch, in a file of its own, in a database of its own, or in Boom.

#### Scenario: The local drive's store

- **WHEN** an act is written to the drive `local`, with Rollway's data folder and state folder in a scratch folder, and no account's `host.toml` names `local`
- **THEN** `stores/rollway_local/` of the data folder holds the store, the state folder holds no store, and the store holds the act's event

#### Scenario: The state folder

- **WHEN** Rollway's state folder is found with `XDG_STATE_HOME` set to `/s`, and then with `XDG_STATE_HOME` unset and `HOME` set to `/h`
- **THEN** the first is `/s/rollway`, and the second is `/h/.local/state/rollway`

#### Scenario: The data folder

- **WHEN** Rollway's data folder is found with `XDG_DATA_HOME` set to `/d`, and then with `XDG_DATA_HOME` unset and `HOME` set to `/h`
- **THEN** the first is `/d/rollway`, and the second is `/h/.local/share/rollway`
