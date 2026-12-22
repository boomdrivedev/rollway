//! The opening of Rollway's store for a drive: the store's folder in
//! Rollway's state folder, the account whose `host.toml` names the drive,
//! and the store, opened through weir-resident as every tool of the family
//! opens its store, with its schema, as the cloud speaks it and with this
//! binary's build. The store syncs where that `host.toml` lists `rollway`
//! among the drive's stores
//! (a-tool-opens-its-store-for-a-drive-through-weir-resident,
//! a-store-syncs-with-its-object-while-host-toml-names-its-drive).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{CallLabels, HostKey, KeyError, KeyName, KeyStore};
pub use weir_resident::store::DriveId;
use weir_resident::store::{Build, Folders, OpenError, OpenStore, Opening, STORES};
use weir_resident::sync::{Attached, AttachedTokens};

use super::{materialize, spoken, STORE};

/// The drive that a command reaches where none is named, whose store never
/// syncs: weir treats every drive alike, so Rollway passes over each
/// `host.toml` for it ([`Accounts::naming`]).
pub const LOCAL: &str = "local";

/// The file of each account's folder that attaches the host to it, as
/// flume writes it.
pub const HOST_TOML: &str = "host.toml";

/// The first word of each call that the host signs to the cloud, as
/// flume's attach names it.
const HOST_CALLS_WORD: &str = "boomdrive";

/// The scheme of the header of each call that the host signs to the cloud.
const HOST_CALLS_SCHEME: &str = "BoomdriveHost";

/// The drive `local`.
pub fn local() -> DriveId {
    DriveId::new(LOCAL).expect("local is a drive")
}

/// The store's id, `rollway_<drive>`.
pub fn store_id(drive: &DriveId) -> String {
    format!("{STORE}_{}", drive.as_str())
}

/// The folder of the drive's store in Rollway's state folder `state`:
/// `stores/rollway_<drive>/`.
pub fn folder(state: &Path, drive: &DriveId) -> PathBuf {
    state.join(STORES).join(store_id(drive))
}

/// The folders that Rollway gives weir at each opening: its state folder
/// `state` as both its data folder and its state folder, as timber gives
/// its own, so the store of every drive, synced or not, lies in
/// `stores/rollway_<drive>/` of `state`. Rollway keeps no store in a data
/// folder yet, as a-history-that-only-its-host-holds-lives-in-the-data-folder
/// asks of a store with no backend.
pub fn folders(state: &Path) -> Folders {
    Folders {
        data: state.to_path_buf(),
        state: state.to_path_buf(),
    }
}

/// This binary's build, its revision and the build that made it, as
/// `rollway --version` prints them. weir names the store's tables by it, so
/// the tables that another build filled are built again from the store's
/// own log at the opening
/// (every-copy-of-a-stores-tables-names-the-build-that-filled-them).
pub fn build() -> Build {
    Build::new(env!("ROLLWAY_REVISION"), env!("ROLLWAY_BUILD"))
}

/// Rollway's state folder: `rollway/` under `xdg_state_home`, else under
/// `home`'s `.local/state`; none where neither is given.
pub fn state_folder(xdg_state_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    xdg_state_home
        .filter(|path| !path.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(".local").join("state")))
        .map(|state| state.join(STORE))
}

/// The accounts folder of flume's configuration: `flume/accounts/` under
/// `xdg_config_home`, else under `home`'s `.config`
/// (a-hosts-attachment-lies-in-flumes-configuration-folder).
pub fn accounts_folder(xdg_config_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    let config = xdg_config_home
        .filter(|path| !path.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(".config")))?;
    Some(config.join("flume").join("accounts"))
}

/// The host's credential store, reached at each ask for a sync token and
/// at no other time, so no opening, and no store with no backend, reads
/// it.
struct HostCredentials;

impl KeyStore for HostCredentials {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        weir_attach::credential_store()?.keep(name, key)
    }

    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
        weir_attach::credential_store()?.read(name)
    }
}

/// Where the host's attachments lie, as the family's other tools find
/// them: flume's accounts folder, each account's `host.toml` in a folder of
/// its own, with the store of the host's key.
#[derive(Clone)]
pub struct Accounts {
    folder: PathBuf,
    keys: Arc<dyn KeyStore + Send + Sync>,
}

