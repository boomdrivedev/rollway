//! The head of Rollway's store, given to timber so that a member's act counts
//! for good: timber checks it, signs it as the computer and writes it into the
//! computer's own ledger
//! (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself;
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//!
//! A write gives one where the ledger holds no head of the store, where a
//! signed act is past the last one, whichever write held it, or where the last
//! one is more than a day old. So the ledger, which is never shortened, grows
//! by what a person signs, and by one head a day at most of what nobody signed.
//! No read, timer or serving process gives one.
//!
//! No command waits for it, since timber can take half a minute. A command
//! that wrote starts this same program again, with the hidden `give-head`, in
//! a process group of its own, and ends. That process reads the store, gives its
//! newest head and ends too. What is owed is kept nowhere: the ledger's last
//! head of the store says it at each write, so where the process ended before
//! it gave the head, the next write starts another. The head covers every event
//! before it, and a store's first one those from before any head was given.
//!
//! Of the processes of one drive, one gives a head and one waits for it, which
//! then gives the newest alone; any other ends at once.
//!
//! A drive that an account names gives none here: its object in the cloud
//! writes its heads.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use tokio::time::Instant;
use weir_resident::store::DriveId;

use crate::ledger::Line;
use crate::store::drive_store::{NotYet, ToGive};
use crate::store::open::store_id;
use crate::store::DriveStore;
use crate::timber::{has_no_own_key, Give, Taken};

/// How old the ledger's last head of a store is at most, before a write that
/// holds no signed act gives another.
const A_DAY: time::Duration = time::Duration::DAY;

/// Whether a head that was written `at`, in RFC 3339, no longer stands for the
/// day at `now`. One from after `now` does not either: the clock was set back,
/// and else nothing would be given until it is there again. The next head has
/// the new clock's time, so that is one more, and no more.
pub fn is_old(at: &str, now: OffsetDateTime) -> bool {
    let at = OffsetDateTime::parse(at, &Rfc3339);
    !at.is_ok_and(|at| at <= now && now - at <= A_DAY)
}

/// How often one process gives a head, each from the last one that timber says
/// it holds: another process can give one meanwhile.
const TRIES: usize = 3;

/// How long a process waits for its turn: longer than one giving takes, whose
/// every step is bounded.
const TURN_WITHIN: Duration = Duration::from_secs(600);

/// How often it looks for its turn.
const LOOKS_EVERY: Duration = Duration::from_millis(100);

/// Why no head is given where the ledger's last is of another store of the
/// drive, with what the person does.
pub const ANOTHER: &str = "this computer's ledger of keys holds a head of another store of this drive, as after the store was begun anew or put back from an earlier backup, and timber takes none that does not go on from it. To have what you sign count for good, put back the drive's store that the ledger knows, from a later backup of Rollway's data folder";

/// The folder of a drive in Rollway's state folder that holds who gives its
/// head now, and why the last one was not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder(PathBuf);

/// A head that timber did not take.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Last {
    /// How many of the store's events it covers.
    pub size: u64,
    /// Why it was not taken.
    pub why: String,
}

impl Folder {
    /// The folder of `drive` in Rollway's state folder `state`.
    pub fn of(state: &Path, drive: &DriveId) -> Folder {
        Folder(state.join("heads").join(store_id(drive)))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    fn not_taken(&self) -> PathBuf {
        self.0.join("not-taken.json")
    }

    fn told(&self) -> PathBuf {
        self.0.join("told")
    }

    /// The last head, where timber did not take it; none where it did, and
    /// where nothing says.
    pub fn last(&self) -> Option<Last> {
        serde_json::from_slice(&std::fs::read(self.not_taken()).ok()?).ok()
    }

    /// Keeps `last`, or that the last head was taken where it is none.
    pub(crate) fn keep(&self, last: Option<&Last>) -> io::Result<()> {
        let Some(last) = last else {
            return [self.not_taken(), self.told()].iter().try_for_each(|file| {
                match std::fs::remove_file(file) {
                    Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                    _ => Ok(()),
                }
            });
        };
        let mut beside = tempfile::NamedTempFile::new_in(&self.0)?;
        serde_json::to_writer(&mut beside, last)?;
        beside.flush()?;
        beside.persist(self.not_taken()).map_err(|e| e.error)?;
        Ok(())
    }

    /// Whether the person was told `why` already, since the last head that
    /// was taken.
    fn is_told(&self, why: &str) -> bool {
        std::fs::read_to_string(self.told()).is_ok_and(|told| told == why)
    }

    /// Takes the lock `name` where nobody holds it.
    fn lock(&self, name: &str) -> Result<Option<File>, String> {
        let path = self.0.join(name);
        let unlocked = |error: io::Error| format!("{} is not locked: {error}", path.display());
        std::fs::create_dir_all(&self.0).map_err(unlocked)?;
        let mut options = OpenOptions::new();
        let file = options.write(true).create(true).truncate(false).open(&path);
        let file = file.map_err(unlocked)?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(unlocked(error)),
        }
    }

