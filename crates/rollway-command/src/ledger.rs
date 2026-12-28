//! The ledger of a drive, which says whose key signed an act and whether
//! the key counts for it: Rollway reads the member from the key, never from
//! its settings, an option or the act's own words
//! (who-signed-is-read-from-the-key;
//! rollway-keeps-the-members-key-in-its-own-settings;
//! timbers-ledger-is-one-object-for-each-account).
//!
//! A drive that an account names has the account's ledger. Rollway opens a
//! copy of it, `ledger_<account>`, in its own state folder through
//! weir-ledger, takes the newest head that the cloud signed and reads the
//! copy up to it. With no answer from the cloud it reads up to the last
//! head that it took. A head that the copy's events do not give, or whose
//! signature does not verify, leaves the ledger unread. A drive keeps the
//! domain of its ledger, that of its first entry, in Rollway's data folder,
//! and a ledger of another domain is not read.
//!
//! A drive that no account names has the ledger of its own host, which
//! Rollway does not read yet. So the ledger of such a drive holds no key, and
//! says what is missing, and no act of a member counts there. No key of
//! Rollway's settings stands in for it: whoever writes the settings would then
//! say whose yes counts.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write as _};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use rollway_rules::counted::{self, Checked, Holder, Place, StoreHead, Unsure};
use rollway_rules::Standing;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::HeadWords;
use weir_ledger::{At, Principal, Words};
use weir_resident::ledger_head::{HeadError, HeadTake};
use weir_resident::store::{Build, DriveId, Folders, OpenError, OpenStore};
use weir_resident::sync::Attached;
use weir_tree::TreeHash;

use crate::commands::now;
use crate::sign::PublicKey;
use crate::store::cloud::Wait;
use crate::store::drive_store::{keep_read, last_read};
use crate::store::open::{call_labels, store_id, Accounts};
use crate::store::STORE;

/// Why the ledger of a drive that no account names holds no key.
pub const NO_LEDGER: &str = "no account of this computer names the drive, so its ledger is this computer's own, which `timber init` makes, and Rollway does not read that one yet";

/// The domain of the origin of each head that the cloud signs.
const HEADS_DOMAIN: &str = "boomdrive.dev";

/// The word of the address of the key that signs the cloud's heads.
const HEADS_WORD: &str = "boomdrive";

/// The folder of Rollway's data folder that holds the domain of each drive's
/// ledger, in a file of the drive's store's name.
const DOMAINS: &str = "ledgers";

/// How long a take of a head waits for the copy to hold it.
const WITHIN: Duration = Duration::from_secs(10);

/// How long a ledger that was read is used before it is read again, so a
/// command that opens its store more than once reads it once.
const READ_AGAIN: Duration = Duration::from_secs(30);

/// How often an opening looks again while another process holds the copy.
const LOOKS_EVERY: Duration = Duration::from_millis(100);

/// A drive's ledger, as one read of it gives it.
pub trait Ledger: Send + Sync {
    /// What names this read among the reads of the ledger, one line with no
    /// `'`. A store's tables are made again from its log where it changes, so
    /// it changes with each key that the ledger registers or revokes.
    fn named(&self) -> String;

    /// Who holds `key`, a revoked key too: none where the ledger never held
    /// it for a member, or why the ledger does not read.
    fn holder(&self, key: &PublicKey) -> Result<Option<Holder>, String>;

    /// What a member is told first where no act that they sign now counts,
    /// since the ledger does not read or not to its end; none where it does.
    fn unread(&self) -> Option<String> {
        None
    }

    /// From when this read is, where the cloud gave no head of the ledger just
    /// now; none where it did, and where nothing is read.
    fn as_last_read(&self) -> Option<AsLastRead> {
        None
    }

    /// Whether the cloud left the ask for a head without an answer for as long
    /// as the read waited.
    fn is_unanswered(&self) -> bool {
        false
    }

    /// The sizes of the store's heads on which this read's answers turn, each
    /// of which the caller proves by the store's own tree.
    fn turns_on(&self) -> Vec<u64> {
        Vec::new()
    }

    /// The same read, by which no head proves an act that is not a head of
    /// the store's own tree, whose root at each size that it holds `roots`
    /// gives; none where the read stays as it is.
    fn held_to(&self, _roots: &BTreeMap<u64, TreeHash>) -> Option<Arc<dyn Ledger>> {
        None
    }

