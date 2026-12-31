//! The opening of Rollway's store for a drive: Rollway's data folder and
//! state folder, of which the store lies in one, the
//! account whose `host.toml` names the drive, and the store, opened
//! through weir-resident as every tool of the family opens its store, with
//! its schema and as the cloud speaks it
//! (a-tool-opens-its-store-for-a-drive-through-weir-resident,
//! a-history-that-only-its-host-holds-lives-in-the-data-folder,
//! a-store-syncs-with-its-object-while-host-toml-names-its-drive).

use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;

use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{CallLabels, HostKey, KeyError, KeyName, KeyStore, ACCOUNTS, HOST_TOML};
use weir_bounded::Halt;
use weir_resident::children::Children;
pub use weir_resident::store::{Build, DriveId, Folders};
use weir_resident::store::{OpenError, OpenStore, Opening, STORES};
use weir_resident::sync::{Attached, AttachedTokens};
use weir_resident::tasks::Tasks;

use super::{cloud, fields, materialize, spoken, STORE};
use crate::ledger::Ledger;

/// The first word of each call that the host signs to the cloud, as
/// flume's attach names it.
const HOST_CALLS_WORD: &str = "boomdrive";

/// The scheme of the header of each call that the host signs to the cloud.
const HOST_CALLS_SCHEME: &str = "BoomdriveHost";

/// The labels of each call that the host signs to the cloud.
pub fn call_labels() -> CallLabels {
    CallLabels::new(HOST_CALLS_WORD, HOST_CALLS_SCHEME)
        .expect("the host's calls' labels are labels")
}

/// The store's id, `rollway_<drive>`.
pub fn store_id(drive: &DriveId) -> String {
    format!("{STORE}_{}", drive.as_str())
}

/// The folder of the drive's store in Rollway's data folder or state
/// folder `tools`: `stores/rollway_<drive>/`.
pub fn folder(tools: &Path, drive: &DriveId) -> PathBuf {
    tools.join(STORES).join(store_id(drive))
}

/// Rollway's state folder: `rollway/` under `xdg_state_home`, else under
/// `home`'s `.local/state`; none where neither is given.
pub fn state_folder(xdg_state_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    tools_folder(xdg_state_home, home, "state")
}

/// Rollway's data folder: `rollway/` under `xdg_data_home`, else under
/// `home`'s `.local/share`; none where neither is given
/// (a-history-that-only-its-host-holds-lives-in-the-data-folder).
pub fn data_folder(xdg_data_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    tools_folder(xdg_data_home, home, "share")
}

/// `rollway/` under `xdg_home`, an `XDG_*_HOME`, else under `home`'s
/// `.local/<under>`, an empty `xdg_home` passed over; none where neither
/// is given.
fn tools_folder(xdg_home: Option<&Path>, home: Option<&Path>, under: &str) -> Option<PathBuf> {
    xdg_home
        .filter(|path| !path.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(".local").join(under)))
        .map(|tools| tools.join(STORE))
}

/// Flume's configuration folder, which holds the `host.toml` files of the
/// host: `flume/` under `xdg_config_home`, else under `home`'s `.config`.
/// weir-attach's `HostFolder` does not form it: that one lies under `weir/`,
/// where flume writes no `host.toml`, and passes over a relative path, which
/// this takes. So this departs from
/// a-hosts-attachment-lies-in-flumes-configuration-folder.
pub fn host_folder(xdg_config_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    let config = xdg_config_home
        .filter(|path| !path.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(".config")))?;
    Some(config.join("flume"))
}

/// The accounts folder of flume's configuration, `accounts/` of
/// [`host_folder`].
pub fn accounts_folder(xdg_config_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    host_folder(xdg_config_home, home).map(|folder| folder.join(ACCOUNTS))
}

/// The host's credential store, reached at each ask for a sync token and
/// at no other time, so no opening, and no store with no backend, reads
/// it. Each read is a child of the command, whose record lies in Rollway's
/// state folder, the one here
/// (each-process-a-tool-starts-goes-through-weir-residents-child-call).
struct HostCredentials(PathBuf);

impl HostCredentials {
    /// The child call of one read, whose children `tasks` end.
    async fn children(&self, tasks: &Tasks) -> io::Result<Children> {
        std::fs::create_dir_all(&self.0)?;
        Children::own(&self.0, tasks, 1).await
    }
}

