//! `DriveStore`, the store of one drive as a command holds it: opened for
//! one read or one write and shut after, so that no command holds it
//! longer (a-rollway-command-opens-its-store-only-to-read-or-write-it).
//! Where `rollway host` holds the store, the command reads a copy of it
//! through the resident's socket and opens none.
//!
//! A write judges each of its acts by Rollway's rules at the head of the
//! host's copy, in its order, and commits its events together only where
//! they take each. An opening that
//! finds the store held by another process tries again for up to the
//! family's limit for a try, and then says that another process holds it
//! (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit). A write
//! to a store with a backend waits, within its own bound, for its events
//! to reach the cloud before it shuts the store; an event still waiting stays
//! on the host's copy.
//!
//! A read and a write of a store with a backend each begin from what the
//! cloud holds: the opening waits, for up to [`PULL_FOR`], until the host's
//! copy holds what its object held when the sync connected
//! (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up). Where
//! it does not in that time, the store goes on from the host's copy as it was
//! last read, and [`DriveStore::behind`] says so, with since when. The store
//! of a command that only reads is [`DriveStore::at_once`], and waits no
//! longer than the cloud's usual time ([`super::cloud`]). A planning
//! run acts on what it reads, so its store is [`DriveStore::from_source`],
//! and is refused there instead, as millpond's tick is.
//!
//! While the store holds an act that nothing can judge, as the drive's ledger
//! does not read or is not known up to it, no write commits and no key signs
//! ([`Reading::judged`]): the plan is then shown and never acted on
//! (a-gate-check-fails-what-it-cannot-read).
//!
//! Each wait is on tokio's clock, so a command runs the store on a runtime
//! of its own, and a test on the kit's paused clock.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use livestore_schema::Event as _;
use rollway_rules::counted::{takes_a_member, Checked};
use rollway_rules::records::Started;
use rollway_rules::{
    for_a_run, judge, Act, Bolt, BoltPlace, BoltStage, ForARun, NewWork, Refusal, Standing,
    UnitState, Unreadable,
};
use serde_json::{Map, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use tokio::sync::OnceCell;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_bounded::Halt;
use weir_resident::check;
use weir_resident::health::CaughtUp;
use weir_resident::serve::wire::Code;
use weir_resident::store::{CommitError, DriveId, OpenError, OpenStore};

use super::acts::{Acts, PART_ANSWER, WHOLE_ANSWER};
use super::cloud::{self, Wait, USUALLY_IN};
use super::held::{Copied, Held};
use super::led::{self, Source as Stands};
use super::open::{self, Accounts, Build, Folders};
use super::reach::{Arrived, Way};
use super::tables::{
    self, ApprovalColumns, MilestoneTimes, PartAnswerColumns, PassedOver, ProposalColumns,
};
use super::through::{Answered, Broken, Connection, News};
use super::{fields, query, spoken, SPOKEN, STORE};
use crate::background::{Folder, Yes};
use crate::commands::{command_on, moment, now};
use crate::drive::Taken;
use crate::events::{v1, Event};
use crate::heads;
use crate::ledger::{Ledger, NotForGood, Source, Told, Unread, UnreadOwn};
use crate::not_judged;
use crate::sign::PublicKey;
use crate::timber::{HeldHead, OnHost, StoreHead};

/// How long a write to a store with a backend waits for none of its events
/// to wait on the cloud before it shuts the store.
pub const PUSH_FOR: Duration = Duration::from_secs(30);

/// How long an opening of a store with a backend waits for the host's copy
/// to hold what the cloud holds: long enough for a sync token, a connection
/// and a pull, and short enough for a person whose cloud does not answer.
pub const PULL_FOR: Duration = Duration::from_secs(10);

/// What a command says while it waits for the cloud's events.
pub(crate) const ASKS: &str = "Waiting for the cloud to say what the drive's plan holds now.";

/// What a command says while it waits for its own events to reach the cloud.
const SENDS: &str = "Waiting for the cloud to take what this computer wrote.";

/// The folder of Rollway's state that holds when each store was last read
/// from its source, as timber's holds its own, beside weir's `stores/` and
/// not in it.
const READ: &str = "read";

/// How many times a store is opened for one read or write where its ledger's
/// heads do not hold to its tree: one finds that, one opens it by the heads
/// that do, and one is left for events that came between.
const OPENINGS: usize = 3;

/// How often an opening of a held store, and a write's wait for its push,
/// look again.
const LOOKS_EVERY: Duration = Duration::from_millis(100);

/// The name of a unit's merge, by its generated type, which
/// [`Reading::landed`] selects. A test holds it to the names that the
/// rules read as a unit's merge
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub(crate) const MERGE: &str = v1::UnitMerged::NAME;

/// The names of the runs of a unit or of an elaboration that carry the number
/// of the record of flume's store that each was read from, by their generated
/// types, each of which raises the position in the store's tables once the rules
/// took it. A test holds them to the names that the rules read as an act and whose schema has `seq`
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub(crate) const RUNS: [&str; 4] = [
    v1::UnitStarted::NAME,
    v1::UnitMerged::NAME,
    v1::WorkAttemptFinished::NAME,
    v1::ElaborationStarted::NAME,
];

/// The names of the ask for a bolt's merge and of its cancel, by their
/// generated types.
const MERGE_ASKS: [&str; 2] = [
    v1::BoltMergeRequested::NAME,
    v1::BoltMergeCancelRequested::NAME,
];

/// The names of the events that a write commits as they are, since they are
/// no acts: that a bolt's branch was made, [`MERGE_ASKS`], which repositories a
/// planning run planned, and an amendment of a unit's attempt, which the
/// drive's judge answers after it
/// (a-changed-claim-reaches-work-in-flight-as-an-amendment).
const NO_ACTS: [&str; 5] = [
    v1::BoltBranchCreated::NAME,
    v1::BoltMergeRequested::NAME,
    v1::BoltMergeCancelRequested::NAME,
    v1::RepositoriesPlanned::NAME,
    v1::WorkAttemptAmended::NAME,
];

/// The newest ask for a bolt's merge that the store holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeAsk {
    /// Its number, from 1.
    pub number: i64,
    /// The commit that it asks for, or none where the store holds its cancel
    /// alone.
    pub head: Option<String>,
    /// Whether its cancel was requested.
    pub is_canceled: bool,
}

/// What the store holds of the runs of the plan's units and bolts beside
/// the standing.
#[derive(Clone, Debug, Default)]
pub struct Runs {
    /// The launch or the place, and the branch, of each started unit, by its
    /// id.
    pub started: BTreeMap<String, Started>,
    /// The launch and the base of each open bolt that has started, by the
    /// bolt's id. The place is flume's to say, by the launch.
    pub bolts: BTreeMap<String, Started>,
    /// Where each try that merged nothing ran, with its unit's id.
    pub earlier: Vec<(String, Started)>,
    /// The newest ask for the merge of each bolt, by its id.
    pub merge_asks: BTreeMap<String, MergeAsk>,
    /// The launches of bolts of which the store holds that each made its bolt's
    /// branch.
    pub branches: BTreeSet<String>,
    /// Each amendment of a unit's attempt, in the store's order
    /// ([`Reading::amendments`]).
    pub amended: Vec<v1::WorkAttemptAmended>,
}

/// The moments from which the plan's work can have waited, as the store holds them,
/// each none where the store holds none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaitedSince {
    /// Those of each unit, by its id.
    pub units: BTreeMap<String, UnitSince>,
    /// Those of each bolt, by its id.
    pub bolts: BTreeMap<String, BoltSince>,
}

/// The moments of one unit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitSince {
    /// When it came to stand queued: it entered the plan, or was last tried again.
    pub queued: Option<OffsetDateTime>,
    /// When its last launch ended, with its work merged or not.
    pub ended: Option<OffsetDateTime>,
}

/// The moments of one bolt.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoltSince {
    /// The member or the place that set its policy.
    pub policy_by: Option<String>,
    pub policy_at: Option<OffsetDateTime>,
    /// When its own last launch ended.
    pub ended: Option<OffsetDateTime>,
    /// When the last of its units that merged did.
    pub units_ended: Option<OffsetDateTime>,
    /// When it was last approved.
    pub approved: Option<OffsetDateTime>,
    /// When its merge was last asked for.
    pub asked: Option<OffsetDateTime>,
}

/// The moment that `at` gives in RFC 3339, or none.
fn moment_of(at: Option<&str>) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(at?, &Rfc3339).ok()
}

/// What the store holds of where one attempt of a unit ran.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ran {
    /// The launch that its start or its end named, by its id.
    pub launch: Option<String>,
    /// flume's place, where its start named one.
    pub place: Option<String>,
}

/// Where a unit ran by a start that named its `launch` or its `place`, from
/// `branch`; none where it names neither, or no branch.
fn started(
    launch: Option<String>,
    place: Option<String>,
    branch: Option<String>,
) -> Option<Started> {
    let is_named = launch.is_some() || place.is_some();
    is_named.then_some(Started {
        launch,
        place,
        branch: branch?,
    })
}

impl Runs {
    /// The place of each open bolt of `standing` as the store alone knows it: one
    /// stands where the store holds that the launch of the bolt's start made its
    /// branch, and its merge is asked for where the newest ask is not taken back.
    /// The store holds no head of a branch, so the head is taken to be the commit
    /// of the bolt's newest approval, which only a run can judge.
    pub fn places(&self, standing: &Standing) -> Vec<BoltPlace> {
        let open = standing.plan.bolts.iter().filter(|bolt| bolt.is_open());
        let made = open.filter(|bolt| {
            let launch = self.bolts.get(&bolt.bolt);
            let launch = launch.and_then(|started| started.launch.as_ref());
            launch.is_some_and(|launch| self.branches.contains(launch))
        });
        let places = made.map(|bolt| {
            let ask = self.merge_asks.get(&bolt.bolt);
            let newest = bolt.approvals.last();
            BoltPlace {
                bolt: bolt.bolt.clone(),
                stage: if ask.is_some_and(|ask| !ask.is_canceled) {
                    BoltStage::MergeRequested
                } else {
                    BoltStage::BranchCreated
                },
                head_commit: newest.map(|approval| approval.artifact.clone()),
            }
        });
        places.collect()
    }

    /// What the store holds of the units and the bolts that `standing` holds
    /// started, and of no other; why where it holds nothing of one of them.
    fn of(mut self, standing: &Standing) -> Result<Runs, String> {
        let units = &standing.plan.units;
        let started = || units.iter().filter(|unit| unit.state == UnitState::Started);
        let lacks_as_left =
            |work: String| format!("the store's tables do not hold {work} as its log leaves it");
        let has_started = |bolt: &&Bolt| bolt.is_open() && bolt.started;
        let bolts = || standing.plan.bolts.iter().filter(has_started);
        self.bolts
            .retain(|id, _| bolts().any(|bolt| bolt.bolt == *id));
        if let Some(bolt) = bolts().find(|bolt| !self.bolts.contains_key(&bolt.bolt)) {
            return Err(lacks_as_left(format!("the bolt {}", bolt.bolt)));
        }
        self.started
            .retain(|id, _| started().any(|unit| unit.id == *id));
        let lacks = started().find(|unit| !self.started.contains_key(&unit.id));
        match lacks {
            Some(unit) => Err(lacks_as_left(format!("the unit {}", unit.id))),
            None => Ok(self),
        }
    }
}

/// Where a bolt merged, as its `v1.BoltClosed` gives it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct MergedBolt {
    pub bolt: String,
    /// The branch that it merged into.
    pub branch: String,
    /// The commit that it merged as.
    pub revision: String,
    pub at: String,
}

/// Where a unit merged, as its `v1.UnitMerged` gives it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct MergedUnit {
    pub unit: String,
    /// The commit that it merged as.
    pub revision: String,
}

/// Where the events of a write are once it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reached {
    /// In the store that orders them: the cloud's, or the host's own where
    /// the store has no backend.
    Store,
    /// On the host's copy alone, waiting to reach the cloud, which can still
    /// put other events before them: a signed act of them may yet not count.
    Waits,
}

/// Why a write took no act.
#[derive(Debug)]
pub enum WriteError {
    /// The rules refused an act at the head of the host's copy, the first
    /// that they refused, with its rule, its words and its offer, and
    /// nothing was committed.
    Refused {
        /// The refused act's event, by its place in the write from 0.
        event: usize,
        refusal: Refusal,
    },
    /// The store did not open, did not read, or did not take the event.
    Failed(String),
}

/// The host's copy as last read: a copy that did not catch up with the cloud
/// in the time that an opening waited.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Behind {
    /// What kept the copy from catching up.
    pub cause: Cause,
    /// When the copy last held what the cloud held, in RFC 3339, or none
    /// where no opening on this host found that it did.
    pub since: Option<String>,
    /// Why it did not catch up: in weir's words, or in those of
    /// [`Cause::NoKey`].
    pub why: String,
}

/// What kept a host's copy from catching up with the cloud.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The computer keeps no key for the cloud: what a person is told.
    NoKey(String),
    /// The cloud was out of reach.
    Unreached,
    /// The copy did not hold it all after an opening waited this long.
    Within(Duration),
}

/// The act of each of `events`, none of one of [`NO_ACTS`], or why another is
/// no act that the rules judge.
fn acts_of(events: &[Event]) -> Result<Vec<Option<Act>>, WriteError> {
    let act = |event: &Event| {
        if NO_ACTS.contains(&event.name()) {
            return Ok(None);
        }
        let act = Act::from_event(event.name(), event.args());
        act.map(Some).map_err(|unreadable| {
            WriteError::Failed(match unreadable {
                Unreadable::NoAct(name) => format!("{name} is no act that the rules judge"),
                Unreadable::Args(name, why) => format!("{name} does not read: {why}"),
            })
        })
    };
    events.iter().map(act).collect()
}

/// Judges each of `acts`, those of one write in their order, against what
/// the acts before it leave of `standing`: the first refusal of the rules,
/// with the place of its event in the write.
fn judged(standing: &mut Standing, acts: &[Option<Act>]) -> Result<(), WriteError> {
    let acts = acts.iter().enumerate();
    for (event, act) in acts.filter_map(|(event, act)| Some((event, act.as_ref()?))) {
        judge(standing, act).map_err(|refusal| WriteError::Refused { event, refusal })?;
    }
    Ok(())
}

/// Holds each act of a member of `events`, those of one write in their order,
/// to `check`, after the events before it are taken into `acts`: each counts,
/// or none is written.
fn signed_held(
    acts: &mut Acts,
    events: &[Event],
    check: impl Fn(&mut Acts, &str, &Value) -> Option<Checked>,
) -> Result<(), WriteError> {
    for event in events {
        let args = event.args();
        let checked = check(acts, event.name(), &args);
        if let Some(Err(why)) = checked.as_ref().map(|checked| &checked.counts) {
            return Err(WriteError::Failed(format!(
                "{} is not written, so run the command again if the store changed meanwhile: {why}",
                event.name()
            )));
        }
        // The rules judged each act of the write before this check.
        let _ = acts.judge(event.name(), &args, checked.as_ref());
    }
    Ok(())
}

/// That none of the events of `store` waits to reach the cloud, of which
/// `waiting` do. The cloud can put other events before one that waits, and
/// the head that a signed act names is then no head of the store.
fn has_settled(store: &str, waiting: usize) -> Result<(), WriteError> {
    if waiting == 0 {
        return Ok(());
    }
    let (events, wait) = match waiting {
        1 => ("event", "waits"),
        _ => ("events", "wait"),
    };
    Err(WriteError::Failed(format!(
        "{waiting} {events} of {store} {wait} to reach the cloud, which can still order others before them, so no key signs now: run the command again once the cloud answers"
    )))
}

/// That the store took each signed act of `events`, those of one write, as
/// `acts`, read after their push, hold them; or why not, with the command that
/// shows how things stand on the drive `named`, where the command named it.
fn has_counted(acts: &Acts, events: &[Event], named: Option<&DriveId>) -> Result<(), WriteError> {
    for event in events.iter().filter(|event| has_signature(event)) {
        if let Some(why) = acts.passed_over(event.name(), &event.args()) {
            return Err(WriteError::Failed(format!(
                "the store passed over your {}, so it changed nothing, and what stood before it still stands: {why}. This happens where another event reaches the store first. See how things stand with `{}`, and then run the command again",
                event.name(),
                command_on(named, "rollway show")
            )));
        }
    }
    Ok(())
}

/// Whether `event` carries a signature.
fn has_signature(event: &Event) -> bool {
    event.args()["signature"].is_string()
}

/// The head of the host's copy as one read reads it, by which a command
/// checks what a key is to sign once the store is shut
/// (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).
pub struct Head {
    /// The store's id.
    store: String,
    /// The client id of the copy.
    client: String,
    pub standing: Standing,
    pub acts: Acts,
    /// How many of the store's events wait to reach the cloud.
    waiting: usize,
}

impl Head {
    /// Checks `events`, whose signed acts `signer` is yet to sign, as a write
    /// of them at this head does, all but the signature: by the rules, by
    /// the form of a signed act, and by weir's check of each event at a
    /// commit, which refuses what the event's schema refuses, a secret, and a
    /// path of the computer in a text that nobody wrote for others.
    /// None is taken while the store's own events wait to reach the cloud.
    pub fn takes(&self, events: &[Event], signer: &PublicKey) -> Result<(), WriteError> {
        has_settled(&self.store, self.waiting)?;
        judged(&mut self.standing.clone(), &acts_of(events)?)?;
        signed_held(&mut self.acts.clone(), events, |acts, name, args| {
            let is_signed = args["signature"].is_string();
            is_signed.then(|| acts.follows(name, args, signer))
        })?;
        let (spoken, fields) = (spoken(), fields());
        for (at, event) in events.iter().enumerate() {
            let (name, args) = (event.name(), event.args());
            // No event that a key signs names its maker, so none is held to
            // the principal that the store syncs as.
            check::check(&spoken, &fields, None, &self.client, None, name, &args).map_err(
                |why| {
                    let unfit = CommitError::Unfit {
                        store: self.store.clone(),
                        at: at + 1,
                        event: name.to_owned(),
                        why,
                    };
                    WriteError::Failed(unfit.to_string())
                },
            )?;
        }
        Ok(())
    }
}

/// Tells a person one line at once.
pub type Tells = Arc<dyn Fn(&str) + Send + Sync>;

/// Starts the process that gives timber the store's newest head
/// ([`crate::heads`]), and waits for nothing of it.
pub type Gives = Arc<dyn Fn() + Send + Sync>;

/// The file of a store's log in the store's folder.
const EVENT_LOG: &str = "eventlog.db";

/// How long a look of the resident waits for another holder of the store.
const HELD_FOR_A_LOOK: Duration = Duration::from_secs(5);

