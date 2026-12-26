//! What a person follows from the terminal: `rollway run --follow`, which
//! makes passes until nothing of the plan is left to run, and the records
//! that it and the wait of `rollway ask` say.
//!
//! [`changes`] decides each record from what flume gives of a place and
//! what was said of it before, on plain values, so that a page can take the
//! same records. The loop beside it makes the calls: it reads flume's
//! launches past the last one that it read, and the status of the places of
//! the plan that run, those alone, after 2 seconds, and up to 10 where
//! nothing changes. It keeps nothing: what it says comes from flume's store
//! and Rollway's, so one stopped at any point and started again starts no
//! unit twice.
//!
//! It makes the branch of a bolt before the bolt's first unit starts, by
//! the launch of its base place, and asks for its landing once each of its
//! units has merged or was dropped
//! (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended). It
//! writes no event for either.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

use rollway_rules::{turns, Bolt, Policy, Standing, Unit, UnitState};
use serde::Serialize;
use serde_json::json;
use weir_resident::children::Run;

use super::plan::name_in;
use super::run::{is_kind, pass, Clones, Made};
use super::{next_command, Answer, Host, Outcome, Refused, WAITING};
use crate::flume::{self, End, Fact, Launch, Launched, Place, Queued, Record, Waiting};

/// How long a look waits for the next where something changed.
const SOON: Duration = Duration::from_secs(2);

/// How long it waits at most, where nothing changes.
const LATE: Duration = Duration::from_secs(10);

/// The kind of a bolt's base place, which its repository declares.
const BOLT: &str = "bolt";

/// Where a command says its lines as it goes, and what stops its waiting.
pub struct Screen {
    /// Says one line or more, as text or as JSON.
    pub say: Box<dyn FnMut(&Answer)>,
    /// Ends once the person stops the waiting.
    pub stop: Pin<Box<dyn Future<Output = ()>>>,
}

impl Screen {
    /// Waits for `time`, and gives whether the person stopped it.
    pub(super) async fn stopped_within(&mut self, time: Duration) -> bool {
        tokio::time::timeout(time, &mut self.stop).await.is_ok()
    }
}

/// How long the look after one waits: [`SOON`] where something changed,
/// and else twice as long as the last, up to [`LATE`].
pub(super) fn next_look(last: Duration, changed: bool) -> Duration {
    if changed {
        SOON
    } else {
        (last * 2).min(LATE)
    }
}

/// What changed of a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    Started,
    /// Its place works at a stage.
    Stage,
    UnderTest,
    /// The merge queue did not land it, in its words.
    SentBack,
    Landed,
    Dropped,
    /// It waits for the person, and `command` answers it.
    Waits,
    /// flume did not start it.
    NotStarted,
    /// flume's store does not give what Rollway needs of it.
    NotRecorded,
}

/// One change of a piece, a unit or a bolt of the plan or a planning run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Change {
    pub repository: String,
    pub piece: String,
    pub change: What,
    pub stage: Option<String>,
    pub words: Option<String>,
    pub branch: Option<String>,
    pub commit: Option<String>,
    /// The command that answers it.
    pub command: Option<String>,
}

impl Change {
    fn of(repository: &str, piece: &str, change: What) -> Change {
        Change {
            repository: repository.to_owned(),
            piece: piece.to_owned(),
            change,
            stage: None,
            words: None,
            branch: None,
            commit: None,
            command: None,
        }
    }

    fn with_words(self, words: impl Into<String>) -> Change {
        Change {
            words: Some(words.into()),
            ..self
        }
    }

    /// The change as a line for a person, and as its JSON.
    pub fn answer(&self) -> Answer {
        let stage = self.stage.as_deref();
        let word = match self.change {
            What::Started => "started",
            What::Stage => stage.unwrap_or("works"),
            What::UnderTest => "checks",
            What::SentBack => "sent back",
            What::Landed => "landed",
            What::Dropped => "dropped",
            What::Waits => "waits",
            What::NotStarted => "not started",
            What::NotRecorded => "not recorded",
        };
        let mut text = format!("{word:<9} {}", self.piece);
        let branch = self.branch.as_deref().unwrap_or_default();
        match (self.change, &self.commit) {
            (What::Started, _) => text.push_str(&format!("  from {branch}")),
            (What::Landed, Some(commit)) => {
                let short = commit.get(..7).unwrap_or(commit);
                text.push_str(&format!("  {short} on {branch}"));
            }
            _ => {}
        }
        if let (What::Waits, Some(stage)) = (self.change, stage) {
            text.push_str(&format!("  at {stage}"));
        }
        if let Some(words) = &self.words {
            let words: Vec<&str> = words.split_whitespace().collect();
            text.push_str(&format!("  {}", words.join(" ")));
        }
        if let Some(command) = &self.command {
            text.push_str(&format!(": {command}"));
        }
        text.push('\n');
        Answer {
            text,
            json: json!(self),
        }
    }
}

/// A place that a person follows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub repository: String,
    /// The name that its lines give.
    pub name: String,
    /// The place as flume's commands name it.
    pub place: String,
    /// Its id in flume's store.
    pub id: Option<String>,
    /// The folder of its repository.
    pub folder: PathBuf,
}

impl Piece {
    fn change(&self, change: What) -> Change {
        Change::of(&self.repository, &self.name, change)
    }

    /// The command `flume <act> <place> <more>` in the piece's repository.
    fn flume(&self, act: &str, more: &str) -> String {
        let space = if more.is_empty() { "" } else { " " };
        let folder = quoted(&self.folder);
        format!(
            "flume {act} {}{space}{more} --repository {folder}",
            self.place
        )
    }
}