    /// Checks an event of the drive's store as the rules do
    /// ([`counted::checked`]). The product has no other check; a test of the
    /// tables alone gives its own.
    fn checked(
        &self,
        standing: &Standing,
        name: &str,
        args: &Value,
        place: &Place,
    ) -> Option<Checked> {
        counted::checked(standing, name, args, place, &|key| self.holder(key))
    }
}

/// A ledger that was read up to the last head that the host's copy took, as
/// the cloud gave none just now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsLastRead {
    /// When the cloud last gave this host a head of it, in RFC 3339, or none
    /// where no read kept that.
    pub since: Option<String>,
}

impl AsLastRead {
    fn words(&self) -> String {
        let since = self.since.as_ref().map_or_else(
            || "at a time that this computer did not keep".to_owned(),
            |since| format!("at {since}"),
        );
        format!(
            "The ledger of the members' keys is as last read {since}, as it could not be read from the cloud just now: a key that was revoked since then still counts here."
        )
    }
}

/// What a member is told of the drive's ledger, on a proposal's sheet and with
/// an answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    /// Why no answer, or no new one, counts now; none where they do.
    pub unread: Option<String>,
    /// From when the ledger is, where it was not read just now.
    pub as_last_read: Option<AsLastRead>,
}

impl Told {
    /// What a member is told of `ledger`.
    pub fn of(ledger: &dyn Ledger) -> Told {
        Told {
            unread: ledger.unread(),
            as_last_read: ledger.as_last_read(),
        }
    }

    /// Each thing that a member is told, in words.
    pub fn lines(&self) -> Vec<String> {
        let old = self.as_last_read.as_ref().map(AsLastRead::words);
        self.unread.clone().into_iter().chain(old).collect()
    }

    /// Puts what a member is told into the fields of `json`: nothing where
    /// the ledger was read just now, and to its end.
    pub fn put(&self, json: &mut Value) {
        if let Some(why) = &self.unread {
            json["unread_ledger"] = json!(why);
        }
        if let Some(old) = &self.as_last_read {
            json["ledger_as_last_read"] = json!({"since": old.since});
        }
    }
}

/// A ledger that does not read, with why.
pub struct Unread(pub String);

impl Ledger for Unread {
    /// It names why, since the tables keep that with each act that nothing
    /// can judge.
    fn named(&self) -> String {
        let why = self.0.replace(['\'', '\n', '\r'], " ");
        format!("none: {why}")
    }

    fn holder(&self, _: &PublicKey) -> Result<Option<Holder>, String> {
        Err(self.0.clone())
    }

    fn unread(&self) -> Option<String> {
        Some(format!(
            "No answer counts on this drive now, as its ledger does not read: {}.",
            self.0
        ))
    }
}

/// The heads of the drive's own store that its ledger holds.
#[derive(Clone, Default)]
struct Heads {
    /// Each head with its root in base64, as the ledger holds it.
    held: Vec<(StoreHead, String)>,
    /// The entry of the ledger up to which a head can change an answer: that
    /// of its last key, or no entry where the ledger was not read to its
    /// end, since each key then counts by the largest head.
    turns_at: Option<u64>,
    /// The entries of the heads that are no head of the store's own tree.
    unproved: BTreeSet<u64>,
    /// Those of `unproved` that hold more events than the host's copy of the
    /// store, so that nothing says yet whether they are its own.
    ahead: BTreeSet<u64>,
}

/// Why nothing judges an act by a key that the ledger revoked after a head
/// that the host's copy of the store does not reach.
const AHEAD: &str = "the ledger holds a head of more of the store than this computer's copy of it does, so nothing says yet whether the act came before its key was revoked";

impl Heads {
    /// The heads that can change an answer.
    fn turned_on(&self) -> impl Iterator<Item = &(StoreHead, String)> {
        let turns = |entry| self.turns_at.is_none_or(|last| entry < last);
        self.held.iter().filter(move |(head, _)| turns(head.entry))
    }

    /// The same heads, held to the store's own tree, whose root at each size
    /// that it holds `roots` gives.
    fn held_to(&self, roots: &BTreeMap<u64, TreeHash>) -> Heads {
        let is_proved = |(head, root): &(StoreHead, String)| {
            let own = roots.get(&head.size);
            own.is_some_and(|own| STANDARD.encode(own.0) == *root)
        };
        let unproved = self.turned_on().filter(|head| !is_proved(head));
        let ahead = self.turned_on();
        let ahead = ahead.filter(|(head, _)| !roots.contains_key(&head.size));
        Heads {
            ahead: ahead.map(|(head, _)| head.entry).collect(),
            unproved: unproved.map(|(head, _)| head.entry).collect(),
            ..self.clone()
        }
    }