    /// The turn to give a head, held until it is dropped; none where another
    /// process waits for it already, which has not read the store yet and so
    /// gives what this one would.
    async fn turn(&self) -> Result<Option<File>, String> {
        let Some(next) = self.lock("next")? else {
            return Ok(None);
        };
        let started = Instant::now();
        loop {
            if let Some(turn) = self.lock("lock")? {
                // Before the store is read, so that a write after that read
                // finds the place free.
                drop(next);
                return Ok(Some(turn));
            }
            if started.elapsed() >= TURN_WITHIN {
                return Err("another process gives the store's head still".to_owned());
            }
            tokio::time::sleep(LOOKS_EVERY).await;
        }
    }
}

/// Gives `timber` the newest head of `store` where one is due at the moment
/// that `now` gives, and keeps why where it was not taken. It gives none where the drive counts by no such ledger that reads.
pub async fn give(
    store: &DriveStore,
    timber: &dyn Give,
    now: impl Fn() -> OffsetDateTime,
) -> Result<(), String> {
    let folder = store.heads()?;
    let Some(_turn) = folder.turn().await? else {
        return Ok(());
    };
    let mut from = None;
    let mut not_taken = None;
    for _ in 0..TRIES {
        let owed = store.reading(|reading| reading.to_give(from.as_ref(), now()));
        let (size, why) = match owed.await? {
            None => return Ok(()),
            Some(ToGive::Nothing) => {
                not_taken = None;
                break;
            }
            Some(ToGive::Another(size)) => (size, ANOTHER.to_owned()),
            Some(ToGive::Head(head)) => match timber.give(&head) {
                Taken::Held | Taken::NoLedger => {
                    not_taken = None;
                    break;
                }
                Taken::Refused { why, last } => {
                    let goes_on = last.is_some() && last != from;
                    if goes_on {
                        from = last;
                    }
                    not_taken = Some((head.size, why));
                    if goes_on {
                        continue;
                    }
                    break;
                }
                Taken::Unread(why) => (head.size, why),
            },
        };
        not_taken = Some((size, why));
        break;
    }
    let last = not_taken.map(|(size, why)| Last { size, why });
    let kept = folder.keep(last.as_ref());
    kept.map_err(|error| format!("{} keeps nothing: {error}", folder.0.display()))
}