/// `path` as a shell reads it back in one word.
fn quoted(path: &Path) -> String {
    let path = path.to_string_lossy();
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._-+@%".contains(c);
    if path.chars().all(plain) {
        path.into_owned()
    } else {
        format!("'{}'", path.replace('\'', r"'\''"))
    }
}

/// What was last said of a piece, so that each change is said once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    stage: Option<(String, u32)>,
    queued: Option<(String, Queued)>,
    waits: Option<Change>,
    /// Why the piece could not be read or landed.
    failed: Option<String>,
}

/// The changes that `place`, the place of `piece` as flume gives it now,
/// makes to what was `told` of it.
pub fn changes(told: &mut Told, piece: &Piece, place: &Place) -> Vec<Change> {
    let mut said = Vec::new();
    let waits = waits(piece, place);
    if let Some((stage, change)) = works(piece, place).filter(|_| waits.is_none()) {
        if told.stage.as_ref() != Some(&stage) {
            told.stage = Some(stage);
            said.push(change);
        }
    }
    let queued = place.submission.as_ref().and_then(|given| given.queued());
    let queued = queued.map(|(id, state)| (id.to_owned(), state));
    if queued != told.queued {
        match &queued {
            Some((_, Queued::UnderTest)) => {
                said.push(piece.change(What::UnderTest).with_words("Sluice tests it"));
            }
            Some((_, Queued::Failed(words))) => {
                said.push(piece.change(What::SentBack).with_words(words));
            }
            _ => {}
        }
        told.queued = queued;
    }
    if waits != told.waits {
        said.extend(waits.clone());
        told.waits = waits;
    }
    said
}

/// The stage that `place` works at, with the number of its start, and the
/// record that says it; none where no agent and no command works.
fn works(piece: &Piece, place: &Place) -> Option<((String, u32), Change)> {
    let current = place.current.as_deref()?;
    let stage = place.stages.iter().find(|stage| stage.name == current)?;
    if !matches!(stage.state.as_str(), "starting" | "started" | "begun") {
        return None;
    }
    let program = place.agent.as_ref().map(|agent| agent.program.as_str());
    let words = match program {
        None | Some("") => return None,
        Some("claude") => "a Claude works".to_owned(),
        Some("rollway") => "Rollway works".to_owned(),
        Some(program) => format!("{program} works"),
    };
    let change = Change {
        stage: Some(stage_name(current).to_owned()),
        ..piece.change(What::Stage).with_words(words)
    };
    Some(((stage.name.clone(), stage.starts), change))
}

/// A stage's own name in its session's, `<region>.<stage>#<entry>/<session>`.
fn stage_name(session: &str) -> &str {
    let stage = session.split_once('#').map_or(session, |(stage, _)| stage);
    stage.rsplit('.').next().unwrap_or(stage)
}

/// What `place` waits for from the person, with the command that answers
/// it, or none.
pub fn waits(piece: &Piece, place: &Place) -> Option<Change> {
    if let Some(waiting) = &place.waiting_on {
        // A base place that nobody submitted waits for Rollway's own ask.
        return (waiting.why != "unsubmitted").then(|| asks(piece, waiting));
    }
    let current = place.current.as_deref()?;
    let stage = place.stages.iter().find(|stage| stage.name == current)?;
    let agent = place.agent.as_ref()?;
    let waits = stage.state == "starting" && agent.started != "yes" && agent.printed.is_some();
    // The start's own line holds the agent's whole prompt, so the command
    // reads it from flume rather than give it.
    let printed = piece.flume("status", "--json");
    waits.then(|| Change {
        stage: Some(stage_name(current).to_owned()),
        command: Some(format!(
            "sh -c \"$({printed} | jq -r '.status.places[0].agent.printed')\""
        )),
        ..piece
            .change(What::Waits)
            .with_words("no terminal of flume's opens it, so start it in one")
    })
}

/// The record of the move that `waiting` asks of the person.
fn asks(piece: &Piece, waiting: &Waiting) -> Change {
    let stage = waiting.stage.as_deref().unwrap_or_default();
    let command = match (waiting.act.as_str(), waiting.why.as_str()) {
        ("retry", _) if stage.is_empty() => piece.flume("retry", "--submission"),
        ("retry", "answer") => piece.flume(
            "retry",
            &format!("--stage {stage} --words \"<your answer>\""),
        ),
        ("retry", _) => piece.flume("retry", &format!("--stage {stage}")),
        ("done", _) => piece.flume("done", ""),
        ("decide", _) => piece.flume("answer", &format!("{stage} \"<your answer>\"")),
        // A dialog is answered in the agent's own terminal, which the
        // status names.
        _ => piece.flume("status", ""),
    };
    let words = waiting.words.clone().unwrap_or_else(|| waiting.why.clone());
    Change {
        stage: (!stage.is_empty()).then(|| stage_name(stage).to_owned()),
        command: Some(command),
        ..piece.change(What::Waits).with_words(words)
    }
}

/// The base places of the drive's bolts and the landings on their
/// branches, as flume's records give them.
#[derive(Default)]
pub(super) struct Bolts {
    /// Each place's launch with its end, in flume's order.
    places: Vec<(String, Launched, Option<End>)>,
    /// What changed of a base place since it was last taken.
    changed: Vec<Change>,
    /// Why flume did not launch a bolt's base place, by the bolt's id.
    refused: BTreeMap<String, String>,
}

/// Where a bolt's branch stands.
enum Branch<'a> {
    None,
    /// Its base place, by its id.
    Live(&'a str),
    Landed,
}

