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
//! head that it took.
//!
//! A drive that no account names has the ledger of its own host. No tool
//! gives a host a copy of one that weir-ledger reads, so the ledger of such
//! a drive holds no key, and says so, and no act of a member counts there.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use rollway_rules::counted::{self, Checked, Holder, Place, StoreHead};
use rollway_rules::Standing;
use serde_json::Value;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::HeadWords;
use weir_ledger::{At, Principal, Words};
use weir_resident::store::{Build, DriveId, Folders, OpenError, OpenStore};
use weir_resident::sync::Attached;

use crate::drive::LOCAL;
use crate::sign::PublicKey;
use crate::store::open::{call_labels, Accounts};
use crate::store::STORE;

/// Why the ledger of a drive that no account names holds no key.
pub const NO_COPY: &str = "this host holds no copy of the drive's ledger";

/// The domain of the origin of each head that the cloud signs.
const HEADS_DOMAIN: &str = "boomdrive.dev";

/// The word of the address of the key that signs the cloud's heads.
const HEADS_WORD: &str = "boomdrive";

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

/// A ledger that does not read, with why.
pub struct Unread(pub String);

impl Ledger for Unread {
    fn named(&self) -> String {
        "none".to_owned()
    }

    fn holder(&self, _: &PublicKey) -> Result<Option<Holder>, String> {
        Err(self.0.clone())
    }
}

/// An account's ledger, as the host's copy holds it up to its last head.
struct OfAccount {
    ledger: weir_ledger::Ledger,
    named: String,
    /// The heads of the drive's own store.
    heads: Vec<StoreHead>,
}

impl Ledger for OfAccount {
    fn named(&self) -> String {
        self.named.clone()
    }

    fn holder(&self, key: &PublicKey) -> Result<Option<Holder>, String> {
        let answer = self.ledger.holder(key, At::Head);
        let answer = answer.map_err(|behind| behind.to_string())?;
        match (answer.value, answer.stale) {
            (Some(held), stop) => Ok(match held.principal {
                Principal::Member(member) => Some(Holder::of(
                    member,
                    held.registered,
                    held.revoked,
                    &self.heads,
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
        Source::Given(Arc::new(Unread(NO_COPY.to_owned())))
    }

    /// The ledger of `drive`, whose copy lies in Rollway's `folders` and
    /// opens with `build`, trying again for up to `held_for` while another
    /// process holds it.
    pub async fn read(
        &self,
        folders: &Folders,
        drive: &DriveId,
        build: &Build,
        held_for: Duration,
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
            None => Arc::new(Unread(NO_COPY.to_owned())),
            Some(attached) => {
                match of_account(folders, drive, build, attached, &words(), held_for).await {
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

/// The ledger of the account that `attached` names, read by `words` for the
/// store of `drive`, or why it does not read.
async fn of_account(
    folders: &Folders,
    drive: &DriveId,
    build: &Build,
    attached: Attached,
    words: &Words,
    held_for: Duration,
) -> Result<OfAccount, String> {
    let attachment = match weir_attach::read_attachment(&attached.host_toml) {
        Ok(Some(attachment)) => attachment,
        Ok(None) => return Err(NO_COPY.to_owned()),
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
            let read = read_copy(&copy, drive, &attachment.host_id, words).await;
            // A lock still held at the end goes with the process, and what
            // was read stands.
            let _ = copy.shut().await;
            read.map_err(unread)
        }
        Err(why) => Err(why),
    };
    stop.cancel();
    tasks.close();
    tasks.wait().await;
    read
}

/// The ledger that `copy` holds up to the newest head that it can take, for
/// the store of `drive` on the host `host`.
async fn read_copy(
    copy: &OpenStore,
    drive: &DriveId,
    host: &str,
    words: &Words,
) -> Result<OfAccount, String> {
    // The last head stays where no newer one is taken, and weir's read says
    // where the copy never took one.
    let taken = copy.take_ledger_head(words.head(), WITHIN).await;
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
    let is_ours = |head: &&weir_ledger::StoreHead| {
        head.store == STORE
            && head.drive == drive.as_str()
            && (head.drive != LOCAL || head.host.as_deref() == Some(host))
    };
    let heads = ledger.heads().iter().filter(is_ours).map(|head| StoreHead {
        entry: head.entry,
        size: head.size,
    });
    Ok(OfAccount {
        heads: heads.collect(),
        named: format!(
            "{} at entry {}{}",
            copy.id(),
            last_key.unwrap_or_default(),
            stop.unwrap_or_default()
        ),
        ledger,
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
    use crate::drive::local;
    use crate::sign::soft::{Made, SoftKey};
    use crate::store::open::tests::{build, folders};
    use rollway_rules::counted::Unsure;
    use weir_resident::kit::cloud::DOMAIN;
    use weir_resident::kit::{self, Cloud, Setup};

    /// The host's copy of an account's ledger, from a stand-in for the cloud:
    /// it holds a member's key, and no other. It holds the key still where the
    /// cloud then gives no head. The two meet on a socket, so the test runs on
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
            let words = Words::new(HeadWords::new(DOMAIN, "example").unwrap(), call_labels());
            let host = kit.state().join("host");
            std::fs::create_dir_all(&host).unwrap();
            let other = SoftKey::new(Made::EcdsaSk, 2).public_key();
            for gives_a_head in [true, false] {
                if !gives_a_head {
                    cloud.keep_no_snapshot();
                }
                let attached = cloud.attached(&host, "acct-1");
                let (folders, drive, build) = (folders(&kit), local(), build());
                let read = of_account(&folders, &drive, &build, attached, &words, Duration::ZERO);
                let ledger = read.await.unwrap_or_else(|why| panic!("{why}"));
                let holder = Holder {
                    member: ada.clone(),
                    after: 0,
                    until: None,
                    unsure: None,
                };
                assert_eq!(ledger.holder(&key), Ok(Some(holder)));
                assert_eq!(ledger.holder(&other), Ok(None));
            }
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
        let no_copy = Unread(NO_COPY.to_owned());
        let ledgers: [(&dyn Ledger, &str); 4] = [
            (&unsure, "the read stopped"),
            (&revoked, "revoked"),
            (&none, "for no member"),
            (&no_copy, NO_COPY),
        ];
        for (ledger, why) in ledgers {
            let words = member(ledger, &key, "stop").unwrap_err();
            assert!(words.contains(why), "{words}");
            assert!(words.contains(&crate::sign::fingerprint(&key)), "{words}");
            assert!(words.ends_with("; stop"), "{words}");
        }
    }
}
