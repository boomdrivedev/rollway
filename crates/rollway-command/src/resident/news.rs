//! What flume tells the resident: one subscription to flume's own resident, on its
//! socket, and at each change that it tells the launches and ends that flume's store
//! of each drive with no cloud gained. A drive with a new one is looked at, and the runs
//! that wait on each such drive hear of every change
//! (news-from-outside-wakes-a-tool-and-decides-nothing). What it reads moves no
//! position that counts: that one moves with a run's event alone
//! (a-reader-keeps-its-own-position).
//!
//! It is one task beside those of the drives, and none of them waits for it. Each line
//! has a bound, but for the subscription's, which can be silent for as long as nothing
//! happens (no-wait-on-another-tool-holds-a-resident-past-its-bounds).

use std::collections::BTreeMap;
use std::future::pending;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::UnixStream;
use tokio::time::{sleep, sleep_until, timeout, Instant};
use tokio_util::sync::CancellationToken;
use weir_bounded::span;

use super::drive::{of_drive, Hosting, EVERY};
use super::lead::Record;

/// How long flume's resident has for each line, as flume's own clients give it.
const ANSWERS_WITHIN: Duration = Duration::from_secs(60);

/// For how long the documents that come are gathered into one round of asks.
const GATHERS_FOR: Duration = Duration::from_secs(1);

/// The most that is kept of a line of the subscription, of which only a refusal is
/// read.
const KEEPS: usize = 4096;

/// What fails, in the log.
const WHAT: &str = "the news of flume host";

/// Gives flume's socket, or why there is none. flume's state folder can be made after
/// the resident starts, so each try asks anew.
pub type Socket = Arc<dyn Fn() -> Result<PathBuf, String> + Send + Sync>;

/// Why an ask got no answer.
enum Failed {
    /// Nothing answers on the connection, as it should have.
    Connection(String),
    /// flume's resident refused the ask, with its words.
    Refused(String),
}

/// A connection to flume's resident.
struct Connection {
    stream: BufReader<UnixStream>,
    /// What came of the line that has not ended.
    line: Vec<u8>,
}

impl Connection {
    /// Connects to `socket`, greets as Rollway of `version`, and sends `ask`.
    async fn asks(socket: &Path, version: &str, ask: &Value) -> Result<Connection, Failed> {
        let lost =
            |error: std::io::Error| Failed::Connection(format!("{}: {error}", socket.display()));
        let connects = async {
            let mut stream = UnixStream::connect(socket).await?;
            let hello = json!({"hello": format!("rollway/{version}")});
            stream
                .write_all(format!("{hello}\n{ask}\n").as_bytes())
                .await?;
            Ok(stream)
        };
        let stream = timeout(ANSWERS_WITHIN, connects)
            .await
            .map_err(|_| silent())?
            .map_err(lost)?;
        let mut connection = Connection {
            stream: BufReader::new(stream),
            line: Vec::new(),
        };
        connection.answers(usize::MAX).await?;
        Ok(connection)
    }

    /// The next line, of which it keeps `most` bytes. A wait for it that is given up
    /// loses nothing of it.
    async fn line(&mut self, most: usize) -> Result<Value, Failed> {
        loop {
            let read = self.stream.fill_buf().await;
            let read = read.map_err(|error| Failed::Connection(error.to_string()))?;
            if read.is_empty() {
                return Err(Failed::Connection("it closed the connection".to_owned()));
            }
            let end = read.iter().position(|byte| *byte == b'\n');
            let part = &read[..end.unwrap_or(read.len())];
            let left = most.saturating_sub(self.line.len());
            self.line.extend_from_slice(&part[..part.len().min(left)]);
            let used = part.len() + usize::from(end.is_some());
            self.stream.consume(used);
            if end.is_some() {
                break;
            }
        }
        let line = std::mem::take(&mut self.line);
        // One that was cut, or that does not read, says nothing but that it came.
        let line: Value = serde_json::from_slice(&line).unwrap_or_default();
        match line["error"].as_str() {
            Some(words) => Err(Failed::Refused(words.to_owned())),
            None => Ok(line),
        }
    }

    /// The next line, which has [`ANSWERS_WITHIN`].
    async fn answers(&mut self, most: usize) -> Result<Value, Failed> {
        let line = timeout(ANSWERS_WITHIN, self.line(most)).await;
        line.unwrap_or_else(|_| Err(silent()))
    }
}