impl Accounts {
    /// The accounts of the folder `folder`, with the host's credential
    /// store.
    pub fn at(folder: &Path) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            keys: Arc::new(HostCredentials),
        }
    }

    /// The accounts of the folder `folder`, whose host's key `keys` keeps:
    /// a test's own, which reaches no credential store of the host.
    pub fn with_keys(folder: &Path, keys: Arc<dyn KeyStore + Send + Sync>) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            keys,
        }
    }

    /// The accounts folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The `host.toml` that names `drive`: the first of the accounts, in
    /// the order of their folders' names, whose file reads and names it;
    /// none for the drive `local`, or where none names it.
    pub fn naming(&self, drive: &DriveId) -> Option<PathBuf> {
        if drive.as_str() == LOCAL {
            return None;
        }
        let mut folders: Vec<PathBuf> = std::fs::read_dir(&self.folder)
            .ok()?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_dir())
            .collect();
        folders.sort();
        folders
            .into_iter()
            .map(|folder| folder.join(HOST_TOML))
            .find(|path| {
                matches!(weir_attach::read_attachment(path), Ok(Some(attachment))
                    if attachment.drives.iter().any(|named| named.id == drive.as_str()))
            })
    }

    /// The `host.toml` that attaches `drive`'s store of Rollway to the
    /// cloud: the one that names the drive, where the drive lists the store
    /// among those that sync; none otherwise.
    pub fn syncing(&self, drive: &DriveId) -> Option<PathBuf> {
        let host_toml = self.naming(drive)?;
        let attachment = weir_attach::read_attachment(&host_toml).ok()??;
        attachment
            .drives
            .iter()
            .any(|named| {
                named.id == drive.as_str() && named.stores.iter().any(|store| store == STORE)
            })
            .then_some(host_toml)
    }

    /// What attaches `drive`'s store to its object, where a `host.toml`
    /// names the drive: none otherwise, and the store has no backend. weir
    /// reads from that file at the opening whether the drive lists the store,
    /// and gives a store that it does not list no backend.
    pub fn attached(&self, drive: &DriveId) -> Option<Attached> {
        let host_toml = self.naming(drive)?;
        let labels = CallLabels::new(HOST_CALLS_WORD, HOST_CALLS_SCHEME)
            .expect("the host's calls' labels are labels");
        let tokens = AttachedTokens::new(&host_toml, self.keys.clone(), labels);
        Some(Attached {
            host_toml,
            tokens: Arc::new(tokens),
        })
    }
}