/// How many times a write is judged where another write comes first each time.
const JUDGINGS: usize = 32;

/// Gives the moment, by which a write judges how old the ledger's last head is.
pub type Clock = Arc<dyn Fn() -> OffsetDateTime + Send + Sync>;

/// What the store has to give timber for the computer's own ledger.
#[derive(Debug, PartialEq, Eq)]
pub enum ToGive {
    /// Nothing: the store holds no event, or none that is due past the
    /// ledger's last head ([`Reading::to_give`]).
    Nothing,
    /// Its newest head, as it goes on from the ledger's last.
    Head(Box<StoreHead>),
    /// The ledger's last head is none of this store's, so timber takes no
    /// other of it; with the store's size.
    Another(u64),
}

/// What an act that counts, and not for good yet, waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotYet {
    /// The next head that timber takes.
    Owed,
    /// The store that the ledger knows: its last head is none of this one's.
    Another,
}

/// `root` as the ledger holds it.
fn root_text(root: weir_tree::TreeHash) -> String {
    STANDARD.encode(root.0)
}

/// What a run of a drive would take further.
#[derive(Debug)]
pub struct Left {
    /// The plan, with what was said of new work.
    pub standing: Standing,
    pub runs: Runs,
    pub due: ForARun,
}

/// The store of one drive: in Rollway's data folder or its state folder,
/// whichever holds it, synced through the account whose `host.toml` names
/// the drive.
#[derive(Clone)]
pub struct DriveStore {
    /// Rollway's data folder and state folder, or why one is unknown.
    folders: Result<Folders, String>,
    drive: DriveId,
    /// The drive where `--drive`, `ROLLWAY_DRIVE` or a planning run's brief
    /// named it, which each command that is printed to run next then names
    /// too, or none where the folder or the computer's default gave it.
    named: Option<DriveId>,
    accounts: Option<Accounts>,
    /// The drive's ledger, by which a member's act counts.
    ledger: Source,
    /// The way to the resident, or none for the resident itself, whose stores
    /// these are, and for a test that opens each store by itself.
    way: Option<Way>,
    /// The build that each opening names the store's tables by.
    build: Build,
    /// How long an opening tries again while another process holds the
    /// store.
    held_for: Duration,
    /// How long a write waits for its push.
    push_for: Duration,
    /// How long an opening waits for the copy to catch up with the cloud.
    pull_for: Duration,
    /// Where an opening found that the copy did not catch up, which each
    /// clone of the store shares: a command waits for that once.
    behind: Arc<Mutex<Option<Behind>>>,
    /// The acts that nothing could judge at the last read, which each clone of
    /// the store shares, so that each answer says them.
    not_judged: Arc<Mutex<Vec<PassedOver>>>,
    /// Whether an opening whose copy did not catch up is refused.
    needs_source: bool,
    /// Whether the command only reads, and so waits no longer than the
    /// cloud's usual time.
    is_at_once: bool,
    /// Whether the cloud was in reach, or why not, which each clone of the
    /// store shares: a command tries that once.
    reached: Arc<OnceCell<Result<(), String>>>,
    /// What a person is told where the computer keeps no key for the cloud,
    /// which each clone of the store shares: a command looks for it once.
    no_key: Arc<OnceCell<Option<String>>>,
    /// Tells a person what the command waits for, where there is one to tell.
    tells: Option<Tells>,
    /// What was told, which each clone of the store shares: each once.
    told: Arc<Mutex<BTreeSet<&'static str>>>,
    /// Starts the process that gives timber the store's head, with the clock
    /// that says when one is due; none in that process itself, and in a test
    /// that starts none.
    gives: Option<(Gives, Clock)>,
}

/// An opening of a store, on the heap.
type Opened<'a> = Pin<Box<dyn Future<Output = Result<Kept, String>> + Send + 'a>>;

/// The store as one read or one write has it.
enum Kept {
    Open(Box<Holding>),
    Copied(Box<Through>),
}

impl Kept {
    /// The read of the store of `of`.
    fn reading<'a>(&'a self, of: &'a DriveStore) -> Reading<'a> {
        match self {
            Kept::Open(holding) => holding.reading(of),
            Kept::Copied(through) => through.reading(of),
        }
    }

    /// Lets the store go: an open one is shut, and the connection to the resident
    /// ends, so that none stands while a key is asked for
    /// (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).
    async fn shut(self) {
        if let Kept::Open(holding) = self {
            holding.shut().await;
        }
    }
}

/// What the resident gives of a store.
enum Asked {
    Copied(Box<Through>),
    /// The store itself, which this command opens, until the connection ends.
    Borrowed(Connection),
    /// The resident does not hold the store.
    Unserved,
    /// No resident answers.
    Nobody,
}

/// A copy of the store that the resident holds, with the connection that gave it.
struct Through {
    copied: Copied,
    by: Connection,
    /// The command's own ledger, by which the copy's tables count.
    ledger: Arc<dyn Ledger>,
}

impl Through {
    /// The read of the copy, of the store of `of`.
    fn reading<'a>(&'a self, of: &'a DriveStore) -> Reading<'a> {
        Reading::of(&self.copied, &of.drive, of.named(), &self.ledger)
    }
}

/// Why a store did not open.
pub(crate) enum Unopened {
    /// Another process holds it, in words.
    Held(String),
    Failed(String),
}

impl Unopened {
    fn why(self) -> String {
        match self {
            Unopened::Held(why) | Unopened::Failed(why) => why,
        }
    }
}

/// An open store, with the tasks that its opening runs on and their stop.
pub(crate) struct Holding {
    store: Arc<OpenStore>,
    ledger: Arc<dyn Ledger>,
    tasks: TaskTracker,
    stop: CancellationToken,
    /// The connection by which the resident lends the store, whose end gives it back,
    /// so it goes only once the store is shut.
    _borrowed: Option<Connection>,
}

impl Holding {
    /// The read of the open store of `of`.
    pub(crate) fn reading<'a>(&'a self, of: &'a DriveStore) -> Reading<'a> {
        Reading::of(&*self.store, &of.drive, of.named(), &self.ledger)
    }

    pub(crate) fn store(&self) -> &Arc<OpenStore> {
        &self.store
    }

    /// What names the ledger that the tables count by.
    pub(crate) fn ledger(&self) -> String {
        self.ledger.named()
    }

    /// Whether the tables count by the ledger `read`, whose heads are held to
    /// the tree of the store of `of` as it stands now.
    pub(crate) fn counts_by(
        &self,
        of: &DriveStore,
        read: &Arc<dyn Ledger>,
    ) -> Result<bool, String> {
        let sizes = read.turns_on();
        let held = match sizes.is_empty() {
            true => None,
            false => read.held_to(&self.reading(of).roots(&sizes)?),
        };
        Ok(held.as_ref().unwrap_or(read).named() == self.ledger())
    }

    /// Shuts the store and ends its tasks. A lock still held at the end is
    /// released with the folder's own lock all the same, and the act's
    /// answer stands.
    pub(crate) async fn shut(&self) {
        let _ = self.store.shut().await;
        self.stop.cancel();
        self.tasks.close();
        self.tasks.wait().await;
    }

    /// That Rollway reads each event of the store of `of`, whose copy went on
    /// `behind` where it did not catch up; or what a person does where one is
    /// of a form that this build does not read, so that no command shows or
    /// writes a part of a plan. LiveStore shuts the store at an event of a
    /// name that this build knows in another form, and passes over one of a
    /// name that it does not know. An unknown name of a version that Rollway
    /// speaks stops nothing.
    pub(crate) fn reads(&self, of: &DriveStore, behind: Option<&Behind>) -> Result<(), String> {
        let folder = self.store.folder();
        if let Some(closed) = self.store.closed() {
            return Err(open::told(closed.to_string(), folder));
        }
        if let Some(behind) = behind {
            let told = open::told(behind.why.clone(), folder);
            if told != behind.why {
                return Err(told);
            }
        }
        match self.reading(of).of_another_version()? {
            Some(event) => Err(open::start_over(&event, folder)),
            None => Ok(()),
        }
    }
}

/// The open store as a command's one read reads it: the standing, the
/// count of the store's log, each proposal's own columns, the events
/// passed over with the client id of the copy that it reads, and an event
/// of the log by its name and a field's value
/// (a-rollway-command-opens-its-store-only-to-read-or-write-it,
/// each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
pub struct Reading<'a> {
    store: &'a dyn Held,
    drive: &'a DriveId,
    /// The drive where the command named it ([`DriveStore::named`]).
    named: Option<&'a DriveId>,
    ledger: &'a Arc<dyn Ledger>,
}