    /// The holder of a key of `member`, which the ledger registered at the
    /// entry `registered` and revoked at `revoked`. A head that is not proved
    /// makes no act count. An act that it says the store held before the key
    /// was registered does not count by the key either. Where the ledger
    /// revoked the key after a head that the host's copy does not reach, no
    /// act past the proved heads can be judged, and none is taken as past the
    /// revocation.
    fn holder(
        &self,
        member: String,
        registered: u64,
        revoked: Option<u64>,
        incomplete: Option<&str>,
    ) -> Holder {
        let held = |takes: &dyn Fn(&StoreHead) -> bool| -> Vec<StoreHead> {
            let heads = self.held.iter().map(|(head, _)| *head);
            heads.filter(|head| takes(head)).collect()
        };
        let proved = held(&|head| !self.unproved.contains(&head.entry));
        let before = held(&|head| head.entry < registered);
        let before = before.iter().map(|head| head.size).max();
        let holder = Holder::of(member, registered, revoked, &proved, incomplete);
        let after = before.unwrap_or_default();
        let is_ahead = |revoked: u64| self.ahead.iter().any(|entry| *entry < revoked);
        match holder.until.filter(|_| revoked.is_some_and(is_ahead)) {
            Some(past) => Holder {
                after,
                until: None,
                unsure: Some(Unsure {
                    past,
                    why: AHEAD.to_owned(),
                }),
                ..holder
            },
            None => Holder { after, ..holder },
        }
    }

    /// What names the heads that are not proved, or nothing where each is.
    fn named(&self) -> String {
        let entries: Vec<String> = self.unproved.iter().map(u64::to_string).collect();
        match entries.as_slice() {
            [] => String::new(),
            entries => format!(", no head of the store at {}", entries.join(" ")),
        }
    }
}

/// An account's ledger, as the host's copy holds it up to its last head.
#[derive(Clone)]
struct OfAccount {
    ledger: Arc<weir_ledger::Ledger>,
    named: String,
    heads: Heads,
    as_last_read: Option<AsLastRead>,
    is_unanswered: bool,
}

impl Ledger for OfAccount {
    fn named(&self) -> String {
        format!("{}{}", self.named, self.heads.named())
    }

    fn unread(&self) -> Option<String> {
        let stop = self.ledger.stop()?;
        Some(format!(
            "No new answer counts on this drive now, as its ledger is not read to its end: {stop}."
        ))
    }

    fn as_last_read(&self) -> Option<AsLastRead> {
        self.as_last_read.clone()
    }

    fn is_unanswered(&self) -> bool {
        self.is_unanswered
    }

    fn turns_on(&self) -> Vec<u64> {
        let heads = self.heads.turned_on();
        heads.map(|(head, _)| head.size).collect()
    }

    fn held_to(&self, roots: &BTreeMap<u64, TreeHash>) -> Option<Arc<dyn Ledger>> {
        Some(Arc::new(OfAccount {
            heads: self.heads.held_to(roots),
            ..self.clone()
        }))
    }

    fn holder(&self, key: &PublicKey) -> Result<Option<Holder>, String> {
        let answer = self.ledger.holder(key, At::Head);
        let answer = answer.map_err(|behind| behind.to_string())?;
        match (answer.value, answer.stale) {
            (Some(held), stop) => Ok(match held.principal {
                Principal::Member(member) => Some(self.heads.holder(
                    member,
                    held.registered,
                    held.revoked,
                    stop.map(|stop| stop.to_string()).as_deref(),
                )),
                Principal::Machine(_) | Principal::Host(_) => None,
            }),
            (None, None) => Ok(None),
            (None, Some(stop)) => Err(stop.to_string()),
        }
    }
}

/// A ledger as it was last read, and when.
type LastRead = Arc<Mutex<Option<(Instant, Arc<dyn Ledger>)>>>;

/// Where a drive's ledger is read from.
#[derive(Clone)]
pub enum Source {
    /// The one that is given.
    Given(Arc<dyn Ledger>),
    /// The ledger of the account of these that names the drive.
    Host {
        accounts: Accounts,
        /// The last read, with when it was.
        read: LastRead,
    },
}