impl Bolts {
    /// Takes `records`, each once, however often it is read.
    pub(super) fn take(&mut self, records: &[Record]) {
        for record in records {
            let held = self.places.iter().position(|each| each.0 == record.place);
            match (&record.fact, held) {
                (Fact::Launch(launch), None) => {
                    if let (true, Some(repository)) =
                        (is_kind(BOLT, &launch.kind), &launch.repository)
                    {
                        self.changed.push(Change {
                            branch: Some(launch.base.clone()),
                            ..Change::of(repository, &branch(&launch.name), What::Started)
                        });
                    }
                    let place = (record.place.clone(), launch.clone(), None);
                    self.places.push(place);
                }
                (Fact::End(end), Some(at)) if self.places[at].2.is_none() => {
                    let (_, launch, ended) = &mut self.places[at];
                    *ended = Some(end.clone());
                    let change = match end.outcome.as_str() {
                        "landed" => What::Landed,
                        "dropped" => What::Dropped,
                        _ => continue,
                    };
                    if let (true, Some(repository)) =
                        (is_kind(BOLT, &launch.kind), &launch.repository)
                    {
                        self.changed.push(Change {
                            branch: Some(launch.base.clone()),
                            commit: end.commit.clone(),
                            ..Change::of(repository, &branch(&launch.name), change)
                        });
                    }
                }
                _ => {}
            }
        }
    }

    /// What changed of the open bolts of `standing` since the last call. A
    /// base place of no bolt of the plan is another's.
    fn changed(&mut self, standing: &Standing) -> Vec<Change> {
        let mut changed = std::mem::take(&mut self.changed);
        changed.retain(|change| {
            let mut bolts = standing.plan.bolts.iter();
            bolts.any(|bolt| {
                bolt.is_open()
                    && bolt.repository == change.repository
                    && branch(&bolt.name) == change.piece
            })
        });
        changed
    }

    /// Where the branch of `bolt` stands: by the newest base place of its
    /// name. A landed one with no merged unit of the bolt was an earlier
    /// bolt's of the same name.
    fn branch(&self, standing: &Standing, bolt: &Bolt) -> Branch<'_> {
        let newest = self.places.iter().rev().find(|(_, launch, end)| {
            launch.name == bolt.name
                && launch.repository.as_ref() == Some(&bolt.repository)
                && is_kind(BOLT, &launch.kind)
                && end.as_ref().is_none_or(|end| end.outcome != "refused")
        });
        match newest {
            Some((place, _, None)) => Branch::Live(place),
            Some((_, _, Some(end))) if end.outcome == "landed" && merged(standing, bolt) => {
                Branch::Landed
            }
            _ => Branch::None,
        }
    }

    /// The head of the branch of `bolt`: the commit of the newest landing
    /// on it.
    fn head(&self, bolt: &Bolt) -> Option<&str> {
        let landed = self.places.iter().filter(|(_, launch, _)| {
            launch.base == branch(&bolt.name)
                && launch.repository.as_ref() == Some(&bolt.repository)
        });
        landed
            .filter_map(|(_, _, end)| end.as_ref())
            .filter_map(|end| Some((&end.ended_at, end.commit.as_deref()?)))
            .max()
            .map(|(_, commit)| commit)
    }

    /// Asks flume for the base place of each bolt that a unit whose turn
    /// has come starts from and that has none, and gives the bolts that
    /// have landed. Where flume refuses one, the bolt's units are asked for
    /// all the same: a branch that something else made serves them.
    pub(super) fn start(
        &mut self,
        run: &dyn Run,
        standing: &Standing,
        drive: &str,
        recipient: Option<&str>,
        clones: &mut Clones,
    ) -> BTreeSet<String> {
        let mut landed = BTreeSet::new();
        let mut asked = BTreeSet::new();
        for id in turns(standing).iter().filter_map(|unit| unit.bolt.as_ref()) {
            let Some(bolt) = standing.plan.bolt(id).filter(|_| asked.insert(id)) else {
                continue;
            };
            match self.branch(standing, bolt) {
                Branch::Live(_) => continue,
                Branch::Landed => {
                    landed.insert(id.clone());
                    continue;
                }
                Branch::None => {}
            }
            let made = clones.folder(run, &bolt.repository).and_then(|folder| {
                let launch = Launch {
                    drive: drive.to_owned(),
                    repository: folder,
                    kind: BOLT.to_owned(),
                    name: bolt.name.clone(),
                    recipient: recipient.map(str::to_owned),
                    ..Launch::default()
                };
                flume::launch(run, &launch)
            });
            match made {
                Ok(_) => self.refused.remove(id),
                Err(why) => self.refused.insert(id.clone(), why),
            };
        }
        landed
    }

    /// The open bolts of `standing` whose units have all ended, one merged
    /// at least, and whose branch stands, each with its place's id and, of
    /// a manual bolt whose head no approval names, that head.
    fn ended<'a>(&'a self, standing: &'a Standing) -> Vec<Ended<'a>> {
        let open = standing.plan.bolts.iter().filter(|bolt| {
            let mut units = units_of(standing, bolt);
            bolt.is_open() && merged(standing, bolt) && units.all(|unit| !unit.in_work())
        });
        open.filter_map(|bolt| {
            let Branch::Live(place) = self.branch(standing, bolt) else {
                return None;
            };
            let head = self.head(bolt);
            let approved = bolt.policy != Some(Policy::Manual)
                || bolt
                    .approvals
                    .iter()
                    .any(|yes| Some(&*yes.artifact) == head);
            Some(Ended {
                bolt,
                place,
                approves: (!approved).then_some(head.unwrap_or("<commit>")),
            })
        })
        .collect()
    }
}

/// A bolt whose units have ended and that has not landed.
struct Ended<'a> {
    bolt: &'a Bolt,
    place: &'a str,
    /// The head that an approval names first, or none where the bolt lands
    /// with no more words.
    approves: Option<&'a str>,
}