/// Why no head in the ledger covers an act that a member signed in `store`, in
/// words for the person, once: none where they were told the same, and none of
/// events that nobody signed. The store and the ledger say first that an act
/// waits still, since timber can have taken a head whose answer went astray,
/// and the drive can count by an account's ledger since.
pub async fn untold(store: &DriveStore) -> Option<Line> {
    let folder = store.heads().ok()?;
    let last = folder.last()?;
    if folder.is_told(&last.why) {
        return None;
    }
    let not_yet = store.reading(|reading| reading.acts_not_yet(|_| true));
    let line = match not_yet.await.ok()? {
        Some(NotYet::Owed) if has_no_own_key(&last.why) => Line::no_own_key(),
        Some(NotYet::Owed) => Line::from(format!(
            "What you sign on this drive counts, and is not for good yet, as timber did not write it into this computer's ledger of keys: {}. Rollway gives it again after its next write.",
            last.why.trim_end_matches('.')
        )),
        Some(NotYet::Another) => Line::from(format!(
            "What you sign on this drive counts only while your key stands, and is not for good yet: {ANOTHER}."
        )),
        None => {
            // The computer's own ledger that does not read now can lack the
            // head still, and an account's holds none of this computer.
            let ledger = store.ledger().await;
            if !ledger.is_own() || ledger.own_heads().is_some() {
                let _ = folder.keep(None);
            }
            return None;
        }
    };
    // One that is not kept is told again, and hides nothing.
    let _ = std::fs::write(folder.told(), &last.why);
    Some(line)
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    use serde_json::json;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_tree::{chain_of, Document, TreeHash};

    use super::*;
    use crate::command::tell_not_taken;
    use crate::commands::support::{self, id, no_bolt, AT, NOW, ROLLWAY};
    use crate::commands::{plain_look, show, status, Host};
    use crate::events::Event;
    use crate::ledger::own::{plain, Log};
    use crate::store::drive_store::Gives;
    use crate::timber::{Answer, Ask, HeldHead, Question, StoreHead};

    /// timber as it takes a head: it holds one to the last of its ledger by
    /// weir's tree, and writes it into the ledger that it gives.
    #[derive(Clone)]
    struct Timber(Arc<Mutex<Held>>);

    struct Held {
        log: Log,
        last: Option<HeldHead>,
        /// What it answers first, in place of taking a head.
        says: VecDeque<Taken>,
        given: Vec<StoreHead>,
        /// The computer's clock, which timber and Rollway read.
        now: OffsetDateTime,
        /// How often a write started the process that gives a head.
        starts: usize,
    }

    /// The seeds of the owner's key, of the machine's and of the owner's
    /// second key.
    const OWNER: u8 = 1;
    const MACHINE: u8 = 2;
    const SECOND: u8 = 3;

    impl Timber {
        fn new() -> Timber {
            let log = Log::made(&plain(OWNER)).with_machine(&plain(MACHINE), &plain(OWNER));
            Timber(Arc::new(Mutex::new(Held {
                log,
                last: None,
                says: VecDeque::new(),
                given: Vec::new(),
                now: at(NOW),
                starts: 0,
            })))
        }

        fn says(&self, taken: Taken) {
            self.0.lock().unwrap().says.push_back(taken);
        }

        /// The size of each head that it was given.
        fn given(&self) -> Vec<u64> {
            let held = self.0.lock().unwrap();
            held.given.iter().map(|head| head.size).collect()
        }

        fn now(&self) -> OffsetDateTime {
            self.0.lock().unwrap().now
        }

        /// Sets the computer's clock on, or back, by `by`.
        fn passes(&self, by: time::Duration) {
            self.0.lock().unwrap().now += by;
        }

        /// How many processes the writes started since this was asked last.
        fn started(&self) -> usize {
            std::mem::take(&mut self.0.lock().unwrap().starts)
        }

        /// The owner revokes the key that signed so far.
        fn revokes(&self) {
            let (owner, second) = (plain(OWNER), plain(SECOND));
            let mut held = self.0.lock().unwrap();
            let log = held.log.clone().with_key(&second, &owner);
            held.log = log.without_key(&owner, &second);
        }
    }

    impl Ask for Timber {
        fn ask(&self, question: Question) -> Answer {
            match question {
                Question::Ledger => self.0.lock().unwrap().log.given(),
                Question::SigningKey => Answer::Absent("it names none".to_owned()),
            }
        }

        fn declared(&self, _: &str, _: &Path, _: &str) -> Answer {
            Answer::Unread("it says nothing of a policy".to_owned())
        }
    }

    impl Give for Timber {
        fn give(&self, head: &StoreHead) -> Taken {
            let mut held = self.0.lock().unwrap();
            held.given.push(head.clone());
            if let Some(says) = held.says.pop_front() {
                return says;
            }
            let root = |root: &TreeHash| {
                use base64::Engine as _;
                base64::engine::general_purpose::STANDARD.encode(root.0)
            };
            let chained = chain_of(&Document {
                store: head.drive.clone(),
                class: head.store.clone(),
                events: head.events.clone(),
                heads: Vec::new(),
                before: head.before.clone(),
                consistency: Vec::new(),
                included: Vec::new(),
            });
            let is_at =
                |size: u64, of: &str| chained.roots.get(&size).map(root).as_deref() == Some(of);
            if let Some(last) = &held.last {
                if !is_at(last.size, &last.root) || !is_at(head.size, &head.root) {
                    return Taken::Refused {
                        why: "it does not go on from the last head".to_owned(),
                        last: held.last.clone(),
                    };
                }
            }
            let bytes = {
                use base64::Engine as _;
                base64::engine::general_purpose::STANDARD.decode(&head.root)
            };
            let bytes: [u8; 32] = bytes.unwrap().try_into().unwrap();
            let (drive, size) = (&head.drive, head.size);
            let log = held.log.clone();
            let now = crate::commands::moment(held.now);
            held.log = log.with_head_of(drive, size, TreeHash(bytes), &now, MACHINE);
            held.last = Some(HeldHead {
                size,
                root: head.root.clone(),
            });
            Taken::Held
        }
    }

    /// The drive `local`'s store as a new process opens it, by `timber`'s
    /// ledger and the computer's clock. `timber` counts each process that a
    /// write starts, and none runs by itself.
    fn store(kit: &Kit, timber: &Timber) -> DriveStore {
        let store = support::store(kit).by_timber(Arc::new(timber.clone()));
        let (starts, clock) = (timber.clone(), timber.clone());
        store.giving(
            Arc::new(move || starts.0.lock().unwrap().starts += 1),
            Arc::new(move || clock.now()),
        )
    }

    fn at(moment: &str) -> OffsetDateTime {
        OffsetDateTime::parse(moment, &Rfc3339).unwrap()
    }

    /// The process that gives a head.
    async fn gives(kit: &Kit, timber: &Timber) {
        let given = give(&store(kit, timber), timber, || timber.now()).await;
        given.unwrap_or_else(|why| panic!("{why}"));
    }

    /// Writes `n` events that no member signs, and answers how many processes
    /// the write started.
    async fn plans(kit: &Kit, timber: &Timber, n: u64) -> usize {
        timber.started();
        store(kit, timber).write_all(&planned(n)).await.unwrap();
        timber.started()
    }

    /// The host of a test, whose store counts by `timber`'s ledger.
    fn host(kit: &Kit, timber: &Timber) -> Host {
        let mut host = support::host(kit, "");
        host.store = store(kit, timber);
        host
    }

    /// Writes the proposal `n` of one unit and the owner's yes to it.
    async fn says_yes(kit: &Kit, timber: &Timber, n: u8) {
        let host = host(kit, timber);
        let unit = no_bolt(&id(0xc0 + n), &format!("unit-{n}"));
        support::made(&host, &id(0xa0 + n), &[], &[unit]).await;
        let yes = support::yes_of(&host, &id(0xa0 + n), &plain(OWNER)).await;
        support::write(&host, "v1.ProposalAnswered", yes).await;
    }

    /// How many units the yeses that count have put into the plan.
    async fn units(kit: &Kit, timber: &Timber) -> usize {
        let (standing, _) = store(kit, timber).read().await.unwrap();
        standing.plan.units.len()
    }

    /// `n` events that no member signs.
    fn planned(n: u64) -> Vec<Event> {
        let event = |point| {
            let args = json!({
                "repositories": [ROLLWAY], "place": null, "boom_point": point, "no_work": [], "at": AT,
            });
            Event::read("v1.RepositoriesPlanned", args).unwrap()
        };
        (1..=n).map(event).collect()
    }

    /// A yes whose head is in the ledger before the key's revocation counts
    /// after it, and one whose head is not does not, nor once a head that comes
    /// after the revocation covers it.
    #[test]
    fn a_yes_its_head_and_a_revocation() {
        for has_head in [true, false] {
            kit::run(Setup::default(), |kit| async move {
                let timber = Timber::new();
                says_yes(&kit, &timber, 1).await;
                if has_head {
                    gives(&kit, &timber).await;
                    assert_eq!(timber.given(), [2]);
                }
                assert_eq!(units(&kit, &timber).await, 1);
                timber.revokes();
                assert_eq!(units(&kit, &timber).await, usize::from(has_head));
                gives(&kit, &timber).await;
                assert_eq!(units(&kit, &timber).await, usize::from(has_head));
            });
        }
    }

    /// A head that went astray is kept as not taken, with why. The next one
    /// covers what it did, and nothing is given after it while no event comes.
    #[test]
    fn a_head_that_went_astray_and_the_next() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            says_yes(&kit, &timber, 1).await;
            timber.says(Taken::Unread("it is busy.".to_owned()));
            gives(&kit, &timber).await;
            let folder = store(&kit, &timber).heads().unwrap();
            let last = folder.last().unwrap();
            assert_eq!((last.size, &*last.why), (2, "it is busy."));

            says_yes(&kit, &timber, 2).await;
            gives(&kit, &timber).await;
            gives(&kit, &timber).await;
            assert_eq!(timber.given(), [2, 4]);
            assert_eq!(folder.last(), None);
            timber.revokes();
            assert_eq!(units(&kit, &timber).await, 2);
        });
    }

    /// What the next command in a terminal tells the person.
    async fn tells(kit: &Kit, timber: &Timber) -> Option<String> {
        let line = untold(&store(kit, timber)).await?;
        assert_eq!(line.command, None);
        Some(line.words)
    }

    /// Why timber did not take a head is told once, however often it says the
    /// same, and again after one that it took.
    #[test]
    fn a_refusal_is_told_once() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            let refused = || Taken::Refused {
                why: "no machine's key is here".to_owned(),
                last: None,
            };
            for (n, is_told) in [(1, true), (2, false)] {
                says_yes(&kit, &timber, n).await;
                timber.says(refused());
                gives(&kit, &timber).await;
                let told = tells(&kit, &timber).await;
                let says = |told: String| told.contains("no machine's key is here");
                assert_eq!(told.is_some_and(says), is_told, "{n}");
                assert_eq!(tells(&kit, &timber).await, None);
            }
            gives(&kit, &timber).await;
            assert_eq!(tells(&kit, &timber).await, None);
            says_yes(&kit, &timber, 3).await;
            timber.says(refused());
            gives(&kit, &timber).await;
            assert!(tells(&kit, &timber).await.is_some());
        });
    }

    /// timber wrote the head into the ledger, and its answer went astray: the
    /// person is told nothing, and what was kept of it goes.
    #[test]
    fn a_head_that_was_taken_with_no_answer() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            says_yes(&kit, &timber, 1).await;
            gives(&kit, &timber).await;
            let folder = store(&kit, &timber).heads().unwrap();
            let astray = Last {
                size: 2,
                why: "it gave no answer".to_owned(),
            };
            folder.keep(Some(&astray)).unwrap();
            assert_eq!(tells(&kit, &timber).await, None);
            assert_eq!(folder.last(), None);
        });
    }

    /// What was kept of a head says nothing of a drive that counts by an
    /// account's ledger since, and goes. It stays where the computer's own
    /// ledger does not read for now, and is told once that does.
    #[test]
    fn a_kept_refusal_and_a_ledger_that_is_not_read() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            says_yes(&kit, &timber, 1).await;
            timber.says(Taken::Unread("it is busy".to_owned()));
            gives(&kit, &timber).await;
            let folder = store(&kit, &timber).heads().unwrap();
            let unread = crate::ledger::UnreadOwn::new("timber is gone".to_owned());
            let unread = support::store(&kit).by_ledger(Arc::new(unread));
            assert_eq!(untold(&unread).await, None);
            assert!(folder.last().is_some());
            assert!(tells(&kit, &timber).await.is_some());

            std::fs::remove_file(folder.told()).unwrap();
            assert_eq!(untold(&support::store(&kit)).await, None);
            assert_eq!(folder.last(), None);
        });
    }

    /// A computer whose ledger is gone by the time that the head comes keeps
    /// nothing to tell.
    #[test]
    fn a_head_that_no_ledger_takes() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            says_yes(&kit, &timber, 1).await;
            timber.says(Taken::NoLedger);
            gives(&kit, &timber).await;
            let folder = store(&kit, &timber).heads().unwrap();
            assert_eq!(folder.last(), None);
        });
    }

    /// Where timber holds another last head than the ledger that was read
    /// says, the head is given again from that one.
    #[test]
    fn a_head_goes_on_from_the_last_that_timber_names() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            says_yes(&kit, &timber, 1).await;
            // This process read the ledger before another gave its head.
            let early = store(&kit, &timber);
            early.read().await.unwrap();
            gives(&kit, &timber).await;
            says_yes(&kit, &timber, 2).await;
            give(&early, &timber, || timber.now()).await.unwrap();
            assert_eq!(timber.given(), [2, 4, 4]);
            let given = timber.0.lock().unwrap().given.clone();
            assert!(given[1].events.is_empty() && given[1].before.is_empty());
            assert_eq!(given[2].events.len(), 2);
            assert_eq!(early.heads().unwrap().last(), None);
        });
    }

    /// Three processes at once: one gives the head, one waits and finds it
    /// given, and one ends. The ledger holds one head.
    #[test]
    fn processes_that_give_a_head_at_once() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            says_yes(&kit, &timber, 1).await;
            tokio::join!(
                gives(&kit, &timber),
                gives(&kit, &timber),
                gives(&kit, &timber)
            );
            assert_eq!(timber.given(), [2]);
        });
    }

    /// A store of a thousand events from before any head: its first head
    /// covers them all and carries none, and the next, more than a day later,
    /// carries the one event since, with the edge of the tree at the first.
    #[test]
    fn the_first_head_of_a_store_of_a_thousand_events() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            assert_eq!(plans(&kit, &timber, 1000).await, 1);
            gives(&kit, &timber).await;
            timber.passes(time::Duration::hours(25));
            assert_eq!(plans(&kit, &timber, 1).await, 1);
            gives(&kit, &timber).await;
            let given = timber.0.lock().unwrap().given.clone();
            let carries = |head: &StoreHead| (head.size, head.before.len(), head.events.len());
            assert_eq!(
                given.iter().map(carries).collect::<Vec<_>>(),
                [(1000, 0, 0), (1001, 6, 1)]
            );
        });
    }

    /// The ledger's last head is of another store of the drive: none is given,
    /// and why is kept.
    #[test]
    fn a_store_begun_anew() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            says_yes(&kit, &timber, 1).await;
            for size in [2, 9] {
                {
                    let mut held = timber.0.lock().unwrap();
                    held.log = held.log.clone().with_head("local", size, MACHINE);
                }
                gives(&kit, &timber).await;
                assert_eq!(timber.given(), Vec::<u64>::new());
                let last = store(&kit, &timber).heads().unwrap().last().unwrap();
                assert!(last.why.contains("another store"), "{}", last.why);
            }
            let told = tells(&kit, &timber).await.unwrap();
            assert!(told.contains("later backup"), "{told}");
            assert!(!told.contains("gives it again"), "{told}");
            assert_eq!(tells(&kit, &timber).await, None);
        });
    }

    /// A yes in a store that the ledger's last head is not of: `status` says
    /// that nothing makes it count for good but the store that the ledger
    /// knows, at once, though no process gave a head yet, and also where the
    /// two stores hold as many events.
    #[test]
    fn a_yes_in_another_store_than_the_ledgers() {
        kit::run(Setup::default(), |kit| async move {
            for size in [2, 9] {
                let timber = Timber::new();
                {
                    let mut held = timber.0.lock().unwrap();
                    held.log = held.log.clone().with_head("local", size, MACHINE);
                    held.now = at("2026-12-14T13:00:00Z");
                }
                if size == 2 {
                    says_yes(&kit, &timber, 1).await;
                    assert_eq!(timber.started(), 2, "each says that it is another");
                } else {
                    std::fs::remove_dir_all(kit.data().join("ledgers")).unwrap();
                }
                let said = status::status(&mut host(&kit, &timber)).await.unwrap();
                let why = json!({"why": ANOTHER});
                assert_eq!(said.json.get("not_for_good"), Some(&why), "{size}");
                let text = said.text();
                let says = |words: &str| text.contains(words);
                assert!(says("not for good yet"), "{}", said.text());
                assert!(!says("gives it to timber"), "{}", said.text());
            }
        });
    }

    /// A write of nothing, one that is refused and a read start no process,
    /// also where a head is owed.
    #[test]
    fn what_starts_no_process() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            store(&kit, &timber).write_all(&[]).await.unwrap();
            store(&kit, &timber).read().await.unwrap();
            assert_eq!(timber.started(), 0);
            says_yes(&kit, &timber, 1).await;
            assert_eq!(timber.started(), 2, "the ledger holds no head yet");
            let merge = json!({
                "unit": id(9), "revision": "b".repeat(40), "branch": "main", "at": AT, "seq": 1,
            });
            let refused = Event::read("v1.UnitMerged", merge).unwrap();
            assert!(store(&kit, &timber).write(&refused).await.is_err());
            store(&kit, &timber).read().await.unwrap();
            status::status(&mut host(&kit, &timber)).await.unwrap();
            assert_eq!(timber.started(), 0);
        });
    }

    /// The writes of a day that no member signs give one head: the first gives
    /// it, none does up to a day later, and the next one after that does. A
    /// process that started before another gave the head gives none either.
    #[test]
    fn a_day_of_writes_that_nobody_signs() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            assert_eq!(plans(&kit, &timber, 1).await, 1);
            gives(&kit, &timber).await;
            for _ in 0..6 {
                timber.passes(time::Duration::hours(4));
                assert_eq!(plans(&kit, &timber, 1).await, 0);
                gives(&kit, &timber).await;
            }
            assert_eq!(timber.given(), [1]);
            timber.passes(time::Duration::SECOND);
            assert_eq!(plans(&kit, &timber, 1).await, 1);
            gives(&kit, &timber).await;
            assert_eq!(plans(&kit, &timber, 1).await, 0);
            gives(&kit, &timber).await;
            assert_eq!(timber.given(), [1, 8]);
        });
    }

    /// A signed act gives a head at once, however new the last one is, and the
    /// proposal before it, which nobody signs, gives none.
    #[test]
    fn a_signed_act_gives_a_head_at_once() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            plans(&kit, &timber, 1).await;
            gives(&kit, &timber).await;
            for (n, given) in [(1, vec![1, 3]), (2, vec![1, 3, 5])] {
                says_yes(&kit, &timber, n).await;
                assert_eq!(timber.started(), 1);
                gives(&kit, &timber).await;
                assert_eq!(timber.given(), given);
            }
        });
    }

    /// The process of a signed act ended before it gave the head: no read
    /// starts another, and the next write does, though nobody signs it. The act
    /// then counts for good, and the write after it gives none.
    #[test]
    fn a_lost_head_after_a_signed_act() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            plans(&kit, &timber, 1).await;
            gives(&kit, &timber).await;
            says_yes(&kit, &timber, 1).await;
            timber.started();
            store(&kit, &timber).read().await.unwrap();
            assert_eq!(timber.started(), 0);
            assert_eq!(plans(&kit, &timber, 1).await, 1);
            gives(&kit, &timber).await;
            assert_eq!(timber.given(), [1, 4]);
            assert_eq!(plans(&kit, &timber, 1).await, 0);
            timber.revokes();
            assert_eq!(units(&kit, &timber).await, 1);
        });
    }

    /// The clock is set back by a day, so the last head is from after now: the
    /// next write gives one, and the one after it none.
    #[test]
    fn a_clock_that_is_set_back() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            plans(&kit, &timber, 1).await;
            gives(&kit, &timber).await;
            timber.passes(-time::Duration::DAY);
            for started in [1, 0] {
                assert_eq!(plans(&kit, &timber, 1).await, started);
                gives(&kit, &timber).await;
                assert_eq!(timber.given(), [1, 2]);
            }
        });
    }

    /// A store that stood for a year gives one head at its first write, whatever
    /// that holds: where the computer had no ledger until now, and where the
    /// ledger's last head is from a year ago. Nothing comes before that write.
    #[test]
    fn the_first_write_of_a_store_of_a_year() {
        for had_ledger in [false, true] {
            kit::run(Setup::default(), |kit| async move {
                let timber = Timber::new();
                if had_ledger {
                    plans(&kit, &timber, 3).await;
                    gives(&kit, &timber).await;
                } else {
                    let none = crate::ledger::UnreadOwn::new("there is none".to_owned());
                    let none = support::store(&kit).by_ledger(Arc::new(none));
                    none.write_all(&planned(3)).await.unwrap();
                }
                timber.passes(time::Duration::days(365));
                store(&kit, &timber).read().await.unwrap();
                assert_eq!(timber.started(), 0);
                assert_eq!(plans(&kit, &timber, 1).await, 1);
                gives(&kit, &timber).await;
                let given: &[u64] = if had_ledger { &[3, 4] } else { &[4] };
                assert_eq!(timber.given(), given);
            });
        }
    }

    /// Events that nobody signed and that no head covers are told nowhere,
    /// though timber did not take their head.
    #[test]
    fn unsigned_events_with_no_head_are_told_nowhere() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            plans(&kit, &timber, 1).await;
            timber.says(Taken::Unread("it is busy".to_owned()));
            gives(&kit, &timber).await;
            assert!(store(&kit, &timber).heads().unwrap().last().is_some());
            let said = status::status(&mut host(&kit, &timber)).await.unwrap();
            assert_eq!(said.json.get("not_for_good"), None);
            assert_eq!(tells(&kit, &timber).await, None);
        });
    }

    /// A drive whose ledger is no computer's own starts nothing, at a write or
    /// a read, and gives nothing.
    #[test]
    fn a_drive_of_an_account_gives_nothing_here() {
        kit::run(Setup::default(), |kit| async move {
            let starts: Gives = Arc::new(|| panic!("a head is given"));
            let of_account = support::store(&kit).giving(starts, Arc::new(|| at(NOW)));
            of_account.write_all(&planned(2)).await.unwrap();
            of_account.read().await.unwrap();
            let timber = Timber::new();
            let given = give(&of_account, &timber, || timber.now()).await;
            assert_eq!(given, Ok(()));
            assert_eq!(timber.given(), Vec::<u64>::new());
        });
    }

    /// How old a head is at which the next write gives another.
    #[test]
    fn a_head_that_is_more_than_a_day_old() {
        for (now, old) in [
            ("2026-12-11T09:00:00Z", false),
            ("2026-12-12T09:00:00Z", false),
            ("2026-12-12T09:00:01Z", true),
            ("2026-12-11T08:59:59Z", true),
        ] {
            assert_eq!(is_old(NOW, at(now)), old, "{now}");
        }
        assert!(is_old("", at(NOW)));
    }

    /// Where a member looks whether their yes counts, the proposal, its unit
    /// and the status, it says that it is not for good until its head is in
    /// the ledger, and nothing of a proposal whose yes is.
    #[test]
    fn a_yes_that_is_not_for_good_yet_says_so() {
        kit::run(Setup::default(), |kit| async move {
            let timber = Timber::new();
            says_yes(&kit, &timber, 1).await;
            gives(&kit, &timber).await;
            says_yes(&kit, &timber, 2).await;
            timber.says(Taken::Unread("it is busy".to_owned()));
            gives(&kit, &timber).await;
            let looked = |named: u8, is_owed: bool| {
                let mut host = host(&kit, &timber);
                async move {
                    let named = id(named);
                    let shown = show::show(&mut host, Some(&named), false).await.unwrap();
                    let words = shown.text();
                    assert_eq!(words.contains("is not for good yet"), is_owed, "{words}");
                    let why = is_owed.then(|| json!({"why": "it is busy"}));
                    assert_eq!(shown.json.get("not_for_good"), why.as_ref());
                }
            };
            looked(0xa1, false).await;
            looked(0xc1, false).await;
            looked(0xa2, true).await;
            looked(0xc2, true).await;
            let says = |text: &str| text.contains("not for good yet");
            let owed = status::status(&mut host(&kit, &timber)).await.unwrap();
            assert!(says(&owed.text()), "{}", owed.text());
            let words = owed.text();
            assert!(words.contains("did not take it: it is busy."), "{words}");

            gives(&kit, &timber).await;
            looked(0xa2, false).await;
            let given = status::status(&mut host(&kit, &timber)).await.unwrap();
            assert!(!says(&given.text()), "{}", given.text());
        });
    }

    /// timber's real words on a head where the computer has no key of its own:
    /// the ledger lacks the key that it has, or there is none to sign with.
    const NO_KEY: [&str; 2] = [
        "the head of rollway_local is not in the ledger: the host's key SHA256:abc stands for no machine of the domain; an owner adds it with timber init --key <owner key>",
        "the head of rollway_local is not in the ledger: the host's signer has no key to sign it: the signer (host key) holds no identity deneb: no key of this computer's own; an owner makes it and adds it with timber init --key <owner key>",
    ];

    /// Where the computer has no key of its own, the status, the proposal and
    /// its unit say in one line that the yes counts and what the missing key
    /// means, with the command below it. timber's words are in the JSON alone.
    #[test]
    fn a_yes_on_a_computer_with_no_key_of_its_own() {
        for why in NO_KEY {
            kit::run(Setup::default(), |kit| async move {
                let timber = Timber::new();
                says_yes(&kit, &timber, 1).await;
                timber.says(Taken::Refused {
                    why: why.to_owned(),
                    last: None,
                });
                gives(&kit, &timber).await;
                let mut host = host(&kit, &timber);
                let status = status::status(&mut host).await.unwrap();
                let proposal = show::show(&mut host, Some(&id(0xa1)), false).await;
                let unit = show::show(&mut host, Some(&id(0xc1)), false).await;
                for said in [status, proposal.unwrap(), unit.unwrap()] {
                    let text = said.pages[0].render(&plain_look());
                    let (words, command) = text.trim_end().rsplit_once('\n').unwrap();
                    let line = "What you signed counts. If you revoke your key, it stops counting: this computer has no key of its own yet.";
                    assert!(support::flat(words).ends_with(line), "{text}");
                    assert_eq!(command.trim(), "timber init --key <file>", "{text}");
                    let text = said.text();
                    for timbers in ["SHA256", "the host's", "owner key", "not for good"] {
                        assert!(!text.contains(timbers), "{text}");
                    }
                    assert_eq!(said.json["not_for_good"], json!({"why": why}));
                }
            });
        }
    }

    /// What a terminal says in front of a command, by whether that is the
    /// status.
    async fn warned(kit: &Kit, timber: &Timber, is_status: bool) -> String {
        let said = Arc::new(Mutex::new(String::new()));
        let mut host = host(kit, timber);
        let hears = Arc::clone(&said);
        host.warn = Box::new(move |page| {
            hears.lock().unwrap().push_str(&page.render(&plain_look()));
        });
        tell_not_taken(&host, is_status).await;
        let said = said.lock().unwrap().clone();
        said
    }

    /// The notice of a terminal says the same line and command, once. In front
    /// of the status, which says it itself, it is left out and counts as told.
    #[test]
    fn the_notice_of_a_computer_with_no_key_of_its_own() {
        for is_status in [false, true] {
            kit::run(Setup::default(), |kit| async move {
                let timber = Timber::new();
                says_yes(&kit, &timber, 1).await;
                timber.says(Taken::Refused {
                    why: NO_KEY[0].to_owned(),
                    last: None,
                });
                gives(&kit, &timber).await;
                let said = warned(&kit, &timber, is_status).await;
                let line = Line::no_own_key();
                if is_status {
                    assert_eq!(said, "");
                } else {
                    let (words, command) = said.trim_end().rsplit_once('\n').unwrap();
                    assert_eq!(support::flat(words), line.words);
                    assert_eq!(Some(command.trim()), line.command);
                }
                assert_eq!(warned(&kit, &timber, false).await, "");
            });
        }
    }
}