impl Source {
    /// The ledger of the account of `accounts` that names the drive.
    pub fn host(accounts: Accounts) -> Source {
        Source::Host {
            accounts,
            read: Arc::default(),
        }
    }

    /// The ledger of a host that holds no copy of one.
    pub fn none() -> Source {
        Source::Given(Arc::new(Unread(NO_LEDGER.to_owned())))
    }

    /// The ledger of `drive`, whose copy lies in Rollway's `folders` and
    /// opens with `build`, trying again for up to `held_for` while another
    /// process holds it, and waits for the cloud's newest head as `wait` says.
    pub async fn read(
        &self,
        folders: &Folders,
        drive: &DriveId,
        build: &Build,
        held_for: Duration,
        wait: Wait,
    ) -> Arc<dyn Ledger> {
        let (accounts, kept) = match self {
            Source::Given(ledger) => return ledger.clone(),
            Source::Host { accounts, read } => (accounts, read),
        };
        let last = kept.lock().unwrap_or_else(PoisonError::into_inner).clone();
        if let Some((_, ledger)) = last.filter(|(at, _)| at.elapsed() < READ_AGAIN) {
            return ledger;
        }
        let ledger: Arc<dyn Ledger> = match accounts.ledger_of(drive) {
            None => Arc::new(Unread(NO_LEDGER.to_owned())),
            Some(attached) => {
                let store = Store {
                    drive,
                    is_synced: accounts.naming(drive).is_some(),
                    wait,
                };
                match of_account(folders, store, build, attached, &words(), held_for).await {
                    Ok(ledger) => Arc::new(ledger),
                    Err(why) => Arc::new(Unread(why)),
                }
            }
        };
        let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
        *kept = Some((Instant::now(), ledger.clone()));
        ledger
    }
}

/// The words that weir's reader takes from Rollway: those of the cloud's
/// heads and of the calls that a host signs.
fn words() -> Words {
    let heads = HeadWords::new(HEADS_DOMAIN, HEADS_WORD).expect("the heads' words are words");
    Words::new(heads, call_labels())
}

/// The store whose heads a read of the ledger takes.
#[derive(Clone, Copy)]
struct Store<'a> {
    drive: &'a DriveId,
    /// Whether the store has an object in the cloud, which alone then writes
    /// its heads. Any host of the account can write a head that names itself.
    is_synced: bool,
    /// How the read waits for the cloud's newest head.
    wait: Wait,
}

/// The ledger of the account that `attached` names, read by `words` for
/// `store`, or why it does not read.
async fn of_account(
    folders: &Folders,
    store: Store<'_>,
    build: &Build,
    attached: Attached,
    words: &Words,
    held_for: Duration,
) -> Result<OfAccount, String> {
    let attachment = match weir_attach::read_attachment(&attached.host_toml) {
        Ok(Some(attachment)) => attachment,
        Ok(None) => {
            return Err(format!(
                "{} attached this computer to the drive's account, and is gone",
                attached.host_toml.display()
            ))
        }
        Err(error) => return Err(error.to_string()),
    };
    let account = &attachment.account_id;
    let unread =
        |why: String| format!("the host's copy of the ledger of {account} does not read: {why}");
    let (tasks, stop) = (TaskTracker::new(), CancellationToken::new());
    let started = Instant::now();
    let opened = loop {
        let mut opening = weir_ledger::opening(folders, account, build.clone());
        opening.attached = Some(attached.clone());
        match weir_resident::store::open(opening, &tasks, stop.child_token()).await {
            Err(OpenError::Held(_) | OpenError::LiveStoreHeld { .. })
                if started.elapsed() < held_for =>
            {
                tokio::time::sleep(LOOKS_EVERY).await;
            }
            opened => break opened.map_err(|error| unread(error.to_string())),
        }
    };
    let read = match opened {
        Ok(copy) => {
            let read = read_copy(&copy, store, &attachment.host_id, words, &folders.state).await;
            // A lock still held at the end goes with the process, and what
            // was read stands.
            let _ = copy.shut().await;
            let domain = folders.data.join(DOMAINS).join(store_id(store.drive));
            read.and_then(|read| {
                hold_domain(&domain, read.ledger.domain())?;
                Ok(read)
            })
            .map_err(unread)
        }
        Err(why) => Err(why),
    };
    stop.cancel();
    tasks.close();
    tasks.wait().await;
    read
}

