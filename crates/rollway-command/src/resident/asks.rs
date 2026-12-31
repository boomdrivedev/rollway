//! The asks that `rollway host` answers for a command of Rollway's, beside the three
//! that weir answers on the same socket ([`crate::store::led`]). Each caller has a
//! connection and a task of its own, so one that waits holds no other.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use livestore::live_queries::{DbQueryDef, Decoder};
use livestore::{query_db, QueryInput};
use serde_json::Value;
use tokio::sync::watch;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use weir_resident::health::CaughtUp;
use weir_resident::serve::wire::Code;
use weir_resident::serve::{Answering, Asks, Caller, Writer};
use weir_resident::wait::{Ended, Watch};

use super::ending::Own;
use super::lead::{Lead, Leads, NoCopy};
use super::NAME;
use crate::store::held::Held;
use crate::store::led::{Ask, Handed, Head, Line, Source};

/// How long a store is lent at most.
const LENT_FOR: Duration = Duration::from_secs(2 * 60);

/// How often the resident says again that a store is lent. weir reads nothing of a
/// connection while an ask is answered, so the write alone shows that its caller went.
const SAYS_AGAIN: Duration = Duration::from_secs(1);

/// How often it repeats a piece of news, which changes nothing for its caller, for the
/// same reason: a caller that went would else count as one that asks still, and hold a
/// resident that is idle.
const REPEATS: Duration = Duration::from_secs(60);

/// How often it reads whether an event waits for the cloud still. It reads its own
/// memory alone.
const LOOKS_EVERY: Duration = Duration::from_millis(100);

/// Answers for the stores that `leads` lead, and for the resident `own` itself.
pub struct Asked {
    pub leads: Leads,
    pub own: Own,
}

/// The failure that ends the connection of an ask as the resident ends.
fn ends() -> io::Error {
    io::Error::other("the resident ends")
}

impl Asks for Asked {
    fn answer<'a>(
        &'a self,
        ask: &'a Value,
        caller: &'a Caller,
        lines: Writer<'a>,
    ) -> Answering<'a> {
        Box::pin(async move {
            // One that comes once the resident ends was not taken.
            let Some(_begun) = self.own.ending.begins() else {
                return Err(ends());
            };
            let mut answer = Answer {
                lines,
                stop: &caller.stop,
            };
            let ask = match Ask::read(ask) {
                Ok(ask) => ask,
                Err(misread) => return answer.lines.write(&Line::from(misread)).await,
            };
            if let Ask::GiveWay { version, managed } = ask {
                return answer
                    .gives_way(&self.own, version, managed, caller.pid)
                    .await;
            }
            let Some(lead) = ask.store().and_then(|store| self.leads.of(store)) else {
                return answer.unserved(ask.store().unwrap_or_default()).await;
            };
            match &ask {
                Ask::Read {
                    store,
                    ledger,
                    within,
                } => answer.read(&lead, store, ledger, *within).await,
                Ask::Settle { store, within } => answer.settle(&lead, store, *within).await,
                Ask::News { store } => answer.news(&lead, store).await,
                Ask::Lend { store } => answer.lend(&lead, store).await,
                // It was answered before a lead was looked for.
                Ask::GiveWay { .. } => Ok(()),
            }
        })
    }
}

/// The answer to one ask, until the stop.
struct Answer<'a> {
    lines: Writer<'a>,
    stop: &'a CancellationToken,
}