fn silent() -> Failed {
    Failed::Connection(format!("it gave no answer within {}", span(ANSWERS_WITHIN)))
}

/// What the task of the news holds from one connection to the next.
struct News<'a> {
    hosting: &'a Hosting,
    /// The greatest number of flume's store that it read, by the id of the drive.
    read_to: BTreeMap<String, i64>,
}

impl Hosting {
    /// Hears flume's news until `quit`. Where flume's resident does not answer, the log
    /// says so once, and the task tries again each minute.
    pub async fn hears_flume(self, quit: CancellationToken) {
        let mut news = News {
            hosting: &self,
            read_to: BTreeMap::new(),
        };
        let hears = async {
            loop {
                let why = news.hears().await;
                self.log.fails(WHAT, &[why]);
                sleep(EVERY).await;
            }
        };
        tokio::select! {
            biased;
            () = quit.cancelled() => {}
            () = hears => {}
        }
    }
}

impl News<'_> {
    /// Subscribes, and asks for what is new at once and at each document, until the
    /// connection or an ask fails, whose reason it gives.
    async fn hears(&mut self) -> String {
        match self.subscribed().await {
            Failed::Connection(why) | Failed::Refused(why) => why,
        }
    }

    async fn subscribed(&mut self) -> Failed {
        let socket = match (self.hosting.flume)() {
            Ok(socket) => socket,
            Err(why) => return Failed::Connection(why),
        };
        let ask = json!({"ask": "subscribe", "line": true});
        let version = &self.hosting.version;
        let mut documents = match Connection::asks(&socket, version, &ask).await {
            Ok(documents) => documents,
            Err(failed) => return failed,
        };
        // It tells how things stand at once, and each change from there on.
        if let Err(failed) = documents.answers(KEEPS).await {
            return failed;
        }
        let mut is_whole = match self.round(&socket, true).await {
            Ok(is_whole) => is_whole,
            Err(failed) => return failed,
        };
        let mut gathers_until = None;
        let mut again = Instant::now() + EVERY;
        loop {
            let due = async {
                match gathers_until {
                    Some(until) => sleep_until(until).await,
                    // A drive that was not asked for has its turn at the minute.
                    None if !is_whole => sleep_until(again).await,
                    None => pending().await,
                }
            };
            tokio::select! {
                biased;
                () = due => {
                    is_whole = match self.round(&socket, gathers_until.is_some()).await {
                        Ok(is_whole) => is_whole,
                        Err(failed) => return failed,
                    };
                    gathers_until = None;
                    again = Instant::now() + EVERY;
                }
                document = documents.line(KEEPS) => match document {
                    Ok(_) => {
                        gathers_until.get_or_insert_with(|| Instant::now() + GATHERS_FOR);
                    }
                    Err(failed) => return failed,
                },
            }
        }
    }

    /// Asks for the new launches and ends of each drive with no cloud, and has each
    /// drive looked at that has one. Where a document brought the round, the runs of
    /// the others hear of it too. Gives whether each drive was answered for.
    async fn round(&mut self, socket: &Path, by_document: bool) -> Result<bool, Failed> {
        let mut is_whole = true;
        for lead in self.hosting.leads.each() {
            let drive = lead.drive.as_str();
            let after = match self.read_to.get(drive) {
                Some(after) => Some(*after),
                None => lead.position().await,
            };
            let Some(after) = after else {
                // Its store is not here, or not open now.
                is_whole = false;
                continue;
            };
            if !lead.is_the_computers().await {
                continue;
            }
            let ask = json!({"ask": "launches", "drive": drive, "after": after});
            let asked = Connection::asks(socket, &self.hosting.version, &ask).await;
            let answer = match asked {
                Ok(mut asked) => asked.answers(usize::MAX).await,
                Err(failed) => Err(failed),
            };
            let (records, refused) = match answer {
                Ok(answer) => (records_of(&answer, after), Vec::new()),
                Err(Failed::Refused(why)) => (Vec::new(), vec![why]),
                Err(failed) => return Err(failed),
            };
            is_whole &= refused.is_empty();
            let what = format!("{}: its launches from flume host", of_drive(&lead.drive));
            self.hosting.log.fails(&what, &refused);
            let last = records.iter().map(|(number, _)| *number).max();
            self.read_to.insert(drive.to_owned(), last.unwrap_or(after));
            if !records.is_empty() {
                lead.hears_of(records);
            } else if by_document {
                lead.tells_runs();
            }
        }
        self.hosting.log.fails(WHAT, &[]);
        Ok(is_whole)
    }
}