/// Holds the drive's ledger to the domain that `file` keeps, `domain` being
/// that of the ledger as it reads: the first one read is kept, and any other
/// is refused, since its keys are of other members.
fn hold_domain(file: &Path, domain: Option<&str>) -> Result<(), String> {
    let named = file.display();
    let kept = match std::fs::read_to_string(file) {
        Ok(kept) => kept,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let Some(domain) = domain else { return Ok(()) };
            let keep = || {
                let folder = file.parent().unwrap_or(Path::new("."));
                std::fs::create_dir_all(folder)?;
                let mut beside = tempfile::NamedTempFile::new_in(folder)?;
                writeln!(beside, "{domain}")?;
                match beside.persist_noclobber(file) {
                    // Another process kept one first, which is held to next.
                    Err(error) if error.error.kind() != io::ErrorKind::AlreadyExists => {
                        Err(error.error)
                    }
                    _ => std::fs::read_to_string(file),
                }
            };
            keep().map_err(|error| format!("{named} does not keep its domain: {error}"))?
        }
        Err(error) => {
            return Err(format!(
                "{named}, which keeps its domain, does not read: {error}"
            ))
        }
    };
    let kept = kept.trim();
    if domain == Some(kept) {
        return Ok(());
    }
    Err(format!(
        "it is of the domain {}, and the drive's ledger is of {kept}, as {named} keeps it; remove that file only where the drive moved to another account",
        domain.unwrap_or("none")
    ))
}

/// The ledger that `copy` holds up to the newest head that it can take, for
/// `store` on the host `host`, whose state folder `state` keeps when the cloud
/// last gave a head.
async fn read_copy(
    copy: &OpenStore,
    store: Store<'_>,
    host: &str,
    words: &Words,
    state: &Path,
) -> Result<OfAccount, String> {
    // The last head stays where the cloud gives no newer one, and weir's read
    // says where the copy never took one. A head that was given and is not
    // the copy's says that the two do not agree, and then nothing says which
    // of them holds the members' keys.
    let since = last_read(state, copy.id());
    let within = store.wait.bound(WITHIN, since.is_some());
    let take = copy.take_ledger_head(words.head(), within);
    // weir bounds the wait for the copy by `within`, and its calls by a limit
    // of its own, so a shorter wait ends both here.
    let taken = if within < WITHIN {
        let taken = tokio::time::timeout(within, take).await;
        taken.unwrap_or_else(|_| {
            Err(HeadError::AtLimit {
                store: copy.id().to_owned(),
                limit: within,
            })
        })
    } else {
        take.await
    };
    if let Err(error @ (HeadError::Refused(_) | HeadError::NotChecked { .. })) = &taken {
        return Err(error.to_string());
    }
    let as_last_read = match &taken {
        // A moment that is not kept leaves the one before it, so a later read
        // says an older time and nothing untrue.
        Ok(HeadTake::Taken { .. } | HeadTake::Kept { .. }) => {
            let _ = keep_read(state, copy.id(), now());
            None
        }
        Ok(HeadTake::NoSnapshot) | Err(_) => Some(AsLastRead { since }),
    };
    let is_unanswered = matches!(taken, Err(HeadError::AtLimit { .. }));
    let ledger = weir_ledger::Ledger::read(copy, words).map_err(|unread| match &taken {
        Err(error) => format!("{unread}: {error}"),
        Ok(_) => unread.to_string(),
    })?;
    let keys: Vec<&str> = weir_ledger::spoken()
        .names
        .iter()
        .copied()
        .filter(|name| name.contains("Key"))
        .collect();
    let size = ledger.head().size;
    let events = copy.events(&keys).map_err(|error| error.to_string())?;
    let numbers = events
        .iter()
        .filter_map(|event| u64::try_from(event.number).ok());
    let last_key = numbers.filter(|number| *number <= size).max();
    // The key events that a stop hides are not read, so it names the read too.
    let stop = ledger.stop();
    let stop = stop.map(|stop| format!(", read up to entry {}", stop.number));
    let writer = (!store.is_synced).then_some(host);
    let is_ours = |head: &&weir_ledger::StoreHead| {
        head.store == STORE && head.drive == store.drive.as_str() && head.host.as_deref() == writer
    };
    let heads = ledger.heads().iter().filter(is_ours).map(|head| {
        let (entry, size) = (head.entry, head.size);
        (StoreHead { entry, size }, head.root.clone())
    });
    Ok(OfAccount {
        heads: Heads {
            held: heads.collect(),
            turns_at: match stop {
                Some(_) => None,
                None => Some(last_key.unwrap_or_default()),
            },
            unproved: BTreeSet::new(),
            ahead: BTreeSet::new(),
        },
        named: format!(
            "{} at entry {}{}",
            copy.id(),
            last_key.unwrap_or_default(),
            stop.unwrap_or_default()
        ),
        ledger: Arc::new(ledger),
        as_last_read,
        is_unanswered,
    })
}

