//! The ledger of a drive, which says whose key signed an act and whether
//! the key counts for it: Rollway reads the member from the key, never from
//! its settings, an option or the act's own words
//! (who-signed-is-read-from-the-key;
//! rollway-signs-with-the-key-that-timber-names;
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
//! A drive that no account names has the ledger of its own computer, which
//! timber alone opens. Rollway asks timber for its entries at each read,
//! judges them through weir's reader, and keeps none
//! (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
//! It keeps the ledger's domain for each drive, and how far it last took the
//! ledger, and refuses one that does not go on from there. The ledger holds
//! one person, its owner, whose plain SSH key counts too, and a machine's key
//! signs no person's act. Where the computer has no ledger, no act of a member
//! counts, and no setting stands in for it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use rollway_rules::counted::{self, a_machines, Checked, Holder, Keys, Place, StoreHead, Unsure};
use rollway_rules::Standing;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{Attachment, HeadWords};
use weir_ledger::{At, HeadAt, HeadWriter, Held, Known, LogEntry, Principal, Words};
use weir_resident::ledger_head::{HeadError, HeadTake};
use weir_resident::store::{Build, DriveId, Folders, OpenError, OpenStore};
use weir_resident::sync::Attached;
use weir_tree::TreeHash;

use crate::commands::now;
use crate::sign::PublicKey;
use crate::store::cloud::{self, Wait};
use crate::store::drive_store::{keep_read, last_read};
use crate::store::led::Handed;
use crate::store::open::{call_labels, store_id, Accounts};
use crate::store::STORE;
use crate::timber::{has_no_own_key, Answer, Ask, HandedOver, HeldHead, Question};

/// The entry of the ledger that holds a store's head as a computer wrote it.
const HEAD_WRITTEN: &str = "v1.HeadWritten";

/// Why no act counts on a drive that no account names, on a computer that has
/// no ledger of its own.
pub const NO_LEDGER: &str = "no account of this computer names the drive, so its ledger is this computer's own, and it has none yet: make it with `timber init --key <file>`, where <file> is your SSH key";

/// Why no act counts where the folder of the computer's accounts is unknown.
const NO_FOLDER: &str = "nothing says whether an account of this computer names the drive: neither XDG_CONFIG_HOME nor HOME names the folder of its accounts";

/// The domain of the origin of each head that the cloud signs.
const HEADS_DOMAIN: &str = "boomdrive.dev";

/// The word of the address of the key that signs the cloud's heads.
const HEADS_WORD: &str = "boomdrive";

/// The folder of Rollway's data folder that holds the domain of each drive's
/// ledger, in a file of the drive's store's name.
const DOMAINS: &str = "ledgers";

/// The folder of [`DOMAINS`] that holds what Rollway keeps of this computer's
/// own ledger: its domain for each drive that counts by it, in a file of the
/// drive's store's name, and [`LAST`].
const OWN: &str = "own";

/// The file of [`OWN`] that holds how far the computer's own ledger was last
/// taken: its domain, its size and its root.
const LAST: &str = "last.json";

/// How often timber is asked again for the computer's own ledger, where
/// another process took more of it during the read.
const ASKS: usize = 4;

/// What the person does where the computer's own ledger is not the one that
/// Rollway took before.
const RESTORE: &str = "restore timber's data folder from its backup";

/// What the person does where a drive's ledger is of another account.
const MOVED: &str = "remove that file only where the drive moved to another account";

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

    /// Why nothing of the ledger reads, or none where it does.
    fn why(&self) -> Option<&str> {
        None
    }

    /// Whether this is a computer's own ledger, which takes the plain SSH key
    /// of its owner.
    fn is_own(&self) -> bool {
        false
    }

    /// The heads of the drive's store that a computer's own ledger holds, in
    /// the ledger's order; none of another ledger, and where it does not read.
    fn own_heads(&self) -> Option<Vec<OwnHead>> {
        None
    }

    /// The machine that `key` is or was of, in a computer's own ledger.
    fn machine(&self, _key: &PublicKey) -> Option<String> {
        None
    }

    /// Checks all of an event but its signature, which `key` is yet to make,
    /// as the rules do ([`counted::follows`]).
    fn follows(
        &self,
        standing: &Standing,
        name: &str,
        args: &Value,
        place: &Place,
        key: &PublicKey,
    ) -> Checked {
        let holders = |key: &PublicKey| self.holder(key);
        let machines = |key: &PublicKey| self.machine(key);
        let keys = if self.is_own() {
            Keys::of_computer(&holders, &machines)
        } else {
            Keys::of_account(&holders)
        };
        counted::follows(standing, name, args, place, key, keys)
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
        let holders = |key: &PublicKey| self.holder(key);
        let machines = |key: &PublicKey| self.machine(key);
        let keys = if self.is_own() {
            Keys::of_computer(&holders, &machines)
        } else {
            Keys::of_account(&holders)
        };
        counted::checked(standing, name, args, place, keys)
    }
}

/// A ledger that was read up to the last head that the host's copy took, as
/// the cloud gave none just now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsLastRead {
    /// When the cloud last gave this host a head of it, in RFC 3339, or none
    /// where no read kept that.
    pub since: Option<String>,
    /// Whether the computer keeps no key for the cloud, by which it could ask
    /// for a newer one.
    pub has_no_key: bool,
}

impl AsLastRead {
    fn words(&self) -> String {
        let since = self.since.as_ref().map_or_else(
            || "at a time that this computer did not keep".to_owned(),
            |since| format!("at {since}"),
        );
        let why = if self.has_no_key {
            "this computer has no key for the cloud"
        } else {
            "it could not be read from the cloud just now"
        };
        format!(
            "The ledger of the members' keys is as last read {since}, as {why}: a key that was revoked since then still counts here."
        )
    }
}

/// One thing that a member is told, with the command that helps where one does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub words: String,
    /// The command to copy, which stands on a line of its own.
    pub command: Option<&'static str>,
}

impl Line {
    /// What a signed act that counts is told as where this computer has no key
    /// of its own, with which timber would write the store's head.
    pub fn no_own_key() -> Line {
        Line {
            words: "What you signed counts. If you revoke your key, it stops counting: this computer has no key of its own yet.".to_owned(),
            command: Some("timber init --key <file>"),
        }
    }
}

impl From<String> for Line {
    fn from(words: String) -> Line {
        Line {
            words,
            command: None,
        }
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
    /// That what is shown holds an act of the member's that counts and is not
    /// for good yet; none where each is.
    pub not_for_good: Option<NotForGood>,
}

/// A head of the drive's store in the computer's own ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnHead {
    pub head: HeldHead,
    /// When timber wrote it, as the ledger holds it; empty where it says none.
    pub at: String,
}

/// An act that a member signed counts, and no head of the store that covers it
/// is in the computer's own ledger yet
/// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotForGood {
    /// Why timber did not take the head that was given last, or why none can
    /// be given; none where nothing says so.
    pub why: Option<String>,
    /// Whether Rollway gives timber a head that covers it after its writes.
    pub is_given_again: bool,
}

impl NotForGood {
    /// What the member is told.
    fn line(&self) -> Line {
        let why = self.why.as_deref().unwrap_or_default();
        if has_no_own_key(why) {
            return Line::no_own_key();
        }
        Line::from(self.words(why.trim_end_matches('.')))
    }

    /// The same in words, with `why` as timber or Rollway gives it.
    fn words(&self, why: &str) -> String {
        if !self.is_given_again {
            return format!(
                "What you signed here counts only while your key stands, and is not for good yet: {why}."
            );
        }
        let last = if why.is_empty() {
            String::new()
        } else {
            format!(" The last time timber did not take it: {why}.")
        };
        format!(
            "What you signed here counts, and is not for good yet: timber has not written it into this computer's ledger of keys. Until then it counts only while your key stands. Rollway gives it to timber after each write, until timber takes it.{last}"
        )
    }
}

impl Told {
    /// What a member is told of `ledger`.
    pub fn of(ledger: &dyn Ledger) -> Told {
        Told {
            unread: ledger.unread(),
            as_last_read: ledger.as_last_read(),
            not_for_good: None,
        }
    }