/// The branch of the bolt named `name`.
fn branch(name: &str) -> String {
    format!("bolt/{name}")
}

fn units_of<'a>(standing: &'a Standing, bolt: &'a Bolt) -> impl Iterator<Item = &'a Unit> {
    let units = standing.plan.units.iter();
    units.filter(|unit| unit.bolt.as_ref() == Some(&bolt.bolt))
}

fn merged(standing: &Standing, bolt: &Bolt) -> bool {
    units_of(standing, bolt).any(|unit| unit.state == UnitState::Merged)
}

/// Makes passes over the host's drive until nothing of the plan is left to
/// run, and says each change of a piece on `screen`.
pub async fn follow(host: &mut Host, recipient: Option<&str>, screen: &mut Screen) -> Outcome {
    let drive = host.store.drive().as_str().to_owned();
    let mut clones = Clones::default();
    let mut bolts = Bolts::default();
    let mut told: BTreeMap<String, Told> = BTreeMap::new();
    if host.store.syncing().is_none() {
        // Each bolt's place, which no run of Rollway's store holds.
        let all = flume::launches(&*host.run, &drive, 0).map_err(Refused::Words)?;
        bolts.take(&all.records);
        bolts.changed.clear();
    }
    loop {
        let made = pass(host, recipient, &mut clones, Some(&mut bolts)).await?;
        let mut said = bolts.changed(&made.plan.standing);
        said.extend(passed(&made, &bolts, &mut told));
        say(screen, &said);
        if turned(&made) {
            continue;
        }
        let mut cursor = made.last;
        let mut wait = SOON;
        loop {
            let pieces = running(&made, &bolts, &mut clones, &*host.run);
            if pieces.is_empty() {
                return over(host, &made, &bolts);
            }
            let said = look(&*host.run, &pieces, &mut told);
            say(screen, &said);
            wait = next_look(wait, !said.is_empty());
            if screen.stopped_within(wait).await {
                return Ok(stopped(host));
            }
            match flume::launches(&*host.run, &drive, cursor) {
                Ok(read) if read.records.is_empty() => cursor = read.last,
                Ok(read) => {
                    bolts.take(&read.records);
                    break;
                }
                // flume's host can be starting again, and the next look
                // asks it once more.
                Err(why) => {
                    let told = told.entry(String::new()).or_default();
                    let change = Change::of("", "flume's store", What::NotRecorded);
                    say(screen, &once(told, change.with_words(why)));
                }
            }
        }
    }
}

fn say(screen: &mut Screen, changes: &[Change]) {
    for change in changes {
        (screen.say)(&change.answer());
    }
}

/// `change`, where its words are not the last that failed of the piece.
fn once(told: &mut Told, change: Change) -> Vec<Change> {
    if told.failed == change.words {
        return Vec::new();
    }
    told.failed.clone_from(&change.words);
    vec![change]
}

/// The changes that a pass made, with what flume refused, said once.
fn passed(made: &Made, bolts: &Bolts, told: &mut BTreeMap<String, Told>) -> Vec<Change> {
    let mut said = Vec::new();
    for moved in &made.pass.moved {
        let change = match moved.state {
            UnitState::Merged => What::Landed,
            UnitState::Dropped => What::Dropped,
            _ => What::Started,
        };
        said.push(Change {
            branch: moved.branch.clone(),
            commit: moved.commit.clone(),
            ..Change::of(&moved.unit.repository, &moved.unit.name, change)
        });
    }
    let units = made.pass.not_started.iter().map(|(unit, why)| {
        let change = Change::of(&unit.repository, &unit.name, What::NotStarted);
        (&unit.unit, change, why)
    });
    let unrecorded = made.pass.unrecorded.iter().map(|each| {
        let change = Change::of(&each.unit.repository, &each.unit.name, What::NotRecorded);
        (&each.unit.unit, change, &each.why)
    });
    let refused = bolts.refused.iter().filter_map(|(id, why)| {
        let bolt = made.plan.standing.plan.bolt(id)?;
        let change = Change::of(&bolt.repository, &branch(&bolt.name), What::NotStarted);
        Some((id, change, why))
    });
    for (id, change, why) in refused.chain(units).chain(unrecorded) {
        let change = Change {
            command: flume::unlocked(why),
            ..change.with_words(why)
        };
        said.extend(once(told.entry(id.clone()).or_default(), change));
    }
    said
}

/// Whether a unit's turn has come that the pass did not ask flume for: one
/// that it freed by its last read.
fn turned(made: &Made) -> bool {
    let named = |unit: &Unit| {
        let mut refused = made.pass.not_started.iter();
        let mut unrecorded = made.pass.unrecorded.iter();
        refused.any(|(each, _)| each.unit == unit.id)
            || unrecorded.any(|each| each.unit.unit == unit.id)
    };
    turns(&made.plan.standing)
        .into_iter()
        .any(|unit| !named(unit))
}

/// A place that the loop looks at, by its unit's or its bolt's id.
struct Running {
    id: String,
    piece: Result<Piece, Change>,
    /// Whether it is a bolt whose landing is to be asked for.
    lands: bool,
}