impl<'a> Reading<'a> {
    /// The read of `store`, the store of `drive`, which the command named where
    /// `named` does, whose members' acts count by `ledger`.
    pub(crate) fn of(
        store: &'a dyn Held,
        drive: &'a DriveId,
        named: Option<&'a DriveId>,
        ledger: &'a Arc<dyn Ledger>,
    ) -> Reading<'a> {
        Reading {
            store,
            drive,
            named,
            ledger,
        }
    }

    /// The plan and its proposals that the host's copy holds.
    pub fn standing(&self) -> Result<Standing, String> {
        tables::standing(|sql, binds| query(self.store, sql, binds))
    }

    /// The acts that nothing can judge, in the store's order.
    pub fn not_judged(&self) -> Result<Vec<PassedOver>, String> {
        tables::not_judged(|sql, binds| query(self.store, sql, binds))
    }

    /// That the plan can be acted on: each act of the store is judged, or why
    /// one is not, with what to do. A command that goes on to write or to
    /// start something asks it first, so that it says this and not what a
    /// plan that nobody may rely on would have it say.
    pub fn judged(&self) -> Result<(), String> {
        not_judged::refusal(&self.not_judged()?, self.named).map_or(Ok(()), Err)
    }

    /// The head that a write is checked at before a key signs it, refused
    /// where an act cannot be judged.
    pub fn head(&self) -> Result<Head, String> {
        self.judged()?;
        Ok(Head {
            store: self.store.id().to_owned(),
            client: self.client().to_owned(),
            standing: self.standing()?,
            acts: self.acts()?,
            waiting: self.store.waiting(),
        })
    }

    /// That a write of `events`, whose acts are `acts`, can be committed at
    /// this read's head: each act of the store is judged, the rules take each
    /// of `acts`, each act of a member counts, and none of the store's own
    /// events waits to reach the cloud where one of `events` is signed.
    fn takes(&self, events: &[Event], acts: &[Option<Act>]) -> Result<(), WriteError> {
        self.judged().map_err(WriteError::Failed)?;
        let is_signed = events.iter().any(has_signature);
        if is_signed {
            has_settled(self.store.id(), self.store.waiting())?;
        }
        let mut standing = self.standing().map_err(WriteError::Failed)?;
        judged(&mut standing, acts)?;
        if is_signed || acts.iter().flatten().any(takes_a_member) {
            let mut acts = self.acts().map_err(WriteError::Failed)?;
            signed_held(&mut acts, events, Acts::check)?;
        }
        Ok(())
    }

    /// What a member is told first of the drive's ledger.
    pub fn told_of_ledger(&self) -> Told {
        Told::of(&**self.ledger)
    }

    /// The drive's ledger, as this read has it.
    pub fn ledger(&self) -> Arc<dyn Ledger> {
        self.ledger.clone()
    }

    /// Each proposal's own columns, in the order of their ids.
    pub fn proposals(&self) -> Result<Vec<ProposalColumns>, String> {
        tables::proposal_columns(|sql, binds| query(self.store, sql, binds))
    }

    /// The events that the store passed over, in the store's order.
    pub fn passed_over(&self) -> Result<Vec<PassedOver>, String> {
        tables::passed_over(|sql, binds| query(self.store, sql, binds))
    }

    /// The client id of the copy that this read reads, the host's own,
    /// which marks each act passed over that this host took.
    pub fn client(&self) -> &str {
        self.store.client_id()
    }

    /// Each approval of each bolt, by bolt and in the store's order.
    pub fn approvals(&self) -> Result<Vec<ApprovalColumns>, String> {
        tables::approvals(|sql, binds| query(self.store, sql, binds))
    }

    /// When each milestone was reached and each target in words ended.
    pub fn milestone_times(&self) -> Result<MilestoneTimes, String> {
        tables::milestone_times(|sql, binds| query(self.store, sql, binds))
    }

    /// Each answer of each part, by proposal and in the store's order.
    pub fn part_answers(&self) -> Result<Vec<PartAnswerColumns>, String> {
        tables::part_answers(|sql, binds| query(self.store, sql, binds))
    }

    /// The signed acts of the store's log, each checked, with what the next
    /// act names.
    pub fn acts(&self) -> Result<Acts, String> {
        Ok(Acts::of(
            self.drive.as_str(),
            self.ledger.clone(),
            self.leaves("")?,
        ))
    }

    /// What names the store among those that the drive had: the leaf of its
    /// log's first event, or nothing where it holds none.
    pub fn first(&self) -> Result<String, String> {
        let first = self.leaves("LIMIT 1")?.next();
        Ok(first.map_or_else(String::new, |first| weir_tree::leaf(&first).to_string()))
    }

    /// The events of the store's log as its tree takes them, in their order,
    /// up to the `limit` of the query.
    fn leaves(&self, limit: &str) -> Result<impl Iterator<Item = weir_tree::Event>, String> {
        let rows = self.log(&format!(
            "SELECT seqNumGlobal, parentSeqNumGlobal, name, argsJson, clientId, sessionId \
             FROM eventlog WHERE seqNumClient = 0 ORDER BY seqNumGlobal {limit}"
        ))?;
        Ok(rows.into_iter().map(|row| {
            let number = |column: &str| row[column].as_i64().unwrap_or_default().unsigned_abs();
            let text = |column: &str| row[column].as_str().unwrap_or_default();
            weir_tree::Event {
                number: number("seqNumGlobal"),
                parent: number("parentSeqNumGlobal"),
                name: text("name").to_owned(),
                args: serde_json::from_str(text("argsJson")).unwrap_or_default(),
                client: text("clientId").to_owned(),
                session: text("sessionId").to_owned(),
            }
        }))
    }

    /// How many events the store's tree holds.
    fn size(&self) -> Result<u64, String> {
        let rows = self.log("SELECT count(*) AS events FROM eventlog WHERE seqNumClient = 0")?;
        let size = rows.first().and_then(|row| row["events"].as_u64());
        Ok(size.unwrap_or_default())
    }

    /// Whether an act of `acts`, the store's, that `is_of` takes by its
    /// arguments, counts and is not for good yet, and what it then waits for
    /// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
    /// Each act that counts up to the last event that a head in the computer's
    /// own ledger covers does so for good. None where the drive counts by
    /// another ledger, or by one that does not read.
    pub fn not_yet(
        &self,
        acts: &Acts,
        is_of: impl Fn(&Value) -> bool,
    ) -> Result<Option<NotYet>, String> {
        let Some(heads) = self.ledger.own_heads() else {
            return Ok(None);
        };
        let heads: Vec<HeldHead> = heads.into_iter().map(|own| own.head).collect();
        let sizes: Vec<u64> = heads.iter().map(|head| head.size).collect();
        let roots = self.roots(&sizes)?;
        let is_own = |head: &&HeldHead| {
            let root = roots.get(&head.size);
            root.is_some_and(|root| root_text(*root) == head.root)
        };
        let until = heads.iter().filter(is_own).map(|head| head.size).max();
        let past = acts.signed_past(until.unwrap_or_default());
        if !past.iter().any(is_of) {
            return Ok(None);
        }
        // The ledger was read before the store, which only grows, so its last
        // head is of the store's own tree or of another store's.
        Ok(Some(match heads.last() {
            Some(last) if !is_own(&last) => NotYet::Another,
            _ => NotYet::Owed,
        }))
    }

    /// The same of the store's own acts, which it reads only where the drive
    /// counts by such a ledger.
    pub fn acts_not_yet(&self, is_of: impl Fn(&Value) -> bool) -> Result<Option<NotYet>, String> {
        if self.ledger.own_heads().is_none() {
            return Ok(None);
        }
        self.not_yet(&self.acts()?, is_of)
    }

    /// Whether a write that this read follows owes timber a head at `now`, as
    /// [`Reading::to_give`] says, by the ledger's last head and the log past
    /// it alone.
    fn owes(&self, now: OffsetDateTime) -> Result<bool, String> {
        let Some(heads) = self.ledger.own_heads() else {
            return Ok(false);
        };
        let Some(last) = heads.last() else {
            return Ok(true);
        };
        // The ledger was read before the write, so a head of as many events as
        // the store now holds is another store's, and the process says so.
        let size = last.head.size;
        if heads::is_old(&last.at, now) || self.size()? <= size {
            return Ok(true);
        }
        let signed = self.log(&format!(
            "SELECT seqNumGlobal FROM eventlog WHERE seqNumClient = 0 AND seqNumGlobal > {size} \
             AND json_type(argsJson, '$.signature') = 'text' LIMIT 1"
        ))?;
        Ok(!signed.is_empty())
    }

    /// What the store has to give timber at `now`, going on from the head
    /// `last`, else from the last that the ledger holds; none where the drive
    /// counts by no ledger of the computer's own that reads. A store's first
    /// head is due at once, and so is one past which the store holds a signed
    /// act. Events that nobody signed wait until the last head is more than a
    /// day old, so that the ledger, which is never shortened, grows by what a
    /// person signs.
    pub fn to_give(
        &self,
        last: Option<&HeldHead>,
        now: OffsetDateTime,
    ) -> Result<Option<ToGive>, String> {
        let Some(heads) = self.ledger.own_heads() else {
            return Ok(None);
        };
        let last = last.or(heads.last().map(|own| &own.head));
        // One that the ledger lacks was written since the ledger was read.
        let is_old = heads
            .iter()
            .rfind(|own| Some(&own.head) == last)
            .is_some_and(|own| heads::is_old(&own.at, now));
        let mut edge = weir_tree::RightEdge::default();
        // The edge at the last head, once the log reached it.
        let mut before = None;
        let mut events = Vec::new();
        for event in self.leaves("")? {
            edge.push(weir_tree::leaf(&event));
            if before.is_some() {
                events.push(event);
            } else if last.is_some_and(|last| last.size == edge.size()) {
                before = Some(edge.clone());
            }
        }
        let size = edge.size();
        if size == 0 {
            return Ok(Some(ToGive::Nothing));
        }
        let before = match (last, before) {
            (None, _) => Vec::new(),
            (Some(last), Some(before)) if root_text(before.root()) == last.root => {
                let is_signed = |event: &weir_tree::Event| event.args["signature"].is_string();
                if events.is_empty() || !(is_old || events.iter().any(is_signed)) {
                    return Ok(Some(ToGive::Nothing));
                }
                before.subtrees().to_vec()
            }
            (Some(_), _) => return Ok(Some(ToGive::Another(size))),
        };
        Ok(Some(ToGive::Head(Box::new(StoreHead {
            store: STORE.to_owned(),
            drive: self.drive.as_str().to_owned(),
            size,
            root: root_text(edge.root()),
            before,
            events,
        }))))
    }

    /// The root of the store's tree at each of `sizes` that its log reaches.
    fn roots(&self, sizes: &[u64]) -> Result<BTreeMap<u64, weir_tree::TreeHash>, String> {
        let mut roots = BTreeMap::new();
        let sizes: BTreeSet<u64> = sizes.iter().copied().collect();
        let Some(largest) = sizes.last() else {
            return Ok(roots);
        };
        let mut edge = weir_tree::RightEdge::default();
        for event in self.leaves(&format!("LIMIT {largest}"))? {
            edge.push(weir_tree::leaf(&event));
            if sizes.contains(&edge.size()) {
                roots.insert(edge.size(), edge.root());
            }
        }
        Ok(roots)
    }

    /// How many events the store's log holds.
    pub fn count(&self) -> Result<u64, String> {
        let rows = self.log("SELECT count(*) AS events FROM eventlog")?;
        let count = rows.first().and_then(|row| row["events"].as_u64());
        Ok(count.unwrap_or_default())
    }

    /// The number of the last event of the store's log, or 0.
    pub(crate) fn last(&self) -> Result<u64, String> {
        let rows = self.log("SELECT max(seqNumGlobal) AS last FROM eventlog")?;
        let last = rows.first().and_then(|row| row["last"].as_u64());
        Ok(last.unwrap_or_default())
    }

    /// The name of the log's first event of a version that Rollway does not
    /// speak, or none.
    fn of_another_version(&self) -> Result<Option<String>, String> {
        let spoken = SPOKEN.iter().map(|version| format!("'v{version}.*'"));
        let spoken: Vec<String> = spoken.map(|name| format!("name NOT GLOB {name}")).collect();
        let rows = self.log(&format!(
            "SELECT name FROM eventlog WHERE {} ORDER BY seqNumGlobal LIMIT 1",
            spoken.join(" AND ")
        ))?;
        let name = rows.first().and_then(|row| row["name"].as_str());
        Ok(name.map(str::to_owned))
    }

    /// The rows that `sql` reads from the store's log.
    fn log(&self, sql: &str) -> Result<Vec<Map<String, Value>>, String> {
        self.store.log(sql)
    }

    /// The number of the newest yes of the store's log, or 0: the last
    /// answer that approves, of a proposal or of a part, approval of a bolt,
    /// or answer to work that came back, each of which a run goes on from.
    pub fn newest_yes(&self) -> Result<i64, String> {
        let answers = [WHOLE_ANSWER, PART_ANSWER].join("', '");
        let rows = self.log(&format!(
            "SELECT max(seqNumGlobal) AS newest FROM eventlog WHERE name IN ('{}', '{}', '{}') \
             OR (name IN ('{answers}') AND json_extract(argsJson, '$.answer') = 'approved')",
            v1::BoltApproved::NAME,
            v1::WorkRetryRequested::NAME,
            v1::WorkRemoved::NAME
        ))?;
        let newest = rows.first().and_then(|row| row["newest"].as_i64());
        Ok(newest.unwrap_or_default())
    }

    /// The newest yes of the store, which a run and a window name it by.
    pub fn yes(&self) -> Result<Yes, String> {
        Ok(Yes {
            number: self.newest_yes()?,
            store: self.first()?,
        })
    }

    /// What a run of the drive would take further, by the store and by `new_work`,
    /// whether new work may start: the resident starts a run by it, and an answer says by
    /// it whether one comes.
    pub fn for_a_run(&self, new_work: NewWork) -> Result<Left, String> {
        let mut standing = self.standing()?;
        standing.new_work = new_work;
        let runs = self.runs()?;
        let due = for_a_run(&standing, &runs.places(&standing));
        Ok(Left {
            standing,
            runs,
            due,
        })
    }

    /// Each unit's last start, by its launch or by its place, by the unit's
    /// id.
    pub fn starts(&self) -> Result<BTreeMap<String, Started>, String> {
        let units = tables::unit_columns(|sql, binds| query(self.store, sql, binds))?;
        let starts = units.into_iter().filter_map(|unit| {
            let started = started(unit.launch, unit.place, unit.branch)?;
            Some((unit.unit, started))
        });
        Ok(starts.collect())
    }

    /// The arguments of the last event of the store's log named `name`
    /// whose field `field` is the text `value`, as the log holds them; none
    /// where no event is.
    pub fn event(&self, name: &str, field: &str, value: &str) -> Result<Option<Value>, String> {
        Ok(self.events(name, field, value)?.pop())
    }

    /// The arguments of each event of the store's log named `name` whose
    /// field `field` is the text `value`, in the store's order.
    pub fn events(&self, name: &str, field: &str, value: &str) -> Result<Vec<Value>, String> {
        let written = self.store.events(&[name])?.into_iter();
        let args = written.map(|event| event.args);
        Ok(args
            .filter(|args| args.get(field).and_then(Value::as_str) == Some(value))
            .collect())
    }

    /// Whether the store's log holds `event`: one of its name with its
    /// arguments.
    pub fn holds(&self, event: &Event) -> Result<bool, String> {
        let written = self.store.events(&[event.name()])?;
        let args = event.args();
        Ok(written.iter().any(|written| written.args == args))
    }

    /// Each amendment of a unit's attempt that the log holds, whole and in the
    /// store's order. Anything that writes the store can write one, so it
    /// proves nothing: the rules judge it from the drive's records.
    pub fn amendments(&self) -> Result<Vec<v1::WorkAttemptAmended>, String> {
        let written = self
            .store
            .events(&[v1::WorkAttemptAmended::NAME])?
            .into_iter();
        let read = written.map(|event| serde_json::from_value(event.args));
        read.collect::<Result<_, _>>()
            .map_err(|why| format!("an amendment of {} does not read: {why}", self.store.id()))
    }

    /// The unit of `units` that landed last and the revision at which it
    /// landed: the `unit` and `revision` of the last event of [`MERGE`] of one
    /// of `units` in the store's order that the rules took, passing over each that they
    /// refused; none where none of them merged.
    pub fn landed(&self, units: &[&str]) -> Result<Option<(String, String)>, String> {
        let merges = self.merged_units()?.into_iter().rev();
        let mut of = merges.filter(|merge| units.contains(&merge.unit.as_str()));
        Ok(of.next().map(|merge| (merge.unit, merge.revision)))
    }

    /// Each unit that merged, the newest last: each event of [`MERGE`] that
    /// the rules took and that names its unit and its revision.
    pub fn merged_units(&self) -> Result<Vec<MergedUnit>, String> {
        let merges = self.taken(&[MERGE])?.into_iter();
        Ok(merges
            .filter_map(|(_, args)| serde_json::from_value(args).ok())
            .collect())
    }

    /// The position in flume's store of the drive that this store's runs
    /// were read to, as the tables hold it: the greatest `seq` of the
    /// runs that [`RUNS`] names and the rules took, or 0 where the store holds none
    /// (a-reader-keeps-its-own-position).
    pub fn position(&self) -> Result<i64, String> {
        tables::flume_position(|sql, binds| query(self.store, sql, binds))
    }

    /// The launch or the place, and the branch, of each started unit, and the
    /// launch and the base of each started bolt, as the row of each holds them.
    pub fn runs(&self) -> Result<Runs, String> {
        let mut runs = Runs {
            merge_asks: self.merge_asks()?,
            branches: self.branches()?,
            amended: self.amendments()?,
            ..Runs::default()
        };
        let units = tables::unit_columns(|sql, binds| query(self.store, sql, binds))?;
        for unit in units
            .into_iter()
            .filter(|unit| unit.state == UnitState::Started)
        {
            let Some(started) = started(unit.launch, unit.place, unit.branch) else {
                return Err(format!(
                    "{} holds the unit {} started by no launch and in no place, or from no branch",
                    self.store.id(),
                    unit.unit
                ));
            };
            runs.started.insert(unit.unit, started);
        }
        let bolts = tables::bolt_columns(|sql, binds| query(self.store, sql, binds))?;
        for bolt in bolts.into_iter().filter(|bolt| bolt.started) {
            let Some(started) = started(bolt.launch, None, bolt.base) else {
                return Err(format!(
                    "{} holds the bolt {} started by no launch, or from no branch",
                    self.store.id(),
                    bolt.bolt
                ));
            };
            runs.bolts.insert(bolt.bolt, started);
        }
        for each in tables::try_columns(|sql, binds| query(self.store, sql, binds))? {
            // A place names the try alone where its start named one.
            let launch = each.place.is_none().then_some(each.launch);
            if let Some(ran) = started(launch, each.place, each.branch) {
                runs.earlier.push((each.unit, ran));
            }
        }
        Ok(runs)
    }

    /// The launch and the place of each attempt of each unit, by the unit's id:
    /// those of each try that merged nothing, in their order, and then those of
    /// its last start, which are its last try's until it starts again.
    pub fn attempts(&self) -> Result<BTreeMap<String, Vec<Ran>>, String> {
        let mut attempts: BTreeMap<String, Vec<Ran>> = BTreeMap::new();
        for each in tables::try_columns(|sql, binds| query(self.store, sql, binds))? {
            attempts.entry(each.unit).or_default().push(Ran {
                launch: Some(each.launch),
                place: each.place,
            });
        }
        for each in tables::unit_columns(|sql, binds| query(self.store, sql, binds))? {
            attempts.entry(each.unit).or_default().push(Ran {
                launch: each.launch,
                place: each.place,
            });
        }
        Ok(attempts)
    }

    /// The plan that a run acts on, with what the store holds of its units'
    /// runs: each unit stands as the store's log leaves it by the one check
    /// of each act, never as its row alone says. It is refused where an act
    /// cannot be judged.
    pub fn plan(&self) -> Result<(Standing, Runs), String> {
        self.judged()?;
        let standing = self.acts()?.standing().clone();
        let runs = self.runs()?.of(&standing)?;
        Ok((standing, runs))
    }

    /// The newest entry of Boom's store to which a planning run planned every
    /// due rule of `repository`: the greatest `boom_point` of the store's
    /// `v1.RepositoriesPlanned` that name it, or none.
    pub fn planned_to(&self, repository: &str) -> Result<Option<u64>, String> {
        let written = self.store.events(&[v1::RepositoriesPlanned::NAME])?;
        let named = written.iter().filter(|event| {
            let named = event.args["repositories"].as_array();
            named.is_some_and(|named| named.iter().any(|one| one == repository))
        });
        Ok(named
            .filter_map(|event| event.args["boom_point"].as_u64())
            .max())
    }

    /// The newest ask for the merge of each bolt, by the bolt's id. A cancel
    /// of an ask that the store does not hold stands for the ask.
    pub fn merge_asks(&self) -> Result<BTreeMap<String, MergeAsk>, String> {
        let written = self.store.events(&MERGE_ASKS)?;
        let mut asks: BTreeMap<String, MergeAsk> = BTreeMap::new();
        for event in written {
            let (Some(bolt), Some(number)) = (
                event.args["bolt"].as_str(),
                event.args["request_number"].as_i64(),
            ) else {
                continue;
            };
            let held = asks.get(bolt);
            if held.is_some_and(|held| held.number > number) {
                continue;
            }
            let held = held.filter(|held| held.number == number);
            let head = event.args["head"].as_str().map(str::to_owned);
            let ask = MergeAsk {
                number,
                head: head.or_else(|| held?.head.clone()),
                is_canceled: event.name == v1::BoltMergeCancelRequested::NAME
                    || held.is_some_and(|held| held.is_canceled),
            };
            asks.insert(bolt.to_owned(), ask);
        }
        Ok(asks)
    }

    /// Since when each unit and each bolt of the plan can have waited, by the tables and
    /// by the events that the rules took.
    pub fn waited_since(&self) -> Result<WaitedSince, String> {
        let mut since = WaitedSince::default();
        let units = tables::unit_columns(|sql, binds| query(self.store, sql, binds))?;
        for unit in &units {
            let of_it = since.units.entry(unit.unit.clone()).or_default();
            of_it.queued = moment_of(unit.entered.as_deref());
        }
        for each in tables::try_columns(|sql, binds| query(self.store, sql, binds))? {
            let of_it = since.units.entry(each.unit).or_default();
            of_it.queued = of_it.queued.max(moment_of(each.retried.as_deref()));
        }
        for bolt in tables::bolt_columns(|sql, binds| query(self.store, sql, binds))? {
            let of_it = since.bolts.entry(bolt.bolt).or_default();
            of_it.policy_at = moment_of(bolt.policy_at.as_deref());
            of_it.policy_by = bolt.policy_by;
        }
        for approval in self.approvals()? {
            let of_it = since.bolts.entry(approval.bolt).or_default();
            of_it.approved = of_it.approved.max(moment_of(approval.at.as_deref()));
        }
        let names = [
            MERGE,
            v1::WorkAttemptFinished::NAME,
            v1::BoltMergeRequested::NAME,
        ];
        for (name, args) in self.taken(&names)? {
            let at = moment_of(args["at"].as_str());
            let id = |of: &Value| of.as_str().unwrap_or_default().to_owned();
            let held = if name == MERGE {
                &mut since.units.entry(id(&args["unit"])).or_default().ended
            } else if name == v1::BoltMergeRequested::NAME {
                &mut since.bolts.entry(id(&args["bolt"])).or_default().asked
            } else if args["work"]["type"] == "bolt" {
                &mut since
                    .bolts
                    .entry(id(&args["work"]["id"]))
                    .or_default()
                    .ended
            } else {
                &mut since
                    .units
                    .entry(id(&args["work"]["id"]))
                    .or_default()
                    .ended
            };
            *held = (*held).max(at);
        }
        for unit in units.iter().filter(|unit| unit.state == UnitState::Merged) {
            let Some(bolt) = &unit.bolt else { continue };
            let ended = since.units.get(&unit.unit).and_then(|unit| unit.ended);
            let of_it = since.bolts.entry(bolt.clone()).or_default();
            of_it.units_ended = of_it.units_ended.max(ended);
        }
        Ok(since)
    }

    /// The launch of each `v1.BoltBranchCreated` of the store's log.
    fn branches(&self) -> Result<BTreeSet<String>, String> {
        let written = self
            .store
            .events(&[v1::BoltBranchCreated::NAME])?
            .into_iter();
        let launches = written.filter_map(|event| Some(event.args["launch"].as_str()?.to_owned()));
        Ok(launches.collect())
    }

    /// Each bolt that merged, by its close, the newest last.
    pub fn merged(&self) -> Result<Vec<MergedBolt>, String> {
        let closes = self.taken(&[v1::BoltClosed::NAME])?;
        let closes = closes.into_iter().map(|(name, args)| {
            serde_json::from_value(args).map_err(|error| {
                format!(
                    "an event {name} of {}'s log does not read: {error}",
                    self.store.id()
                )
            })
        });
        closes.collect()
    }

    /// Each event of the store's log that `names` names and the rules took,
    /// by its name and its arguments, in the store's order.
    fn taken(&self, names: &[&str]) -> Result<Vec<(String, Value)>, String> {
        let refused: Vec<i64> = self
            .passed_over()?
            .into_iter()
            .map(|passed| passed.number)
            .collect();
        let written = self.store.events(names)?.into_iter();
        Ok(written
            .filter(|event| !refused.contains(&event.number))
            .map(|event| (event.name, event.args))
            .collect())
    }
}

impl DriveStore {
    /// The store of `drive` in the data folder `data` or the state folder
    /// `state`, each none where it is unknown, synced where an account of
    /// `accounts` names the drive, and opened with the build `build`. A
    /// folder that is unknown refuses each read and each write, naming it.
    pub fn new(
        data: Option<PathBuf>,
        state: Option<PathBuf>,
        drive: DriveId,
        accounts: Option<Accounts>,
        build: Build,
    ) -> DriveStore {
        let unknown = |folder: &str, variable: &str| {
            format!(
                "Rollway's {folder} folder is unknown: neither {variable} nor HOME names a folder"
            )
        };
        let folders = match (data, state) {
            (Some(data), Some(state)) => Ok(Folders { data, state }),
            (None, _) => Err(unknown("data", "XDG_DATA_HOME")),
            (_, None) => Err(unknown("state", "XDG_STATE_HOME")),
        };
        DriveStore {
            folders,
            drive,
            named: None,
            accounts,
            ledger: Source::none(),
            way: None,
            build,
            held_for: weir_bounded::TRY_FOR,
            push_for: PUSH_FOR,
            pull_for: PULL_FOR,
            behind: Arc::default(),
            not_judged: Arc::default(),
            needs_source: false,
            is_at_once: false,
            reached: Arc::default(),
            no_key: Arc::default(),
            tells: None,
            told: Arc::default(),
            gives: None,
        }
    }

    /// The store of the drive `taken` on this host: in Rollway's data folder,
    /// `$XDG_DATA_HOME/rollway`, else `~/.local/share/rollway`, or its state
    /// folder, `$XDG_STATE_HOME/rollway`, else `~/.local/state/rollway`,
    /// synced through flume's accounts, `$XDG_CONFIG_HOME/flume/accounts`,
    /// else `~/.config/flume/accounts`, and opened with the build `build`. It takes the
    /// resident as it is, and starts none.
    pub fn of_host(taken: Taken, build: Build) -> DriveStore {
        let named = taken.named().cloned();
        let store = DriveStore::of_vars(taken.drive, build, |name| {
            std::env::var_os(name).map(PathBuf::from)
        });
        let way = store.state().map(led::socket).map(Way::as_it_is);
        DriveStore { way, ..store }.naming(named)
    }

    /// The news of the store, which `rollway host` tells while it holds it, or none
    /// where this knows of no resident's socket.
    pub fn news(&self) -> Option<News> {
        let socket = self.way.as_ref()?.socket();
        Some(News::of(socket.to_path_buf(), self.id()))
    }

    /// The same store, read and written through the resident on `socket`, where one
    /// holds it: a test's own.
    #[cfg(test)]
    pub(crate) fn through(self, socket: &Path) -> DriveStore {
        self.by_way(Way::as_it_is(socket.to_path_buf()))
    }

    /// The same store, whose first opening goes `way` to the resident.
    pub fn by_way(self, way: Way) -> DriveStore {
        DriveStore {
            way: Some(way),
            ..self
        }
    }