impl Answer<'_> {
    /// Says that the resident does not hold `store` now, so that the caller opens it
    /// by itself.
    async fn unserved(&mut self, store: &str) -> io::Result<()> {
        let why = format!("{NAME} does not hold the store {store}");
        let refused = Line::refused(Code::Unserved, why, Some(store));
        self.lines.write(&refused).await
    }

    /// Says that the resident `own` ends for the asker, whose process is `pid`, and has
    /// it end once that was said; or says why it runs on.
    async fn gives_way(
        &mut self,
        own: &Own,
        version: String,
        managed: bool,
        pid: Option<u32>,
    ) -> io::Result<()> {
        match own.answers(version, managed, pid) {
            Ok(why) => {
                let managed = own.managed;
                self.lines.write(&Line::GivesWay { managed }).await?;
                own.ending.set(why);
                Err(ends())
            }
            Err(why) => {
                // Not the code of an ask that does not read, by which the asker tells a
                // resident that knows no such ask.
                let refused = Line::refused(Code::Unserved, why, None);
                self.lines.write(&refused).await
            }
        }
    }

    /// Gives the store at one moment, once its copy caught up with the cloud or
    /// `within` passed.
    async fn read(
        &mut self,
        lead: &Lead,
        id: &str,
        ledger: &Handed,
        within: Duration,
    ) -> io::Result<()> {
        let Some(store) = lead.store().await else {
            return self.unserved(id).await;
        };
        let source = match store.caught_up(within).await {
            Ok(CaughtUp::NoBackend) => Source::Own,
            Ok(CaughtUp::At(_)) => Source::CaughtUp,
            Err(not) => Source::Behind(not.to_string()),
        };
        // It would hold the store past its shut.
        drop(store);
        let copy = match lead.copy(ledger).await {
            Ok(copy) => copy,
            Err(NoCopy::NotHeld) => return self.unserved(id).await,
            Err(NoCopy::Failed(why)) => {
                let refused = Line::refused(Code::Unreadable, why, Some(id));
                return self.lines.write(&refused).await;
            }
        };
        let head = Line::Head(Head {
            client: copy.client,
            last: copy.dump.last,
            waiting: copy.waiting,
            source,
            ledger: copy.ledger,
        });
        self.lines.write(&head).await?;
        for line in copy.dump.tables.into_iter().flat_map(Line::of_table) {
            self.lines.write(&line).await?;
        }
        self.lines.write(&Line::Read {}).await
    }

    /// Says how many of the store's events wait for the cloud once none does, or
    /// `within` passed.
    async fn settle(&mut self, lead: &Lead, id: &str, within: Duration) -> io::Result<()> {
        let until = Instant::now() + within;
        loop {
            let Some(store) = lead.store().await else {
                return self.unserved(id).await;
            };
            let waiting = Held::waiting(&*store);
            drop(store);
            if waiting == 0 || Instant::now() >= until {
                return self.lines.write(&Line::Settled { waiting }).await;
            }
            tokio::time::sleep(LOOKS_EVERY).await;
        }
    }

    /// Says one line once it hears of news, and then one at each piece of it: an event
    /// of the store, what the lead tells, or a change in flume that it tells the runs
    /// alone. An opening of the store between ends nothing. It repeats the line after
    /// [`REPEATS`], which ends the answer to a caller that went.
    async fn news(&mut self, lead: &Lead, id: &str) -> io::Result<()> {
        let mut heard = Heard::default();
        let mut changes = lead.changes();
        loop {
            changes.mark_unchanged();
            heard.marks(lead).await;
            if lead.is_over().await {
                return self.unserved(id).await;
            }
            self.lines.write(&Line::News {}).await?;
            tokio::select! {
                biased;
                () = self.stop.cancelled() => return Ok(()),
                () = heard.more(self.stop) => {}
                Ok(()) = changes.changed() => {}
                () = tokio::time::sleep(REPEATS) => {}
            }
        }
    }

    /// Shuts the store for the caller until its connection ends, [`LENT_FOR`] at most,
    /// and then opens it again.
    async fn lend(&mut self, lead: &Lead, id: &str) -> io::Result<()> {
        if !lead.lends().await {
            return self.unserved(id).await;
        }
        let until = Instant::now() + LENT_FOR;
        let went = loop {
            if let Err(went) = self.lines.write(&Line::Lent {}).await {
                break Err(went);
            }
            tokio::select! {
                biased;
                () = self.stop.cancelled() => return Ok(()),
                () = tokio::time::sleep(SAYS_AGAIN) => {}
            }
            if Instant::now() >= until {
                break Ok(());
            }
        };
        lead.takes_back().await;
        went
    }
}