/// Opens the drive's store, `stores/rollway_<drive>/` of `state`, through
/// weir-resident on the current runtime, with the store's schema and as
/// the cloud speaks it, attached through `attached` where a `host.toml`
/// names the drive. It syncs where that file lists `rollway` among the
/// drive's stores, and has no backend otherwise. Its end runs on
/// `tasks`, when `stop` is cancelled or the store is shut.
pub async fn open(
    state: &Path,
    drive: &DriveId,
    attached: Option<Attached>,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> Result<OpenStore, OpenError> {
    let mut opening = Opening::new(
        &folders(state),
        STORE,
        drive.as_str(),
        materialize::schema(),
        spoken(),
        build(),
    );
    opening.attached = attached;
    weir_resident::store::open(opening, tasks, stop).await
}

#[cfg(test)]
pub(crate) mod tests {
    use weir_resident::health::SyncHealth;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::sync::Backend;

    use super::*;

    /// The host's key store of a test: each key it gives is made in the
    /// test, so no key of the host is read and none is in the tree.
    pub(crate) struct MadeKeys;

    impl KeyStore for MadeKeys {
        fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
            Ok(())
        }

        fn read(&self, _: &KeyName) -> Result<Option<HostKey>, KeyError> {
            HostKey::make().map(Some)
        }
    }

    /// The accounts of the folder `accounts` in a test, with its own keys.
    pub(crate) fn accounts(folder: &Path) -> Accounts {
        Accounts::with_keys(folder, Arc::new(MadeKeys))
    }

    /// Writes the account `account`'s `host.toml` in `accounts`, attaching
    /// the host for `drives`, each of which lists the store `rollway`, to
    /// the cloud at an origin that refuses every connection.
    pub(crate) fn attach(accounts: &Path, account: &str, drives: &[&str]) {
        let folder = accounts.join(account);
        std::fs::create_dir_all(&folder).unwrap();
        let attachment = weir_attach::Attachment {
            host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
            account_id: account.into(),
            cloud_origin: weir_attach::Origin::of_address("http://127.0.0.1:9").unwrap(),
            drives: drives
                .iter()
                .map(|id| weir_attach::Drive {
                    id: (*id).to_string(),
                    name: None,
                    stores: vec![STORE.to_string()],
                })
                .collect(),
            tools: Default::default(),
        };
        weir_attach::write_attachment(&folder.join(HOST_TOML), &attachment).unwrap();
    }

    /// Each way that a drive's table of `host.toml` leaves Rollway's store
    /// out: no `stores`, as a host attached before weir wrote the key has it,
    /// an empty list, and a list of another tool's store alone.
    pub(crate) const UNLISTED: [&str; 3] = ["", "stores = []\n", "stores = [\"timber\"]\n"];

    /// Writes the account `account`'s `host.toml` in `accounts` as text, its
    /// one drive `drive`, whose table holds `stores` as its last lines.
    pub(crate) fn attach_as_written(accounts: &Path, account: &str, drive: &str, stores: &str) {
        let folder = accounts.join(account);
        std::fs::create_dir_all(&folder).unwrap();
        let text = format!(
            "format = \"weir-attachment/1\"\nhost_id = \"hst-21fe31dfa154a261626bf854046fd227\"\naccount_id = \"{account}\"\ncloud_origin = \"http://127.0.0.1:9\"\n\n[[drives]]\nid = \"{drive}\"\n{stores}"
        );
        std::fs::write(folder.join(HOST_TOML), text).unwrap();
    }

    async fn opened(kit: &Kit, drive: &DriveId, attached: Option<Attached>) -> OpenStore {
        open(
            kit.state(),
            drive,
            attached,
            kit.tasks().tracker(),
            kit.tasks().token().child_token(),
        )
        .await
        .unwrap_or_else(|error| panic!("the store did not open: {error}"))
    }

    /// Rollway's state folder is `rollway` under `XDG_STATE_HOME`, else
    /// under `HOME`'s `.local/state`, and a drive's store is
    /// `stores/rollway_<drive>/` of it.
    #[test]
    fn the_state_folder() {
        assert_eq!(
            state_folder(Some(Path::new("/s")), Some(Path::new("/h"))),
            Some(PathBuf::from("/s/rollway"))
        );
        assert_eq!(
            state_folder(None, Some(Path::new("/h"))),
            Some(PathBuf::from("/h/.local/state/rollway"))
        );
        assert_eq!(
            state_folder(Some(Path::new("")), Some(Path::new("/h"))),
            Some(PathBuf::from("/h/.local/state/rollway"))
        );
        assert_eq!(state_folder(None, None), None);
        assert_eq!(store_id(&local()), "rollway_local");
        assert_eq!(
            folder(Path::new("/s/rollway"), &local()),
            Path::new("/s/rollway/stores/rollway_local")
        );
        assert_eq!(
            accounts_folder(Some(Path::new("/c")), Some(Path::new("/h"))),
            Some(PathBuf::from("/c/flume/accounts"))
        );
        assert_eq!(
            accounts_folder(None, Some(Path::new("/h"))),
            Some(PathBuf::from("/h/.config/flume/accounts"))
        );
    }

    /// A drive that no account's `host.toml` names, and the drive `local`
    /// even where one names it, have no backend.
    #[test]
    fn no_account_names_the_drive() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts(&kit.state().join("accounts"));
            let d1 = DriveId::new("d1").unwrap();
            assert_eq!(accounts.naming(&d1), None, "no account is attached yet");
            attach(accounts.folder(), "a", &[LOCAL, "d2"]);
            std::fs::create_dir_all(accounts.folder().join("0")).unwrap();
            std::fs::write(accounts.folder().join("0").join(HOST_TOML), "not toml [").unwrap();
            assert_eq!(accounts.naming(&d1), None);
            assert_eq!(accounts.naming(&local()), None);

            let store = opened(&kit, &d1, accounts.attached(&d1)).await;
            assert_eq!(store.id(), "rollway_d1");
            assert_eq!(store.folder(), kit.state().join("stores/rollway_d1"));
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
            let local = opened(&kit, &local(), accounts.attached(&local())).await;
            assert!(matches!(local.backend(), Backend::None));
        });
    }

    /// A `host.toml` whose drive holds `stores`, and one whose drive holds
    /// none, are each read and their drive found. The store syncs where
    /// `stores` lists `rollway`, and opens in the same folder with no backend
    /// where it does not.
    #[test]
    fn a_drives_stores_are_read() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts(&kit.state().join("accounts"));
            let d1 = DriveId::new("d1").unwrap();
            let named = accounts.folder().join("a").join(HOST_TOML);

            attach_as_written(
                accounts.folder(),
                "a",
                "d1",
                "stores = [\"rollway\", \"timber\"]\n",
            );
            assert_eq!(accounts.naming(&d1), Some(named.clone()));
            let store = opened(&kit, &d1, accounts.attached(&d1)).await;
            assert!(matches!(store.backend(), Backend::Cloud { .. }));
            let folder = store.folder().to_path_buf();
            store.shut().await.unwrap();

            for stores in UNLISTED {
                attach_as_written(accounts.folder(), "a", "d1", stores);
                assert_eq!(accounts.naming(&d1), Some(named.clone()), "{stores:?}");
                let store = opened(&kit, &d1, accounts.attached(&d1)).await;
                assert!(matches!(store.backend(), Backend::None), "{stores:?}");
                assert_eq!(store.health(), SyncHealth::NoBackend, "{stores:?}");
                assert_eq!(store.folder(), folder, "{stores:?}");
                store.shut().await.unwrap();
            }
        });
    }

    /// The accounts `a` and `b` each hold a `host.toml` that names the
    /// drive: the store syncs through `a`'s.
    #[test]
    fn two_accounts_name_the_drive() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts(&kit.state().join("accounts"));
            attach(accounts.folder(), "b", &["d1"]);
            attach(accounts.folder(), "a", &["d2", "d1"]);
            let d1 = DriveId::new("d1").unwrap();
            let named = accounts.folder().join("a").join(HOST_TOML);
            assert_eq!(accounts.naming(&d1), Some(named.clone()));
            let attached = accounts.attached(&d1).expect("a attaches d1");
            assert_eq!(attached.host_toml, named);

            let store = opened(&kit, &d1, Some(attached)).await;
            match store.backend() {
                Backend::Cloud { origin, .. } => {
                    assert_eq!(origin.to_string(), "http://127.0.0.1:9");
                }
                other => panic!("d1's store has the backend {other:?}"),
            }
            assert!(matches!(store.health(), SyncHealth::Cloud(_)));
        });
    }
}