    /// Each thing that a member is told.
    pub fn lines(&self) -> Vec<Line> {
        let old = self.as_last_read.as_ref().map(AsLastRead::words);
        let not_for_good = self.not_for_good.as_ref().map(NotForGood::line);
        let unread = self.unread.clone().into_iter();
        let words = unread.chain(old).map(Line::from);
        words.chain(not_for_good).collect()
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
        if let Some(not) = &self.not_for_good {
            json["not_for_good"] = json!({"why": not.why});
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

    fn why(&self) -> Option<&str> {
        Some(&self.0)
    }
}

/// This computer's own ledger, where it does not read, with why. A plain SSH
/// key can be its owner's, so nothing judges an act by one either.
pub struct UnreadOwn(Unread);

impl UnreadOwn {
    /// The ledger that does not read for `why`.
    pub fn new(why: String) -> UnreadOwn {
        UnreadOwn(Unread(why))
    }
}

impl Ledger for UnreadOwn {
    fn named(&self) -> String {
        self.0.named()
    }

    fn holder(&self, key: &PublicKey) -> Result<Option<Holder>, String> {
        self.0.holder(key)
    }

    fn unread(&self) -> Option<String> {
        self.0.unread()
    }

    fn why(&self) -> Option<&str> {
        self.0.why()
    }

    fn is_own(&self) -> bool {
        true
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

/// A ledger that was read: an account's, as the host's copy holds it up to
/// its last head, or this computer's own, as timber gave its entries.
#[derive(Clone)]
struct AsRead {
    /// Whether it is this computer's own.
    is_own: bool,
    ledger: Arc<weir_ledger::Ledger>,
    named: String,
    heads: Heads,
    /// When timber wrote each head of a computer's own ledger, by its entry;
    /// none of an account's.
    written: BTreeMap<u64, String>,
    as_last_read: Option<AsLastRead>,
    is_unanswered: bool,
}

impl Ledger for AsRead {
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
        Some(Arc::new(AsRead {
            heads: self.heads.held_to(roots),
            ..self.clone()
        }))
    }

    fn is_own(&self) -> bool {
        self.is_own
    }

    fn own_heads(&self) -> Option<Vec<OwnHead>> {
        let heads = self.heads.held.iter().map(|(head, root)| OwnHead {
            head: HeldHead {
                size: head.size,
                root: root.clone(),
            },
            at: self.written.get(&head.entry).cloned().unwrap_or_default(),
        });
        self.is_own.then(|| heads.collect())
    }

    fn machine(&self, key: &PublicKey) -> Option<String> {
        let held = self.ledger.holder(key, At::Head).ok()?.value?;
        match held.principal {
            Principal::Machine(name) => Some(name),
            Principal::Member(_) | Principal::Host(_) => None,
        }
    }

    /// Of this computer's own ledger, whose one person is its owner, the
    /// owner's keys alone are a member's
    /// (a-local-trust-domain-holds-one-person-its-owner).
    fn holder(&self, key: &PublicKey) -> Result<Option<Holder>, String> {
        let answer = self.ledger.holder(key, At::Head);
        let answer = answer.map_err(|behind| behind.to_string())?;
        let owner = self.ledger.owner();
        let is_owners = |held: &Held| owner.as_ref() == Some(&held.principal);
        match (answer.value, answer.stale) {
            (Some(held), _) if self.is_own && !is_owners(&held) => Ok(None),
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

/// timber, with the last answer to the ask for the ledger, which a command hands to
/// the resident.
pub struct Heard {
    timber: Arc<dyn Ask>,
    said: Mutex<Option<Answer>>,
}

impl Heard {
    fn said(&self) -> Option<Answer> {
        self.said
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Ask for Heard {
    fn ask(&self, question: Question) -> Answer {
        let answer = self.timber.ask(question);
        if question == Question::Ledger {
            let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
            *said = Some(answer.clone());
        }
        answer
    }

    fn versions(&self, drive: &str, repository: &str) -> Answer {
        self.timber.versions(drive, repository)
    }

    fn declared(&self, drive: &str, folder: &Path, component: &str) -> Answer {
        self.timber.declared(drive, folder, component)
    }
}

/// Where a drive's ledger is read from.
#[derive(Clone)]
pub enum Source {
    /// The one that is given.
    Given(Arc<dyn Ledger>),
    /// The ledger of the account of these that names the drive, or this
    /// computer's own where each of them reads and none does, or where there
    /// are none.
    Host {
        accounts: Option<Accounts>,
        /// timber, which alone opens the computer's own.
        timber: Arc<Heard>,
        /// The last read, with when it was.
        read: LastRead,
    },
}

impl Source {
    /// The ledger of the account of `accounts` that names the drive, else the
    /// computer's own, which `timber` gives.
    pub fn host(accounts: Option<Accounts>, timber: Arc<dyn Ask>) -> Source {
        Source::Host {
            accounts,
            timber: Arc::new(Heard {
                timber,
                said: Mutex::default(),
            }),
            read: Arc::default(),
        }
    }

    /// The same source, whose computer's own ledger is by `answer`, as
    /// [`Source::handed`] says.
    pub fn by_answer(&self, answer: Answer) -> Source {
        match self {
            Source::Given(_) => self.clone(),
            Source::Host { accounts, .. } => {
                Source::host(accounts.clone(), Arc::new(HandedOver(answer)))
            }
        }
    }

    /// What a command hands to the resident for `read`, which it read from this
    /// source: timber's answer where it is the computer's own ledger, else what names
    /// it, or why there was none to read.
    pub fn hands(&self, read: &dyn Ledger) -> Handed {
        let said = match self {
            Source::Host { timber, .. } if read.is_own() => timber.said(),
            _ => None,
        };
        match (said, read.why()) {
            (Some(answer), _) => Handed::Own(answer),
            (None, Some(why)) => Handed::Unread(why.to_owned()),
            (None, None) => Handed::Account(read.named()),
        }
    }

    /// Whether timber was asked for the computer's own ledger, and if so whether it
    /// took the connection and said nothing.
    pub fn met_silence(&self) -> Option<bool> {
        match self {
            Source::Given(_) => None,
            Source::Host { timber, .. } => timber.said().map(|answer| answer.is_silence()),
        }
    }

    /// Has the next read read the ledger anew, however short ago the last one was.
    pub fn forgets(&self) {
        if let Source::Host { read, .. } = self {
            *read.lock().unwrap_or_else(PoisonError::into_inner) = None;
        }
    }

    /// The ledger of a drive on this computer, whose `accounts` are none where
    /// no variable says which folder holds them: nothing says then whether one
    /// names the drive, so its ledger does not read.
    pub fn of_accounts(accounts: Option<Accounts>, timber: Arc<dyn Ask>) -> Source {
        match accounts {
            Some(accounts) => Source::host(Some(accounts), timber),
            None => Source::Given(Arc::new(UnreadOwn::new(NO_FOLDER.to_owned()))),
        }
    }

    /// The same, where the computer's own is by `answer`, which another process
    /// got from timber and handed over: its entries are judged from the first,
    /// and it is held to the kept domain and to how far it was last taken, as
    /// one that timber gives here
    /// (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
    pub fn handed(accounts: Option<Accounts>, answer: Answer) -> Source {
        Source::of_accounts(accounts, Arc::new(HandedOver(answer)))
    }

    /// The ledger of a computer that has none.
    pub fn none() -> Source {
        Source::Given(Arc::new(UnreadOwn::new(NO_LEDGER.to_owned())))
    }

    /// The ledger of `drive`. An account's copy lies in Rollway's `folders`
    /// and opens with `build`, trying again for up to `held_for` while another
    /// process holds it, and waits for the cloud's newest head as `wait` says.
    pub async fn read(
        &self,
        folders: &Folders,
        drive: &DriveId,
        build: &Build,
        held_for: Duration,
        wait: Wait,
    ) -> Arc<dyn Ledger> {
        let (accounts, timber, kept) = match self {
            Source::Given(ledger) => return ledger.clone(),
            Source::Host {
                accounts,
                timber,
                read,
            } => (accounts.as_ref(), timber, read),
        };
        let last = kept.lock().unwrap_or_else(PoisonError::into_inner).clone();
        if let Some((_, ledger)) = last.filter(|(at, _)| at.elapsed() < READ_AGAIN) {
            return ledger;
        }
        let attached = accounts.and_then(|accounts| accounts.ledger_of(drive));
        let ledger: Arc<dyn Ledger> = match attached {
            None => {
                // One that does not read can name the drive.
                let unread = accounts.map_or(Ok(()), Accounts::each_reads);
                let unread = unread.map_err(|why| {
                    format!(
                        "nothing says whether an account of this computer names the drive: {why}"
                    )
                });
                let of_computer =
                    unread.and_then(|()| of_computer(&folders.data, drive, &**timber, &words()));
                match of_computer {
                    Ok(ledger) => Arc::new(ledger),
                    Err(why) => Arc::new(UnreadOwn::new(why)),
                }
            }
            Some(attached) => {
                let is_synced = accounts.and_then(|accounts| accounts.naming(drive));
                let store = Store {
                    drive,
                    is_synced: is_synced.is_some(),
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
) -> Result<AsRead, String> {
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
            let read = read_copy(&copy, store, &attachment, words, &folders.state).await;
            // A lock still held at the end goes with the process, and what
            // was read stands.
            let _ = copy.shut().await;
            let domain = folders.data.join(DOMAINS).join(store_id(store.drive));
            read.and_then(|read| {
                hold_domain(&domain, read.ledger.domain(), MOVED)?;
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
/// is refused, since its keys are of other members. `then` says what the
/// person does.
fn hold_domain(file: &Path, domain: Option<&str>, then: &str) -> Result<(), String> {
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
                // Else a crash can leave the name with nothing in it.
                beside.as_file().sync_all()?;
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
    let kept = kept_domain(file, &kept)?;
    if domain == Some(kept) {
        return Ok(());
    }
    Err(format!(
        "it is of the domain {}, and the drive's ledger is of {kept}, as {named} keeps it; {then}",
        domain.unwrap_or("none")
    ))
}

/// The domain that `text` of the file `file` keeps, or that it keeps none,
/// which says nothing of another ledger.
fn kept_domain<'a>(file: &Path, text: &'a str) -> Result<&'a str, String> {
    match text.trim() {
        "" => Err(format!(
            "{} is empty, which kept the first entry of the drive's ledger, so nothing says which ledger that was: put the file back from a backup, or remove it where the drive never had another ledger than the one here now",
            file.display()
        )),
        domain => Ok(domain),
    }
}

/// The ledger that `copy` holds up to the newest head that it can take, for
/// `store` on the host that `attachment` attaches, whose state folder `state`
/// keeps when the cloud last gave a head.
async fn read_copy(
    copy: &OpenStore,
    store: Store<'_>,
    attachment: &Attachment,
    words: &Words,
    state: &Path,
) -> Result<AsRead, String> {
    // The last head stays where the cloud gives no newer one, and weir's read
    // says where the copy never took one. A head that was given and is not
    // the copy's says that the two do not agree, and then nothing says which
    // of them holds the members' keys.
    let since = last_read(state, copy.id());
    let has_no_key = store.wait == Wait::NoKey;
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
        Ok(HeadTake::NoSnapshot) | Err(_) => Some(AsLastRead { since, has_no_key }),
    };
    let is_unanswered = matches!(taken, Err(HeadError::AtLimit { .. }));
    let ledger = weir_ledger::Ledger::read(copy, words).map_err(|unread| match &taken {
        Err(_) if has_no_key => format!("{unread}: {}", cloud::no_key(attachment)),
        Err(error) => format!("{unread}: {error}"),
        Ok(_) => unread.to_string(),
    })?;
    let names = weir_ledger::spoken().names.iter().copied();
    let keys: Vec<&str> = names.filter(|name| is_of_a_key(name)).collect();
    let size = ledger.head().size;
    let events = copy.events(&keys).map_err(|error| error.to_string())?;
    let numbers = events
        .iter()
        .filter_map(|event| u64::try_from(event.number).ok());
    let last_key = numbers.filter(|number| *number <= size).max();
    let writer = if store.is_synced {
        HeadWriter::Cloud
    } else {
        HeadWriter::Host(attachment.host_id.clone())
    };
    let is_ours = |head: &&weir_ledger::StoreHead| {
        head.store == STORE && head.drive == store.drive.as_str() && head.writer == writer
    };
    Ok(AsRead {
        as_last_read,
        is_unanswered,
        ..as_read(ledger, copy.id(), last_key.unwrap_or_default(), is_ours)
    })
}

/// Whether the entry of the ledger named `name` makes, registers or revokes a
/// key, and so can change whose a key is.
fn is_of_a_key(name: &str) -> bool {
    name.contains("Key") || name.contains("DomainMade")
}

/// The read `ledger` of the ledger `id`, whose last entry of a key is
/// `last_key`, with those of its heads that `is_ours` takes as the store's.
fn as_read(
    ledger: weir_ledger::Ledger,
    id: &str,
    last_key: u64,
    is_ours: impl Fn(&&weir_ledger::StoreHead) -> bool,
) -> AsRead {
    let heads = ledger.heads().iter().filter(is_ours).map(|head| {
        let (entry, size) = (head.entry, head.size);
        (StoreHead { entry, size }, head.root.clone())
    });
    let heads = heads.collect();
    // The key events that a stop hides are not read, so it names the read too.
    let stop = ledger.stop();
    let stop = stop.map(|stop| format!(", read up to entry {}", stop.number));
    AsRead {
        is_own: false,
        heads: Heads {
            held: heads,
            turns_at: stop.is_none().then_some(last_key),
            unproved: BTreeSet::new(),
            ahead: BTreeSet::new(),
        },
        named: format!("{id} at entry {last_key}{}", stop.unwrap_or_default()),
        ledger: Arc::new(ledger),
        written: BTreeMap::new(),
        as_last_read: None,
        is_unanswered: false,
    }
}

/// This computer's own ledger, whose entries `timber` gives and weir's reader
/// judges by `words`, for the store of `drive`, or why it does not read
/// (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
///
/// What Rollway took of it before lies in the data folder `data`, and is read
/// before timber is asked, so that an answer is never held to a later one. It
/// is kept only of a read that is not refused. Where anything is kept, "there
/// is none" says that the ledger is lost, and never that there was none.
///
/// How far the ledger was taken is kept before the drive's domain is, so a
/// domain with no such file beside it says that the file is gone, and never
/// that a read ended between the two. Nothing shows then that the ledger is
/// whole, and it is refused until the person says that it is.
fn of_computer(
    data: &Path,
    drive: &DriveId,
    timber: &dyn Ask,
    words: &Words,
) -> Result<AsRead, String> {
    let ledgers = data.join(DOMAINS);
    let of_an_account = ledgers.join(store_id(drive));
    let is_an_accounts = of_an_account.try_exists().map_err(|error| {
        format!(
            "nothing says whether the drive's ledger was an account's: {} does not read: {error}",
            of_an_account.display()
        )
    })?;
    if is_an_accounts {
        return Err(format!(
            "no account of this computer names the drive now, and its ledger was an account's, as {} keeps it: attach this computer to that account again; remove that file only where the drive left the account for good",
            of_an_account.display()
        ));
    }
    let own = ledgers.join(OWN);
    let (of_drive, last) = (own.join(store_id(drive)), own.join(LAST));
    let mut asks = 0..ASKS;
    let OwnLedger {
        ledger,
        last_key,
        written,
    } = loop {
        let before = known(&own, &of_drive, &last)?;
        let read = given_by(timber, &before, (&own, &last), words)?;
        if keep_last(&own, &of_drive, &last, &before, &read.ledger)? {
            break read;
        }
        if asks.next().is_none() {
            return Err(format!(
                "this computer's own ledger does not read: another process took more of it during each of {} reads; try again",
                ASKS + 1
            ));
        }
    };
    let domain = ledger.domain().unwrap_or_default().to_owned();
    hold_domain(&of_drive, Some(&domain), RESTORE)
        .map_err(|why| format!("this computer's own ledger does not read: {why}"))?;
    // weir's reader counts a head only by the key of a machine that this
    // ledger holds, and the store's own tree proves it.
    let is_ours =
        |head: &&weir_ledger::StoreHead| head.store == STORE && head.drive == drive.as_str();
    let id = format!("own ledger {domain}");
    Ok(AsRead {
        is_own: true,
        written,
        ..as_read(ledger, &id, last_key, is_ours)
    })
}

/// This computer's own ledger as timber gave it.
struct OwnLedger {
    ledger: weir_ledger::Ledger,
    /// The number of its last entry of a key.
    last_key: u64,
    /// When timber wrote each head, by its entry, which weir's reader does not
    /// give.
    written: BTreeMap<u64, String>,
}

/// This computer's own ledger as `timber` gives it now, judged by `words` as
/// going on from `known`, which the file `last` of the folder `own` keeps; or
/// why it does not read.
fn given_by(
    timber: &dyn Ask,
    known: &Known,
    (own, last): (&Path, &Path),
    words: &Words,
) -> Result<OwnLedger, String> {
    let value = match (timber.ask(Question::Ledger), known) {
        (Answer::Given(value), _) => value,
        (Answer::Absent(_), Known::Nothing) => return Err(NO_LEDGER.to_owned()),
        // timber's own words say to make a ledger, which is wrong for a lost one.
        (Answer::Absent(_), Known::Domain(domain) | Known::Last { domain, .. }) => {
            return Err(format!(
                "this computer's own ledger, {domain}, by which the drive's acts count, is lost: timber finds none now; {RESTORE}"
            ))
        }
        (Answer::Unread(why), _) => {
            return Err(format!("this computer's own ledger does not read: {why}"))
        }
    };
    let entries: Vec<LogEntry> =
        serde_json::from_value(value["entries"].clone()).map_err(|error| {
            format!("timber's answer with this computer's own ledger does not read: {error}")
        })?;
    let of_keys = entries.iter().filter(|entry| is_of_a_key(&entry.name));
    let of_keys: Vec<u64> = of_keys.map(|entry| entry.number).collect();
    let heads = entries.iter().filter(|entry| entry.name == HEAD_WRITTEN);
    let written = heads.filter_map(|entry| Some((entry.number, entry.args["at"].as_str()?.into())));
    let written = written.collect();
    let ledger = weir_ledger::Ledger::read_entries(entries, known, words).map_err(refused)?;
    if let Known::Domain(_) = known {
        return Err(format!(
            "{} is gone, which kept how far Rollway took this computer's own ledger, so nothing shows whether an entry was cut from the ledger since, such as a key's revocation: put the file back from a backup, or, where `timber ledger entries` shows each key that you added and each that you revoked, remove the folder {}, and Rollway takes the ledger as it is",
            last.display(),
            own.display()
        ));
    }
    let size = ledger.head().size;
    let last_key = of_keys.into_iter().filter(|number| *number <= size).max();
    Ok(OwnLedger {
        ledger,
        last_key: last_key.unwrap_or_default(),
        written,
    })
}

/// Why this computer's own ledger is refused, in words that say which of the
/// ways it went wrong.
fn refused(unread: weir_ledger::Unread) -> String {
    match unread {
        weir_ledger::Unread::AnotherDomain { pinned, found } => format!(
            "another ledger stands in the place of this computer's own: its first entry is {}, and the drive's acts count by the ledger that begins with {pinned}; {RESTORE}",
            found.as_deref().unwrap_or("none")
        ),
        weir_ledger::Unread::NotFromLast {
            last,
            size,
            root: None,
        } => format!(
            "the end of this computer's own ledger was cut: it has {size} entries, and Rollway took {} of it before; {RESTORE}",
            last.size
        ),
        weir_ledger::Unread::NotFromLast { last, .. } => format!(
            "an entry of this computer's own ledger was changed, among the first {} that Rollway took before; {RESTORE}",
            last.size
        ),
        unread => format!("this computer's own ledger does not read: {unread}"),
    }
}

/// How far this computer's own ledger was last taken, as [`LAST`] holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LastTaken {
    /// The digest of its first entry.
    domain: String,
    /// The number of its entries.
    size: u64,
    /// The root of its tree over them.
    root: String,
}

/// What Rollway knows of this computer's own ledger before it reads it: how
/// far it last took it, by the file `last`, else the domain alone that the
/// drive's file `of_drive` keeps, or that of any other drive in the folder
/// `own`, since each counts by the one ledger, else nothing.
fn known(own: &Path, of_drive: &Path, last: &Path) -> Result<Known, String> {
    if let Some(taken) = last_taken(last)? {
        let root = TreeHash::parse(&taken.root)
            .map_err(|error| format!("{} does not read: {error}", last.display()))?;
        return Ok(Known::Last {
            domain: taken.domain,
            head: HeadAt {
                size: taken.size,
                root,
            },
        });
    }
    let of_drives =
        of_drives(own).map_err(|error| format!("{} does not read: {error}", own.display()))?;
    for file in std::iter::once(of_drive.to_path_buf()).chain(of_drives) {
        match std::fs::read_to_string(&file) {
            Ok(domain) => return Ok(Known::Domain(kept_domain(&file, &domain)?.to_owned())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{} does not read: {error}", file.display())),
        }
    }
    Ok(Known::Nothing)
}

/// The files of the folder `own` that keep a drive's domain, in the order of
/// their names; none where there is no such folder.
fn of_drives(own: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(own) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        if name.to_string_lossy().starts_with(&format!("{STORE}_")) {
            files.push(entry.path());
        }
    }
    files.sort();
    Ok(files)
}

/// What the file `last` holds, or none where there is no file.
fn last_taken(last: &Path) -> Result<Option<LastTaken>, String> {
    match std::fs::read(last) {
        Ok(text) => serde_json::from_slice(&text)
            .map(Some)
            .map_err(|error| format!("{} does not read: {error}", last.display())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{} does not read: {error}", last.display())),
    }
}

/// Keeps in the file `last` that this computer's own ledger was taken as
/// `ledger`, which was judged by what was known `before`; or answers that it
/// did not, where another process kept more meanwhile. The read then goes on
/// from nothing that is kept now: the other can hold a revocation that this
/// one lacks, so the caller reads again.
fn keep_last(
    own: &Path,
    of_drive: &Path,
    last: &Path,
    before: &Known,
    ledger: &weir_ledger::Ledger,
) -> Result<bool, String> {
    let unkept = |error: io::Error| {
        format!(
            "{} does not keep how far this computer's own ledger was taken: {error}",
            last.display()
        )
    };
    std::fs::create_dir_all(own).map_err(unkept)?;
    // The lock goes with the file's handle.
    let lock = File::create(last.with_extension("lock")).map_err(unkept)?;
    lock.lock().map_err(unkept)?;
    if known(own, of_drive, last)? != *before {
        return Ok(false);
    }
    let (domain, head) = (ledger.domain().unwrap_or_default(), ledger.head());
    if matches!(before, Known::Last { head: taken, .. } if *taken == head) {
        return Ok(true);
    }
    let taken = LastTaken {
        domain: domain.to_owned(),
        size: head.size,
        root: head.root.to_string(),
    };
    let keep = || {
        let mut beside = tempfile::NamedTempFile::new_in(own)?;
        serde_json::to_writer(&mut beside, &taken)?;
        beside.as_file().sync_all()?;
        beside.persist(last).map_err(|error| error.error)
    };
    keep().map(|_| true).map_err(unkept)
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
        Ok(None) => Err(match ledger.machine(key) {
            Some(machine) => format!("{}; {then}", a_machines(&fingerprint, &machine)),
            None => format!("the drive's ledger holds the key {fingerprint} for no member; {then}"),
        }),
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
            let holders = |key: &PublicKey| self.holder(key);
            counted::checked(standing, name, args, place, Keys::of_account(&holders))
        }
    }
}

/// A computer's own ledger of a test, whose every key is a plain one that the
/// test makes, so no signature of it marks a touch. The messages are built
/// here from the lines of the ledger's schema.
#[cfg(test)]
pub(crate) mod own {
    use super::*;
    use crate::sign::soft::{Made, SoftKey};
    use weir_resident::kit::cloud::head_note;

    /// The machine whose key a test's ledger holds.
    pub(crate) const MACHINE: &str = "deploy";

    /// The plain key of the seed `seed`.
    pub(crate) fn plain(seed: u8) -> SoftKey {
        SoftKey::new(Made::Plain, seed)
    }

    fn line(key: &SoftKey) -> String {
        key.public_key().to_openssh().unwrap()
    }

    /// The entries of a computer's own ledger.
    #[derive(Clone)]
    pub(crate) struct Log {
        entries: Vec<LogEntry>,
        /// The digest of the last entry of the owner's keys.
        last: String,
    }

    impl Log {
        /// The ledger that `owner` makes.
        pub(crate) fn made(owner: &SoftKey) -> Log {
            let mut log = Log {
                entries: Vec::new(),
                last: String::new(),
            };
            let at = "2026-12-14T09:00:00Z";
            let signature = sign(owner, &["domain-made", &line(owner), at]);
            let args = json!({"key": line(owner), "signature": signature, "at": at});
            log.push("v1.LocalDomainMade", args);
            log.last = log.digest(1);
            log
        }

        fn push(&mut self, name: &str, args: Value) {
            let parent = self.entries.len() as u64;
            self.entries.push(LogEntry {
                number: parent + 1,
                parent,
                name: name.to_owned(),
                args,
                client: "timber".to_owned(),
                session: "s1".to_owned(),
            });
        }

        fn digest(&self, entry: usize) -> String {
            format!("sha256:{}", weir_tree::leaf(&self.entries[entry - 1]))
        }

        /// The id of the ledger, which is its owner's too.
        pub(crate) fn domain(&self) -> String {
            self.digest(1)
        }

        /// The number of its entries and the digest of the last.
        fn read(&self) -> (usize, String) {
            (self.entries.len(), self.digest(self.entries.len()))
        }

        /// The same ledger with the key `key` of [`MACHINE`] too, signed by
        /// `owner`.
        pub(crate) fn with_machine(mut self, key: &SoftKey, owner: &SoftKey) -> Log {
            let (size, head) = self.read();
            let (domain, of_size) = (self.domain(), size.to_string());
            let signature = sign(
                owner,
                &[
                    "machine-registered",
                    &domain,
                    MACHINE,
                    &line(key),
                    "",
                    "",
                    &of_size,
                    &head,
                    &domain,
                ],
            );
            let args = json!({
                "machine": MACHINE, "key": line(key), "size": size, "head": head,
                "by": domain, "signature": signature, "at": "2026-12-14T10:00:00Z",
            });
            self.push("v1.MachineKeyRegistered", args);
            self
        }

        /// The change `kind` of the owner's key `key`, signed by `signer`.
        fn change(&self, kind: &str, key: &SoftKey, signer: &SoftKey) -> Value {
            let (size, head) = self.read();
            let (domain, of_size) = (self.domain(), size.to_string());
            let lines = [kind, &domain, &line(key), &self.last, &of_size, &head];
            json!({
                "key": line(key), "previous": self.last, "size": size, "head": head,
                "signature": sign(signer, &lines), "at": "2026-12-14T11:00:00Z",
            })
        }

        /// The same ledger with the owner's key `key` too, signed by `owner`.
        pub(crate) fn with_key(mut self, key: &SoftKey, owner: &SoftKey) -> Log {
            let mut args = self.change("owner-registered", key, owner);
            args["possession"] = json!(sign(key, &["holds", &self.domain(), &line(key)]));
            self.push("v1.LocalOwnerKeyRegistered", args);
            self.last = self.digest(self.entries.len());
            self
        }

        /// The same ledger with the owner's key `key` revoked by `owner`.
        pub(crate) fn without_key(mut self, key: &SoftKey, owner: &SoftKey) -> Log {
            let args = self.change("owner-revoked", key, owner);
            self.push("v1.LocalOwnerKeyRevoked", args);
            self.last = self.digest(self.entries.len());
            self
        }

        /// The same ledger with the head of the first `size` events of
        /// Rollway's store of `drive`, signed by the plain key of the seed
        /// `seed` as the host's whose key it is.
        pub(crate) fn with_head(self, drive: &str, size: u64, seed: u8) -> Log {
            self.with_head_of(drive, size, TreeHash([7; 32]), "2026-12-14T12:00:00Z", seed)
        }

        /// The same as [`Log::with_head`], whose root is `root`, written at
        /// `at`.
        pub(crate) fn with_head_of(
            mut self,
            drive: &str,
            size: u64,
            root: TreeHash,
            at: &str,
            seed: u8,
        ) -> Log {
            let public = plain(seed).public_key();
            let host = weir_attach::host_id_of(&public.key_data().ed25519().unwrap().0);
            let origin = match drive {
                "local" => format!("{HEADS_DOMAIN}/{STORE}/{drive}/{host}"),
                drive => format!("{HEADS_DOMAIN}/{STORE}/{drive}"),
            };
            let args = json!({
                "store": STORE, "drive": drive, "size": size,
                "writtenBy": {"is": "host", "host": host},
                "root": STANDARD.encode(root.0),
                "checkpoint": head_note(&origin, size, root, [seed; 32]),
                "at": at,
            });
            self.push(HEAD_WRITTEN, args);
            self
        }

        /// timber's answer with the ledger's entries.
        pub(crate) fn given(&self) -> Answer {
            Answer::Given(json!({"store": "ledger_local", "entries": self.entries}))
        }
    }

    /// `key`'s signature, as the ledger's keys are signed, over the message of
    /// `lines`.
    fn sign(key: &SoftKey, lines: &[&str]) -> String {
        let lines = ["timber-key/1"].iter().chain(lines);
        let message: String = lines.map(|line| format!("{line}\n")).collect();
        key.sign("timber-key", message.as_bytes())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::given::Given;
    use super::own::{plain, Log, MACHINE};
    use super::*;
    use crate::drive::local;
    use crate::sign::soft::{Made, SoftKey};
    use crate::store::open::tests::{build, folders};
    use crate::timber::script::Script;
    use weir_resident::kit::cloud::DOMAIN;
    use weir_resident::kit::{self, Cloud, Setup};

    /// The first domain that a drive's ledger gives is kept, and then no
    /// other, nor none.
    #[test]
    fn a_drive_keeps_the_domain_of_its_ledger() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("ledgers/rollway_d1");
        assert_eq!(hold_domain(&file, None, MOVED), Ok(()));
        assert!(!file.exists());
        for (domain, holds) in [
            (Some("sha256:a"), true),
            (Some("sha256:a"), true),
            (Some("sha256:b"), false),
            (None, false),
        ] {
            let held = hold_domain(&file, domain, MOVED);
            assert_eq!(held.is_ok(), holds, "{domain:?}");
            assert_eq!(std::fs::read_to_string(&file).unwrap(), "sha256:a\n");
        }
    }

    /// A kept file with nothing in it, as a crash can leave one, is told as
    /// that and never as another ledger, and holds until the person removes it.
    #[test]
    fn a_kept_domain_that_is_empty() {
        let data = tempfile::tempdir().unwrap();
        let log = Log::made(&plain(1));
        assert!(read_own(data.path(), log.given()).is_ok());
        let own = data.path().join("ledgers/own");
        let file = own.join(store_id(&local()));
        for text in ["", "\n"] {
            std::fs::write(&file, text).unwrap();
            let refused = read_own(data.path(), log.given()).err().unwrap();
            let says = format!("{} is empty", file.display());
            assert!(refused.contains(&says), "{refused}");
            assert!(!refused.contains("another ledger stands"), "{refused}");
            let of_an_account = hold_domain(&file, Some("sha256:a"), MOVED).unwrap_err();
            assert!(of_an_account.contains(&says), "{of_an_account}");
        }
        std::fs::remove_file(&file).unwrap();
        assert!(read_own(data.path(), log.given()).is_ok());
    }

    /// Where the file that keeps how far the ledger was taken is gone too, an
    /// empty domain says nothing of another ledger, for the drive whose file it
    /// is and for one that never read the ledger. Nothing is kept anew.
    #[test]
    fn an_empty_domain_with_no_file_of_how_far() {
        let data = tempfile::tempdir().unwrap();
        let log = Log::made(&plain(1));
        assert!(read_own(data.path(), log.given()).is_ok());
        let own = data.path().join("ledgers/own");
        let (file, last) = (own.join(store_id(&local())), own.join(LAST));
        std::fs::remove_file(&last).unwrap();
        std::fs::write(&file, "").unwrap();
        for drive in ["local", "7c9e6679-7425-40de-944b-e07fc1f90ae7"] {
            let timber = Script::default();
            timber.ledger(log.given());
            let drive = DriveId::new(drive).unwrap();
            let refused = of_computer(data.path(), &drive, &timber, &words());
            let refused = refused.err().unwrap();
            let says = format!("{} is empty", file.display());
            assert!(refused.contains(&says), "{refused}");
            assert!(!refused.contains("another ledger stands"), "{refused}");
            assert!(!last.exists());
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
                    "vouchedBy": {"is": "sign_in", "signedIn": "2026-12-14T08:55:00Z"},
                    "at": "2026-12-14T09:00:00Z",
                }),
            );
            let drive = DriveId::new("7c9e6679-7425-40de-944b-e07fc1f90ae7").unwrap();
            let head = |size: u64, writer: Value| {
                serde_json::json!({
                    "store": STORE,
                    "drive": drive.as_str(),
                    "writtenBy": writer,
                    "size": size,
                    "root": STANDARD.encode([7; 32]),
                    "checkpoint": "a note",
                    "at": "2026-12-14T10:00:00Z",
                })
            };
            cloud.write(HEAD_WRITTEN, head(2, json!({"is": "cloud"})));
            let host = json!({"is": "host", "host": "hst-21fe31dfa154a261626bf854046fd227"});
            cloud.write(HEAD_WRITTEN, head(40, host));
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
                let old = (!gives_a_head).then_some(AsLastRead {
                    since: kept,
                    has_no_key: false,
                });
                assert_eq!(told.as_last_read, old);
                assert_eq!(told.lines().len(), usize::from(!gives_a_head));
            }

            // With no key it says that, both from the last head that it took
            // and where the copy never took one.
            let store = Store {
                wait: Wait::NoKey,
                ..store
            };
            let attached = || cloud.attached(&host, "acct-1");
            let read_in = |folders, attached| {
                of_account(folders, store, &build, attached, &words, Duration::ZERO)
            };
            let ledger = read_in(&folders, attached()).await;
            let told = Told::of(&ledger.unwrap_or_else(|why| panic!("{why}"))).lines();
            assert!(
                told[0].words.contains("has no key for the cloud"),
                "{told:?}"
            );
            let new = Folders {
                data: folders.data.join("new"),
                state: folders.state.join("new"),
            };
            let refused = read_in(&new, attached()).await.err().unwrap();
            assert!(refused.contains("has no key for the cloud"), "{refused}");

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

    /// timber's words for a computer with no ledger.
    const TIMBERS_ABSENT: &str =
        "a ledger of keys on this computer: it has none; make one with timber init --key <file>";

    /// An entry that registers a key with the signature of a key that does not
    /// stand for the owner: Rollway refuses the whole ledger, naming the entry,
    /// though timber gave it, and keeps nothing of it.
    #[test]
    fn a_key_entry_that_no_owner_signed() {
        let data = tempfile::tempdir().unwrap();
        let log = Log::made(&plain(1)).with_machine(&plain(3), &plain(2));
        let refused = read_own(data.path(), log.given()).err().unwrap();
        assert!(refused.contains("does not read"), "{refused}");
        assert!(refused.contains("entry `2`"), "{refused}");
        assert!(!data.path().join(DOMAINS).exists());
    }

    /// The read of the computer's own ledger for the drive `local`, which
    /// timber answers with `answer`, by what the data folder `data` keeps.
    fn read_own(data: &Path, answer: Answer) -> Result<AsRead, String> {
        let timber = Script::default();
        timber.ledger(answer);
        of_computer(data, &local(), &timber, &words())
    }

    /// What names the computer's own ledger that timber answers with `answer`.
    pub(crate) fn named_of_own(data: &Path, answer: Answer) -> String {
        let ledger = read_own(data, answer).unwrap_or_else(|why| panic!("{why}"));
        ledger.named()
    }

    /// The size of each head of the store of the drive `local` in the
    /// computer's own ledger that timber answers with `answer`.
    pub(crate) fn sizes_of_own_heads(answer: Answer) -> Vec<u64> {
        let data = tempfile::tempdir().unwrap();
        let ledger = read_own(data.path(), answer).unwrap_or_else(|why| panic!("{why}"));
        let heads = ledger.own_heads().expect("the computer's own ledger");
        heads.iter().map(|own| own.head.size).collect()
    }

    /// This computer's own ledger, of plain keys alone: its owner's keys are of
    /// its one member, whose id is the ledger's. A machine's key is of no
    /// member, by its name, nor is a key that the ledger lacks. A key that the
    /// owner revoked counts for no act that no head holds.
    #[test]
    fn a_computers_own_ledger() {
        let data = tempfile::tempdir().unwrap();
        let (owner, second, machine) = (plain(1), plain(2), plain(3));
        let log = Log::made(&owner).with_machine(&machine, &owner);
        let ledger = read_own(data.path(), log.given()).unwrap_or_else(|why| panic!("{why}"));
        let stands = |ledger: &AsRead, key: &SoftKey| {
            let held = ledger.holder(&key.public_key()).unwrap();
            held.map(|held| (held.member, held.after, held.until))
        };
        assert!(ledger.is_own());
        assert_eq!(stands(&ledger, &owner), Some((log.domain(), 0, None)));
        assert_eq!(stands(&ledger, &machine), None);
        assert_eq!(stands(&ledger, &second), None);
        assert_eq!(
            ledger.machine(&machine.public_key()).as_deref(),
            Some(MACHINE)
        );
        assert_eq!(ledger.machine(&owner.public_key()), None);
        let refused = member(&ledger, &machine.public_key(), "stop").unwrap_err();
        assert!(refused.contains("of the machine deploy"), "{refused}");
        assert!(!ledger.named().contains('\''), "{}", ledger.named());

        let log = log.with_key(&second, &owner).without_key(&owner, &second);
        let later = read_own(data.path(), log.given()).unwrap_or_else(|why| panic!("{why}"));
        assert_eq!(stands(&later, &owner), Some((log.domain(), 0, Some(0))));
        assert_eq!(stands(&later, &second), Some((log.domain(), 0, None)));
        assert_ne!(later.named(), ledger.named());
    }

    /// The acts that a revoked key of the owner's signed count up to the
    /// largest head of the drive's store that a machine's key wrote into the
    /// ledger before the revocation. A head after it, one of another drive and
    /// one that no machine's key signed keep none.
    #[test]
    fn a_head_before_the_revocation_of_an_owners_key() {
        let (owner, second) = (plain(1), plain(2));
        let made = Log::made(&owner)
            .with_key(&second, &owner)
            .with_machine(&plain(3), &owner);
        let cases = [
            (made.clone().with_head("local", 3, 3), 3),
            (made.clone().with_head("d1", 3, 3), 0),
            (made.clone().with_head("local", 3, 4), 0),
            (made, 0),
        ];
        for (before, until) in cases {
            let data = tempfile::tempdir().unwrap();
            let log = before.without_key(&owner, &second).with_head("local", 9, 3);
            let ledger = read_own(data.path(), log.given()).unwrap_or_else(|why| panic!("{why}"));
            let held = ledger.holder(&owner.public_key()).unwrap().unwrap();
            assert_eq!((held.after, held.until), (0, Some(until)));
        }
    }

    /// Once Rollway took this computer's own ledger, it takes one alone that
    /// goes on from there. Each other answer is refused in words that say what
    /// happened, and changes nothing that is kept. A drive that never read the
    /// ledger is told so too.
    #[test]
    fn a_ledger_that_does_not_go_on_from_the_last() {
        let data = tempfile::tempdir().unwrap();
        let (owner, other) = (plain(1), plain(2));
        let shorter = Log::made(&owner).with_machine(&plain(3), &owner);
        let whole = shorter.clone().with_key(&other, &owner);
        let changed = Log::made(&owner)
            .with_machine(&plain(4), &owner)
            .with_key(&other, &owner);
        let another = Log::made(&other).with_machine(&plain(3), &other);
        for log in [&shorter, &whole] {
            read_own(data.path(), log.given()).unwrap_or_else(|why| panic!("{why}"));
        }
        let cases = [
            (shorter.given(), "was cut: it has 2 entries"),
            (changed.given(), "was changed, among the first 3"),
            (another.given(), "another ledger stands in the place"),
            (Answer::Absent(TIMBERS_ABSENT.to_owned()), "is lost"),
            (
                Answer::Unread("timber is gone".to_owned()),
                "timber is gone",
            ),
        ];
        for (answer, says) in cases {
            for drive in ["local", "7c9e6679-7425-40de-944b-e07fc1f90ae7"] {
                let timber = Script::default();
                timber.ledger(answer.clone());
                let drive = DriveId::new(drive).unwrap();
                let refused = of_computer(data.path(), &drive, &timber, &words());
                let refused = refused.err().unwrap();
                assert!(refused.contains(says), "{says}: {refused}");
                assert!(!refused.contains("timber init"), "{refused}");
            }
            assert!(read_own(data.path(), whole.given()).is_ok(), "{says}");
        }

        // The drive's own file holds the ledger's domain by itself.
        std::fs::remove_file(data.path().join("ledgers/own/last.json")).unwrap();
        let refused = read_own(data.path(), another.given()).err().unwrap();
        assert!(refused.contains("another ledger stands"), "{refused}");
        let refused = read_own(data.path(), Answer::Absent(String::new()));
        assert!(refused.err().unwrap().contains("is lost"));
    }

    /// The domain that a drive keeps holds by itself: where what is kept of how
    /// far the ledger was taken is another ledger's, whole and agreeing with
    /// it, so that the other goes on from there, the drive refuses it still. The
    /// drive's own ledger reads once what was kept of it is back.
    #[test]
    fn another_ledger_that_goes_on_from_what_is_kept() {
        let (data, others) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (own, another) = (Log::made(&plain(1)), Log::made(&plain(2)));
        assert!(read_own(data.path(), own.given()).is_ok());
        assert!(read_own(others.path(), another.given()).is_ok());
        let last = |data: &Path| data.join(DOMAINS).join(OWN).join(LAST);
        let kept = std::fs::read(last(data.path())).unwrap();
        std::fs::copy(last(others.path()), last(data.path())).unwrap();
        let refused = read_own(data.path(), another.given()).err().unwrap();
        for domain in [own.domain(), another.domain()] {
            assert!(refused.contains(&domain), "{refused}");
        }
        assert!(refused.contains("the drive's ledger is of"), "{refused}");
        std::fs::write(last(data.path()), kept).unwrap();
        assert!(read_own(data.path(), own.given()).is_ok());
    }

    /// Where the file that keeps how far the ledger was taken is gone, nothing
    /// shows that the ledger is whole. No drive counts by it then, one that
    /// never read it neither, and nothing is kept anew, until the person
    /// removes what is left.
    #[test]
    fn how_far_the_ledger_was_taken_is_gone() {
        let data = tempfile::tempdir().unwrap();
        let (owner, second) = (plain(1), plain(2));
        let before = Log::made(&owner).with_key(&second, &owner);
        let whole = before.clone().without_key(&second, &owner);
        assert!(read_own(data.path(), whole.given()).is_ok());
        let own = data.path().join("ledgers/own");
        let last = own.join(LAST);
        std::fs::remove_file(&last).unwrap();
        for drive in ["7c9e6679-7425-40de-944b-e07fc1f90ae7", "local"] {
            let timber = Script::default();
            timber.ledger(before.given());
            let drive = DriveId::new(drive).unwrap();
            let refused = of_computer(data.path(), &drive, &timber, &words());
            let refused = refused.err().unwrap();
            let says = format!("{} is gone", last.display());
            assert!(refused.contains(&says), "{refused}");
            assert!(!last.exists());
        }
        std::fs::remove_dir_all(&own).unwrap();
        assert!(read_own(data.path(), whole.given()).is_ok());
    }

    /// timber, which answers once with `first`, while another process reads
    /// the ledger that it then gives, `then`, into the data folder `data`.
    struct Meanwhile<'a> {
        data: &'a Path,
        first: Mutex<Option<Answer>>,
        then: Answer,
    }

    impl Ask for Meanwhile<'_> {
        fn ask(&self, _: Question) -> Answer {
            let first = self.first.lock().unwrap().take();
            if first.is_some() {
                let read = read_own(self.data, self.then.clone());
                assert!(read.is_ok());
            }
            first.unwrap_or_else(|| self.then.clone())
        }

        fn declared(&self, _: &str, _: &Path, _: &str) -> Answer {
            Answer::Unread("it says nothing of a policy".to_owned())
        }
    }

    /// Where another process takes the ledger during a read, the read goes on
    /// from what that one kept: it holds a revocation that its own first
    /// answer lacked, and a longer first answer with a changed entry does not
    /// take the other's place. So it is on the first read of all.
    #[test]
    fn two_reads_at_once() {
        let (owner, second) = (plain(1), plain(2));
        let made = Log::made(&owner);
        let shorter = made.clone().with_key(&second, &owner);
        let revoked = shorter.clone().without_key(&owner, &second);
        for is_first in [true, false] {
            let data = tempfile::tempdir().unwrap();
            if !is_first {
                assert!(read_own(data.path(), made.given()).is_ok());
            }
            let read = |first: &Log, then: &Log| {
                let timber = Meanwhile {
                    data: data.path(),
                    first: Mutex::new(Some(first.given())),
                    then: then.given(),
                };
                of_computer(data.path(), &local(), &timber, &words())
            };
            let ledger = read(&shorter, &revoked).unwrap_or_else(|why| panic!("{why}"));
            let held = ledger.holder(&owner.public_key()).unwrap().unwrap();
            assert_eq!(held.until, Some(0));

            let kept = std::fs::read(data.path().join("ledgers/own/last.json")).unwrap();
            let taken: LastTaken = serde_json::from_slice(&kept).unwrap();
            assert_eq!(taken.size, 3);
        }

        let data = tempfile::tempdir().unwrap();
        let forked = made
            .clone()
            .with_machine(&plain(3), &owner)
            .with_key(&second, &owner);
        let timber = Meanwhile {
            data: data.path(),
            first: Mutex::new(Some(forked.given())),
            then: shorter.given(),
        };
        let ledger = of_computer(data.path(), &local(), &timber, &words());
        let ledger = ledger.unwrap_or_else(|why| panic!("{why}"));
        assert_eq!(ledger.ledger.head().size, 2);
        let refused = read_own(data.path(), forked.given()).err().unwrap();
        assert!(refused.contains("was changed"), "{refused}");
    }

    /// timber, whose ledger another process takes with one more entry during
    /// each read of it.
    struct Growing<'a> {
        data: &'a Path,
        log: Mutex<Log>,
        asked: Mutex<u8>,
    }

    impl Ask for Growing<'_> {
        fn ask(&self, _: Question) -> Answer {
            let mut asked = self.asked.lock().unwrap();
            *asked += 1;
            let mut log = self.log.lock().unwrap();
            let given = log.given();
            *log = log.clone().with_key(&plain(*asked + 1), &plain(1));
            assert!(read_own(self.data, log.given()).is_ok());
            given
        }

        fn declared(&self, _: &str, _: &Path, _: &str) -> Answer {
            Answer::Unread("it says nothing of a policy".to_owned())
        }
    }

    /// Where another process takes more of the ledger during every read, the
    /// reads end with a refusal, and what the other kept stays.
    #[test]
    fn a_ledger_that_grows_during_each_read() {
        let data = tempfile::tempdir().unwrap();
        let timber = Growing {
            data: data.path(),
            log: Mutex::new(Log::made(&plain(1))),
            asked: Mutex::new(0),
        };
        let refused = of_computer(data.path(), &local(), &timber, &words());
        let refused = refused.err().unwrap();
        assert!(refused.contains("during each of 5 reads"), "{refused}");
        assert_eq!(*timber.asked.lock().unwrap(), 5);
        let taken = last_taken(&data.path().join("ledgers/own/last.json"));
        assert_eq!(taken.unwrap().unwrap().size, 6);
    }

    /// Where Rollway can't look whether the drive's ledger was an account's,
    /// the drive does not count by the computer's own, and timber is asked for
    /// nothing.
    #[test]
    fn a_folder_of_ledgers_that_does_not_read() {
        let data = tempfile::tempdir().unwrap();
        std::fs::write(data.path().join(DOMAINS), "no folder").unwrap();
        let timber = Script::default();
        timber.ledger(Log::made(&plain(1)).given());
        let refused = of_computer(data.path(), &local(), &timber, &words());
        let refused = refused.err().unwrap();
        let says = "nothing says whether the drive's ledger was an account's";
        assert!(refused.contains(says), "{refused}");
        assert_eq!(timber.asked(), 0);
    }

    /// A read that ends between the two files that it keeps leaves how far it
    /// took the ledger, and the next goes on from there.
    #[test]
    fn a_read_that_ends_between_its_two_files() {
        let data = tempfile::tempdir().unwrap();
        let log = Log::made(&plain(1)).with_machine(&plain(3), &plain(1));
        let own = data.path().join("ledgers/own");
        let of_drive = own.join(store_id(&local()));
        assert!(read_own(data.path(), log.given()).is_ok());
        std::fs::remove_file(&of_drive).unwrap();
        // A folder in the place of the drive's file ends the read there.
        std::fs::create_dir(&of_drive).unwrap();
        let later = log.with_key(&plain(2), &plain(1));
        assert!(read_own(data.path(), later.given()).is_err());
        let taken = last_taken(&own.join(LAST)).unwrap().unwrap();
        assert_eq!(taken.size, 3);
        std::fs::remove_dir(&of_drive).unwrap();
        assert!(read_own(data.path(), later.given()).is_ok());
    }

    /// The ledger of the drive `local` by timber's `answer`, which another
    /// process got and handed over, by what the data folder of `folders` keeps.
    async fn handed(folders: &Folders, answer: Answer) -> Arc<dyn Ledger> {
        let source = Source::handed(Some(no_accounts(folders)), answer);
        let (drive, build) = (local(), build());
        let read = source.read(folders, &drive, &build, Duration::ZERO, Wait::None);
        read.await
    }

    /// The accounts of a computer that has none, beside `folders`.
    fn no_accounts(folders: &Folders) -> Accounts {
        crate::store::open::tests::accounts(&folders.state.join("accounts"))
    }

    /// An answer of timber's that was handed over is judged as one that timber
    /// gave here: a ledger that goes on from what was last taken counts and is
    /// kept, by its domain and how far it goes, and its name is that of the
    /// read by timber itself.
    #[test]
    fn a_handed_answer_that_is_given() {
        kit::run(Setup::default(), |kit| async move {
            let folders = folders(&kit);
            let (owner, second) = (plain(1), plain(2));
            let log = Log::made(&owner);
            let longer = log.clone().with_key(&second, &owner);
            for (log, size) in [(&log, 1), (&longer, 2)] {
                let ledger = handed(&folders, log.given()).await;
                assert!(ledger.is_own());
                assert!(ledger.holder(&owner.public_key()).unwrap().is_some());
                let by_timber = read_own(&folders.data, log.given());
                let by_timber = by_timber.unwrap_or_else(|why| panic!("{why}"));
                assert_eq!(ledger.named(), by_timber.named());
                let own = folders.data.join(DOMAINS).join(OWN);
                let taken = last_taken(&own.join(LAST)).unwrap().unwrap();
                assert_eq!((taken.domain, taken.size), (log.domain(), size));
                let domain = std::fs::read_to_string(own.join(store_id(&local()))).unwrap();
                assert_eq!(domain.trim(), log.domain());
            }
        });
    }

    /// A handed answer that gives no ledger says why, and one with an entry
    /// that no owner signed is refused whole. Nothing is kept of any.
    #[test]
    fn a_handed_answer_that_is_absent_or_unread() {
        kit::run(Setup::default(), |kit| async move {
            let folders = folders(&kit);
            let forged = Log::made(&plain(1)).with_machine(&plain(3), &plain(2));
            let cases = [
                (Answer::Absent(TIMBERS_ABSENT.to_owned()), NO_LEDGER),
                (
                    Answer::Unread("timber is gone".to_owned()),
                    "timber is gone",
                ),
                (forged.given(), "entry `2`"),
            ];
            for (answer, says) in cases {
                let ledger = handed(&folders, answer).await;
                let refused = ledger.holder(&plain(1).public_key()).unwrap_err();
                assert!(refused.contains(says), "{says}: {refused}");
            }
            assert!(!folders.data.join(DOMAINS).exists());
        });
    }

    /// A handed ledger of another owner, and one that is shorter than what was
    /// last taken, count for nothing and change nothing that is kept, nor does
    /// one that is absent where one was taken.
    #[test]
    fn a_handed_answer_that_does_not_go_on_from_the_last() {
        kit::run(Setup::default(), |kit| async move {
            let folders = folders(&kit);
            let (owner, other) = (plain(1), plain(2));
            let shorter = Log::made(&owner);
            let whole = shorter.clone().with_key(&other, &owner);
            let last = folders.data.join(DOMAINS).join(OWN).join(LAST);
            assert!(handed(&folders, whole.given()).await.is_own());
            let kept = std::fs::read(&last).unwrap();
            let cases = [
                (Log::made(&other).given(), "another ledger stands"),
                (shorter.given(), "was cut: it has 1 entries"),
                (Answer::Absent(TIMBERS_ABSENT.to_owned()), "is lost"),
            ];
            for (answer, says) in cases {
                let ledger = handed(&folders, answer).await;
                let refused = ledger.holder(&owner.public_key()).unwrap_err();
                assert!(refused.contains(says), "{says}: {refused}");
                assert_eq!(std::fs::read(&last).unwrap(), kept);
            }
        });
    }

    /// Where Rollway took no ledger of this computer before, timber's `absent`
    /// says that there is none, with the command that makes it, and any other
    /// answer that gives none never says so. Nothing is kept of either.
    #[test]
    fn a_computer_with_no_ledger() {
        let data = tempfile::tempdir().unwrap();
        let none = read_own(data.path(), Answer::Absent("it has none".to_owned()));
        assert_eq!(none.err().unwrap(), NO_LEDGER);
        assert!(NO_LEDGER.contains("timber init --key <file>"));
        for answer in [
            Answer::Unread("timber is too old".to_owned()),
            Answer::Given(json!({"entries": "none"})),
            Answer::Given(json!({"entries": []})),
        ] {
            let refused = read_own(data.path(), answer).err().unwrap();
            assert!(refused.contains("does not read"), "{refused}");
            assert!(!refused.contains("timber init"), "{refused}");
        }
        assert!(!data.path().join(DOMAINS).exists());
    }

    /// A drive that counted by an account's ledger does not count by the
    /// computer's own once no account names it, and one that an account names
    /// asks timber for nothing.
    #[test]
    fn a_drive_of_an_account_and_the_computers_own_ledger() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Script::default();
            let log = Log::made(&plain(1));
            timber.ledger(log.given());
            let folders = folders(&kit);
            let accounts = crate::store::open::tests::accounts(&kit.state().join("accounts"));
            let of_an_account = [("local", crate::store::open::tests::ROLLWAYS)];
            crate::store::open::tests::attach(accounts.folder(), "a", &of_an_account);
            let read = |accounts| {
                let source = Source::host(accounts, Arc::new(timber.clone()));
                let (folders, build) = (folders.clone(), build());
                async move {
                    let (drive, wait) = (local(), Wait::None);
                    let read = source.read(&folders, &drive, &build, Duration::ZERO, wait);
                    read.await
                }
            };
            assert!(!read(Some(accounts)).await.is_own());
            assert_eq!(timber.asked(), 0);

            let own = read(None).await;
            assert_eq!(timber.asked(), 1);
            assert!(own.holder(&plain(1).public_key()).unwrap().is_some());

            let file = folders.data.join(DOMAINS).join(store_id(&local()));
            std::fs::write(&file, "sha256:an-accounts\n").unwrap();
            let refused = read(None).await.holder(&plain(1).public_key()).unwrap_err();
            assert!(refused.contains("was an account's"), "{refused}");
            assert!(refused.contains(&file.display().to_string()), "{refused}");
        });
    }

    /// Where an account's `host.toml` does not read, it can name the drive, so
    /// the drive does not count by the computer's own ledger, nor where the
    /// folder of the accounts is unknown or does not read. An account that
    /// reads and names another drive changes nothing, nor does a folder that
    /// is not there.
    #[test]
    fn an_account_that_does_not_read_can_name_the_drive() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Script::default();
            timber.ledger(Log::made(&plain(1)).given());
            let folders = folders(&kit);
            let folder = kit.state().join("accounts");
            let accounts = || Some(crate::store::open::tests::accounts(&folder));
            let read = |accounts| {
                let source = Source::of_accounts(accounts, Arc::new(timber.clone()));
                let (folders, build) = (folders.clone(), build());
                async move {
                    let (drive, wait) = (local(), Wait::None);
                    let read = source.read(&folders, &drive, &build, Duration::ZERO, wait);
                    read.await.holder(&plain(1).public_key())
                }
            };
            let refused = read(None).await.unwrap_err();
            assert!(refused.contains("XDG_CONFIG_HOME"), "{refused}");
            assert!(read(accounts()).await.unwrap().is_some());

            let of_another = [("d1", crate::store::open::tests::ROLLWAYS)];
            crate::store::open::tests::attach(&folder, "a", &of_another);
            assert!(read(accounts()).await.unwrap().is_some());

            let asked = timber.asked();
            let file = folder.join("b").join("host.toml");
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            for text in ["", "drives = [", "format = \"weir-attachment/1\"\n"] {
                std::fs::write(&file, text).unwrap();
                let refused = read(accounts()).await.unwrap_err();
                assert!(refused.contains("whether an account"), "{refused}");
            }
            std::fs::remove_dir_all(&folder).unwrap();
            std::fs::write(&folder, "no folder").unwrap();
            let refused = read(accounts()).await.unwrap_err();
            assert!(refused.contains("whether an account"), "{refused}");
            assert_eq!(timber.asked(), asked);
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