/// The member for whom `ledger` holds `key` now, or why none is read. Each
/// refusal names the key's fingerprint, and ends with `then`, what the
/// person does instead.
pub fn member(ledger: &dyn Ledger, key: &PublicKey, then: &str) -> Result<String, String> {
    let fingerprint = crate::sign::fingerprint(key);
    match ledger.holder(key) {
        Ok(Some(Holder {
            member,
            until: None,
            unsure: None,
            ..
        })) => Ok(member),
        Ok(Some(Holder {
            until: None,
            unsure: Some(unsure),
            ..
        })) => Err(format!(
            "{}, so nothing says whether the key {fingerprint} still stands; {then}",
            unsure.why
        )),
        Ok(Some(holder)) => Err(format!(
            "the drive's ledger revoked the key {fingerprint} of {}; {then}",
            holder.member
        )),
        Ok(None) => Err(format!(
            "the drive's ledger holds the key {fingerprint} for no member; {then}"
        )),
        Err(why) => Err(format!(
            "{why}, so it reads no member for the key {fingerprint}; {then}"
        )),
    }
}

/// A ledger of a test, which holds the keys that the test gives.
#[cfg(test)]
pub(crate) mod given {
    use super::*;
    use crate::sign::soft::{Made, SoftKey};
    use crate::store::tables::tests::SIGNATURE;

    /// The member of the key made in software of the seed `seed`, in a
    /// ledger of [`Given::members`].
    pub(crate) fn member_of(seed: u8) -> String {
        format!("mbr-00000000-0000-4000-8000-{seed:012x}")
    }

    /// The member who approves a test's plan with [`a_key`].
    pub(crate) const ADA: &str = "mbr-ada";

    /// The security key of [`ADA`], made in software.
    pub(crate) fn a_key() -> SoftKey {
        SoftKey::new(Made::Ed25519Sk, 9)
    }

    /// The keys that a test gives. It counts an act that carries
    /// [`SIGNATURE`], which no key made, as a test of the plan alone writes
    /// one, and holds every other to the rules' check.
    #[derive(Clone, Default)]
    pub(crate) struct Given {
        pub(crate) keys: Vec<(PublicKey, Holder)>,
        pub(crate) as_last_read: Option<AsLastRead>,
    }

    impl Given {
        /// A key of each of `members` that stands.
        pub(crate) fn standing(members: &[(PublicKey, &str)]) -> Given {
            let keys = members.iter().map(|(key, member)| {
                let member = (*member).to_owned();
                (
                    key.clone(),
                    Holder {
                        member,
                        after: 0,
                        until: None,
                        unsure: None,
                    },
                )
            });
            Given {
                keys: keys.collect(),
                as_last_read: None,
            }
        }

        /// The first four security keys that a test makes in software, each
        /// of its own member, and the key of [`ADA`].
        pub(crate) fn members() -> Given {
            let ada = Given::standing(&[(a_key().public_key(), ADA)]).keys;
            let keys = [Made::Ed25519Sk, Made::EcdsaSk]
                .into_iter()
                .flat_map(|made| {
                    (1..=4).map(move |seed| {
                        let member = member_of(seed);
                        let key = SoftKey::new(made, seed).public_key();
                        (
                            key,
                            Holder {
                                member,
                                after: 0,
                                until: None,
                                unsure: None,
                            },
                        )
                    })
                });
            Given {
                keys: keys.chain(ada).collect(),
                as_last_read: None,
            }
        }
    }

    impl Ledger for Given {
        fn named(&self) -> String {
            let names = self.keys.iter().map(|(key, holder)| {
                let key = crate::sign::fingerprint(key);
                format!(
                    "{key} {} {} {:?}",
                    holder.member, holder.after, holder.until
                )
            });
            names.collect::<Vec<_>>().join(", ")
        }

        fn as_last_read(&self) -> Option<AsLastRead> {
            self.as_last_read.clone()
        }