/// The places of the plan that run: each started unit's, and that of each
/// bolt whose landing is due.
fn running(made: &Made, bolts: &Bolts, clones: &mut Clones, run: &dyn Run) -> Vec<Running> {
    let mut of = |id: &str, repository: &str, name: String, place: String, at: &str, lands| {
        let piece = match clones.folder(run, repository) {
            Ok(folder) => Ok(Piece {
                repository: repository.to_owned(),
                name,
                place,
                id: Some(at.to_owned()),
                folder,
            }),
            Err(why) => Err(Change::of(repository, &name, What::NotRecorded).with_words(why)),
        };
        Running {
            id: id.to_owned(),
            piece,
            lands,
        }
    };
    let standing = &made.plan.standing;
    let mut running = Vec::new();
    for (id, started) in &made.plan.runs.started {
        if let Some(unit) = standing.plan.unit(id) {
            let place = flume::place_name(&unit.kind, &unit.name);
            let name = unit.name.clone();
            running.push(of(id, &unit.repository, name, place, &started.place, false));
        }
    }
    for ended in bolts.ended(standing) {
        if ended.approves.is_none() {
            let Bolt {
                bolt,
                repository,
                name,
                ..
            } = ended.bolt;
            let place = flume::place_name(BOLT, name);
            running.push(of(bolt, repository, branch(name), place, ended.place, true));
        }
    }
    running
}

/// Reads the status of each of `pieces`, asks for each landing that nobody
/// asked for, and gives what changed.
fn look(run: &dyn Run, pieces: &[Running], told: &mut BTreeMap<String, Told>) -> Vec<Change> {
    let mut said = Vec::new();
    for Running { id, piece, lands } in pieces {
        let told = told.entry(id.clone()).or_default();
        let piece = match piece {
            Ok(piece) => piece,
            Err(change) => {
                said.extend(once(told, change.clone()));
                continue;
            }
        };
        let place = match flume::status(run, &piece.folder, &piece.place) {
            Ok(Some(place)) => place,
            // Its end is the next record of flume's store.
            Ok(None) => continue,
            Err(why) => {
                let change = piece.change(What::NotRecorded).with_words(why);
                said.extend(once(told, change));
                continue;
            }
        };
        if place.store_id.is_some() && place.store_id != piece.id {
            continue;
        }
        said.extend(changes(told, piece, &place));
        if *lands && unsubmitted(&place) {
            if let Err(why) = flume::submit(run, &piece.folder, &piece.place) {
                let change = Change {
                    command: Some(piece.flume("status", "")),
                    ..piece.change(What::Waits).with_words(why)
                };
                said.extend(once(told, change));
            }
        }
    }
    said
}

/// Whether nobody asked the merge queue to land the base place `place`.
fn unsubmitted(place: &Place) -> bool {
    let held = place.submission.as_ref().and_then(|given| given.queued());
    let waits = place.waiting_on.as_ref();
    held.is_none() && waits.is_none_or(|waiting| waiting.why == "unsubmitted")
}

/// The answer once nothing of the plan runs: that nothing is left, or,
/// refused, each piece that is and why it does not run.
fn over(host: &Host, made: &Made, bolts: &Bolts) -> Outcome {
    let standing = &made.plan.standing;
    let mut left = Vec::new();
    let queued = |unit: &&Unit| unit.state == UnitState::Queued;
    for unit in standing.plan.units.iter().filter(queued) {
        let refused = made.pass.not_started.iter();
        let refused = refused.map(|(each, why)| (&each.unit, why));
        let unrecorded = made.pass.unrecorded.iter();
        let unrecorded = unrecorded.map(|each| (&each.unit.unit, &each.why));
        let why = refused.chain(unrecorded).find(|(id, _)| **id == unit.id);
        let bolt = unit.bolt.as_deref().and_then(|id| standing.plan.bolt(id));
        let why = match why {
            Some((_, why)) => why.clone(),
            None if bolt.is_some_and(|bolt| bolt.held) => "its bolt is held".to_owned(),
            None => {
                let merged = |id: &&String| {
                    let unit = standing.plan.unit(id);
                    unit.is_none_or(|unit| unit.state != UnitState::Merged)
                };
                let waits = unit.waits.iter().filter(merged);
                let waits: Vec<String> = waits.map(|id| name_in(&standing.plan, id)).collect();
                format!("it waits for {}", waits.join(", "))
            }
        };
        left.push(format!("{}: {why}", unit.name));
    }
    for ended in bolts.ended(standing) {
        if let Some(head) = ended.approves {
            let name = &ended.bolt.name;
            let yes = format!("rollway approve --bolt {name} --artifact {head}");
            left.push(format!(
                "{}: its units have landed, and it waits for your approval: {}",
                branch(name),
                next_command(host, &yes)
            ));
        }
    }
    for (id, why) in &bolts.refused {
        let bolt = standing.plan.bolt(id);
        if let Some(bolt) = bolt.filter(|bolt| merged(standing, bolt)) {
            let branch = branch(&bolt.name);
            left.push(format!(
                "{branch}: flume made no place that lands it: {why}"
            ));
        }
    }
    if left.is_empty() {
        let mut answer = Answer {
            text: "done: nothing of the plan is left to run\n".to_owned(),
            json: json!({"done": true}),
        };
        if standing.proposals.iter().any(|proposal| proposal.waits()) {
            let next = next_command(host, WAITING);
            answer.text = format!(
                "done: nothing of the plan is left to run, and a proposal waits for your answer: {next}\n"
            );
            answer.json["next"] = json!([next]);
        }
        return Ok(answer);
    }
    Err(Refused::Words(format!(
        "nothing of the plan runs, and this is left:\n  {}\nonce that is mended, go on with: {}",
        left.join("\n  "),
        next_command(host, "rollway run --follow")
    )))
}

/// The answer to a person who stopped the waiting.
fn stopped(host: &Host) -> Answer {
    let next = next_command(host, "rollway run --follow");
    Answer {
        text: format!("stopped following: what runs goes on. Follow it again: {next}\n"),
        json: json!({"done": false, "next": [next]}),
    }
}

/// A flume of the tests that goes on as its places do: it keeps its
/// launches, and gives each place's status by the steps that a test names.
#[cfg(test)]
pub(super) mod world {
    use std::io;
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::ExitStatus;
    use std::sync::{Arc, Mutex};