/// The number of the newest event of the store's tree, which each event of a name that
/// this build knows moves.
pub fn newest() -> DbQueryDef<i64> {
    let decode: Decoder<i64> = Arc::new(|rows| {
        let newest = rows.first().map(|row| row["newest"].as_i64());
        // A store with no event has none.
        newest
            .map(Option::unwrap_or_default)
            .ok_or_else(|| "the newest event does not read".to_owned())
    });
    let sql = r#"select max("number") as "newest" from "store_tree""#;
    query_db(QueryInput::new(sql, Vec::new(), decode))
}

/// What one reader has heard of news on a drive.
#[derive(Default)]
pub struct Heard {
    /// What the lead tells, and the events of the store that it holds.
    told: Option<watch::Receiver<()>>,
    events: Option<Watch<DbQueryDef<i64>>>,
    last: Option<i64>,
}

impl Heard {
    /// Takes all that came on the drive of `lead` as heard. What comes from here on is
    /// news, so a reader marks before it reads.
    pub async fn marks(&mut self, lead: &Lead) {
        let told = self.told.get_or_insert_with(|| {
            let mut told = lead.news();
            told.mark_changed();
            told
        });
        // The store can be another now.
        if told.has_changed().unwrap_or(true) {
            told.mark_unchanged();
            let store = lead.store().await;
            self.events = store.and_then(|store| store.watch(newest()).ok());
        }
        self.last = self.events.as_mut().map(Watch::seen);
    }

    /// Returns once there is news since the last mark: any number of events is one. It
    /// returns never where nothing was marked yet.
    pub async fn more(&mut self, stop: &CancellationToken) {
        let Some(told) = &mut self.told else {
            return std::future::pending().await;
        };
        tokio::select! {
            biased;
            changed = told.changed() => {
                if changed.is_err() {
                    std::future::pending::<()>().await;
                }
                // The next mark reads which store it is.
                told.mark_changed();
            }
            () = moved(&mut self.events, &mut self.last, stop) => {}
        }
    }
}