impl KeyStore for HostCredentials {
    /// Refuses: flume attaches the host and keeps its key, which Rollway
    /// only reads.
    fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
        Err(KeyError::Store {
            run: "the keep of the host's key".to_owned(),
            why: "is flume's, and Rollway only reads the key".to_owned(),
        })
    }

    fn read<'a>(&'a self, name: &'a KeyName, halt: &'a Halt) -> Read<'a> {
        Box::pin(async move {
            let tasks = Tasks::new();
            let read = async {
                let children = self.children(&tasks).await;
                let children = children.map_err(|error| KeyError::Store {
                    run: "the read of the host's key".to_owned(),
                    why: format!("did not start: {error}"),
                })?;
                let keys = weir_attach::credential_store(Arc::new(children), halt).await?;
                keys.read(name, halt).await
            }
            .await;
            tasks.token().cancel();
            tasks.tracker().close();
            tasks.tracker().wait().await;
            read
        })
    }
}

/// A read of the host's key, as [`KeyStore`] gives it.
type Read<'a> = Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>>;

/// Where the host's attachments lie, as the family's other tools find
/// them: flume's accounts folder, each account's `host.toml` in a folder of
/// its own, with the store of the host's key.
#[derive(Clone)]
pub struct Accounts {
    folder: PathBuf,
    keys: Arc<dyn KeyStore + Send + Sync>,
    /// The source of each store's sync tokens in place of the host's own ask
    /// of the cloud, where a unit test gives one.
    #[cfg(test)]
    tokens: Option<Arc<dyn weir_resident::sync::Tokens>>,
}

impl Accounts {
    /// The accounts of the folder `folder`, with the host's credential
    /// store, whose reads leave their records in Rollway's state folder
    /// `state`.
    pub fn at(folder: &Path, state: &Path) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            keys: Arc::new(HostCredentials(state.to_path_buf())),
            #[cfg(test)]
            tokens: None,
        }
    }

    /// The accounts of the folder `folder`, whose host's key `keys` keeps:
    /// a test's own, which reaches no credential store of the host.
    pub fn with_keys(folder: &Path, keys: Arc<dyn KeyStore + Send + Sync>) -> Accounts {
        Accounts {
            folder: folder.to_path_buf(),
            keys,
            #[cfg(test)]
            tokens: None,
        }
    }

    /// The same accounts, whose stores sync with the tokens that `tokens`
    /// gives: a stand-in for the cloud takes them, and answers no ask for
    /// one.
    #[cfg(test)]
    pub(crate) fn given(mut self, tokens: Arc<dyn weir_resident::sync::Tokens>) -> Accounts {
        self.tokens = Some(tokens);
        self
    }

    /// The accounts folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The `host.toml` through which `drive`'s store syncs: the first of
    /// the accounts, in the order of their folders' names, whose file reads
    /// and, as weir-attach's `Attachment::syncs` answers, names the drive
    /// and lists `rollway` among its stores; none where none does, whatever
    /// the drive's id
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
    /// a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it,
    /// a-drive-is-the-same-with-or-without-the-cloud). weir-resident asks
    /// the same of the file that it is given, so a file that names the
    /// drive alone is passed over for one that lists the store. weir-attach's
    /// `read_host_drives` gives each drive under the first account that names
    /// it, whether or not that one lists the store, so it can't answer here.
    pub fn naming(&self, drive: &DriveId) -> Option<PathBuf> {
        self.first(|attachment| attachment.syncs(STORE, drive.as_str()))
    }

    /// What attaches the copy of the ledger of the account whose drive
    /// `drive` is: the account whose `host.toml` the drive's store syncs
    /// through, else the first that names the drive, whichever stores it
    /// lists; none where no account does.
    pub fn ledger_of(&self, drive: &DriveId) -> Option<Attached> {
        let host_toml = self.naming(drive).or_else(|| {
            self.first(|attachment| {
                let mut drives = attachment.drives.iter();
                drives.any(|each| each.id == drive.as_str())
            })
        })?;
        Some(self.through(host_toml))
    }

    /// What a person is told where the computer keeps no key for the account
    /// whose drive `drive` is; none where it keeps one, and where no account
    /// names the drive. A key store that does not answer says nothing of
    /// whether it keeps one, and the sync says that.
    pub async fn no_key(&self, drive: &DriveId) -> Option<String> {
        let host_toml = self.ledger_of(drive)?.host_toml;
        let attachment = weir_attach::read_attachment(&host_toml).ok()??;
        let halt = Halt::default();
        let kept = weir_attach::key_of(&host_toml, &attachment, &*self.keys, &halt).await;
        matches!(kept, Err(KeyError::NoneKept(_))).then(|| cloud::no_key(&attachment))
    }

    /// The first account's `host.toml`, in the order of their folders'
    /// names, that reads and that `is_it` takes.
    fn first(&self, is_it: impl Fn(&weir_attach::Attachment) -> bool) -> Option<PathBuf> {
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
                    if is_it(&attachment))
            })
    }

    /// That the `host.toml` of each account reads, where the account has one,
    /// or why one does not, so that nothing says which drives it names. A
    /// folder that is not there holds no account.
    pub fn each_reads(&self) -> Result<(), String> {
        let unread = |error: io::Error| format!("{} does not read: {error}", self.folder.display());
        let entries = match std::fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(unread(error)),
        };
        for entry in entries {
            let folder = entry.map_err(unread)?.path();
            if folder.is_dir() {
                weir_attach::read_attachment(&folder.join(HOST_TOML))
                    .map_err(|error| error.to_string().replace('\n', "; "))?;
            }
        }
        Ok(())
    }

    /// What attaches `drive`'s store to its object, where a `host.toml`
    /// names it with `rollway` among its stores: none otherwise, and the
    /// store has no backend.
    pub fn attached(&self, drive: &DriveId) -> Option<Attached> {
        Some(self.through(self.naming(drive)?))
    }

    /// The attachment through `host_toml`, with the tokens of its host.
    fn through(&self, host_toml: PathBuf) -> Attached {
        #[cfg(test)]
        if let Some(tokens) = self.tokens.clone() {
            return Attached { host_toml, tokens };
        }
        let tokens = AttachedTokens::new(&host_toml, self.keys.clone(), call_labels());
        Attached {
            host_toml,
            tokens: Arc::new(tokens),
        }
    }
}