    use serde_json::Value;
    use weir_resident::children::{Call, Ended};

    use super::*;
    use crate::commands::support::ROLLWAY;

    /// What the next look at a place finds.
    #[derive(Clone)]
    pub(in crate::commands) enum Step {
        /// The place stands so.
        Is(Value),
        /// It landed at this commit.
        Lands(&'static str),
    }

    #[derive(Default)]
    pub(in crate::commands) struct State {
        /// flume's records, whose numbers go up from 1.
        pub(in crate::commands) records: Vec<Value>,
        /// The steps that each place has left, the last of which stays.
        steps: BTreeMap<String, Vec<Step>>,
        /// Each call's words.
        pub(in crate::commands) calls: Vec<Vec<String>>,
        /// The repository that flume gives of a launch, or none.
        pub(in crate::commands) no_repository: bool,
        /// Whether flume finds nobody to answer a launch.
        pub(in crate::commands) nobody: bool,
    }

    #[derive(Clone, Default)]
    pub(in crate::commands) struct World(pub(in crate::commands) Arc<Mutex<State>>);

    impl World {
        /// The place `place`, `<kind>--<name>`, goes by `steps`.
        pub(in crate::commands) fn goes(&self, place: &str, steps: &[Step]) {
            let mut state = self.0.lock().unwrap();
            state.steps.insert(place.to_owned(), steps.to_vec());
        }

        /// The names of the launches that flume took, in order.
        pub(in crate::commands) fn launched(&self) -> Vec<String> {
            let state = self.0.lock().unwrap();
            let names = state.records.iter().filter_map(|each| {
                let launch = each.get("launch")?;
                Some(place_of(launch))
            });
            names.collect()
        }

        /// The calls of `flume <act>`.
        pub(in crate::commands) fn calls(&self, act: &str) -> Vec<Vec<String>> {
            let state = self.0.lock().unwrap();
            let calls = state.calls.iter();
            calls.filter(|call| call[0] == act).cloned().collect()
        }
    }

    fn place_of(launch: &Value) -> String {
        let of = |field: &str| launch[field].as_str().unwrap().to_owned();
        flume::place_name(&of("kind"), &of("name"))
    }

    impl State {
        fn end(&mut self, place: &str, commit: &str) {
            let number = self.records.len() + 1;
            self.records
                .push(json!({"number": number, "place": id_of(place), "end": {
                    "outcome": "landed",
                    "commit": commit,
                    "ended_at": format!("2026-12-12T11:00:{number:02}Z"),
                }}));
        }

        fn answers(&mut self, arguments: &[String]) -> Result<Value, String> {
            let after = |option: &str| {
                let at = arguments.iter().position(|each| each == option)?;
                Some(arguments[at + 1].clone())
            };
            match arguments[0].as_str() {
                "clone" => Ok(json!({"clone": {"folder": "/clones/rollway"}})),
                "launches" => {
                    let after = after("--after").unwrap().parse().unwrap();
                    Ok(json!({"launches": {
                        "launches": self.records.iter().skip(after).collect::<Vec<_>>(),
                        "last": self.records.len(),
                    }}))
                }
                "launch" => {
                    if self.nobody && after("--recipient").is_none() {
                        return Err(
                            "the launch finds no one to answer it: it names no --recipient".into(),
                        );
                    }
                    let launch = json!({
                        "name": after("--name").unwrap(),
                        "kind": format!("flume/{}@5", after("--kind").unwrap()),
                        "repository": (!self.no_repository).then_some(ROLLWAY),
                        "base": after("--base").unwrap_or_else(|| "main".into()),
                        "launched_at": "2026-12-12T10:00:00Z",
                    });
                    let place = place_of(&launch);
                    let launch_kind = launch["kind"].clone();
                    let id = id_of(&place);
                    let number = self.records.len() + 1;
                    let record = json!({"number": number, "place": id, "launch": launch});
                    self.records.push(record);
                    Ok(
                        json!({"launched": {"place": {"place": place, "store_id": id, "identity": launch_kind}}}),
                    )
                }
                "status" => {
                    let place = arguments[1].clone();
                    let steps = self.steps.entry(place.clone()).or_default();
                    let step = match steps.len() {
                        0 => Step::Is(json!({})),
                        1 => steps[0].clone(),
                        _ => steps.remove(0),
                    };
                    match step {
                        Step::Is(status) => Ok(json!({"status": {"places": [status]}})),
                        Step::Lands(commit) => {
                            self.end(&place, commit);
                            Err(format!("no place {place} stands on this host"))
                        }
                    }
                }
                "retry" => Ok(json!({"acted": {}})),
                other => panic!("flume {other} was asked"),
            }
        }
    }

    /// The id of the place named `place` in flume's store.
    fn id_of(place: &str) -> String {
        let bytes = place.bytes().map(|byte| format!("{byte:02x}"));
        let id: String = bytes.rev().collect();
        format!("{id:0<32}")[..32].to_owned()
    }

    impl Run for World {
        fn output(&self, call: Call) -> io::Result<Ended> {
            let command = call.command();
            assert_eq!(command.get_program(), "flume");
            let arguments = command
                .get_args()
                .map(|each| each.to_str().unwrap().to_owned());
            let arguments: Vec<String> = arguments.collect();
            let mut state = self.0.lock().unwrap();
            let answer = state.answers(&arguments);
            state.calls.push(arguments);
            let (code, answer) = match answer {
                Ok(answer) => (0, answer),
                Err(why) => (1, json!({"refused": {"refusal": {"reason": why}}})),
            };
            Ok(Ended {
                status: Some(ExitStatus::from_raw(code << 8)),
                stopped: None,
                stdout: answer.to_string().into_bytes(),
                stderr: Vec::new(),
                stdout_cut: false,
                stderr_cut: false,
            })
        }
    }