/// Returns once the store that `events` follows holds a newer event than `last`; never
/// where it follows none, or where the store shut, whose next opening is news of its
/// own.
async fn moved(
    events: &mut Option<Watch<DbQueryDef<i64>>>,
    last: &mut Option<i64>,
    stop: &CancellationToken,
) {
    if let Some(watch) = events {
        loop {
            match watch.changed(stop).await {
                Ok(()) => {}
                Err(Ended::Shut | Ended::Stopped) => break,
            }
            // It wakes each minute too.
            let newest = Some(watch.seen());
            if newest != *last {
                *last = newest;
                return;
            }
        }
    }
    std::future::pending().await
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::{Path, PathBuf};

    use serde_json::json;
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
    use tokio::net::UnixStream;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::run::{Run, Why};
    use weir_resident::serve::{About, Serving};
    use weir_resident::store::DriveId;

    use super::super::drive::tests::Kept;
    use super::super::log::Log;
    use super::*;
    use crate::commands::support::{self, approved, id, no_bolt};
    use crate::drive::local;
    use crate::store::drive_store::{Clock, Reading};
    use crate::store::held::{Copied, Dump, Table};
    use crate::store::led::{self, Made};
    use crate::store::open::tests::{accounts, attach, build, BUILT, ROLLWAYS};
    use crate::store::{open, DriveStore};

    /// How long a test waits for a line that is on its way.
    const STEP: Duration = Duration::from_secs(20);

    /// The id of the store of the drive `local`.
    const ID: &str = "rollway_local";

    /// A resident's socket in the folder of a kit, and what it leads.
    pub(crate) struct Served {
        pub(crate) socket: PathBuf,
        pub(crate) leads: Leads,
        serving: Serving,
        /// A short path, which a socket needs.
        _folder: tempfile::TempDir,
    }

    impl Served {
        /// A resident of the build that the tests' stores have, which leads nothing
        /// yet. The two ends meet on a socket, so the test's clock runs from here on.
        pub(crate) async fn of(kit: &Kit) -> Served {
            Served::by(kit, BUILT, led::PROTOCOL).await
        }

        /// The same, whose hello names another build or another protocol.
        pub(crate) async fn by(kit: &Kit, build: (&str, &str), protocol: u32) -> Served {
            Served::with(kit, build, protocol, "1.0.0", Own::none()).await
        }

        /// The same, of the version `version`, which ends as `own` says.
        async fn with(
            kit: &Kit,
            (revision, built_by): (&str, &str),
            protocol: u32,
            version: &str,
            own: Own,
        ) -> Served {
            tokio::time::resume();
            let folder = tempfile::tempdir().unwrap();
            let leads = Leads::default();
            let about = About {
                version: version.to_owned(),
                revision: revision.to_owned(),
                build: built_by.to_owned(),
                protocol,
            };
            let asked = Asked {
                leads: leads.clone(),
                own,
            };
            let serving = Serving::new(about, kit.tasks()).asks(asked);
            let socket = led::socket(folder.path());
            serving.listen(&socket).await.unwrap();
            Served {
                socket,
                leads,
                serving,
                _folder: folder,
            }
        }

        /// Leads the store of `drive`, which `stores` gives.
        pub(crate) async fn leads(
            &self,
            kit: &Kit,
            drive: &DriveId,
            stores: super::super::drive::Stores,
        ) -> Arc<Lead> {
            let clock = kit.clock();
            let clock: Clock = Arc::new(move || clock.now());
            let log = Log::new(Box::new(Kept::default()), clock);
            let (serving, tasks) = (self.serving.clone(), kit.tasks().clone());
            let lead = Lead::new(drive.clone(), stores, serving, tasks, Arc::new(log));
            let lead = Arc::new(lead);
            self.leads.add(&lead);
            lead.keeps().await;
            lead
        }
    }

    /// Each drive's store in the kit's folders, attached by the kit's accounts.
    pub(crate) fn stores(kit: &Kit) -> super::super::drive::Stores {
        let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
        Arc::new(move |drive, _| {
            let accounts = accounts(&state.join("accounts"));
            let folders = (Some(data.clone()), Some(state.clone()));
            let given = crate::ledger::given::Given::members();
            DriveStore::new(folders.0, folders.1, drive.clone(), Some(accounts), build())
                .by_ledger(Arc::new(given))
        })
    }

    /// A caller at its end of a connection.
    pub(crate) struct Talk(BufReader<UnixStream>);

    impl Talk {
        /// A caller that heard the resident's hello.
        pub(crate) async fn to(socket: &Path) -> Talk {
            let mut talk = Talk(BufReader::new(UnixStream::connect(socket).await.unwrap()));
            let hello = talk.ask(json!({"hello": "a-test/1.0.0"})).await;
            assert_eq!(hello["hello"]["protocol"], json!(led::PROTOCOL));
            talk
        }

        pub(crate) async fn say(&mut self, line: Value) {
            let line = format!("{line}\n");
            self.0.get_mut().write_all(line.as_bytes()).await.unwrap();
        }

        /// The next line; the end of the connection is null.
        pub(crate) async fn hear(&mut self) -> Value {
            let mut line = String::new();
            let heard = tokio::time::timeout(STEP, self.0.read_line(&mut line)).await;
            heard.expect("a line comes in time").unwrap();
            serde_json::from_str(&line).unwrap_or_default()
        }

        pub(crate) async fn ask(&mut self, ask: Value) -> Value {
            self.say(ask).await;
            self.hear().await
        }
    }

    /// The unit `name` proposed on `drive` by a command, which makes its store.
    async fn has_work(kit: &Kit, drive: &DriveId) {
        let store = stores(kit)(drive, &Default::default());
        let host = support::host_of(store, "");
        approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
    }

    /// The event of a proposal numbered `n`, as a caller commits it.
    fn a_proposal(n: u8) -> Value {
        let unit = no_bolt(&id(0xd0 + n), &format!("later-{n}"));
        json!({"name": "v1.ProposalMade", "args": support::proposal_made(&id(0xb0 + n), &[], &[unit])})
    }

    fn commit(events: &[Value], last: u64) -> Value {
        json!({"op": "commit", "store": ID, "events": events, "last": last})
    }

    fn code(line: &Value) -> &str {
        line["refused"]["code"]
            .as_str()
            .unwrap_or_else(|| panic!("no refusal: {line}"))
    }

    /// The ask for a read by the ledger that a test gives both ends.
    fn read(store: &str, within: Duration) -> Value {
        let ledger = Handed::Account(String::new());
        let store = store.to_owned();
        Ask::Read {
            store,
            ledger,
            within,
        }
        .line()
    }

    /// The head and the copy that the lines of a read give, whose first is `line`.
    async fn copied(talk: &mut Talk, line: Value) -> (Head, Copied) {
        let head = match serde_json::from_value(line).unwrap() {
            Line::Head(head) => head,
            line => panic!("{line:?}"),
        };
        let mut tables: Vec<Table> = Vec::new();
        loop {
            match serde_json::from_value(talk.hear().await).unwrap() {
                Line::Table(Made {
                    name,
                    made,
                    columns,
                }) => tables.push(Table {
                    name,
                    made,
                    columns,
                    rows: Vec::new(),
                }),
                Line::Row(row) => tables.last_mut().unwrap().rows.push(row),
                Line::Read {} => break,
                line => panic!("{line:?}"),
            }
        }
        let dump = Dump {
            last: head.last,
            tables,
        };
        let copy = Copied::of(ID, &head.client, head.waiting, &dump).unwrap();
        (head, copy)
    }

    /// The three calls of weir on a drive's store: a subscriber gets the act that
    /// another caller commits, with the number that the commit's answer gives, and the
    /// events after the number before it are that act alone. A commit whose second
    /// event does not fit writes neither, and one that names an event that another
    /// write has followed writes nothing.
    #[test]
    fn the_three_calls() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit, &local()).await;
            let served = Served::of(&kit).await;
            let lead = served.leads(&kit, &local(), stores(&kit)).await;
            let mut follower = Talk::to(&served.socket).await;
            let mut writer = Talk::to(&served.socket).await;
            let at = follower.ask(json!({"op": "subscribe", "store": ID})).await;
            let last = at["at"]["last"].as_u64().unwrap();

            let committed = writer.ask(commit(&[a_proposal(1)], last)).await;
            assert_eq!(committed["committed"], json!([last + 1]), "{committed}");
            let event = follower.hear().await;
            assert_eq!(event["event"]["number"], json!(last + 1), "{event}");
            assert_eq!(event["event"]["args"], a_proposal(1)["args"]);
            let after = writer
                .ask(json!({"op": "after", "store": ID, "after": last}))
                .await;
            assert_eq!(after["event"]["number"], json!(last + 1), "{after}");
            assert_eq!(writer.hear().await["at"]["last"], json!(last + 1));

            let unfit = json!({"name": "v1.ProposalMade", "args": {"proposal": 7}});
            let refused = writer.ask(commit(&[a_proposal(2), unfit], last + 1)).await;
            assert_eq!(code(&refused), "unfit");
            assert_eq!(refused["refused"]["at"], json!(2), "{refused}");
            let refused = writer.ask(commit(&[a_proposal(3)], last)).await;
            assert_eq!(code(&refused), "moved");
            let after = json!({"op": "after", "store": ID, "after": last + 1});
            assert_eq!(writer.ask(after).await["at"]["last"], json!(last + 1));
            lead.ends().await;
        });
    }

    /// A read gives the store as the open store reads, with where it stands. `settle`
    /// says at once that nothing waits, `news` says one line at first and one at each
    /// act and each word from elsewhere, and goes on across an opening. A store that
    /// the resident does not hold is `unserved`, and a line that is no ask `unread`.
    #[test]
    fn each_ask_of_rollways_own() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit, &local()).await;
            let served = Served::of(&kit).await;
            let lead = served.leads(&kit, &local(), stores(&kit)).await;
            let mut caller = Talk::to(&served.socket).await;
            let line = caller.ask(read(ID, Duration::ZERO)).await;
            let (head, copy) = copied(&mut caller, line).await;
            let of = stores(&kit)(&local(), &Default::default());
            let ledger = of.ledger().await;
            assert_eq!((head.waiting, &head.source), (0, &Source::Own));
            assert_eq!(head.ledger, ledger.named());
            let drive = local();
            let reading = Reading::of(&copy, &drive, None, &ledger);
            let of_copy = (reading.standing().unwrap(), reading.count().unwrap());
            let open = lead.reads(|open| Ok((open.standing()?, open.count()?)));
            let open = open.await.unwrap().unwrap();
            assert_eq!(format!("{of_copy:?}"), format!("{open:?}"));
            assert_eq!(open.1, head.last);

            let settle = json!({"ask": "settle", "store": ID, "within_ms": 60_000});
            assert_eq!(caller.ask(settle).await, json!({"settled": {"waiting": 0}}));

            let mut hears = Talk::to(&served.socket).await;
            let news = json!({"news": {}});
            assert_eq!(hears.ask(json!({"ask": "news", "store": ID})).await, news);
            for _ in 0..2 {
                let last = lead
                    .reads(|reading| reading.count())
                    .await
                    .unwrap()
                    .unwrap();
                let act = a_proposal(u8::try_from(last).unwrap());
                let committed = caller.ask(commit(&[act], last)).await;
                assert_eq!(committed["committed"], json!([last + 1]));
                assert_eq!(hears.hear().await, news);
                lead.tells();
                assert_eq!(hears.hear().await, news);
                // The next act is heard from the store as it is opened again.
                assert!(lead.lends().await);
                lead.takes_back().await;
                assert_eq!(hears.hear().await, news);
            }

            for ask in [
                read("rollway_d1", Duration::ZERO),
                json!({"ask": "settle", "store": "rollway_d1", "within_ms": 0}),
                json!({"ask": "news", "store": "rollway_d1"}),
                json!({"ask": "lend", "store": "rollway_d1"}),
            ] {
                assert_eq!(code(&caller.ask(ask).await), "unserved");
            }
            assert_eq!(code(&caller.ask(json!({"ask": "none"})).await), "unread");
            served.leads.remove(&lead);
            assert_eq!(
                code(&caller.ask(read(ID, Duration::ZERO)).await),
                "unserved"
            );
            lead.ends().await;
            assert_eq!(code(&hears.hear().await), "unserved");
        });
    }

    /// Opens the store of the drive `local` as another process does, trying again
    /// until the resident let it go.
    async fn opened_beside(kit: &Kit) -> weir_resident::store::OpenStore {
        let folders = open::tests::folders(kit);
        let ledger = Arc::new(crate::ledger::given::Given::members());
        let stop = kit.tasks().token().child_token();
        let tracker = kit.tasks().tracker();
        let drive = local();
        let opened = open::open(&folders, build(), &drive, ledger, None, tracker, stop);
        opened.await.unwrap()
    }

    /// Returns once the lead holds its store.
    pub(crate) async fn is_back(lead: &Lead) {
        let back = async {
            while lead.store().await.is_none() {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        };
        tokio::time::timeout(STEP, back)
            .await
            .expect("the store comes back");
    }

    /// A store that is lent is another process's to open, and the resident answers
    /// for it as `unserved`. It comes back where the caller dies, and after two
    /// minutes where the caller stays.
    #[test]
    fn a_store_that_is_lent() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit, &local()).await;
            let served = Served::of(&kit).await;
            let lead = served.leads(&kit, &local(), stores(&kit)).await;
            let lend = json!({"ask": "lend", "store": ID});
            let mut borrows = Talk::to(&served.socket).await;
            assert_eq!(borrows.ask(lend.clone()).await, json!({"lent": {}}));
            let store = opened_beside(&kit).await;
            let mut other = Talk::to(&served.socket).await;
            assert_eq!(code(&other.ask(read(ID, Duration::ZERO)).await), "unserved");
            assert_eq!(code(&other.ask(lend.clone()).await), "unserved");
            store.shut().await.unwrap();
            // As the end of its process closes it.
            drop(borrows);
            is_back(&lead).await;

            assert_eq!(other.ask(lend).await, json!({"lent": {}}));
            assert!(lead.store().await.is_none());
            tokio::time::pause();
            tokio::time::advance(LENT_FOR).await;
            tokio::time::resume();
            is_back(&lead).await;
            lead.ends().await;
        });
    }

    /// While a read waits for a cloud that does not answer, another caller is
    /// answered, for the same store and for another. The read then says that the copy
    /// is behind, with why.
    #[test]
    fn a_read_that_waits_for_the_cloud() {
        kit::run(Setup::default(), |kit| async move {
            let d1 = DriveId::new("d1").unwrap();
            for drive in [local(), d1.clone()] {
                has_work(&kit, &drive).await;
            }
            attach(&kit.state().join("accounts"), "a", &[("d1", ROLLWAYS)]);
            let served = Served::of(&kit).await;
            let own = served.leads(&kit, &local(), stores(&kit)).await;
            let synced = served.leads(&kit, &d1, stores(&kit)).await;
            let mut waits = Talk::to(&served.socket).await;
            waits.say(read("rollway_d1", Duration::from_secs(3))).await;
            let mut other = Talk::to(&served.socket).await;
            for store in [ID, "rollway_d1"] {
                let line = other.ask(read(store, Duration::ZERO)).await;
                let (head, _) = copied(&mut other, line).await;
                assert_eq!(head.source == Source::Own, store == ID);
            }
            let is_heard = tokio::select! {
                biased;
                _ = waits.0.fill_buf() => true,
                () = std::future::ready(()) => false,
            };
            assert!(!is_heard, "the read waits still");
            let line = waits.hear().await;
            let (head, _) = copied(&mut waits, line).await;
            assert!(matches!(head.source, Source::Behind(_)), "{head:?}");
            assert!(head.waiting > 0);
            own.ends().await;
            synced.ends().await;
        });
    }

    /// A resident of `version`, which a service keeps where it is `managed`, with a run
    /// in the state folder of the kit, and its log.
    async fn running(kit: &Kit, version: &str, managed: bool) -> (Served, Own, Kept) {
        let kept = Kept::default();
        let clock = weir_resident::tasks::Clock::system();
        let log = Box::new(kept.clone());
        let run = Run::start(kit.state(), NAME, version, clock, log).unwrap();
        let own = Own::of(run, managed);
        let served = Served::with(kit, BUILT, led::PROTOCOL, version, own.clone()).await;
        (served, own, kept)
    }

    fn give_way(version: &str, managed: bool) -> Value {
        json!({"ask": "give_way", "version": version, "managed": managed})
    }

    /// Has the resident of `served` give way to an asker of `version`, and gives the
    /// line that it ends with.
    async fn gives_way(
        (served, own, kept): (Served, Own, Kept),
        version: &str,
        managed: bool,
    ) -> String {
        let mut talk = Talk::to(&served.socket).await;
        let answer = talk.ask(give_way(version, managed)).await;
        assert_eq!(answer, json!({"gives_way": {"managed": own.managed}}));
        assert_eq!(talk.hear().await, Value::Null, "the connection ends");
        let why = own.ending.comes().await;
        own.takes().unwrap().end(why).unwrap();
        kept.lines().pop().unwrap()
    }

    /// A command of a newer version has the resident end, which says whether a service
    /// keeps it, and the resident's line names that version.
    #[test]
    fn give_way_to_a_newer_command() {
        for managed in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let of = running(&kit, "0.8.0", managed).await;
                assert_eq!(
                    gives_way(of, "0.9.0", false).await,
                    "ends: 0.9.0 takes over"
                );
            });
        }
    }

    /// Clients that are older, of the same version and of none are refused, and so are
    /// starts of a service of an older version and of none. The resident runs on.
    #[test]
    fn give_way_to_no_other() {
        kit::run(Setup::default(), |kit| async move {
            let (served, own, kept) = running(&kit, "0.8.0", false).await;
            let mut talk = Talk::to(&served.socket).await;
            let asks = [
                (
                    "0.7.0",
                    false,
                    "0.7.0 is refused: it is not newer than 0.8.0",
                ),
                (
                    "0.8.0",
                    false,
                    "0.8.0 is refused: it is not newer than 0.8.0",
                ),
                ("", false, "a client that gives no version"),
                ("0.7.0", true, "is refused: it is older than 0.8.0"),
                ("", true, "a client that gives no version"),
            ];
            for (version, managed, words) in asks {
                let refused = talk.ask(give_way(version, managed)).await;
                assert_eq!(code(&refused), "unserved", "{refused}");
                let why = refused["refused"]["why"].as_str().unwrap();
                assert!(why.contains(words), "{why}");
            }
            assert!(own.ending.begins().is_some(), "it runs on");
            assert_eq!(kept.lines(), Vec::<String>::new());
        });
    }

    /// Any version takes over from a resident of none, and no version does not.
    #[test]
    fn give_way_of_a_resident_of_no_version() {
        kit::run(Setup::default(), |kit| async move {
            let of = running(&kit, "", false).await;
            let mut talk = Talk::to(&of.0.socket).await;
            assert_eq!(code(&talk.ask(give_way("", false)).await), "unserved");
            assert_eq!(
                gives_way(of, "0.1.0", false).await,
                "ends: 0.1.0 takes over"
            );
        });
    }

    /// The start of a service has a command's resident of its own version end, and the
    /// line names it and its process.
    #[test]
    fn give_way_to_a_service() {
        kit::run(Setup::default(), |kit| async move {
            let of = running(&kit, "0.8.0", false).await;
            let id = std::process::id();
            assert_eq!(
                gives_way(of, "0.8.0", true).await,
                format!("ends: asked to end by 0.8.0, pid {id}")
            );
        });
    }

    /// A resident that a service keeps ends for no other start of a service, also of a
    /// newer version, and then still for a newer command.
    #[test]
    fn give_way_of_a_services_resident() {
        kit::run(Setup::default(), |kit| async move {
            let of = running(&kit, "0.8.0", true).await;
            let mut talk = Talk::to(&of.0.socket).await;
            for version in ["0.8.0", "0.9.0"] {
                let refused = talk.ask(give_way(version, true)).await;
                assert_eq!(code(&refused), "unserved", "{refused}");
                let why = refused["refused"]["why"].as_str().unwrap();
                assert!(why.contains("a service keeps this rollway host"), "{why}");
            }
            assert_eq!(
                gives_way(of, "0.9.0", false).await,
                "ends: 0.9.0 takes over"
            );
        });
    }

    /// An ask that comes once the resident ends for a reason gets no answer but the end
    /// of its connection, and that reason stays.
    #[test]
    fn give_way_once_the_end_was_set() {
        kit::run(Setup::default(), |kit| async move {
            let (served, own, _) = running(&kit, "0.8.0", false).await;
            let mut asks = Talk::to(&served.socket).await;
            let mut reads = Talk::to(&served.socket).await;
            own.ending.set(Why::Signal(15));
            assert_eq!(asks.ask(give_way("0.9.0", false)).await, Value::Null);
            assert_eq!(reads.ask(read(ID, Duration::ZERO)).await, Value::Null);
            assert_eq!(own.ending.comes().await, Why::Signal(15));
        });
    }

    /// Where the socket's path holds a file, the resident does not start, names the
    /// path and has opened no store, and the file is as it was.
    #[test]
    fn a_path_that_holds_a_file() {
        kit::run(Setup::default(), |kit| async move {
            let state = tempfile::tempdir().unwrap();
            let socket = led::socket(state.path());
            std::fs::write(&socket, "a file").unwrap();
            let host = super::super::Host {
                state: state.path().to_path_buf(),
                configuration: state.path().join("config"),
                stores: Arc::new(|_, _| panic!("no store is asked for")),
                new_work: Arc::new(|_| panic!("no look is made")),
                program: PathBuf::from("rollway"),
                version: None,
                managed: false,
                flume: Arc::new(|| panic!("flume is not asked for")),
                build: crate::version::Build {
                    tree: BUILT.0,
                    built_by: BUILT.1,
                },
            };
            let log = Box::new(Kept::default());
            let hosting = host.hosting(kit.tasks(), Own::none(), log).await;
            let refused = hosting.err().unwrap();
            assert!(refused.contains(socket.to_str().unwrap()), "{refused}");
            assert_eq!(std::fs::read_to_string(&socket).unwrap(), "a file");
        });
    }
}