        fn holder(&self, key: &PublicKey) -> Result<Option<Holder>, String> {
            let mut keys = self.keys.iter();
            let held = keys.find(|(held, _)| held.key_data() == key.key_data());
            Ok(held.map(|(_, holder)| holder.clone()))
        }

        fn checked(
            &self,
            standing: &Standing,
            name: &str,
            args: &Value,
            place: &Place,
        ) -> Option<Checked> {
            if args["signature"] == SIGNATURE {
                return None;
            }
            counted::checked(standing, name, args, place, &|key| self.holder(key))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::given::Given;
    use super::*;
    use crate::sign::soft::{Made, SoftKey};
    use crate::store::open::tests::{build, folders};
    use weir_resident::kit::cloud::DOMAIN;
    use weir_resident::kit::{self, Cloud, Setup};

    /// The first domain that a drive's ledger gives is kept, and then no
    /// other, nor none.
    #[test]
    fn a_drive_keeps_the_domain_of_its_ledger() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("ledgers/rollway_d1");
        assert_eq!(hold_domain(&file, None), Ok(()));
        assert!(!file.exists());
        for (domain, holds) in [
            (Some("sha256:a"), true),
            (Some("sha256:a"), true),
            (Some("sha256:b"), false),
            (None, false),
        ] {
            assert_eq!(hold_domain(&file, domain).is_ok(), holds, "{domain:?}");
            assert_eq!(std::fs::read_to_string(&file).unwrap(), "sha256:a\n");
        }
    }

    /// The heads of a store whose tree has the roots `roots`, at the entries 2
    /// and 4 of a ledger that registers a key at 1, revokes it at 5, and
    /// registers another at 3: the acts by the first that count are those of
    /// the largest head that is the tree's own, and none by the second that
    /// either head before it holds. Where the tree does not reach a head yet,
    /// nothing judges an act by the first past the head that it does.
    #[test]
    fn a_head_that_is_not_the_stores() {
        let root = |fill: u8| TreeHash([fill; 32]);
        let head = |entry, size, fill: u8| {
            let written = STANDARD.encode(root(fill).0);
            (StoreHead { entry, size }, written)
        };
        let heads = Heads {
            held: vec![head(2, 3, 3), head(4, 9, 9)],
            turns_at: Some(5),
            unproved: BTreeSet::new(),
            ahead: BTreeSet::new(),
        };
        let cases = [
            // Each is the tree's own.
            (vec![(3, root(3)), (9, root(9))], 9, 3, ""),
            // The tree has another root at the second, or no event there.
            (vec![(3, root(3)), (9, root(8))], 3, 3, "store at 4"),
            (vec![(3, root(3))], 3, 3, "store at 4"),
            (vec![(3, root(2)), (9, root(8))], 0, 3, "store at 2 4"),
        ];
        for (roots, until, after, named) in cases {
            let sizes = roots.len();
            let held = heads.held_to(&roots.into_iter().collect());
            assert!(held.named().ends_with(named), "{}", held.named());
            assert_eq!(held.named().is_empty(), named.is_empty());
            let first = held.holder("mbr-ada".to_owned(), 1, Some(5), None);
            assert_eq!(first.after, 0);
            let past = first.unsure.map(|unsure| unsure.past);
            let is_ahead = sizes == 1;
            assert_eq!(first.until, (!is_ahead).then_some(until));
            assert_eq!(past, is_ahead.then_some(until));
            let second = held.holder("mbr-sam".to_owned(), 3, None, None);
            assert_eq!((second.after, second.until), (after, None));
        }
    }