    /// A place whose stage `code` works in its start number `starts`.
    pub(in crate::commands) fn works(starts: u32) -> Step {
        Step::Is(json!({
            "current": "code",
            "stages": [{"name": "code", "state": "begun", "starts": starts}],
            "agent": {"program": "claude", "started": "yes"},
            "submission": {"read": "none"},
        }))
    }

    /// A place whose submission `id` stands at `state`.
    pub(in crate::commands) fn queued(id: &str, state: Value) -> Step {
        Step::Is(json!({
            "current": "code",
            "stages": [{"name": "code", "state": "delivered", "starts": 1}],
            "submission": {"read": {"found": {"submission": {"id": id, "state": state}}}},
        }))
    }

    /// A screen that keeps what it is told, and that a person stops once
    /// `stop` ends.
    pub(in crate::commands) fn screen(
        stop: impl Future<Output = ()> + 'static,
    ) -> (Screen, Arc<Mutex<Vec<Answer>>>) {
        let told: Arc<Mutex<Vec<Answer>>> = Arc::default();
        let kept = Arc::clone(&told);
        let screen = Screen {
            say: Box::new(move |answer| kept.lock().unwrap().push(answer.clone())),
            stop: Box::pin(stop),
        };
        (screen, told)
    }
}

#[cfg(test)]
mod tests {
    use std::future::pending;

    use weir_resident::kit::{self, Kit, Setup};

    use super::world::{queued, screen, works, Step, World};
    use super::*;
    use crate::commands::support::{self, approved, chore, id, made_bolt, unit};

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const C: &str = "cccccccccccccccccccccccccccccccccccccccc";

    fn host(kit: &Kit) -> (Host, World) {
        let mut host = support::host(kit, "");
        let world = World::default();
        host.run = Box::new(world.clone());
        (host, world)
    }

    /// Approves the bolt `the-bolt` with `first`, and `second`, which waits
    /// for it.
    async fn two_units(host: &Host) {
        let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
        let units = [
            unit(&first, Some(&bolt), "first", &[]),
            unit(&second, Some(&bolt), "second", &[&first]),
        ];
        approved(host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
    }

    /// What a follow says, as text, and its outcome.
    async fn followed(host: &mut Host) -> (String, Outcome) {
        let (mut screen, told) = screen(pending());
        let outcome = follow(host, None, &mut screen).await;
        let told = told.lock().unwrap();
        (told.iter().map(|each| each.text.clone()).collect(), outcome)
    }

    fn done(outcome: Outcome) {
        let text = outcome.unwrap().text;
        assert_eq!(text, "done: nothing of the plan is left to run\n");
    }

    /// The bolt's branch is made, its first unit runs and lands, then the
    /// one that waits for it, and then the bolt lands: one line for each
    /// change.
    #[test]
    fn a_bolt_of_two_units_to_main() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            let tested = || queued("1", json!("under_test"));
            world.goes(
                "change--first",
                &[works(1), works(1), tested(), Step::Lands(A)],
            );
            world.goes("change--second", &[works(1), Step::Lands(B)]);
            let made = Step::Is(json!({"waiting_on": {"act": "retry", "why": "unsubmitted"}}));
            world.goes("bolt--the-bolt", &[made, tested(), Step::Lands(C)]);

            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   bolt/the-bolt  from main\n\
                 started   first  from bolt/the-bolt\n\
                 code      first  a Claude works\n\
                 checks    first  Sluice tests it\n\
                 landed    first  aaaaaaa on bolt/the-bolt\n\
                 started   second  from bolt/the-bolt\n\
                 code      second  a Claude works\n\
                 landed    second  bbbbbbb on bolt/the-bolt\n\
                 checks    bolt/the-bolt  Sluice tests it\n\
                 landed    bolt/the-bolt  ccccccc on main\n"
            );
            done(outcome);
            assert_eq!(world.calls("retry").len(), 1, "one ask for the landing");
            let places = world.calls("status");
            assert!(
                places.iter().all(|call| call[1].contains("--")),
                "{places:?}"
            );