/// Opens the drive's store, `stores/rollway_<drive>/` of the data folder
/// or the state folder of `folders`, whichever holds it, through
/// weir-resident on the current runtime, with the store's schema, as the
/// cloud speaks it, with what its events' fields hold and with the build
/// `build`, its members' acts counted by the drive's `ledger`, attached
/// through `attached`
/// where a `host.toml` names the drive with `rollway` among its stores,
/// and with no backend otherwise.
/// weir makes a new store with no backend in the data folder, and a new
/// synced one in the state folder
/// (a-tool-opens-its-store-for-a-drive-through-weir-resident). Its end
/// runs on `tasks`, when `stop` is cancelled or the store is shut.
pub async fn open(
    folders: &Folders,
    build: Build,
    drive: &DriveId,
    ledger: Arc<dyn Ledger>,
    attached: Option<Attached>,
    tasks: &TaskTracker,
    stop: CancellationToken,
) -> Result<OpenStore, OpenError> {
    let mut opening = Opening::new(
        folders,
        STORE,
        drive.as_str(),
        materialize::schema(drive, ledger),
        spoken(),
        build,
    );
    opening.fields = fields();
    opening.attached = attached;
    weir_resident::store::open(opening, tasks, stop).await
}

/// `why` the store in `folder` does not read, and where that is an event in a
/// form that this build does not read, what the person does, in one sentence.
pub(crate) fn told(why: String, folder: &Path) -> String {
    match of_another_form(&why) {
        Some(event) => start_over(event, folder),
        None => why,
    }
}

/// The event that LiveStore's failure `why` names as one of another form than
/// its type. LiveStore gives the failure as text alone.
fn of_another_form(why: &str) -> Option<&str> {
    let (_, named) = why.split_once("invalid args for ")?;
    named.split_once(": ").map(|(event, _)| event)
}