    /// The store of `drive` on this host, as [`DriveStore::of_host`] gives it, for
    /// one call of the resident: it asks timber on its socket alone and starts no
    /// command of timber's, the wait there ends at `halt`, and an opening waits
    /// [`HELD_FOR_A_LOOK`] at most for another holder, since the next look opens it
    /// again.
    pub fn of_resident(drive: DriveId, build: Build, halt: &Halt) -> DriveStore {
        let store = DriveStore::of_vars(drive, build, |name| {
            std::env::var_os(name).map(PathBuf::from)
        });
        let timber = Arc::new(OnHost::socket_alone(store.state(), halt));
        let ledger = Source::of_accounts(store.accounts.clone(), timber);
        DriveStore { ledger, ..store }.waiting(HELD_FOR_A_LOOK, PUSH_FOR)
    }

    /// The store of `drive` on the host whose variables `var` gives, as
    /// [`DriveStore::of_host`] says.
    fn of_vars(drive: DriveId, build: Build, var: impl Fn(&str) -> Option<PathBuf>) -> DriveStore {
        let home = var("HOME");
        let (data, state, config) = (
            var("XDG_DATA_HOME"),
            var("XDG_STATE_HOME"),
            var("XDG_CONFIG_HOME"),
        );
        let state = open::state_folder(state.as_deref(), home.as_deref());
        let accounts = open::accounts_folder(config.as_deref(), home.as_deref());
        let accounts = accounts.zip(state.as_ref());
        let accounts = accounts.map(|(folder, state)| Accounts::at(&folder, state));
        let timber = Arc::new(OnHost::beside(state.as_deref()));
        let ledger = Source::of_accounts(accounts.clone(), timber);
        let store = DriveStore::new(
            open::data_folder(data.as_deref(), home.as_deref()),
            state,
            drive,
            accounts,
            build,
        );
        DriveStore { ledger, ..store }
    }

    /// The same store, whose command named the drive `named`, or none.
    pub fn naming(self, named: Option<DriveId>) -> DriveStore {
        DriveStore { named, ..self }
    }

    /// The drive where the command named it, which a command that is printed
    /// to run next then names too, or none.
    pub fn named(&self) -> Option<&DriveId> {
        self.named.as_ref()
    }

    /// The same store, whose members' acts count by `ledger`: a test's own.
    pub fn by_ledger(self, ledger: Arc<dyn Ledger>) -> DriveStore {
        DriveStore {
            ledger: Source::Given(ledger),
            ..self
        }
    }

    /// The same store, which no account names, whose members' acts count by
    /// the computer's own ledger that `timber` gives: a test's own.
    #[cfg(test)]
    pub(crate) fn by_timber(self, timber: Arc<dyn crate::timber::Ask>) -> DriveStore {
        DriveStore {
            ledger: Source::host(None, timber),
            ..self
        }
    }

    /// The same store, whose members' acts count by timber's `answer`, which
    /// another process got, where they count by the computer's own ledger.
    pub(crate) fn by_answer(self, answer: crate::timber::Answer) -> DriveStore {
        DriveStore {
            ledger: self.ledger.by_answer(answer),
            ..self
        }
    }

    /// A ledger of the drive that does not read, for `why`.
    pub(crate) fn unread(&self, why: String) -> Arc<dyn Ledger> {
        let accounts = self.accounts.as_ref();
        match accounts.and_then(|accounts| accounts.ledger_of(&self.drive)) {
            Some(_) => Arc::new(Unread(why)),
            None => Arc::new(UnreadOwn::new(why)),
        }
    }

    /// The drive's ledger as this computer holds it, which waits neither for the
    /// cloud nor for another holder of an account's copy.
    pub(crate) async fn ledger_at_hand(&self) -> Arc<dyn Ledger> {
        match &self.folders {
            Ok(folders) => {
                let (source, build) = (&self.ledger, &self.build);
                let read = source.read(folders, &self.drive, build, Duration::ZERO, Wait::None);
                Box::pin(read).await
            }
            Err(why) => Arc::new(Unread(why.clone())),
        }
    }

    /// Whether a read of the ledger met a timber that says nothing, or none where it
    /// asked timber nothing ([`Source::met_silence`]).
    pub(crate) fn met_silence(&self) -> Option<bool> {
        self.ledger.met_silence()
    }

    /// The drive's ledger as it reads now, or one that says why it does not.
    pub async fn ledger(&self) -> Arc<dyn Ledger> {
        match &self.folders {
            Ok(folders) => {
                let source = &self.ledger;
                let wait = self.wait().await;
                let read = source.read(folders, &self.drive, &self.build, self.held_for, wait);
                self.telling_of(ASKS, Box::pin(read)).await
            }
            Err(why) => Arc::new(Unread(why.clone())),
        }
    }

    /// The same store, whose opening tries again for `held_for` while
    /// another process holds it, and whose write waits `push_for` for its
    /// push: shorter waits for a test.
    pub fn waiting(self, held_for: Duration, push_for: Duration) -> DriveStore {
        DriveStore {
            held_for,
            push_for,
            ..self
        }
    }

    /// The same store, whose openings wait `pull_for` for the copy to catch
    /// up with the cloud: another wait for a test.
    #[cfg(test)]
    pub(crate) fn pulling(self, pull_for: Duration) -> DriveStore {
        DriveStore { pull_for, ..self }
    }

    /// The same store, each read and write of which is refused where the copy
    /// does not catch up with the cloud, for a command that acts on what it
    /// reads (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
    pub fn from_source(self) -> DriveStore {
        DriveStore {
            needs_source: true,
            ..self
        }
    }

    /// The same store for a command that only reads: where the cloud is out
    /// of reach or does not answer in its usual time, each read goes on at
    /// once from the copy as it was last read.
    pub fn at_once(self) -> DriveStore {
        DriveStore {
            is_at_once: true,
            ..self
        }
    }

    /// The same store, which tells a person by `tells` what a command waits
    /// for once the wait is longer than the cloud's usual time.
    pub fn telling(self, tells: Tells) -> DriveStore {
        DriveStore {
            tells: Some(tells),
            ..self
        }
    }

    /// The same store, which starts by `gives` the process that gives timber
    /// its newest head, after each write that finds one due by `clock`.
    pub fn giving(self, gives: Gives, clock: Clock) -> DriveStore {
        DriveStore {
            gives: Some((gives, clock)),
            ..self
        }
    }

    /// The folder of what was given to timber of the drive's store, or why
    /// Rollway's state folder is unknown.
    pub fn heads(&self) -> Result<heads::Folder, String> {
        let folders = self.folders.as_ref().map_err(String::clone)?;
        Ok(heads::Folder::of(&folders.state, &self.drive))
    }

    /// What a member is told where what is shown holds an act that is not for
    /// good yet, which waits as `not_yet` says.
    pub fn told_not_for_good(&self, not_yet: Option<NotYet>) -> Option<NotForGood> {
        let (why, is_given_again) = match not_yet? {
            NotYet::Another => (Some(heads::ANOTHER.to_owned()), false),
            NotYet::Owed => {
                let last = self.heads().ok().and_then(|heads| heads.last());
                // What was kept of another store says nothing of this one.
                let last = last.filter(|last| last.why != heads::ANOTHER);
                (last.map(|last| last.why), true)
            }
        };
        Some(NotForGood {
            why,
            is_given_again,
        })
    }

    /// Shuts `holding` after a write that added events, and then starts the
    /// process that gives timber the store's head where one is due. It waits
    /// for nothing of that process, which judges by itself again.
    async fn shut_written(&self, holding: Kept) {
        let gives = self.gives.as_ref().filter(|(_, clock)| {
            // A log that does not read here leaves the process to judge.
            holding.reading(self).owes(clock()).unwrap_or(true)
        });
        holding.shut().await;
        if let Some((gives, _)) = gives {
            gives();
        }
    }

    /// Awaits `wait`, an answer of the cloud, and tells `words` once it takes
    /// longer than the cloud's usual time, and no words twice. It takes
    /// `wait` on the heap: held in its own future, the wait would count there
    /// twice, as what it was given and as what it polls.
    async fn telling_of<T>(
        &self,
        words: &'static str,
        mut wait: Pin<Box<impl Future<Output = T>>>,
    ) -> T {
        let Some(tells) = &self.tells else {
            return wait.await;
        };
        if let Ok(done) = tokio::time::timeout(USUALLY_IN, &mut wait).await {
            return done;
        }
        let is_new = {
            let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
            told.insert(words)
        };
        if is_new {
            tells(words);
        }
        wait.await
    }

    /// How this command waits for an answer of the cloud: not at all where the
    /// computer keeps no key for it, which each command looks for once. One
    /// that only reads tries beside that whether the cloud is in reach, once.
    async fn wait(&self) -> Wait {
        let usual = if self.is_at_once {
            Wait::Usual
        } else {
            Wait::Whole
        };
        let accounts = self.accounts.as_ref();
        let Some((accounts, attached)) =
            accounts.and_then(|accounts| Some((accounts, accounts.ledger_of(&self.drive)?)))
        else {
            return usual;
        };
        let no_key = self.no_key.get_or_init(|| accounts.no_key(&self.drive));
        let reached = async {
            if !self.is_at_once {
                return true;
            }
            let reach = || cloud::reach(&attached.host_toml);
            self.reached.get_or_init(reach).await.is_ok()
        };
        match tokio::join!(no_key, reached) {
            (Some(_), _) => Wait::NoKey,
            (None, true) => usual,
            (None, false) => Wait::None,
        }
    }

    /// What a person is told where this command found that the computer keeps
    /// no key for the cloud.
    fn told_of_no_key(&self) -> Option<&String> {
        self.no_key.get()?.as_ref()
    }