    /// The host's copy of an account's ledger, from a stand-in for the cloud:
    /// it holds a member's key, and no other, and of a synced store the heads
    /// that its object wrote and none that a host did. It holds the key still
    /// where the cloud then gives no head. It does not read where the drive
    /// keeps another domain, nor where the cloud's head is signed by another
    /// key than the cloud serves. The two meet on a socket, so the test runs on
    /// the real clock.
    #[test]
    fn the_copy_of_an_accounts_ledger() {
        kit::run(Setup::default(), |kit| async move {
            tokio::time::resume();
            let cloud = Cloud::serve().await;
            let key = SoftKey::new(Made::EcdsaSk, 1).public_key();
            let ada = given::member_of(1);
            cloud.write(
                "v1.FirstKeyRegistered",
                serde_json::json!({
                    "member": ada,
                    "credential": "credential-1",
                    "key": key.to_openssh().unwrap(),
                    "signedIn": "2026-12-14T08:00:00Z",
                    "at": "2026-12-14T09:00:00Z",
                }),
            );
            let drive = DriveId::new("7c9e6679-7425-40de-944b-e07fc1f90ae7").unwrap();
            let head = |size: u64| {
                serde_json::json!({
                    "store": STORE,
                    "drive": drive.as_str(),
                    "size": size,
                    "root": STANDARD.encode([7; 32]),
                    "checkpoint": "a note",
                    "at": "2026-12-14T10:00:00Z",
                })
            };
            cloud.write("v1.HourlyHeadWritten", head(2));
            let mut hosts = head(40);
            hosts["host"] = serde_json::json!("hst-21fe31dfa154a261626bf854046fd227");
            cloud.write("v1.HeadWritten", hosts);
            let words = Words::new(HeadWords::new(DOMAIN, "example").unwrap(), call_labels());
            let host = kit.state().join("host");
            std::fs::create_dir_all(&host).unwrap();
            let other = SoftKey::new(Made::EcdsaSk, 2).public_key();
            let store = Store {
                drive: &drive,
                is_synced: true,
                wait: Wait::Whole,
            };
            let (folders, build) = (folders(&kit), build());
            let read = || {
                let attached = cloud.attached(&host, "acct-1");
                of_account(&folders, store, &build, attached, &words, Duration::ZERO)
            };
            for gives_a_head in [true, false] {
                if !gives_a_head {
                    cloud.serve_key_of([9; 32]);
                    let refused = read().await.err().unwrap();
                    assert!(refused.contains("does not read"), "{refused}");
                    cloud.keep_no_snapshot();
                }
                let ledger = read().await.unwrap_or_else(|why| panic!("{why}"));
                let holder = Holder {
                    member: ada.clone(),
                    after: 0,
                    until: None,
                    unsure: None,
                };
                assert_eq!(ledger.holder(&key), Ok(Some(holder)));
                assert_eq!(ledger.holder(&other), Ok(None));
                let sizes: Vec<u64> = ledger
                    .heads
                    .held
                    .iter()
                    .map(|(head, _)| head.size)
                    .collect();
                assert_eq!(sizes, [2]);

                // It says from when it is only where the cloud gave no head.
                let kept = last_read(&folders.state, "ledger_acct-1");
                assert!(kept.is_some());
                let told = Told::of(&ledger);
                let old = (!gives_a_head).then_some(AsLastRead { since: kept });
                assert_eq!(told.as_last_read, old);
                assert_eq!(told.lines().len(), usize::from(!gives_a_head));
            }

            let file = folders.data.join(DOMAINS).join(store_id(&drive));
            let kept = std::fs::read_to_string(&file).unwrap();
            std::fs::write(&file, "sha256:another\n").unwrap();
            let refused = read().await.err().unwrap();
            assert!(refused.contains("sha256:another"), "{refused}");
            assert!(refused.contains(kept.trim()), "{refused}");
            std::fs::write(&file, kept).unwrap();
            assert!(read().await.is_ok());
        });
    }

    /// A key that no member holds, one that stands, one revoked, one of a
    /// ledger that was not read to its end, and a host with no copy: the
    /// member, or why none is read.
    #[test]
    fn the_member_of_a_key() {
        let key = SoftKey::new(Made::Ed25519Sk, 1).public_key();
        let ledger = Given::standing(&[(key.clone(), "mbr-ada")]);
        assert_eq!(member(&ledger, &key, "stop"), Ok("mbr-ada".to_owned()));

        let mut unsure = ledger.clone();
        unsure.keys[0].1.unsure = Some(Unsure {
            past: 4,
            why: "the read stopped".to_owned(),
        });
        let mut revoked = ledger;
        revoked.keys[0].1.until = Some(4);
        let none = Given::default();
        let no_copy = Unread(NO_LEDGER.to_owned());
        let ledgers: [(&dyn Ledger, &str); 4] = [
            (&unsure, "the read stopped"),
            (&revoked, "revoked"),
            (&none, "for no member"),
            (&no_copy, NO_LEDGER),
        ];
        for (ledger, why) in ledgers {
            let words = member(ledger, &key, "stop").unwrap_err();
            assert!(words.contains(why), "{words}");
            assert!(words.contains(&crate::sign::fingerprint(&key)), "{words}");
            assert!(words.ends_with("; stop"), "{words}");
        }
    }
}