/// What a person does where the store in `folder` holds `event` in a form that
/// this build does not read. Rollway reads one form of each event
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format),
/// and moves no store by itself, since what it held is then in the copy alone.
pub(crate) fn start_over(event: &str, folder: &Path) -> String {
    format!(
        "the store at {} holds `{event}` in a form that this Rollway does not read: where an \
         earlier Rollway wrote it, start over with an empty plan by moving that folder to \
         another place, which keeps it as your copy, or, where the cloud keeps the drive, by \
         making a new drive; where a newer one wrote it, update Rollway",
        folder.display()
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use weir_resident::health::SyncHealth;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::sync::Backend;

    use super::*;
    use crate::drive::{local, LOCAL};

    /// The stores of a drive that holds Rollway's.
    pub(crate) const ROLLWAYS: &[&str] = &[STORE];

    /// The tree and the compiler of [`build`].
    pub(crate) const BUILT: (&str, &str) = (
        "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        "rustc 0.0.0 for a-test",
    );

    /// The build that a test opens a store with.
    pub(crate) fn build() -> Build {
        Build::new(BUILT.0, BUILT.1)
    }

    /// The kit's data folder and state folder, as Rollway's.
    pub(crate) fn folders(kit: &Kit) -> Folders {
        Folders {
            data: kit.data().to_path_buf(),
            state: kit.state().to_path_buf(),
        }
    }

    /// The host's key store of a test: each key it gives is made in the
    /// test, so no key of the host is read and none is in the tree.
    pub(crate) struct MadeKeys;

    impl KeyStore for MadeKeys {
        fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
            Ok(())
        }

        fn read<'a>(&'a self, _: &'a KeyName, _: &'a Halt) -> Read<'a> {
            Box::pin(async { HostKey::make().map(Some) })
        }
    }

    /// The key store of a computer that keeps no key.
    pub(crate) struct NoKeys;

    impl KeyStore for NoKeys {
        fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
            Ok(())
        }

        fn read<'a>(&'a self, _: &'a KeyName, _: &'a Halt) -> Read<'a> {
            Box::pin(async { Ok(None) })
        }
    }

    /// The accounts of the folder `accounts` in a test, with its own keys.
    pub(crate) fn accounts(folder: &Path) -> Accounts {
        Accounts::with_keys(folder, Arc::new(MadeKeys))
    }

    /// Writes the account `account`'s `host.toml` in `accounts`, attaching
    /// the host for `drives`, each with its stores, to the cloud at an
    /// origin that refuses every connection.
    pub(crate) fn attach(accounts: &Path, account: &str, drives: &[(&str, &[&str])]) {
        attach_at("http://127.0.0.1:9", accounts, account, drives);
    }

    /// Writes the account's `host.toml` as [`attach`] does, attaching the
    /// host to the cloud at `origin`.
    pub(crate) fn attach_at(
        origin: &str,
        accounts: &Path,
        account: &str,
        drives: &[(&str, &[&str])],
    ) {
        let folder = accounts.join(account);
        std::fs::create_dir_all(&folder).unwrap();
        let attachment = weir_attach::Attachment {
            host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
            account_id: account.into(),
            cloud_origin: weir_attach::Origin::of_address(origin).unwrap(),
            drives: drives
                .iter()
                .map(|(id, stores)| weir_attach::Drive {
                    id: (*id).to_string(),
                    name: None,
                    stores: stores.iter().map(|store| (*store).to_string()).collect(),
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
            &folders(kit),
            build(),
            drive,
            Arc::new(crate::ledger::given::Given::members()),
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
            host_folder(Some(Path::new("/c")), Some(Path::new("/h"))),
            Some(PathBuf::from("/c/flume"))
        );
        assert_eq!(
            host_folder(None, Some(Path::new("/h"))),
            Some(PathBuf::from("/h/.config/flume"))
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

    /// Rollway's data folder is `rollway` under `XDG_DATA_HOME`, else under
    /// `HOME`'s `.local/share`, an empty `XDG_DATA_HOME` passed over, as the
    /// state folder's is
    /// (a-history-that-only-its-host-holds-lives-in-the-data-folder).
    #[test]
    fn the_data_folder() {
        assert_eq!(
            data_folder(Some(Path::new("/d")), Some(Path::new("/h"))),
            Some(PathBuf::from("/d/rollway"))
        );
        assert_eq!(
            data_folder(None, Some(Path::new("/h"))),
            Some(PathBuf::from("/h/.local/share/rollway"))
        );
        assert_eq!(
            data_folder(Some(Path::new("")), Some(Path::new("/h"))),
            Some(PathBuf::from("/h/.local/share/rollway"))
        );
        assert_eq!(data_folder(None, None), None);
        assert_eq!(
            folder(Path::new("/d/rollway"), &local()),
            Path::new("/d/rollway/stores/rollway_local")
        );
    }

    /// A store that fails for another reason keeps that reason's words.
    #[test]
    fn a_store_that_fails_otherwise_is_told_as_it_was() {
        let folder = Path::new("/d/rollway/stores/rollway_local");
        for why in [
            "another leader holds the store",
            "the head of its session's tables could not be read",
        ] {
            assert_eq!(told(why.to_owned(), folder), why);
        }
    }

    /// A drive that no account's `host.toml` names has no backend, and its
    /// new store lies in the data folder.
    #[test]
    fn no_account_names_the_drive() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts(&kit.state().join("accounts"));
            let d1 = DriveId::new("d1").unwrap();
            assert_eq!(accounts.naming(&d1), None, "no account is attached yet");
            attach(accounts.folder(), "a", &[("d2", ROLLWAYS)]);
            std::fs::create_dir_all(accounts.folder().join("0")).unwrap();
            std::fs::write(accounts.folder().join("0").join(HOST_TOML), "not toml [").unwrap();
            assert_eq!(accounts.naming(&d1), None);

            let store = opened(&kit, &d1, accounts.attached(&d1)).await;
            assert_eq!(store.id(), "rollway_d1");
            assert_eq!(store.folder(), kit.data().join("stores/rollway_d1"));
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
        });
    }

    /// One account's `host.toml` names the drive with the stores `timber`
    /// alone, and another names it with no stores: the store has no
    /// backend (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    #[test]
    fn a_drive_whose_stores_leave_out_rollway() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts(&kit.state().join("accounts"));
            attach(accounts.folder(), "a", &[("d1", &["timber"])]);
            attach(accounts.folder(), "b", &[("d1", &[])]);
            let d1 = DriveId::new("d1").unwrap();
            assert_eq!(accounts.naming(&d1), None);
            assert!(accounts.attached(&d1).is_none());

            let store = opened(&kit, &d1, accounts.attached(&d1)).await;
            assert!(matches!(store.backend(), Backend::None));
            assert_eq!(store.health(), SyncHealth::NoBackend);
        });
    }

    /// An account's `host.toml` names the drive `local` with `rollway` among
    /// its stores: the store of `local` syncs through that file, as any
    /// drive's does (a-drive-is-the-same-with-or-without-the-cloud).
    #[test]
    fn the_drive_local_takes_the_same_rule() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts(&kit.state().join("accounts"));
            attach(accounts.folder(), "a", &[(LOCAL, ROLLWAYS)]);
            let named = accounts.folder().join("a").join(HOST_TOML);
            assert_eq!(accounts.naming(&local()), Some(named.clone()));
            let attached = accounts.attached(&local()).expect("a attaches local");
            assert_eq!(attached.host_toml, named);

            let store = opened(&kit, &local(), Some(attached)).await;
            match store.backend() {
                Backend::Cloud { origin, .. } => {
                    assert_eq!(origin.to_string(), "http://127.0.0.1:9");
                }
                other => panic!("local's store has the backend {other:?}"),
            }
            assert_eq!(store.folder(), kit.state().join("stores/rollway_local"));
        });
    }

    /// A `host.toml` whose drive holds `stores`, and one whose drive holds
    /// none, are each read. The store syncs through the file where `stores`
    /// lists `rollway`, and opens in the same folder with no backend where it
    /// does not.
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
                assert!(
                    matches!(weir_attach::read_attachment(&named), Ok(Some(_))),
                    "{stores:?}"
                );
                assert_eq!(accounts.naming(&d1), None, "{stores:?}");
                let store = opened(&kit, &d1, accounts.attached(&d1)).await;
                assert!(matches!(store.backend(), Backend::None), "{stores:?}");
                assert_eq!(store.health(), SyncHealth::NoBackend, "{stores:?}");
                assert_eq!(store.folder(), folder, "{stores:?}");
                store.shut().await.unwrap();
            }
        });
    }

    /// The accounts `a` and `b` each hold a `host.toml` that names the
    /// drive and lists `rollway` among its stores: the store syncs through
    /// `a`'s.
    #[test]
    fn two_accounts_name_the_drive() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts(&kit.state().join("accounts"));
            attach(accounts.folder(), "b", &[("d1", ROLLWAYS)]);
            attach(
                accounts.folder(),
                "a",
                &[("d2", ROLLWAYS), ("d1", ROLLWAYS)],
            );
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