/// The number of each record of `answer` past `after`, with the id of its launch.
/// Nothing else of a record is read.
fn records_of(answer: &Value, after: i64) -> Vec<Record> {
    let records = answer["launches"].as_array().into_iter().flatten();
    let records = records.filter_map(|record| {
        let launch = record["args"]["launch_id"].as_str();
        Some((record["number"].as_i64()?, launch.map(str::to_owned)))
    });
    records.filter(|(number, _)| *number > after).collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Mutex;

    use tokio::net::UnixListener;
    use tokio::sync::watch;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::store::DriveId;

    use super::super::asks::tests::Talk;
    use super::super::asks::Heard;
    use super::super::drive::tests::{hosting, of_status, Kept, Runs, FAILED};
    use super::super::lead::Lead;
    use super::*;
    use crate::commands::follow::world::World;
    use crate::commands::support::{self, id, no_bolt};
    use crate::drive::local;
    use crate::flume::host_socket;
    use crate::store::led;

    /// How a made-up flume takes each ask.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Mood {
        Answers,
        Refuses,
        Closes,
        Silent,
    }

    /// A resident of flume's that a test makes up, which holds the launches and ends of
    /// each drive by their numbers.
    #[derive(Clone)]
    pub(crate) struct Flume {
        folder: Arc<tempfile::TempDir>,
        records: Arc<Mutex<BTreeMap<String, Vec<Value>>>>,
        /// Each ask for launches that it was asked, by its drive and the number.
        asked: Arc<Mutex<Vec<(String, i64)>>>,
        /// How it takes an ask, and how many documents it told. Its subscriptions end
        /// as it closes or says nothing.
        stands: Arc<watch::Sender<(Mood, u32)>>,
    }

    impl Flume {
        pub(crate) fn of(kit: &Kit) -> Flume {
            let folder = tempfile::tempdir().unwrap();
            let listener = UnixListener::bind(folder.path().join("flume.sock")).unwrap();
            let flume = Flume {
                folder: Arc::new(folder),
                records: Arc::default(),
                asked: Arc::default(),
                stands: Arc::new(watch::Sender::new((Mood::Answers, 0))),
            };
            let serves = flume.clone();
            kit.tasks().spawn(|stop| async move {
                let all = async {
                    loop {
                        let (caller, _) = listener.accept().await.unwrap();
                        let serves = serves.clone();
                        tokio::spawn(async move { serves.answers(caller).await });
                    }
                };
                tokio::select! {
                    () = stop.cancelled() => {}
                    () = all => {}
                }
            });
            flume
        }

        pub(crate) fn socket(&self) -> Socket {
            let socket = self.folder.path().join("flume.sock");
            Arc::new(move || Ok(socket.clone()))
        }

        pub(crate) fn is(&self, mood: Mood) {
            self.stands.send_modify(|stands| stands.0 = mood);
        }

        /// Tells a document.
        pub(crate) fn tells(&self) {
            self.stands.send_modify(|stands| stands.1 += 1);
        }

        /// Whether a caller waits on it now.
        pub(crate) fn is_called(&self) -> bool {
            self.stands.receiver_count() > 0
        }

        /// Its store of `drive` takes an end of `launch`, which gets `number`.
        pub(crate) fn ends(&self, drive: &str, number: i64, launch: Option<&str>) {
            let end =
                json!({"number": number, "name": "v10.PlaceEnded", "args": {"launch_id": launch}});
            let mut records = self.records.lock().unwrap();
            records.entry(drive.to_owned()).or_default().push(end);
        }

        /// The asks for launches since the last call of this.
        fn asked(&self) -> Vec<(String, i64)> {
            std::mem::take(&mut *self.asked.lock().unwrap())
        }

        async fn answers(&self, caller: UnixStream) -> Option<()> {
            let mut stands = self.stands.subscribe();
            let (mood, _) = *stands.borrow_and_update();
            let mut lines = BufReader::new(caller);
            if mood == Mood::Closes {
                return None;
            }
            let greets = async |lines: &mut BufReader<UnixStream>| {
                let mut line = String::new();
                lines.read_line(&mut line).await.ok()?;
                serde_json::from_str::<Value>(&line).ok()
            };
            let hello = greets(&mut lines).await?;
            assert_eq!(hello, json!({"hello": "rollway/1.0.0"}));
            if mood == Mood::Silent {
                let _ = stands.wait_for(|(mood, _)| *mood != Mood::Silent).await;
                return None;
            }
            let says = async |lines: &mut BufReader<UnixStream>, line: Value| {
                let line = format!("{line}\n");
                lines.get_mut().write_all(line.as_bytes()).await.ok()
            };
            says(&mut lines, json!({"version": "1.0.0", "protocol": 5})).await?;
            let ask = greets(&mut lines).await?;
            if ask["ask"] == "launches" {
                let (drive, after) = (ask["drive"].as_str()?, ask["after"].as_i64()?);
                let asked = (drive.to_owned(), after);
                self.asked.lock().unwrap().push(asked);
                if mood == Mood::Refuses {
                    return says(&mut lines, json!({"error": "no such drive"})).await;
                }
                let records = self.records.lock().unwrap().get(drive).cloned();
                let mut records = records.unwrap_or_default();
                records.retain(|record| record["number"].as_i64() > Some(after));
                return says(&mut lines, json!({ "launches": records })).await;
            }
            assert_eq!(ask, json!({"ask": "subscribe", "line": true}));
            // Longer than what is kept of a line.
            let document = json!({"document": "a place. ".repeat(KEEPS)});
            let is_broken = |mood| matches!(mood, Mood::Closes | Mood::Silent);
            loop {
                says(&mut lines, document.clone()).await?;
                let before = stands.borrow_and_update().1;
                let next = stands.wait_for(|(is, told)| is_broken(*is) || *told != before);
                if is_broken(next.await.ok()?.0) {
                    return None;
                }
            }
        }
    }

    async fn seconds(seconds: u64) {
        sleep(Duration::from_secs(seconds)).await;
    }

    /// The computer's drives `local` and `d1`, whose stores a resident holds, with what
    /// tells of a look at each, and the task that hears `flume`.
    struct Two {
        local: Arc<Lead>,
        d1: Arc<Lead>,
        kept: Kept,
        /// The resident's own socket.
        socket: PathBuf,
        quit: CancellationToken,
        hears: tokio::task::JoinHandle<()>,
    }

    fn d1() -> DriveId {
        DriveId::new("d1").unwrap()
    }

    /// Runs that end at once with their unit left.
    fn failing(kit: &Kit) -> Runs {
        let runs = Runs::of(kit, &World::default());
        runs.doing(|_, _| Ok(of_status(FAILED, "no flume")))
    }

    /// The unit `tidy` that waits for a yes on `drive`.
    async fn has_a_proposal(runs: &Runs, drive: &DriveId) {
        let host = support::host_of((runs.stores)(drive, &weir_bounded::Halt::default()), "");
        support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
    }

    async fn two(kit: &Kit, flume: &Flume) -> Two {
        let (runs, kept) = (failing(kit), Kept::default());
        for drive in [local(), d1()] {
            has_a_proposal(&runs, &drive).await;
        }
        let hosting = Hosting {
            flume: flume.socket(),
            ..hosting(kit, &runs, &kept).await
        };
        let (local, d1) = (hosting.lead(&local()), hosting.lead(&d1()));
        local.keeps().await;
        d1.keeps().await;
        let socket = led::socket(runs.socket.lock().unwrap().as_ref().unwrap().path());
        let quit = CancellationToken::new();
        let hears = kit.tasks().spawn(|_| hosting.hears_flume(quit.clone()));
        Two {
            local,
            d1,
            kept,
            socket,
            quit,
            hears,
        }
    }

    /// A run that waits on the drive of the store `id`, which heard its first line.
    async fn waits(socket: &Path, id: &str) -> Talk {
        let mut run = Talk::to(socket).await;
        let first = run.ask(json!({"ask": "news", "store": id})).await;
        assert_eq!(first, json!({"news": {}}));
        run
    }

    /// How many lines of news `run` hears in the next `within` seconds.
    async fn lines_of(run: &mut Talk, within: u64) -> usize {
        let (until, mut lines) = (Instant::now() + Duration::from_secs(within), 0);
        // Each line has less than the bound of `hear`.
        let step = Duration::from_secs(5);
        while Instant::now() < until {
            if let Ok(line) = timeout(step, run.hear()).await {
                assert_eq!(line, json!({"news": {}}));
                lines += 1;
            }
        }
        lines
    }

    impl Two {
        /// What tells of a look at each drive, from now on.
        fn looks(&self) -> [watch::Receiver<()>; 2] {
            [self.local.news(), self.d1.news()]
        }

        async fn ends(self) {
            self.quit.cancel();
            self.hears.await.unwrap();
            self.local.ends().await;
            self.d1.ends().await;
        }
    }

    fn told(looks: &mut [watch::Receiver<()>; 2]) -> [bool; 2] {
        looks.each_mut().map(|look| {
            let is_told = look.has_changed().unwrap();
            look.mark_unchanged();
            is_told
        })
    }

    /// flume's socket for a folder of its state: the key is the first ten digits of
    /// `printf %s <folder> | shasum`.
    #[test]
    fn the_name_of_flumes_socket() {
        assert_eq!(crate::flume::key(Path::new("/a/state/flume")), "96f287de99");
        let folder = tempfile::tempdir().unwrap();
        let state = folder.path().join("flume");
        let of = |home: bool, scratch: bool| {
            let (folder, state) = (folder.path().to_owned(), folder.path().join("home"));
            host_socket(move |name| match name {
                "XDG_STATE_HOME" if !home => Some(folder.clone()),
                "HOME" => Some(state.clone()),
                "FLUME_USER_SCRATCH" if scratch => Some(PathBuf::from("/a/scratch")),
                // One that is set to nothing is not set.
                _ => Some(PathBuf::new()),
            })
        };
        let none = of(false, true).unwrap_err();
        assert!(none.starts_with("flume's state folder"), "{none}");
        std::fs::create_dir(&state).unwrap();
        let name = |state: &Path| {
            let key = crate::flume::key(&state.canonicalize().unwrap());
            format!("host-{key}.sock")
        };
        let given = Path::new("/a/scratch").join(name(&state));
        assert_eq!(of(false, true).unwrap(), given);
        let user = format!("flume-{}", rustix::process::geteuid().as_raw());
        let tmp = Path::new("/tmp").canonicalize().unwrap().join(user);
        assert_eq!(of(false, false).unwrap(), tmp.join(name(&state)));
        let state = folder.path().join("home/.local/state/flume");
        std::fs::create_dir_all(&state).unwrap();
        let given = Path::new("/a/scratch").join(name(&state));
        assert_eq!(of(true, true).unwrap(), given);
    }

    /// An end has its own drive looked at and no other. Two documents that tell nothing
    /// new bring no look, and many of one second are one round of asks. Each ask goes on
    /// from the last number that was read.
    #[test]
    fn an_end_and_documents_with_nothing_new() {
        kit::run(Setup::default(), |kit| async move {
            let flume = Flume::of(&kit);
            let two = two(&kit, &flume).await;
            seconds(5).await;
            let ask = |drive: &str, after| (drive.to_owned(), after);
            assert_eq!(flume.asked(), [ask("d1", 0), ask("local", 0)]);
            let mut looks = two.looks();

            flume.ends("d1", 7, Some("lch-another"));
            flume.tells();
            seconds(2).await;
            assert_eq!(told(&mut looks), [false, true]);
            assert_eq!(flume.asked(), [ask("d1", 0), ask("local", 0)]);

            for _ in 0..2 {
                flume.tells();
                seconds(5).await;
            }
            assert_eq!(told(&mut looks), [false, false]);
            let round = [ask("d1", 7), ask("local", 0)];
            assert_eq!(flume.asked(), [round.clone(), round.clone()].concat());

            for _ in 0..20 {
                flume.tells();
                sleep(Duration::from_millis(40)).await;
            }
            seconds(5).await;
            assert_eq!(flume.asked(), round);
            // It asks for nothing at a minute with no document.
            seconds(300).await;
            assert_eq!(flume.asked(), []);
            assert_eq!(two.kept.lines(), Vec::<String>::new());
            two.ends().await;
        });
    }

    /// A document that tells no new launch or end gives one line to each run that waits,
    /// also where flume refuses the ask for them, and no look of the resident. One that
    /// tells a new one gives both. The asks of each minute, which no document brings,
    /// give no line.
    #[test]
    fn a_document_with_nothing_new_tells_the_runs_alone() {
        kit::run(Setup::default(), |kit| async move {
            let flume = Flume::of(&kit);
            let two = two(&kit, &flume).await;
            seconds(5).await;
            let mut on_local = waits(&two.socket, "rollway_local").await;
            let mut on_d1 = waits(&two.socket, "rollway_d1").await;
            let mut looks = Heard::default();
            looks.marks(&two.d1).await;
            let is_looked_at = async |looks: &mut Heard| {
                let more = looks.more(&two.quit);
                timeout(Duration::from_secs(1), more).await.is_ok()
            };

            for mood in [Mood::Answers, Mood::Refuses] {
                flume.is(mood);
                flume.tells();
                assert_eq!(lines_of(&mut on_local, 10).await, 1, "{mood:?}");
                assert_eq!(lines_of(&mut on_d1, 10).await, 1, "{mood:?}");
                assert!(!is_looked_at(&mut looks).await, "{mood:?}");
            }
            assert_eq!(lines_of(&mut on_d1, 300).await, 0);
            flume.is(Mood::Answers);
            assert_eq!(lines_of(&mut on_d1, 120).await, 0);
            assert!(!is_looked_at(&mut looks).await);

            flume.ends("d1", 7, Some("lch-another"));
            flume.tells();
            assert_eq!(lines_of(&mut on_d1, 10).await, 1);
            assert!(is_looked_at(&mut looks).await);
            two.ends().await;
        });
    }

    /// A flume that refuses the ask, one that closes the connection and one that says
    /// nothing are each named once in ten minutes. Meanwhile a yes on a drive has its
    /// run started at once. Once flume answers again, what ended while the connection
    /// was broken has its drive looked at within the bounds of a try.
    #[test]
    fn a_flume_that_does_not_answer() {
        for mood in [Mood::Refuses, Mood::Closes, Mood::Silent] {
            kit::run(Setup::default(), move |kit| async move {
                let flume = Flume::of(&kit);
                flume.is(mood);
                let two = two(&kit, &flume).await;
                seconds(600).await;
                let lines = two.kept.lines();
                let named = match mood {
                    // Once for each drive that it refused.
                    Mood::Refuses => 2,
                    _ => 1,
                };
                assert_eq!(lines.len(), named, "{mood:?}: {lines:?}");
                assert!(lines[0].contains("flume host"), "{mood:?}: {lines:?}");
                let mut looks = two.looks();
                flume.ends("local", 3, None);
                flume.is(Mood::Answers);
                seconds(125).await;
                assert_eq!(told(&mut looks), [true, false], "{mood:?}");
                assert_eq!(two.kept.lines().len(), named, "{mood:?}");
                two.ends().await;
            });
        }
    }

    /// While flume says nothing, another drive's look comes with its event.
    #[test]
    fn a_look_beside_a_silent_flume() {
        kit::run(Setup::default(), |kit| async move {
            let flume = Flume::of(&kit);
            flume.is(Mood::Silent);
            let (runs, kept) = (failing(&kit), Kept::default());
            has_a_proposal(&runs, &d1()).await;
            let hosting = Hosting {
                flume: flume.socket(),
                ..hosting(&kit, &runs, &kept).await
            };
            let quit = kit.tasks().token().child_token();
            let (_reads, unread) = watch::channel(Vec::new());
            let keeps = hosting.clone().keep(d1(), unread, quit.clone());
            let keeps = kit.tasks().spawn(|_| keeps);
            let hears = kit.tasks().spawn(|_| hosting.hears_flume(quit.clone()));
            seconds(30).await;
            assert_eq!(runs.drives(), Vec::<String>::new());
            let command = (runs.stores)(&d1(), &weir_bounded::Halt::default());
            let command = support::host_of(command, "");
            let yes = support::yes_of(&command, &id(0xa1), &support::a_key()).await;
            support::write(&command, "v1.ProposalAnswered", yes).await;
            seconds(1).await;
            assert_eq!(runs.drives(), ["d1"]);
            quit.cancel();
            keeps.await.unwrap();
            hears.await.unwrap();
        });
    }

    /// A stop ends the task at once, while flume says nothing and while it is quiet.
    #[test]
    fn a_stop_ends_the_news() {
        for mood in [Mood::Silent, Mood::Answers] {
            kit::run(Setup::default(), move |kit| async move {
                let flume = Flume::of(&kit);
                flume.is(mood);
                let two = two(&kit, &flume).await;
                seconds(5).await;
                assert!(!two.hears.is_finished());
                let stopped = Instant::now();
                two.quit.cancel();
                two.ends().await;
                assert!(stopped.elapsed() < Duration::from_secs(1), "{mood:?}");
            });
        }
    }
}