            // Followed again, it finds each landing in the stores.
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(said, "");
            done(outcome);
        });
    }

    /// A chore whose first submission fails is sent back with Sluice's
    /// words, and lands on its second.
    #[test]
    fn a_piece_sent_back_that_lands() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[chore(&id(0xc1), "tidy")]).await;
            let words = json!({"failed": {"words": "#1 failed on main: sh check.sh."}});
            let steps = [
                works(1),
                queued("1", json!("under_test")),
                queued("1", words.clone()),
                works(2),
                queued("2", json!("under_test")),
                Step::Lands(A),
            ];
            world.goes("chore--tidy", &steps);

            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   tidy  from main\n\
                 code      tidy  a Claude works\n\
                 checks    tidy  Sluice tests it\n\
                 sent back tidy  #1 failed on main: sh check.sh.\n\
                 code      tidy  a Claude works\n\
                 checks    tidy  Sluice tests it\n\
                 landed    tidy  aaaaaaa on main\n"
            );
            done(outcome);
        });
    }

    /// Stopped after its launch and started again: one launch.
    #[test]
    fn stopped_and_started_again() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[chore(&id(0xc1), "tidy")]).await;
            world.goes("chore--tidy", &[works(1), works(1), Step::Lands(A)]);
            let (mut screen, _) = screen(async {});
            let answer = follow(&mut host, None, &mut screen).await.unwrap();
            assert!(
                answer.text.contains("rollway run --follow"),
                "{}",
                answer.text
            );
            let (said, outcome) = followed(&mut host).await;
            assert!(
                said.ends_with("landed    tidy  aaaaaaa on main\n"),
                "{said}"
            );
            done(outcome);
            assert_eq!(world.launched(), ["chore--tidy"]);
        });
    }

    /// A place that asks its caller is said once, with the command that
    /// answers it, and the other piece goes on and lands meanwhile.
    #[test]
    fn a_place_that_asks() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let chores = [chore(&id(0xc1), "asks"), chore(&id(0xc2), "tidy")];
            approved(&host, id(0xa1), &[], &chores).await;
            let asks = Step::Is(json!({"waiting_on": {
                "act": "retry", "stage": "code", "why": "answer", "words": "Which color is it?",
            }}));
            let steps = [asks.clone(), asks.clone(), asks, works(2), Step::Lands(B)];
            world.goes("chore--asks", &steps);
            world.goes("chore--tidy", &[works(1), Step::Lands(A)]);

            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   asks  from main\n\
                 started   tidy  from main\n\
                 waits     asks  at code  Which color is it?: \
                 flume retry chore--asks --stage code --words \"<your answer>\" --repository /clones/rollway\n\
                 code      tidy  a Claude works\n\
                 landed    tidy  aaaaaaa on main\n\
                 code      asks  a Claude works\n\
                 landed    asks  bbbbbbb on main\n"
            );
            done(outcome);
        });
    }

    /// A manual bolt whose units have landed is not asked for: the follow
    /// ends and names the approval of its head.
    #[test]
    fn a_manual_bolt_waits_for_its_approval() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            let policy = json!({"bolt": id(0xb1), "policy": "manual", "by": support::PLACE, "at": support::AT});
            support::write(&host, "v2.BoltPolicySet", policy).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            let (_, outcome) = followed(&mut host).await;
            let Err(Refused::Words(words)) = outcome else {
                panic!("{outcome:?}");
            };
            let yes = format!("rollway approve --bolt the-bolt --artifact {B}");
            assert!(words.contains(&yes), "{words}");
            assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());
        });
    }

    /// A plan with nothing to run, beside a proposal that waits: the follow
    /// ends and names the command that shows it.
    #[test]
    fn a_proposal_that_still_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = host(&kit);
            support::made(&host, &id(0xa1), &[], &[chore(&id(0xc1), "tidy")]).await;
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(said, "");
            assert_eq!(outcome.unwrap().json["next"], json!(["rollway proposals"]));
        });
    }

    /// Where flume finds nobody to answer a launch, the launch names
    /// `rollway`, and is not refused.
    #[test]
    fn a_launch_that_finds_nobody() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[chore(&id(0xc1), "tidy")]).await;
            world.0.lock().unwrap().nobody = true;
            world.goes("chore--tidy", &[Step::Lands(A)]);
            done(followed(&mut host).await.1);
            let launch = world.calls("launch").pop().unwrap();
            let named = launch
                .windows(2)
                .any(|pair| pair == ["--recipient", "rollway"]);
            assert!(named, "{launch:?}");
        });
    }

    /// A launch of a place of no repository and one of another form, beside
    /// the plan's own, stop nothing: the plan's own is recorded.
    #[test]
    fn launches_of_other_places() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[chore(&id(0xc1), "tidy")]).await;
            let other = |number: i64, repository: serde_json::Value| {
                json!({"number": number, "place": format!("{number:032x}"), "launch": {
                    "name": "other",
                    "kind": "flume/chore@5",
                    "repository": repository,
                    "base": "main",
                    "launched_at": "2026-12-12T10:00:00Z",
                }})
            };
            let others = [other(1, json!(null)), other(2, json!({"folder": "/r"}))];
            world.0.lock().unwrap().records.extend(others);
            let answer = super::super::run::run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["started"][0]["name"], "tidy");
            assert_eq!(answer.json["unrecorded"], json!([]));
        });
    }

    /// A start that no terminal opens is one line, whose command runs the
    /// line that flume prints for it; it ends once the agent starts.
    #[test]
    fn a_start_that_a_person_runs() {
        let piece = Piece {
            repository: "acme/atlas".into(),
            name: "tidy".into(),
            place: "chore--tidy".into(),
            id: None,
            folder: "/my clones/atlas".into(),
        };
        let at = |state: &str, started: &str| -> Place {
            serde_json::from_value(json!({
                "current": "code",
                "stages": [{"name": "code", "state": state, "starts": 1}],
                "agent": {"program": "claude", "started": started, "printed": "claude 'two\nlines'"},
            }))
            .unwrap()
        };
        let mut told = Told::default();
        let said = changes(&mut told, &piece, &at("starting", "no"));
        assert_eq!(
            said[0].answer().text,
            "waits     tidy  at code  no terminal of flume's opens it, so start it in one: \
             sh -c \"$(flume status chore--tidy --json --repository '/my clones/atlas' | jq -r '.status.places[0].agent.printed')\"\n"
        );
        assert_eq!(changes(&mut told, &piece, &at("starting", "no")), []);
        let said = changes(&mut told, &piece, &at("begun", "yes"));
        assert_eq!(said[0].change, What::Stage);
    }

    /// A change as `--json` gives it: one object, with each of its members.
    #[test]
    fn a_change_as_json() {
        let change = Change {
            branch: Some("main".into()),
            commit: Some(A.into()),
            ..Change::of("acme/atlas", "tidy", What::Landed)
        };
        assert_eq!(
            change.answer().json,
            json!({
                "repository": "acme/atlas", "piece": "tidy", "change": "landed", "stage": null,
                "words": null, "branch": "main", "commit": A, "command": null,
            })
        );
    }
}