    /// The copy that this store's reads and writes went on from, where it
    /// did not catch up with the cloud; none where each began from what the
    /// cloud held, and where the drive has no cloud.
    pub fn behind(&self) -> Option<Behind> {
        let behind = self.behind.lock();
        behind.unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// The acts that nothing could judge at this store's last read.
    pub fn not_judged(&self) -> Vec<PassedOver> {
        let held = self.not_judged.lock();
        held.unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Gives `holding` to `read`, and keeps the acts that nothing can judge.
    fn read_of<T>(
        &self,
        holding: &Kept,
        read: impl FnOnce(&Reading<'_>) -> Result<T, String>,
    ) -> Result<T, String> {
        let reading = holding.reading(self);
        let acts = reading.not_judged()?;
        *self
            .not_judged
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = acts;
        read(&reading)
    }

    /// Rollway's state folder, or none where it or the data folder is
    /// unknown.
    pub fn state(&self) -> Option<&Path> {
        Some(&self.folders.as_ref().ok()?.state)
    }

    /// The folder of the drive's run in Rollway's state folder, or why that
    /// one is unknown.
    pub fn run(&self) -> Result<Folder, String> {
        let folders = self.folders.as_ref().map_err(String::clone)?;
        Ok(Folder::of(&folders.state, &self.drive))
    }

    /// Whether a resident answers after a write of this command, whose way was gone
    /// before its first read: one can have ended since, while a key waited, and then
    /// another is started where the command may start one.
    pub async fn wakes(&self) -> bool {
        match &self.way {
            Some(way) => way.wakes(self.state()).await,
            None => false,
        }
    }

    /// The store's drive.
    pub fn drive(&self) -> &DriveId {
        &self.drive
    }

    /// The `host.toml` that attaches the store to the cloud, or none where
    /// the drive has no cloud.
    pub fn syncing(&self) -> Option<PathBuf> {
        self.accounts.as_ref()?.naming(&self.drive)
    }

    /// This computer's id, as the cloud that the store syncs with names it, or
    /// none where the drive has no cloud, and a computer has no such id; and why
    /// it is not known where the drive has one.
    pub fn host_id(&self) -> Result<Option<String>, String> {
        let Some(host_toml) = self.syncing() else {
            return Ok(None);
        };
        let unknown = |why: String| {
            format!(
                "{} does not give this computer's id: {why}",
                host_toml.display()
            )
        };
        let attachment = weir_attach::read_attachment(&host_toml);
        let attachment = attachment.map_err(|error| unknown(error.to_string()))?;
        let id = attachment.map(|attachment| attachment.host_id);
        let id = id.filter(|id| !id.is_empty());
        let id = id.ok_or_else(|| unknown("its `host_id` is not there".to_owned()))?;
        Ok(Some(id))
    }

    /// The address of the drive's page in the cloud that the store syncs
    /// with, where a member answers too; none where the store has no cloud,
    /// whose page would not hold its plan.
    pub fn page(&self) -> Option<String> {
        let attachment = weir_attach::read_attachment(&self.syncing()?).ok()??;
        Some(format!(
            "{}/a/{}/d/{}",
            attachment.cloud_origin,
            attachment.account_id,
            self.drive.as_str()
        ))
    }

    /// Whether the store is on this host already, or the cloud holds it, so
    /// that a read of it makes no store of a drive that has none.
    pub fn is_there(&self) -> bool {
        self.is_made() || self.syncing().is_some()
    }

    /// Whether the store's folder is on this host.
    pub(crate) fn is_made(&self) -> bool {
        let folders = self.folders.as_ref();
        folders.is_ok_and(|folders| self.folder_of(folders).exists())
    }

    /// The same as [`DriveStore::syncing`], or why an account's `host.toml` does
    /// not read, which can name the drive too.
    pub(crate) fn attachment(&self) -> Result<Option<PathBuf>, String> {
        self.accounts
            .as_ref()
            .map_or(Ok(()), Accounts::each_reads)?;
        Ok(self.syncing())
    }

    /// The file of the store's log, which each event changes and no read does, or none
    /// where Rollway's folders are unknown.
    pub fn log_file(&self) -> Option<PathBuf> {
        let folders = self.folders.as_ref().ok()?;
        Some(self.folder_of(folders).join(EVENT_LOG))
    }

    /// The store's folder in the one of `folders` that holds it, else in the
    /// data folder.
    fn folder_of(&self, folders: &Folders) -> PathBuf {
        let [data, state] =
            [&folders.data, &folders.state].map(|tools| open::folder(tools, &self.drive));
        if state.exists() && !data.exists() {
            state
        } else {
            data
        }
    }

    /// The store's id, `rollway_<drive>`.
    pub fn id(&self) -> String {
        open::store_id(&self.drive)
    }

    /// Opens the store, its members' acts counted by the drive's ledger. The
    /// ledger's heads are checked against the store's own tree, which only the
    /// open store gives: where one is not a head of it, the store is opened
    /// again by the ledger without that head.
    ///
    /// The opening is the largest future of a command, and each read and
    /// write of the store awaits one, so it lies on the heap, and no caller's
    /// future or stack frame holds it.
    ///
    /// Where the resident holds the store, this gives a copy of it, and else opens
    /// it. While another process holds the store, it tries both again, each in turn,
    /// for up to `held_for`, so that it finds a resident that starts meanwhile. One that
    /// came up for this command has a moment to open the store first.
    fn opened(&self) -> Opened<'_> {
        Box::pin(self.opened_by_its_ledger())
    }

    async fn opened_by_its_ledger(&self) -> Result<Kept, String> {
        let arrived = match &self.way {
            Some(way) => way.goes().await,
            None => Arrived { opens_until: None },
        };
        let mut read = self.ledger().await;
        let started = Instant::now();
        let mut borrowed = None;
        loop {
            if let (Some(way), None) = (&self.way, &borrowed) {
                match self.asked(way.socket(), &mut read).await? {
                    Asked::Copied(through) => return Ok(Kept::Copied(through)),
                    Asked::Borrowed(by) => borrowed = Some(by),
                    Asked::Unserved => {
                        let may_open = arrived.opens_until.is_some_and(|end| Instant::now() < end);
                        if may_open && self.is_made() {
                            tokio::time::sleep(LOOKS_EVERY).await;
                            continue;
                        }
                    }
                    Asked::Nobody => {}
                }
            }
            match self.opened_with(read.clone(), None).await {
                Ok(holding) => {
                    return Ok(Kept::Open(Box::new(Holding {
                        _borrowed: borrowed,
                        ..holding
                    })))
                }
                Err(Unopened::Held(_)) if started.elapsed() < self.held_for => {
                    tokio::time::sleep(LOOKS_EVERY).await;
                }
                Err(unopened) => return Err(unopened.why()),
            }
        }
    }

    /// What the resident on `socket` gives of the store. One of another build filled its
    /// tables by that build, and one of another protocol speaks other lines, so it lends
    /// the store, and this command opens it by itself and reads none of those tables
    /// (every-copy-of-a-stores-tables-names-the-build-that-filled-them).
    async fn asked(&self, socket: &Path, read: &mut Arc<dyn Ledger>) -> Result<Asked, String> {
        let Some(mut by) = Connection::to(socket).await? else {
            return Ok(Asked::Nobody);
        };
        if self.is_of_our_build(&by) {
            let copied = self.copied(by, read).await?;
            return Ok(copied.map_or(Asked::Unserved, |through| Asked::Copied(Box::new(through))));
        }
        match by.borrows(&self.id()).await {
            Ok(Answered::Given(())) => Ok(Asked::Borrowed(by)),
            Ok(Answered::Unserved) | Err(Broken::Ended) => Ok(Asked::Unserved),
            Ok(Answered::Refused(refusal)) => Err(refusal.why),
            Err(Broken::Silent(why)) => Err(why),
        }
    }

    /// The copy that the resident at the end of `by` gives of the store, its members'
    /// acts counted by the ledger `read`; none where it does not hold the store. Where the resident's tables count by another ledger
    /// than the one that this command holds to the copy's own tree, it reads the
    /// ledger again and asks again, [`OPENINGS`] times in all.
    async fn copied(
        &self,
        mut by: Connection,
        read: &mut Arc<dyn Ledger>,
    ) -> Result<Option<Through>, String> {
        for opening in 0..OPENINGS {
            if opening > 0 {
                self.ledger.forgets();
                *read = self.ledger().await;
            }
            let pull = self.pull(read.is_unanswered()).await;
            let within = pull.as_ref().map_or(Duration::ZERO, |pull| pull.within);
            let handed = self.ledger.hands(&**read);
            let id = self.id();
            let asked = Box::pin(by.reads(&id, handed, within));
            let answered = match self.syncing() {
                Some(_) => self.telling_of(ASKS, asked).await,
                None => asked.await,
            };
            let (head, copied) = match answered {
                Ok(Answered::Given((head, copied))) => (head, copied?),
                Ok(Answered::Refused(refusal)) => return Err(refusal.why),
                Ok(Answered::Unserved) | Err(Broken::Ended) => return Ok(None),
                Err(Broken::Silent(why)) => return Err(why),
            };
            if let Some(pull) = pull {
                self.pulled(
                    pull,
                    match head.source {
                        Stands::Own => Ok(false),
                        Stands::CaughtUp => Ok(true),
                        Stands::Behind(why) => Err(why),
                    },
                );
            }
            self.goes_on()?;
            let mut through = Through {
                copied,
                by,
                ledger: read.clone(),
            };
            let sizes = read.turns_on();
            if !sizes.is_empty() {
                let roots = through.reading(self).roots(&sizes)?;
                through.ledger = read.held_to(&roots).unwrap_or_else(|| read.clone());
            }
            if through.ledger.named() == head.ledger {
                return Ok(Some(through));
            }
            by = through.by;
        }
        Err(format!(
            "{} counted by another ledger at each of {OPENINGS} reads through rollway host",
            self.id()
        ))
    }

    /// Whether the resident at the end of `by` fills its tables as this build does, and
    /// speaks its lines.
    fn is_of_our_build(&self, by: &Connection) -> bool {
        let build = Build::new(&by.hello.revision, &by.hello.build);
        by.hello.protocol == led::PROTOCOL && build.name() == self.build.name()
    }

    /// What a person does where the copy did not catch up, as an event of the cloud's
    /// is of a form that this build does not read, or why the command needs its source;
    /// nothing where it goes on.
    fn goes_on(&self) -> Result<(), String> {
        let (Some(behind), Ok(folders)) = (self.behind(), &self.folders) else {
            return Ok(());
        };
        let told = open::told(behind.why.clone(), &self.folder_of(folders));
        if told != behind.why || self.needs_source {
            return Err(told);
        }
        Ok(())
    }

    /// Opens the store for the resident, which holds it until `stop`, its members'
    /// acts counted by the ledger `read`. It waits neither for the cloud nor for
    /// another holder of the store
    /// (a-call-that-can-wait-never-holds-a-queue).
    pub(crate) async fn led_with(
        &self,
        read: Arc<dyn Ledger>,
        stop: &CancellationToken,
    ) -> Result<Holding, Unopened> {
        Box::pin(self.opened_with(read, Some(stop))).await
    }

    /// Opens the store by the ledger `read`, held to the store's own tree, as
    /// [`DriveStore::opened`] says, or for the resident that `leads` it until that
    /// stop.
    async fn opened_with(
        &self,
        read: Arc<dyn Ledger>,
        leads: Option<&CancellationToken>,
    ) -> Result<Holding, Unopened> {
        let sizes = read.turns_on();
        let mut ledger = read.clone();
        for _ in 0..OPENINGS {
            let holding = self.opened_by(ledger.clone(), leads).await?;
            if sizes.is_empty() {
                return Ok(holding);
            }
            let roots = holding.reading(self).roots(&sizes);
            let held = roots.map(|roots| read.held_to(&roots).unwrap_or_else(|| read.clone()));
            match held {
                Ok(held) if held.named() == ledger.named() => return Ok(holding),
                Ok(held) => ledger = held,
                Err(why) => {
                    holding.shut().await;
                    return Err(Unopened::Failed(why));
                }
            }
            holding.shut().await;
        }
        Err(Unopened::Failed(format!(
            "{} changed under each of {OPENINGS} checks of its ledger's heads",
            self.id()
        )))
    }

    /// Opens the store as [`DriveStore::opened`] does, for an act that a
    /// member signs: it waits for the store's own events to reach the cloud,
    /// where the cloud answers.
    async fn opened_to_sign(&self) -> Result<Kept, String> {
        let mut kept = self.opened().await?;
        if self.behind().is_some() {
            return Ok(kept);
        }
        match &mut kept {
            Kept::Open(holding) => {
                self.wait_for_push(&holding.store).await;
            }
            Kept::Copied(through) if Held::waiting(&through.copied) > 0 => {
                self.settled(&mut through.by).await;
                // The cloud can have put others before them.
                kept = self.opened().await?;
            }
            Kept::Copied(_) => {}
        }
        Ok(kept)
    }

    /// Opens the store on the current runtime, with its build, and
    /// waits for its copy to catch up with the cloud; why where it does not
    /// open, where it holds an event that Rollway does not read, or where it
    /// needs its source and did not catch up. Its members' acts count by
    /// `ledger`. A resident that `leads` the store waits for no cloud.
    async fn opened_by(
        &self,
        ledger: Arc<dyn Ledger>,
        leads: Option<&CancellationToken>,
    ) -> Result<Holding, Unopened> {
        let folders = self.folders.clone().map_err(Unopened::Failed)?;
        let attached = self
            .accounts
            .as_ref()
            .and_then(|accounts| accounts.attached(&self.drive));
        let stop = leads.map_or_else(CancellationToken::new, CancellationToken::child_token);
        let tasks = TaskTracker::new();
        let tried = open::open(
            &folders,
            self.build.clone(),
            &self.drive,
            ledger.clone(),
            attached,
            &tasks,
            stop.child_token(),
        )
        .await;
        let opened = tried.map_err(|error| match error {
            OpenError::Held(_) | OpenError::LiveStoreHeld { .. } => Unopened::Held(format!(
                "another process holds {}, after {} seconds",
                self.id(),
                self.held_for.as_secs()
            )),
            error => {
                let folder = self.folder_of(&folders);
                Unopened::Failed(open::told(error.to_string(), &folder))
            }
        });
        match opened {
            Ok(store) => {
                if leads.is_none() {
                    self.catch_up(&store, ledger.is_unanswered()).await;
                }
                let holding = Holding {
                    store: Arc::new(store),
                    ledger,
                    tasks,
                    stop,
                    _borrowed: None,
                };
                let behind = self.behind();
                let read = holding.reads(self, behind.as_ref());
                let read = match behind.filter(|_| self.needs_source) {
                    Some(behind) => read.and(Err(behind.why)),
                    None => read,
                };
                match read {
                    Ok(()) => Ok(holding),
                    Err(why) => {
                        holding.shut().await;
                        Err(Unopened::Failed(why))
                    }
                }
            }
            Err(why) => {
                stop.cancel();
                tasks.close();
                tasks.wait().await;
                Err(why)
            }
        }
    }

    /// Waits up to `pull_for` for the host's copy to hold what the cloud
    /// holds, and keeps when it did; a command that only reads waits as
    /// [`DriveStore::at_once`] says, and not at all where the cloud `is_silent`,
    /// having left the ask for the ledger's head unanswered, nor where the
    /// computer keeps no key for it. Where the copy
    /// does not catch up in time, the store is
    /// [`DriveStore::behind`], and no later opening of it waits again. A
    /// store with no backend is its own source and waits for nothing.
    async fn catch_up(&self, store: &OpenStore, is_silent: bool) {
        let Some(pull) = self.pull(is_silent).await else {
            return;
        };
        let caught = self
            .telling_of(ASKS, Box::pin(store.caught_up(pull.within)))
            .await;
        self.pulled(
            pull,
            match caught {
                Ok(CaughtUp::NoBackend) => Ok(false),
                Ok(CaughtUp::At(_)) => Ok(true),
                Err(not) => Err(not.to_string()),
            },
        );
    }

    /// How the next opening waits for the copy to catch up, as
    /// [`DriveStore::catch_up`] says; none where an earlier one found that it does
    /// not.
    async fn pull(&self, is_silent: bool) -> Option<Pull> {
        if self.behind().is_some() {
            return None;
        }
        let wait = match self.wait().await {
            Wait::Usual if is_silent => Wait::None,
            wait => wait,
        };
        let since = self.last_read();
        Some(Pull {
            wait,
            within: wait.bound(self.pull_for, since.is_some()),
            since,
        })
    }

    /// Keeps what came of the wait `pull`: whether the copy holds what the cloud
    /// held, which a store with no backend never does, or why it did not catch up.
    fn pulled(&self, pull: Pull, caught: Result<bool, String>) {
        let Pull {
            wait,
            within,
            since,
        } = pull;
        match caught {
            Ok(false) => {}
            // A moment that is not kept leaves the one before it, so a later
            // read says less than it could and nothing untrue.
            Ok(true) => {
                let _ = self.keep_read(now());
            }
            Err(not) => {
                let unreached = self
                    .reached
                    .get()
                    .and_then(|reached| reached.as_ref().err());
                let (cause, why) = match (self.told_of_no_key(), unreached) {
                    (Some(told), _) => (Cause::NoKey(told.clone()), told.clone()),
                    (None, Some(unreached)) => (Cause::Unreached, format!("{unreached}; {not}")),
                    (None, None) if wait == Wait::None => (Cause::Unreached, not),
                    (None, None) => (Cause::Within(within), not),
                };
                let mut behind = self.behind.lock().unwrap_or_else(PoisonError::into_inner);
                *behind = Some(Behind { cause, since, why });
            }
        }
    }

    /// When the copy last held what the cloud held, or none where no opening
    /// kept it.
    fn last_read(&self) -> Option<String> {
        last_read(self.state()?, &self.id())
    }

    /// Keeps `at` as the moment at which the copy held what the cloud held.
    fn keep_read(&self, at: OffsetDateTime) -> std::io::Result<()> {
        self.state()
            .map_or(Ok(()), |state| keep_read(state, &self.id(), at))
    }

    /// Writes `event` alone: the write of [`DriveStore::write_all`] with one
    /// event.
    pub async fn write(&self, event: &Event) -> Result<Reached, WriteError> {
        self.write_all(std::slice::from_ref(event)).await
    }

    /// Writes `events` together: it opens the store, whose copy catches up
    /// with the cloud first, reads the plan and its
    /// proposals at the head of the host's copy once, and judges each
    /// event's act in order against what the acts before it in the write
    /// leave. Where the rules refuse one, or a member's act does not count
    /// at the head, it commits nothing and gives the
    /// first refusal, and so it does where the store holds an act that nothing
    /// can judge; where they take each, it commits every event in one
    /// commit, waits once for their push where the store has a backend, and
    /// shuts the store. The cloud can put another event before a signed act
    /// at its push, by which the act then does not count: the write fails and
    /// says so, though the log holds the act. Where the push did not end
    /// within the wait, the write says that its events wait. The events of `NO_ACTS` are
    /// committed as they are. A write of no event opens no store.
    pub async fn write_all(&self, events: &[Event]) -> Result<Reached, WriteError> {
        if events.is_empty() {
            return Ok(Reached::Store);
        }
        let acts = acts_of(events)?;
        let is_signed = events.iter().any(has_signature);
        for _ in 0..JUDGINGS {
            let kept = if is_signed {
                self.opened_to_sign().await
            } else {
                self.opened().await
            };
            let written = match kept.map_err(WriteError::Failed)? {
                Kept::Open(holding) => self.commits(*holding, events, &acts).await?,
                Kept::Copied(through) => {
                    match Box::pin(self.commits_through(*through, events, &acts)).await? {
                        Some(written) => written,
                        // Another write came first, so it is judged again.
                        None => continue,
                    }
                }
            };
            return Box::pin(self.reaches(written, events)).await;
        }
        Err(WriteError::Failed(format!(
            "others write {}: another write came first at each of {JUDGINGS} tries, so nothing is written. Run the command again",
            self.id()
        )))
    }

    /// Judges `events`, whose acts are `acts`, in the store that this command opened,
    /// and commits them. A refused write shuts the store.
    async fn commits(
        &self,
        holding: Holding,
        events: &[Event],
        acts: &[Option<Act>],
    ) -> Result<Kept, WriteError> {
        let committed = async {
            holding.reading(self).takes(events, acts)?;
            let inputs = events.iter().map(Event::input).collect::<Result<_, _>>();
            let inputs = inputs.map_err(|refused| WriteError::Failed(refused.to_string()))?;
            let committed = holding.store.commit(inputs).await;
            committed.map_err(|error| WriteError::Failed(error.to_string()))
        }
        .await;
        match committed {
            Ok(_) => Ok(Kept::Open(Box::new(holding))),
            Err(refused) => {
                holding.shut().await;
                Err(refused)
            }
        }
    }

    /// Judges `events`, whose acts are `acts`, on the copy of `through`, and has the
    /// resident commit them where the copy's last event is still the store's: none
    /// where it is not, or where the resident holds the store no more, and nothing is
    /// written. A commit whose answer is lost is looked for and never sent again
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    async fn commits_through(
        &self,
        mut through: Through,
        events: &[Event],
        acts: &[Option<Act>],
    ) -> Result<Option<Kept>, WriteError> {
        through.reading(self).takes(events, acts)?;
        let last = through.copied.last();
        let lost = match through.by.commits(&self.id(), events, last).await {
            Ok(Answered::Given(())) => return Ok(Some(Kept::Copied(Box::new(through)))),
            Ok(Answered::Unserved) => return Ok(None),
            Ok(Answered::Refused(refusal)) => match refusal.code {
                Code::Moved => return Ok(None),
                Code::Unheld => refusal.why,
                _ => return Err(WriteError::Failed(refusal.why)),
            },
            Err(Broken::Ended) => "rollway host ended before it answered".to_owned(),
            Err(Broken::Silent(why)) => why,
        };
        // Its connection ends before the look.
        drop(through);
        let unknown = |why: &str| {
            WriteError::Failed(format!(
                "nobody knows yet whether the store took your {}: {why}. See how things stand with `{}` before you run the command again",
                events[0].name(),
                command_on(self.named(), "rollway show")
            ))
        };
        let kept = self.opened().await;
        let kept = kept.map_err(|why| unknown(&format!("{lost}, and then {why}")))?;
        let held = {
            let reading = kept.reading(self);
            let each = events.iter().map(|event| reading.holds(event));
            each.collect::<Result<Vec<bool>, String>>()
        };
        match held {
            Ok(held) if held.iter().all(|is_held| *is_held) => Ok(Some(kept)),
            held => {
                kept.shut().await;
                Err(unknown(&held.err().map_or_else(
                    || lost.clone(),
                    |why| format!("{lost}, and then {why}"),
                )))
            }
        }
    }

    /// Waits for `events`, which the store took, to reach the cloud, holds that each
    /// signed one of them counted, and lets the store go.
    async fn reaches(&self, mut kept: Kept, events: &[Event]) -> Result<Reached, WriteError> {
        let is_signed = events.iter().any(has_signature);
        // The events stand, whatever the reads after them say.
        let unseen = |why: String| {
            WriteError::Failed(format!(
                "the store took your {}, and did not read after it: {why}. See how things stand with `{}`",
                events[0].name(),
                command_on(self.named(), "rollway show")
            ))
        };
        let reached = match &mut kept {
            Kept::Open(holding) => self.wait_for_push(&holding.store).await,
            Kept::Copied(through) => {
                let settled = self.settled(&mut through.by).await;
                if is_signed || settled.is_none() {
                    // The copy is of before the write.
                    drop(kept);
                    kept = self.opened().await.map_err(unseen)?;
                }
                match (settled, &kept) {
                    (Some(reached), _) => reached,
                    (None, Kept::Open(holding)) => self.wait_for_push(&holding.store).await,
                    (None, Kept::Copied(through)) if Held::waiting(&through.copied) == 0 => {
                        Reached::Store
                    }
                    (None, Kept::Copied(_)) => Reached::Waits,
                }
            }
        };
        let counted = if is_signed {
            let acts = kept.reading(self).acts().map_err(WriteError::Failed);
            acts.and_then(|acts| has_counted(&acts, events, self.named()))
        } else {
            Ok(())
        };
        self.shut_written(kept).await;
        counted.map(|()| reached)
    }

    /// Reads the plan and its proposals that the host's copy holds, and the
    /// events that it passed over, in the store's order, and shuts the
    /// store.
    pub async fn read(&self) -> Result<(Standing, Vec<PassedOver>), String> {
        let holding = self.opened().await?;
        let reading = holding.reading(self);
        let read = reading
            .standing()
            .and_then(|standing| Ok((standing, reading.passed_over()?)));
        holding.shut().await;
        read
    }

    /// Opens the store, gives it to `read`, and shuts it: a command's one
    /// read, which holds the store no longer than `read` runs.
    pub async fn reading<T>(
        &self,
        read: impl FnOnce(&Reading<'_>) -> Result<T, String>,
    ) -> Result<T, String> {
        let holding = self.opened().await?;
        let read = self.read_of(&holding, read);
        holding.shut().await;
        read
    }

    /// Reads the store as [`DriveStore::reading`] does, for an act that a
    /// member then signs at the [`Head`] that it reads.
    pub async fn reading_to_sign<T>(
        &self,
        read: impl FnOnce(&Reading<'_>) -> Result<T, String>,
    ) -> Result<T, String> {
        let holding = self.opened_to_sign().await?;
        let read = self.read_of(&holding, read);
        holding.shut().await;
        read
    }

    /// The same as [`DriveStore::wait_for_push`], for a store that the resident at
    /// the end of `by` holds; none where the resident does not say.
    async fn settled(&self, by: &mut Connection) -> Option<Reached> {
        let push_for = match self.told_of_no_key() {
            Some(_) => Duration::ZERO,
            None => self.push_for,
        };
        let id = self.id();
        let settled = Box::pin(by.settles(&id, push_for));
        match self.telling_of(SENDS, settled).await {
            Ok(Answered::Given(0)) => Some(Reached::Store),
            Ok(Answered::Given(_)) => Some(Reached::Waits),
            Ok(_) | Err(_) => None,
        }
    }

    /// Waits up to `push_for` for none of the store's events to wait on the
    /// cloud, where the store has a backend, and says whether one still does.
    /// It waits for none where the computer keeps no key for the cloud.
    async fn wait_for_push(&self, store: &OpenStore) -> Reached {
        let push_for = match self.told_of_no_key() {
            Some(_) => Duration::ZERO,
            None => self.push_for,
        };
        let pushed = async {
            let started = Instant::now();
            while store.waiting() > 0 {
                if started.elapsed() >= push_for {
                    return Reached::Waits;
                }
                tokio::time::sleep(LOOKS_EVERY).await;
            }
            Reached::Store
        };
        self.telling_of(SENDS, Box::pin(pushed)).await
    }
}

/// How an opening waits for the copy to catch up with the cloud.
struct Pull {
    wait: Wait,
    within: Duration,
    /// When the copy last held what the cloud held.
    since: Option<String>,
}

/// When the copy of the store `id` last held what the cloud held, as the
/// state folder `state` keeps it, or none where it keeps no moment.
pub(crate) fn last_read(state: &Path, id: &str) -> Option<String> {
    let kept = std::fs::read_to_string(state.join(READ).join(id)).ok()?;
    let at = OffsetDateTime::parse(kept.trim(), &Rfc3339).ok()?;
    Some(moment(at))
}

/// Keeps `at` in the state folder `state` as the moment at which the copy of
/// the store `id` held what the cloud held, written beside its file first and
/// renamed, so that no reader sees half of it.
pub(crate) fn keep_read(state: &Path, id: &str, at: OffsetDateTime) -> std::io::Result<()> {
    let folder = state.join(READ);
    std::fs::create_dir_all(&folder)?;
    let file = folder.join(id);
    let beside = file.with_extension("new");
    std::fs::write(&beside, format!("{}\n", moment(at)))?;
    std::fs::rename(&beside, &file)
}

#[cfg(test)]
mod tests {
    use rollway_rules::act::{Work, WorkType};
    use rollway_rules::{launch_id, Rule};
    use serde::{Deserialize, Serialize};
    use serde_json::json;
    use weir_resident::health::SyncHealth;
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::support;
    use crate::drive::local;
    use crate::ledger::given::Given;
    use crate::ledger::own::{plain, Log};
    use crate::store::open::tests::{
        accounts, attach, attach_as_written, build, folders, ROLLWAYS, UNLISTED,
    };
    use crate::store::open::Build;
    use crate::store::tables::tests::{
        as_made, bolt_owned, client_of, id, logged, proposal_made, unit, AT, CLAIM, PLACE, ROLLWAY,
        SIGNATURE,
    };
    use crate::store::tables::Reason;
    use crate::timber::script::Script;

    /// A drive whose store syncs has the id that its account's `host.toml`
    /// gives this computer, and one with no cloud has none.
    #[test]
    fn the_computers_id_on_a_drive_with_the_cloud() {
        kit::run(Setup::default(), |kit| async move {
            assert_eq!(local_store(&kit).host_id(), Ok(None));

            let accounts = accounts(&kit.state().join("accounts"));
            attach(accounts.folder(), "a", &[("another", ROLLWAYS)]);
            let store = |accounts| {
                DriveStore::new(
                    Some(kit.data().to_path_buf()),
                    Some(kit.state().to_path_buf()),
                    local(),
                    Some(accounts),
                    build(),
                )
            };
            assert_eq!(store(accounts.clone()).host_id(), Ok(None));
            attach(accounts.folder(), "b", &[("local", ROLLWAYS)]);
            let id = "hst-21fe31dfa154a261626bf854046fd227".to_owned();
            assert_eq!(store(accounts).host_id(), Ok(Some(id)));
        });
    }

    /// What the store alone knows of a bolt's place at each stage of the bolt.
    #[test]
    fn the_places_of_the_bolts_by_the_store_alone() {
        let ask = |is_canceled| MergeAsk {
            number: 1,
            head: Some("c1".to_owned()),
            is_canceled,
        };
        let approved = json!({"policy": "manual", "approvals": [
            {"artifact": "c1", "approver": "someone"},
            {"artifact": "c2", "approver": "someone"},
        ]});
        let (made, asked) = (BoltStage::BranchCreated, BoltStage::MergeRequested);
        let cases = [
            ("not started", json!({}), false, false, None, None),
            ("asked of flume", json!({}), true, false, None, None),
            ("made", json!({}), true, true, None, Some((made, None))),
            (
                "approved",
                approved,
                true,
                true,
                None,
                Some((made, Some("c2"))),
            ),
            (
                "its merge asked for",
                json!({}),
                true,
                true,
                Some(ask(false)),
                Some((asked, None)),
            ),
            (
                "its ask taken back",
                json!({}),
                true,
                true,
                Some(ask(true)),
                Some((made, None)),
            ),
            // The store holds no start of it then, and the branch still.
            (
                "back",
                json!({"came_back": true}),
                false,
                true,
                Some(ask(false)),
                None,
            ),
            (
                "closed",
                json!({"state": "closed"}),
                true,
                true,
                Some(ask(false)),
                None,
            ),
        ];
        for (what, more, is_started, is_made, ask, expected) in cases {
            let mut bolt = json!({
                "bolt": id(0xb1), "repository": ROLLWAY, "name": "one", "goal": "One.",
                "state": "open",
            });
            let fields = bolt.as_object_mut().unwrap();
            fields.extend(more.as_object().unwrap().clone());
            let standing =
                json!({"plan": {"bolts": [bolt], "units": [], "lines": {}}, "proposals": []});
            let standing = serde_json::from_value(standing).unwrap();
            let start = started(Some("lch-1".into()), None, Some("main".into())).unwrap();
            let runs = Runs {
                bolts: is_started.then(|| (id(0xb1), start)).into_iter().collect(),
                branches: is_made.then(|| "lch-1".to_owned()).into_iter().collect(),
                merge_asks: ask.map(|ask| (id(0xb1), ask)).into_iter().collect(),
                ..Runs::default()
            };
            let expected = expected.map(|(stage, head)| BoltPlace {
                bolt: id(0xb1),
                stage,
                head_commit: head.map(str::to_owned),
            });
            let places = runs.places(&standing);
            assert_eq!(places, Vec::from_iter(expected), "{what}");
        }
    }

    fn given() -> Arc<dyn Ledger> {
        Arc::new(Given::members())
    }

    /// The `v1.ProposalMade` of the proposal `n` for `repository`, which
    /// makes one bolt with one unit.
    fn proposal(n: u8, repository: &str) -> Event {
        let (bolt, made) = (id(0xb0 + n), id(0xc0 + n));
        let mut args = proposal_made(&id(0xa0 + n), &bolt, &[unit(&made, &bolt, "one", &[])]);
        args["repositories"] = json!([repository]);
        args["bolts"][0]["repository"] = json!(repository);
        args["units"][0]["repository"] = json!(repository);
        Event::read("v1.ProposalMade", args).unwrap()
    }

    /// The drive `local`'s store in the kit's data folder or state folder.
    fn local_store(kit: &Kit) -> DriveStore {
        DriveStore::new(
            Some(kit.data().to_path_buf()),
            Some(kit.state().to_path_buf()),
            local(),
            None,
            build(),
        )
        .by_ledger(given())
    }

    /// The drive's store, opened apart from a `DriveStore`, as another
    /// process holds it.
    async fn held(kit: &Kit, drive: &DriveId) -> OpenStore {
        open::open(
            &folders(kit),
            build(),
            drive,
            given(),
            None,
            kit.tasks().tracker(),
            kit.tasks().token().child_token(),
        )
        .await
        .unwrap_or_else(|error| panic!("the store did not open: {error}"))
    }

    /// The name of each event that the drive's store logs, read once it is
    /// open again.
    async fn names(kit: &Kit, drive: &DriveId) -> Vec<String> {
        let store = held(kit, drive).await;
        let names = logged(&store);
        store.shut().await.unwrap();
        names
    }

    fn names_of(events: &[&Event]) -> Vec<String> {
        events
            .iter()
            .map(|event| event.name().to_string())
            .collect()
    }

    /// An act written to the drive `local`, which no account's `host.toml`
    /// names: `stores/rollway_local/` of the data folder holds the store,
    /// the state folder holds none, and the store holds the act's event
    /// (a-host-with-no-account-keeps-each-of-its-drives-on-the-host).
    #[test]
    fn the_local_drives_store() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            assert_eq!(store.id(), "rollway_local");
            let made = proposal(1, ROLLWAY);
            store.write(&made).await.unwrap();
            assert!(kit.data().join("stores/rollway_local").is_dir());
            assert!(!kit.state().join("stores/rollway_local").exists());
            assert_eq!(names(&kit, &local()).await, names_of(&[&made]));
        });
    }

    /// Where no variable says which folder holds the computer's accounts,
    /// nothing says whether one names the drive, so the store of the host does
    /// not count by the computer's own ledger. The drive keeps the domain of an
    /// account's ledger here, so a read of the computer's own would be refused
    /// for that, before it asks the timber of the computer that runs the test.
    #[test]
    fn a_host_whose_accounts_folder_is_unknown() {
        kit::run(Setup::default(), |kit| async move {
            let ledgers = kit.data().join("rollway/ledgers");
            std::fs::create_dir_all(&ledgers).unwrap();
            std::fs::write(ledgers.join("rollway_local"), "sha256:an-accounts\n").unwrap();
            let store = DriveStore::of_vars(local(), build(), |name| match name {
                "XDG_DATA_HOME" => Some(kit.data().to_path_buf()),
                "XDG_STATE_HOME" => Some(kit.state().to_path_buf()),
                _ => None,
            });
            let why = store.ledger().await.unread().unwrap();
            assert!(why.contains("XDG_CONFIG_HOME"), "{why}");
        });
    }

    /// A ledger with one head of the store's first event, whose name says
    /// whether the head is the store's own.
    struct Headed {
        root: weir_tree::TreeHash,
        is_held: bool,
    }

    impl Ledger for Headed {
        fn named(&self) -> String {
            format!("held {}", self.is_held)
        }

        fn holder(&self, _: &PublicKey) -> Result<Option<rollway_rules::counted::Holder>, String> {
            Ok(None)
        }

        fn turns_on(&self) -> Vec<u64> {
            vec![1]
        }

        fn held_to(&self, roots: &BTreeMap<u64, weir_tree::TreeHash>) -> Option<Arc<dyn Ledger>> {
            Some(Arc::new(Headed {
                root: self.root,
                is_held: roots.get(&1) == Some(&self.root),
            }))
        }
    }

    /// A store whose ledger holds a head of its first event: it is read by the
    /// ledger with the head where the head's root is the store's own, and
    /// without it where it is another.
    #[test]
    fn a_ledgers_head_is_held_to_the_stores_tree() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
            let own = store.reading(|reading| reading.roots(&[1, 2])).await;
            let own = own.unwrap();
            assert_eq!(own.len(), 1);
            let another = weir_tree::TreeHash([7; 32]);
            for (root, is_held) in [(own[&1], true), (another, false)] {
                let ledger = Headed {
                    root,
                    is_held: true,
                };
                let store = local_store(&kit).by_ledger(Arc::new(ledger));
                let named = store.reading(|reading| Ok(reading.ledger.named())).await;
                assert_eq!(named, Ok(format!("held {is_held}")));
            }
        });
    }

    /// A proposal for `boomdrivedev/rollway` written while a proposal that
    /// covers it waits: refused under `repository-waits`, and the store
    /// holds the events that it held before.
    #[test]
    fn a_refused_act() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let first = proposal(1, ROLLWAY);
            store.write(&first).await.unwrap();
            match store.write(&proposal(2, ROLLWAY)).await {
                Err(WriteError::Refused { event: 0, refusal }) => {
                    assert_eq!(refusal.rule, Rule::RepositoryWaits);
                    assert!(refusal.words.contains(&id(0xa1)), "{}", refusal.words);
                }
                other => panic!("the write answered {other:?}"),
            }
            assert_eq!(names(&kit, &local()).await, names_of(&[&first]));
            let (standing, passed) = store.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1);
            assert_eq!(passed, Vec::new());
        });
    }

    /// A proposal written to an empty store: the store holds one
    /// `v1.ProposalMade`, and its tables hold the proposal, waiting.
    #[test]
    fn a_taken_act() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
            assert_eq!(names(&kit, &local()).await, ["v1.ProposalMade"]);
            let (standing, passed) = store.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1, "{standing:?}");
            assert_eq!(standing.proposals[0].proposal, id(0xa1));
            assert!(standing.proposals[0].waits());
            assert_eq!(passed, Vec::new());
        });
    }

    /// A yes whose notes changed after it was signed, given to the write with no
    /// command's own check before it: the write refuses it, and the store holds the
    /// events that it held before.
    #[test]
    fn a_yes_changed_after_its_signature() {
        kit::run(Setup::default(), |kit| async move {
            let owner = plain(1);
            let timber = Script::default();
            timber.ledger(Log::made(&owner).given());
            let store = local_store(&kit).by_timber(Arc::new(timber));
            let made = proposal(1, ROLLWAY);
            store.write(&made).await.unwrap();
            let host = support::host_of(store.clone(), "");
            let mut yes = support::yes_of(&host, &id(0xa1), &owner).await;
            yes["notes"] = json!("Changed after the signature.");
            let yes = Event::read("v1.ProposalAnswered", yes).unwrap();

            match store.write(&yes).await {
                Err(WriteError::Failed(why)) => assert!(why.contains("is not written"), "{why}"),
                other => panic!("the write answered {other:?}"),
            }
            assert_eq!(names(&kit, &local()).await, names_of(&[&made]));
            let (standing, passed) = store.read().await.unwrap();
            assert!(standing.proposals[0].waits());
            assert_eq!(passed, Vec::new());
        });
    }

    /// The `v1.BoltOwnerSet` of the bolt of the proposal `n`, under
    /// `repository`, owned by `mbr-ada` as the drive's member.
    fn owner(n: u8, repository: &str) -> Event {
        let bolt = id(0xb0 + n);
        let mut args = bolt_owned(
            &bolt,
            &format!("bolt/bolt-{bolt}"),
            Some("mbr-ada"),
            "drive",
            None,
            AT,
        );
        args["repository"] = json!(repository);
        Event::read("v1.BoltOwnerSet", args).unwrap()
    }

    /// A write of a proposal that makes a bolt, then that bolt's owner set
    /// under another repository: refused under
    /// `bolt-of-another-repository`, naming its second event, and the store
    /// holds the events that it held before.
    #[test]
    fn a_write_whose_second_act_is_refused() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let first = proposal(2, "boomdrivedev/boom");
            store.write(&first).await.unwrap();
            let write = [proposal(1, ROLLWAY), owner(1, "boomdrivedev/boom")];
            match store.write_all(&write).await {
                Err(WriteError::Refused { event: 1, refusal }) => {
                    assert_eq!(refusal.rule, Rule::BoltOfAnotherRepository);
                    assert!(refusal.words.contains(&id(0xb1)), "{}", refusal.words);
                }
                other => panic!("the write answered {other:?}"),
            }
            assert_eq!(names(&kit, &local()).await, names_of(&[&first]));
            let (standing, passed) = store.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1, "{standing:?}");
            assert_eq!(standing.owners, Vec::new());
            assert_eq!(passed, Vec::new());
        });
    }

    /// A write of a proposal that makes a bolt, then that bolt's owner, to
    /// an empty store: the store holds the `v1.ProposalMade` and then the
    /// `v1.BoltOwnerSet`, and its tables hold the proposal waiting and the
    /// bolt's owner.
    #[test]
    fn a_proposal_and_its_bolts_owner_in_one_write() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let write = [proposal(1, ROLLWAY), owner(1, ROLLWAY)];
            store.write_all(&write).await.unwrap();
            assert_eq!(
                names(&kit, &local()).await,
                ["v1.ProposalMade", "v1.BoltOwnerSet"]
            );
            let (standing, passed) = store.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1, "{standing:?}");
            assert!(standing.proposals[0].waits());
            assert_eq!(
                standing.owners,
                [rollway_rules::Owner {
                    bolt: id(0xb1),
                    owner: Some("mbr-ada".to_owned()),
                    from: rollway_rules::OwnerSource::Drive,
                    intent: None,
                }]
            );
            assert_eq!(passed, Vec::new());
        });
    }

    /// A proposal made, changed and approved: the one read, run while the
    /// store is open, counts a log of three events, gives the proposal's
    /// place, reasons and answer as they were written, and the arguments of
    /// its `v1.ProposalAnswered` from the log whole; and the store is shut
    /// after it.
    #[test]
    fn a_read_of_the_log_and_a_proposals_columns() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let (made, unit) = (id(0xa1), id(0xc1));
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
            let change = json!({
                "proposal": made,
                "number": 1,
                "change": {"act": "points", "unit": unit, "points": 5},
                "place": PLACE,
                "signature": null,
                "at": AT,
            });
            let changed = filled(&store, "v1.ProposalChanged", change).await;
            store.write(&changed).await.unwrap();
            let answer = json!({
                "proposal": made,
                "answer": "approved",
                "changes": 1,
                "units": [{"unit": unit, "claims": [CLAIM]}],
                "notes": "Yes.",
                "signature": SIGNATURE,
                "at": AT,
            });
            let answered = filled(&store, "v1.ProposalAnswered", answer).await;
            let answer = answered.args();
            store.write(&answered).await.unwrap();

            let (count, columns, logged, none) = store
                .reading(|reading| {
                    Ok((
                        reading.count()?,
                        reading.proposals()?,
                        reading.event(v1::ProposalAnswered::NAME, "proposal", &made)?,
                        reading.event(v1::ProposalAnswered::NAME, "proposal", &id(0xa2))?,
                    ))
                })
                .await
                .unwrap();
            assert_eq!(count, 3);
            assert_eq!(columns.len(), 1, "{columns:?}");
            let columns = &columns[0];
            assert_eq!(columns.proposal, made);
            assert_eq!(columns.place.as_deref(), Some(PLACE));
            assert_eq!(columns.point, Some(7));
            assert_eq!(
                columns.reasons,
                [
                    Reason {
                        why: "asked".into(),
                        link: None
                    },
                    Reason {
                        why: "not-holding".into(),
                        link: Some(CLAIM.into())
                    },
                ]
            );
            assert_eq!(columns.changes, Some(1));
            assert_eq!(columns.notes.as_deref(), Some("Yes."));
            assert_eq!(columns.signature.as_deref(), Some(SIGNATURE));
            assert_eq!(logged, Some(answer));
            assert_eq!(none, None);
            assert_eq!(names(&kit, &local()).await.len(), 3, "the store is shut");
        });
    }

    /// A second proposal for `boomdrivedev/rollway`, committed with no judge
    /// while the first waits: the one read gives that event passed over
    /// under `repository-waits`, with the store's client id, its proposal
    /// and its place; and `client()` is the text of the file `client-id` of
    /// the store's folder.
    #[test]
    fn a_read_of_the_acts_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
            let copy = held(&kit, &local()).await;
            copy.commit(vec![proposal(2, ROLLWAY).input().unwrap()])
                .await
                .unwrap();
            copy.shut().await.unwrap();
            drop(copy);

            let (client, passed) = store
                .reading(|reading| Ok((reading.client().to_string(), reading.passed_over()?)))
                .await
                .unwrap();
            assert_eq!(client, client_of(kit.data()));
            assert_eq!(client.len(), 32, "{client}");
            assert_eq!(passed.len(), 1, "{passed:?}");
            assert_eq!(
                passed[0],
                PassedOver {
                    number: 2,
                    event: "v1.ProposalMade".into(),
                    rule: "repository-waits".into(),
                    words: passed[0].words.clone(),
                    client,
                    proposal: Some(id(0xa2)),
                    place: Some(PLACE.into()),
                    ..PassedOver::default()
                }
            );
            assert!(passed[0].words.contains(&id(0xa1)), "{}", passed[0].words);
        });
    }

    /// One write holds the drive's store, and a second write opens it: the
    /// second waits, writes its act once the first shuts the store, and the
    /// store holds both events.
    #[test]
    fn two_writes_at_once() {
        kit::run(Setup::default(), |kit| async move {
            let first = proposal(1, ROLLWAY);
            let second = proposal(2, "boomdrivedev/boom");
            let holder = held(&kit, &local()).await;
            let store = local_store(&kit);
            let waiting = {
                let second = second.clone();
                tokio::spawn(async move { store.write(&second).await })
            };
            tokio::time::sleep(Duration::from_secs(5)).await;
            assert!(!waiting.is_finished(), "the second write did not wait");
            holder.commit(vec![first.input().unwrap()]).await.unwrap();
            holder.shut().await.unwrap();
            drop(holder);
            waiting.await.unwrap().unwrap();
            assert_eq!(names(&kit, &local()).await, names_of(&[&first, &second]));
        });
    }

    /// Another process holds `rollway_local` for longer than 30 seconds:
    /// the write is refused, naming `rollway_local` and that another process
    /// holds it, and keeps nothing.
    #[test]
    fn a_store_held_past_the_wait() {
        kit::run(Setup::default(), |kit| async move {
            assert_eq!(weir_bounded::TRY_FOR, Duration::from_secs(30));
            let holder = held(&kit, &local()).await;
            let store = local_store(&kit);
            let started = Instant::now();
            match store.write(&proposal(1, ROLLWAY)).await {
                Err(WriteError::Failed(why)) => {
                    assert!(why.contains("another process holds rollway_local"), "{why}");
                }
                other => panic!("the write answered {other:?}"),
            }
            assert!(started.elapsed() >= weir_bounded::TRY_FOR);
            holder.shut().await.unwrap();
            drop(holder);
            assert_eq!(names(&kit, &local()).await, Vec::<String>::new());
        });
    }

    /// A part's answer as an earlier Rollway wrote it, under a name that no
    /// event has now.
    #[derive(livestore_schema::Event, Deserialize, Serialize, Clone, Debug)]
    #[event(name = "v5.PartAnswered")]
    struct OlderAnswer {
        proposal: String,
    }

    /// A unit's start as an earlier Rollway wrote it, under a name that
    /// stands, with no number.
    #[derive(livestore_schema::Event, Deserialize, Serialize, Clone, Debug)]
    #[event(name = "v1.UnitStarted")]
    struct OlderStart {
        unit: String,
    }

    fn takes_any(name: &str) -> Result<weir_instance::Checker, weir_instance::Refused> {
        const ANY: &str = r#"{"type": "object"}"#;
        let versions = [(1, "UnitStarted"), (5, "PartAnswered")].map(|(number, event)| {
            let files: &'static [(&str, &str)] = Box::leak(Box::new([(event, ANY)]));
            weir_instance::Version {
                number,
                shared: None,
                files,
            }
        });
        weir_instance::checker(&versions, name)
    }

    /// The store that an earlier Rollway left with `older`, the event `name`:
    /// each read and each write is refused in one sentence that says what to
    /// do, and the store keeps its log. Once its folder is moved, the plan
    /// starts over empty and takes a write.
    fn an_older_store_says_how_to_start_over<E>(older: E, name: &'static str)
    where
        E: livestore_schema::Event,
    {
        kit::run(Setup::default(), move |kit| async move {
            let opening = weir_resident::store::Opening::new(
                &folders(&kit),
                crate::store::STORE,
                "local",
                livestore_schema::Schema::builder().materialize::<E, _>(|_, _| Ok(Vec::new())),
                weir_resident::check::Spoken {
                    names: &["v1.UnitStarted", "v5.PartAnswered"],
                    checker: takes_any,
                    makers: &[],
                },
                build(),
            );
            let (tasks, stop) = (kit.tasks().tracker(), kit.tasks().token().child_token());
            let left = weir_resident::store::open(opening, tasks, stop).await;
            let left = left.unwrap_or_else(|error| panic!("the store did not open: {error}"));
            left.commit(vec![older.into()]).await.unwrap();
            left.shut().await.unwrap();
            drop(left);

            let folder = open::folder(kit.data(), &local());
            let says = format!(
                "the store at {} holds `{name}` in a form that this Rollway does not read: \
                 where an earlier Rollway wrote it, start over with an empty plan by moving \
                 that folder to another place, which keeps it as your copy, or, where the cloud \
                 keeps the drive, by making a new drive; where a newer one wrote it, update \
                 Rollway",
                folder.display()
            );
            let store = local_store(&kit);
            for _ in 0..2 {
                assert_eq!(store.read().await.unwrap_err(), says);
                match store.write(&proposal(1, ROLLWAY)).await {
                    Err(WriteError::Failed(why)) => assert_eq!(why, says),
                    other => panic!("the write answered {other:?}"),
                }
            }

            std::fs::rename(&folder, kit.data().join("kept")).unwrap();
            assert_eq!(store.read().await.unwrap().0, Standing::default());
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
        });
    }

    #[test]
    fn a_store_with_an_event_of_an_older_name() {
        let proposal = id(0xa1);
        an_older_store_says_how_to_start_over(OlderAnswer { proposal }, "v5.PartAnswered");
    }

    #[test]
    fn a_store_with_an_event_of_an_older_form() {
        let unit = id(0xc1);
        an_older_store_says_how_to_start_over(OlderStart { unit }, "v1.UnitStarted");
    }

    /// An act written to a drive that an account's `host.toml` names with
    /// Rollway's store not among the drive's stores: the write takes the act
    /// and waits for no push, and a read gives it.
    #[test]
    fn a_write_where_host_toml_lists_no_store() {
        for stores in UNLISTED {
            kit::run(Setup::default(), move |kit| async move {
                let accounts = accounts(&kit.state().join("accounts"));
                attach_as_written(accounts.folder(), "a", "d1", stores);
                let d1 = DriveId::new("d1").unwrap();
                assert!(accounts.attached(&d1).is_none(), "{stores:?}");
                let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
                let store = DriveStore::new(Some(data), Some(state), d1, Some(accounts), build());
                let started = Instant::now();
                store.write(&proposal(1, ROLLWAY)).await.unwrap();
                assert!(started.elapsed() < PUSH_FOR, "{stores:?}");
                let (standing, _) = store.read().await.unwrap();
                assert_eq!(standing.proposals.len(), 1, "{stores:?}");
            });
        }
    }

    /// An act written to a drive that an account's `host.toml` names with
    /// `rollway` among its stores, while the cloud does not answer: the
    /// write takes the act once its wait of 30 seconds ends, and the host's
    /// copy holds its event, waiting to be pushed. The drive's new store
    /// lies in `stores/rollway_d1/` of the state folder, and the data folder
    /// holds none
    /// (a-tool-opens-its-store-for-a-drive-through-weir-resident).
    #[test]
    fn a_write_while_the_cloud_does_not_answer() {
        kit::run(Setup::default(), |kit| async move {
            assert_eq!(PUSH_FOR, Duration::from_secs(30));
            let accounts = accounts(&kit.state().join("accounts"));
            attach(accounts.folder(), "a", &[("d1", ROLLWAYS)]);
            let d1 = DriveId::new("d1").unwrap();
            let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
            let synced = DriveStore::new(
                Some(data.clone()),
                Some(state.clone()),
                d1.clone(),
                Some(accounts.clone()),
                build(),
            );
            let made = proposal(1, ROLLWAY);
            let started = Instant::now();
            assert_eq!(synced.write(&made).await.unwrap(), Reached::Waits);
            assert!(started.elapsed() >= PUSH_FOR, "{:?}", started.elapsed());
            assert!(state.join("stores/rollway_d1").is_dir());
            assert!(!data.join("stores/rollway_d1").exists());

            let copy = open::open(
                &folders(&kit),
                build(),
                &d1,
                given(),
                accounts.attached(&d1),
                kit.tasks().tracker(),
                kit.tasks().token().child_token(),
            )
            .await
            .unwrap();
            match copy.health() {
                SyncHealth::Cloud(sync) => assert_eq!(sync.waiting, 1, "{sync:?}"),
                other => panic!("d1's store has the health {other:?}"),
            }
            assert_eq!(logged(&copy), names_of(&[&made]));
            copy.shut().await.unwrap();
            drop(copy);
            let on_host = DriveStore::new(Some(data), Some(state), d1, None, build());
            let (standing, _) = on_host.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1);
        });
    }

    /// A store of `local` that one build opened takes an act and shuts;
    /// opened by another build, its tables give the plan that the store's
    /// events give, the act's proposal among its proposals
    /// (a-copy-names-its-build-by-the-default-of-an-empty-build-table,
    /// every-copy-of-a-stores-tables-names-the-build-that-filled-them).
    #[test]
    fn tables_that_another_build_filled() {
        kit::run(Setup::default(), |kit| async move {
            let opened = |build: Build| {
                let folders = folders(&kit);
                let kit = kit.clone();
                async move {
                    open::open(
                        &folders,
                        build,
                        &local(),
                        given(),
                        None,
                        kit.tasks().tracker(),
                        kit.tasks().token().child_token(),
                    )
                    .await
                    .unwrap_or_else(|error| panic!("the store did not open: {error}"))
                }
            };
            let made = proposal(1, ROLLWAY);
            let first = opened(Build::new("one", "the first build")).await;
            first.commit(vec![made.input().unwrap()]).await.unwrap();
            first.shut().await.unwrap();
            drop(first);

            let second = opened(Build::new("two", "the second build")).await;
            let standing = tables::standing(|sql, binds| query(&second, sql, binds)).unwrap();
            second.shut().await.unwrap();
            let proposals: Vec<&str> = standing
                .proposals
                .iter()
                .map(|proposal| proposal.proposal.as_str())
                .collect();
            assert_eq!(proposals, [id(0xa1)], "{standing:?}");
        });
    }

    /// The state folder holds `d1`'s store, opened synced, with an act's
    /// event, and no account's `host.toml` names `d1`: a read of `d1` gives
    /// the plan with that act, from the store in the state folder, and the
    /// data folder holds no store of `d1`
    /// (a-tool-opens-its-store-for-a-drive-through-weir-resident).
    #[test]
    fn a_store_that_the_state_folder_holds() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts(&kit.state().join("accounts"));
            attach(accounts.folder(), "a", &[("d1", ROLLWAYS)]);
            let d1 = DriveId::new("d1").unwrap();
            let made = proposal(1, ROLLWAY);
            let synced = open::open(
                &folders(&kit),
                build(),
                &d1,
                given(),
                accounts.attached(&d1),
                kit.tasks().tracker(),
                kit.tasks().token().child_token(),
            )
            .await
            .unwrap();
            assert_eq!(synced.folder(), kit.state().join("stores/rollway_d1"));
            synced.commit(vec![made.input().unwrap()]).await.unwrap();
            synced.shut().await.unwrap();
            drop(synced);

            let on_host = DriveStore::new(
                Some(kit.data().to_path_buf()),
                Some(kit.state().to_path_buf()),
                d1,
                None,
                build(),
            );
            let (standing, _) = on_host.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1, "{standing:?}");
            assert_eq!(standing.proposals[0].proposal, id(0xa1));
            assert!(!kit.data().join("stores/rollway_d1").exists());
        });
    }

    /// The event `name` with `args`, filled by [`as_made`] at the head of
    /// `store`.
    async fn filled(store: &DriveStore, name: &str, args: Value) -> Event {
        let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.count()?));
        let (standing, count) = store.reading(read).await.unwrap();
        Event::read(name, as_made(&standing, count, name, args)).unwrap()
    }

    /// The position is 0 over a log of no run, and the greatest number over a
    /// log of runs, whatever their order. A run that the rules passed over
    /// moves nothing, whatever its number, and nor does the end of a bolt's
    /// launch, which they take.
    #[test]
    fn the_position_is_the_greatest_number_of_a_run() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let position = || store.reading(|reading| reading.position());
            assert_eq!(position().await, Ok(0));
            for (n, repository) in [
                (1, ROLLWAY),
                (2, "boomdrivedev/boom"),
                (3, "boomdrivedev/sluice"),
            ] {
                store.write(&proposal(n, repository)).await.unwrap();
                let yes = json!({
                    "proposal": id(0xa0 + n),
                    "answer": "approved",
                    "changes": 0,
                    "units": [{"unit": id(0xc0 + n), "claims": [CLAIM]}],
                    "notes": "",
                    "signature": SIGNATURE,
                    "at": AT,
                });
                let yes = filled(&store, "v1.ProposalAnswered", yes).await;
                store.write(&yes).await.unwrap();
            }
            let commit = |name: &'static str, unit: u8, mut args: Value| {
                args["unit"] = json!(id(unit));
                args["at"] = json!(AT);
                let event = Event::read(name, args).unwrap();
                let kit = kit.clone();
                async move {
                    let copy = held(&kit, &local()).await;
                    copy.commit(vec![event.input().unwrap()]).await.unwrap();
                    copy.shut().await.unwrap();
                }
            };
            let revision = "a".repeat(40);
            assert_eq!(position().await, Ok(0));
            commit(
                "v1.UnitStarted",
                0xc2,
                json!({"place": PLACE, "branch": "bolt/b", "seq": 20}),
            )
            .await;
            assert_eq!(position().await, Ok(20));
            commit(
                "v1.UnitMerged",
                0xc2,
                json!({"branch": "bolt/b", "revision": revision, "seq": 131}),
            )
            .await;
            commit(
                "v1.UnitStarted",
                0xc3,
                json!({"place": PLACE, "branch": "bolt/c", "seq": 44}),
            )
            .await;
            assert_eq!(position().await, Ok(131));
            commit(
                "v1.UnitMerged",
                0xcf,
                json!({"branch": "bolt/b", "revision": revision, "seq": 9_007_199_254_740_991_i64}),
            )
            .await;
            assert_eq!(position().await, Ok(131));

            let end = json!({
                "work": {"type": "bolt", "id": id(0xb1)},
                "launch": format!("lch-{}", id(0xd1)),
                "outcome": "dropped",
                "branch": null,
                "revision": null,
                "words": null,
                "head": null,
                "seq": 9_007_199_254_740_991_i64,
                "at": AT,
            });
            let end = Event::read("v1.WorkAttemptFinished", end).unwrap();
            let (_, before) = store.read().await.unwrap();
            store.write(&end).await.unwrap();
            let (_, passed) = store.read().await.unwrap();
            assert_eq!(passed, before, "the rules take the end");
            assert_eq!(position().await, Ok(131));
        });
    }

    /// The events that the position selects are those of the generated list
    /// of names that the rules read as an act and whose schema has `seq`.
    #[test]
    fn the_position_selects_each_run_that_carries_a_number() {
        let schema = crate::check::schema().unwrap_or_else(|why| panic!("{why}"));
        let numbered: Vec<&str> = crate::events::NAMES
            .iter()
            .copied()
            .filter(|name| {
                let (version, event) = name.split_once('.').expect("a name v<N>.<Name>");
                let path = schema.join(version).join(format!("{event}.schema.json"));
                let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
                let is_act = Act::from_event(name, file["examples"][0].clone()).is_ok();
                is_act && file["properties"].get("seq").is_some()
            })
            .collect();
        let sorted = |mut names: Vec<&'static str>| {
            names.sort_unstable();
            names
        };
        assert_eq!(sorted(numbered), sorted(RUNS.to_vec()));
    }

    /// A unit of an approved proposal entered the plan at the approval, not
    /// at a later answer that the rules passed over; a unit that a member
    /// added, at its adding; and a unit of a proposal approved by parts, at
    /// the last part's answer. Once the first starts, the read gives its
    /// place and its branch.
    #[test]
    fn when_a_unit_entered_the_plan() {
        const BOOM: &str = "boomdrivedev/boom";
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let write = |name: &'static str, args: Value| {
                let store = store.clone();
                async move {
                    let event = filled(&store, name, args).await;
                    store.write(&event).await.unwrap();
                }
            };
            let answered = |at: &str| {
                json!({
                    "proposal": id(0xa1),
                    "answer": "approved",
                    "changes": 0,
                    "units": [{"unit": id(0xc1), "claims": [CLAIM]}],
                    "notes": "",
                    "signature": SIGNATURE,
                    "at": at,
                })
            };
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
            write("v1.ProposalAnswered", answered("2026-12-12T10:00:00Z")).await;
            let again = answered("2026-12-19T10:00:00Z");
            let again = filled(&store, "v1.ProposalAnswered", again).await;
            let copy = held(&kit, &local()).await;
            copy.commit(vec![again.input().unwrap()]).await.unwrap();
            copy.shut().await.unwrap();
            drop(copy);

            write(
                "v1.UnitAdded",
                json!({
                    "unit": unit(&id(0xd1), &id(0xb1), "added", &[]),
                    "signature": SIGNATURE,
                    "at": "2026-12-13T10:00:00Z",
                }),
            )
            .await;

            // Two repositories' bolts, each the part of its own owner.
            let mut parted = proposal(2, BOOM).args();
            let mut second = proposal(3, "boomdrivedev/sluice").args();
            parted["repositories"] = json!([BOOM, "boomdrivedev/sluice"]);
            for list in ["bolts", "units"] {
                let other = second[list][0].take();
                parted[list].as_array_mut().unwrap().push(other);
            }
            write("v1.ProposalMade", parted).await;
            write(
                "v1.ProposalPartsSet",
                json!({
                    "proposal": id(0xa2),
                    "change": 0,
                    "parts": [
                        {"owner": "mbr-ada", "intents": [], "bolts": [id(0xb2)], "units": [id(0xc2)]},
                        {"owner": "mbr-sam", "intents": [], "bolts": [id(0xb3)], "units": [id(0xc3)]},
                    ],
                    "at": AT,
                }),
            )
            .await;
            for (owner, made, at) in [
                ("mbr-ada", 0xc2, "2026-12-14T10:00:00Z"),
                ("mbr-sam", 0xc3, "2026-12-15T10:00:00Z"),
            ] {
                write(
                    "v1.ProposalPartAnswered",
                    json!({
                        "proposal": id(0xa2),
                        "owner": owner,
                        "answer": "approved",
                        "changes": 0,
                        "units": [{"unit": id(made), "claims": [CLAIM]}],
                        "notes": "",
                        "signature": SIGNATURE,
                        "at": at,
                    }),
                )
                .await;
            }

            let runs = store.reading(|reading| reading.runs()).await.unwrap();
            assert_eq!(runs.started, BTreeMap::new());
            let rows = |reading: &Reading<'_>| {
                tables::unit_columns(|sql, binds| query(reading.store, sql, binds))
            };
            let rows = store.reading(rows).await.unwrap().into_iter();
            let entered = |unit: u8, at: &str| (id(unit), Some(at.to_owned()));
            assert_eq!(
                rows.map(|row| (row.unit, row.entered))
                    .collect::<BTreeMap<_, _>>(),
                BTreeMap::from([
                    entered(0xc1, "2026-12-12T10:00:00Z"),
                    entered(0xc2, "2026-12-15T10:00:00Z"),
                    entered(0xc3, "2026-12-15T10:00:00Z"),
                    entered(0xd1, "2026-12-13T10:00:00Z"),
                ])
            );

            write(
                "v1.UnitStarted",
                json!({"unit": id(0xc1), "place": PLACE, "branch": "bolt/one", "at": AT, "seq": 3}),
            )
            .await;
            let runs = store.reading(|reading| reading.runs()).await.unwrap();
            assert_eq!(
                runs.started,
                BTreeMap::from([(
                    id(0xc1),
                    Started {
                        launch: None,
                        place: Some(PLACE.to_owned()),
                        branch: "bolt/one".to_owned(),
                    }
                )])
            );
        });
    }

    /// The starts of bolts, each as its last start names it while its try goes
    /// on: of one that never started, one that started, one that came back, one
    /// in its second try and one dropped after its start. None moves the
    /// position in flume's store, whatever number an end gives. A started bolt
    /// whose row lacks its launch or its base is refused with words.
    #[test]
    fn the_starts_of_bolts() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let drive = store.drive().as_str().to_owned();
            // One bolt of one unit in a repository of its own, each approved.
            for n in 1..=5 {
                store
                    .write(&proposal(n, &format!("acme/shop-{n}")))
                    .await
                    .unwrap();
                let yes = json!({
                    "proposal": id(0xa0 + n), "answer": "approved", "changes": 0,
                    "units": [{"unit": id(0xc0 + n), "claims": [CLAIM]}],
                    "notes": "", "signature": SIGNATURE, "at": AT,
                });
                let yes = filled(&store, "v1.ProposalAnswered", yes).await;
                store.write(&yes).await.unwrap();
            }
            let launch =
                |n: u8, attempt: usize| launch_id(&drive, WorkType::Bolt, &id(0xb0 + n), attempt);
            let work = |n: u8| json!({"type": "bolt", "id": id(0xb0 + n)});
            let start = |n: u8, attempt: usize, base: &str| {
                let args = json!({
                    "work": work(n), "launch": launch(n, attempt), "attempt": attempt,
                    "branch": base, "at": AT,
                });
                ("v1.WorkAttemptStarted", args)
            };
            let end = |n: u8| {
                let args = json!({
                    "work": work(n), "launch": launch(n, 1), "outcome": "dropped",
                    "words": null, "head": null, "branch": null, "revision": null,
                    "seq": 40 + n, "at": AT,
                });
                ("v1.WorkAttemptFinished", args)
            };
            let retry = json!({
                "work": work(4), "launch": launch(4, 1), "words": null,
                "member": "mbr-ada", "place": null, "request_number": null, "at": AT,
            });
            let (standing, _) = store.read().await.unwrap();
            let dropped = Work {
                id: id(0xb5),
                kind: WorkType::Bolt,
            };
            let events = [
                start(2, 1, "main"),
                start(3, 1, "main"),
                end(3),
                start(4, 1, "main"),
                end(4),
                ("v1.WorkRetryRequested", retry),
                start(4, 2, "trunk"),
                start(5, 1, "main"),
                (
                    "v1.WorkRemoved",
                    json!({
                        "format": "rollway-act/1", "act": "WorkRemoved", "drive": "local",
                        "read_up_to": {"number": 0, "head": "0".repeat(64)},
                        "signers_last_act": null, "signature": SIGNATURE,
                        "work": dropped, "launch": launch(5, 1),
                        "dependents": standing.dependents(&dropped),
                        "work_hash": standing.work_hash(&dropped), "at": AT,
                    }),
                ),
            ];
            for (name, args) in events {
                let event = filled(&store, name, args).await;
                store.write(&event).await.unwrap();
                let position = store.reading(|reading| reading.position()).await;
                assert_eq!(position, Ok(0), "{name}");
            }
            let from = |n: u8, attempt: usize, base: &str| {
                let started = Started {
                    launch: Some(launch(n, attempt)),
                    place: None,
                    branch: base.to_owned(),
                };
                (id(0xb0 + n), started)
            };
            let (_, runs) = store.reading(|reading| reading.plan()).await.unwrap();
            let expected = BTreeMap::from([from(2, 1, "main"), from(4, 2, "trunk")]);
            assert_eq!(runs.bolts, expected);

            for column in ["launch", "base"] {
                let folder = kit.data().join("stores/rollway_local");
                let files = std::fs::read_dir(folder).unwrap();
                let tables = files.map(|entry| entry.unwrap().path()).find(|path| {
                    let name = path.file_name().unwrap().to_string_lossy().into_owned();
                    name.starts_with("state") && name.ends_with(".db")
                });
                let tables = rusqlite::Connection::open(tables.unwrap()).unwrap();
                let sql = format!("UPDATE bolts SET {column} = ?2 WHERE bolt = ?1");
                let sets = |value: Option<&str>| {
                    let set = tables.execute(&sql, rusqlite::params![id(0xb2), value]);
                    assert_eq!(set, Ok(1));
                };
                sets(None);
                let why = store.reading(|reading| reading.plan()).await.unwrap_err();
                sets(Some("held"));
                let bolt = format!("holds the bolt {} started by no launch", id(0xb2));
                assert!(why.contains(&bolt), "{why}");
            }
        });
    }

    /// Since when work can have waited: a unit that merged, one that came back and was
    /// tried again, and a bolt set to manual, approved and then asked for. An end that
    /// the rules pass over gives no moment.
    #[test]
    fn waited_since_of_units_and_of_a_bolt() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let drive = store.drive().as_str().to_owned();
            let write = |name: &'static str, args: Value| {
                let store = store.clone();
                async move {
                    let event = filled(&store, name, args).await;
                    store.write(&event).await.unwrap();
                }
            };
            let at = |hour: u8| format!("2026-12-12T{hour:02}:00:00Z");
            let (bolt, merged, again) = (id(0xb1), id(0xc1), id(0xc2));
            let branch = format!("bolt/bolt-{bolt}");
            let units = [(&merged, "merged"), (&again, "again")]
                .map(|(unit_id, name)| unit(unit_id, &bolt, name, &[]));
            write("v1.ProposalMade", proposal_made(&id(0xa1), &bolt, &units)).await;
            let yes = json!({
                "proposal": id(0xa1), "answer": "approved", "changes": 0,
                "units": [
                    {"unit": merged, "claims": [CLAIM]}, {"unit": again, "claims": [CLAIM]},
                ],
                "notes": "", "signature": SIGNATURE, "at": at(1),
            });
            write("v1.ProposalAnswered", yes).await;
            for unit in [&merged, &again] {
                let work = json!({"type": "unit", "id": unit});
                let launch = launch_id(&drive, WorkType::Unit, unit, 1);
                let start = json!({
                    "work": work, "launch": launch, "attempt": 1, "branch": branch, "at": at(2),
                });
                write("v1.WorkAttemptStarted", start).await;
            }
            let revision = "a".repeat(40);
            let merge = |unit: &str, seq: u8, hour: u8| {
                json!({
                    "unit": unit, "branch": branch, "revision": revision, "seq": seq,
                    "at": at(hour),
                })
            };
            write("v1.UnitMerged", merge(&merged, 20, 3)).await;
            let launch = launch_id(&drive, WorkType::Unit, &again, 1);
            let end = json!({
                "work": {"type": "unit", "id": again}, "launch": launch, "outcome": "dropped",
                "words": null, "head": null, "branch": null, "revision": null, "seq": 21,
                "at": at(4),
            });
            write("v1.WorkAttemptFinished", end).await;
            let retry = json!({
                "work": {"type": "unit", "id": again}, "launch": launch, "words": null,
                "member": "mbr-ada", "place": null, "request_number": null, "at": at(5),
            });
            write("v1.WorkRetryRequested", retry).await;
            let policy =
                json!({"bolt": bolt, "policy": "manual", "by": "member-7f3a", "at": at(6)});
            write("v1.BoltPolicySet", policy).await;
            let approval = json!({
                "bolt": bolt, "artifact": revision, "approver": "member-7f3a", "at": at(7),
                "signature": SIGNATURE,
            });
            write("v1.BoltApproved", approval).await;
            for (number, hour) in [(1, 8), (2, 9)] {
                let ask = json!({
                    "bolt": bolt, "launch": format!("lch-{}", id(0xd1)), "head": revision,
                    "request_number": number, "at": at(hour),
                });
                write("v1.BoltMergeRequested", ask).await;
            }
            // The rules take no second merge of a unit.
            let passed = Event::read("v1.UnitMerged", merge(&merged, 22, 10)).unwrap();
            let copy = held(&kit, &local()).await;
            copy.commit(vec![passed.input().unwrap()]).await.unwrap();
            copy.shut().await.unwrap();

            let hour = |hour: u8| moment_of(Some(&at(hour)));
            let since = store.reading(|reading| reading.waited_since()).await;
            let expected = WaitedSince {
                units: BTreeMap::from([
                    (
                        merged,
                        UnitSince {
                            queued: hour(1),
                            ended: hour(3),
                        },
                    ),
                    (
                        again,
                        UnitSince {
                            queued: hour(5),
                            ended: hour(4),
                        },
                    ),
                ]),
                bolts: BTreeMap::from([(
                    bolt,
                    BoltSince {
                        policy_by: Some("member-7f3a".to_owned()),
                        policy_at: hour(6),
                        ended: None,
                        units_ended: hour(3),
                        approved: hour(7),
                        asked: hour(9),
                    },
                )]),
            };
            assert_eq!(since, Ok(expected));
        });
    }

    /// The record that a launch made its bolt's branch, of none, one and two
    /// launches of one bolt: a read gives each launch, and the plan and the
    /// position in flume's store stay, though the record gives a number past it.
    #[test]
    fn the_branches_that_the_store_holds() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
            let yes = json!({
                "proposal": id(0xa1), "answer": "approved", "changes": 0,
                "units": [{"unit": id(0xc1), "claims": [CLAIM]}],
                "notes": "", "signature": SIGNATURE, "at": AT,
            });
            let launch = |attempt| launch_id("local", WorkType::Bolt, &id(0xb1), attempt);
            let work = json!({"type": "bolt", "id": id(0xb1)});
            let start = |attempt: usize| {
                json!({
                    "work": work, "launch": launch(attempt), "attempt": attempt,
                    "branch": "main", "at": AT,
                })
            };
            let end = json!({
                "work": work, "launch": launch(1), "outcome": "dropped",
                "words": null, "head": null, "branch": null, "revision": null,
                "seq": 91, "at": AT,
            });
            let retry = json!({
                "work": work, "launch": launch(1), "words": null,
                "member": "mbr-ada", "place": null, "request_number": null, "at": AT,
            });
            let before = [
                vec![
                    ("v1.ProposalAnswered", yes),
                    ("v1.WorkAttemptStarted", start(1)),
                ],
                vec![
                    ("v1.WorkAttemptFinished", end),
                    ("v1.WorkRetryRequested", retry),
                    ("v1.WorkAttemptStarted", start(2)),
                ],
            ];
            let read = || {
                store.reading(|reading| {
                    let (standing, runs) = reading.plan()?;
                    Ok((standing, reading.position()?, runs.branches))
                })
            };
            let mut held = BTreeSet::new();
            for (acts, attempt) in before.into_iter().zip(1..) {
                for (name, args) in acts {
                    let event = filled(&store, name, args).await;
                    store.write(&event).await.unwrap();
                }
                let (standing, position, branches) = read().await.unwrap();
                assert_eq!((position, &branches), (0, &held));
                let made = json!({
                    "bolt": id(0xb1), "launch": launch(attempt), "branch": "bolt/one",
                    "seq": 90 + attempt, "at": AT,
                });
                let made = Event::write(v1::BoltBranchCreated::NAME, made).unwrap();
                store.write(&made).await.unwrap();
                held.insert(launch(attempt));
                assert_eq!(read().await, Ok((standing, 0, held.clone())));
            }
            assert_eq!(held.len(), 2);
        });
    }

    /// An amendment of a started unit, the same event again and one of a unit
    /// that merged: the log holds the three, the plan stays, and a read gives
    /// them whole in that order. A yes after them names the head at the last
    /// one, and counts.
    #[test]
    fn amendments_are_taken_and_change_no_plan() {
        const BOOM: &str = "boomdrivedev/boom";
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let write = |name: &'static str, args: Value| {
                let store = store.clone();
                async move {
                    let event = filled(&store, name, args).await;
                    store.write(&event).await.unwrap();
                }
            };
            let approves = |made: u8| {
                json!({
                    "proposal": id(0xa0 + made),
                    "answer": "approved",
                    "changes": 0,
                    "units": [{"unit": id(0xc0 + made), "claims": [CLAIM]}],
                    "notes": "",
                    "signature": SIGNATURE,
                    "at": AT,
                })
            };
            let starts = |made: u8, seq: u8| {
                json!({
                    "unit": id(0xc0 + made), "place": PLACE, "branch": "bolt/one",
                    "at": AT, "seq": seq,
                })
            };
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
            write("v1.ProposalAnswered", approves(1)).await;
            write("v1.UnitStarted", starts(1, 3)).await;
            store.write(&proposal(2, BOOM)).await.unwrap();
            write("v1.ProposalAnswered", approves(2)).await;
            write("v1.UnitStarted", starts(2, 4)).await;
            let merges = json!({
                "unit": id(0xc2), "revision": "a".repeat(40), "branch": "bolt/one",
                "at": AT, "seq": 5,
            });
            write("v1.UnitMerged", merges).await;
            store
                .write(&proposal(3, "boomdrivedev/sluice"))
                .await
                .unwrap();

            let amended = |made: u8, amendment: &str| {
                json!({
                    "unit": id(0xc0 + made),
                    "launch": "lch-7034704878bf24b504bbad616e392bb4",
                    "host": null,
                    "amendment": {
                        "id": amendment,
                        "follows": null,
                        "made_by": PLACE,
                        "claims": [{"claim": CLAIM, "replaces": CLAIM}],
                        "words": "The new words.",
                        "change": "What to change.",
                    },
                    "at": AT,
                })
            };
            let first = amended(1, "6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92");
            let of_merged = amended(2, "b4d8f2a6c0e39517d3f7a1b5c9e02468");
            let events = [first.clone(), first, of_merged];
            let (plan, passed) = store.read().await.unwrap();
            let count = store.reading(|reading| reading.count()).await.unwrap();
            let copy = held(&kit, &local()).await;
            for args in &events {
                let event = Event::read("v1.WorkAttemptAmended", args.clone()).unwrap();
                copy.commit(vec![event.input().unwrap()]).await.unwrap();
            }
            copy.shut().await.unwrap();
            drop(copy);

            assert_eq!(store.read().await.unwrap(), (plan, passed));
            let read = |reading: &Reading<'_>| Ok((reading.amendments()?, reading.count()?));
            let (amendments, now) = store.reading(read).await.unwrap();
            assert_eq!(now, count + 3);
            let given = amendments
                .iter()
                .map(|one| serde_json::to_value(one).unwrap());
            assert_eq!(given.collect::<Vec<_>>(), events);

            let yes = filled(&store, "v1.ProposalAnswered", approves(3)).await;
            assert_eq!(yes.args()["read_up_to"]["number"], json!(count + 3));
            store.write(&yes).await.unwrap();
            let (standing, _) = store.read().await.unwrap();
            assert!(standing.plan.units.iter().any(|unit| unit.id == id(0xc3)));
        });
    }

    /// Three units of three plans: one started by its launch, one by a
    /// `v1.UnitStarted`, and one of each as a try that was dropped. Each
    /// reads by what its start named, and the read says as much of each unit's
    /// last start. The number of the ends alone is the position.
    #[test]
    fn the_runs_of_units_by_launch_and_by_place() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let (tried, placed, dropped) = (id(0xc1), id(0xc2), id(0xc3));
            for (n, repository) in [
                (1, ROLLWAY),
                (2, "boomdrivedev/boom"),
                (3, "boomdrivedev/sluice"),
            ] {
                store.write(&proposal(n, repository)).await.unwrap();
                let yes = json!({
                    "proposal": id(0xa0 + n), "answer": "approved", "changes": 0,
                    "units": [{"unit": id(0xc0 + n), "claims": [CLAIM]}],
                    "notes": "", "signature": SIGNATURE, "at": AT,
                });
                let yes = filled(&store, "v1.ProposalAnswered", yes).await;
                store.write(&yes).await.unwrap();
            }
            let branch = |n: u8| {
                let bolt = &proposal(n, ROLLWAY).args()["bolts"][0]["name"];
                format!("bolt/{}", bolt.as_str().unwrap())
            };
            let by_launch = |n: u8, attempt: usize| {
                let launch =
                    rollway_rules::launch_id("local", WorkType::Unit, &id(0xc0 + n), attempt);
                (launch, branch(n))
            };
            let start = |n: u8, attempt: usize| {
                let (launch, branch) = by_launch(n, attempt);
                let work = json!({"type": "unit", "id": id(0xc0 + n)});
                let args = json!({
                    "work": work, "launch": launch, "attempt": attempt, "branch": branch, "at": AT,
                });
                Event::write("v1.WorkAttemptStarted", args).unwrap()
            };
            let by_place = |n: u8| {
                let args = json!({
                    "unit": id(0xc0 + n), "place": PLACE, "branch": branch(n), "at": AT, "seq": 3,
                });
                Event::write("v1.UnitStarted", args).unwrap()
            };
            let end = |n: u8, attempt: usize, seq: i64| {
                let args = json!({
                    "work": {"type": "unit", "id": id(0xc0 + n)},
                    "launch": by_launch(n, attempt).0, "outcome": "dropped", "words": null,
                    "head": null, "branch": null, "revision": null, "seq": seq, "at": AT,
                });
                Event::write("v1.WorkAttemptFinished", args).unwrap()
            };
            let again = |n: u8, attempt: usize| {
                let args = json!({
                    "work": {"type": "unit", "id": id(0xc0 + n)},
                    "launch": by_launch(n, attempt).0, "words": null, "member": null,
                    "place": PLACE, "request_number": null, "at": AT,
                });
                Event::write("v1.WorkRetryRequested", args).unwrap()
            };
            for event in [
                start(1, 1),
                by_place(2),
                start(3, 1),
                end(3, 1, 7),
                again(3, 1),
                by_place(3),
                end(3, 2, 9),
            ] {
                store.write(&event).await.unwrap();
            }
            let (runs, starts, position) = store
                .reading(|reading| Ok((reading.runs()?, reading.starts()?, reading.position()?)))
                .await
                .unwrap();
            let launched = |n: u8, attempt: usize| {
                let (launch, branch) = by_launch(n, attempt);
                super::started(Some(launch), None, Some(branch)).unwrap()
            };
            let in_place =
                |n: u8| super::started(None, Some(PLACE.into()), Some(branch(n))).unwrap();
            let expected = BTreeMap::from([
                (tried.clone(), launched(1, 1)),
                (placed.clone(), in_place(2)),
            ]);
            assert_eq!(runs.started, expected);
            let earlier = [
                (dropped.clone(), launched(3, 1)),
                (dropped.clone(), in_place(3)),
            ];
            assert_eq!(runs.earlier, earlier);
            let mut last = expected;
            last.insert(dropped, in_place(3));
            assert_eq!(starts, last);
            assert_eq!(position, 9);
        });
    }
}
