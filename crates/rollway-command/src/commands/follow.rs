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

use std::collections::BTreeMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

use rollway_rules::records::branch;
use rollway_rules::{waits_for_approval, Bolt, BoltStage, Due, Unit, UnitState};
use serde::Serialize;
use serde_json::json;
use weir_resident::children::Run;

use super::bolts::{approval_awaited, change_of, Bolts};
use super::plan::name_in;
use super::run::{pass, Clones, Made, Unmade};
use super::{next_command, Answer, Host, Outcome, Refused, WAITING};
use crate::flume::{self, Place, Queued, Waiting};

/// How long a look waits for the next where something changed.
const SOON: Duration = Duration::from_secs(2);

/// How long it waits at most, where nothing changes.
const LATE: Duration = Duration::from_secs(10);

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
    /// The merge of a bolt was asked for.
    MergeRequested,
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
    pub(super) fn of(repository: &str, piece: &str, change: What) -> Change {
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

    pub(super) fn with_words(self, words: impl Into<String>) -> Change {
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
            What::MergeRequested => "merging",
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
            (What::Started, _) if !branch.is_empty() => text.push_str(&format!("  from {branch}")),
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
    pub(super) fn flume(&self, act: &str, more: &str) -> String {
        let space = if more.is_empty() { "" } else { " " };
        let (place, folder) = (quoted(self.place.as_ref()), quoted(&self.folder));
        format!("flume {act} {place}{space}{more} --repository {folder}")
    }
}

/// `path` as a shell reads it back in one word.
pub(super) fn quoted(path: &Path) -> String {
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
        return (!waiting.is_for_a_request()).then(|| asks(piece, waiting));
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

/// Makes passes over the host's drive until nothing of the plan is left to
/// run, and says each change of a piece on `screen`.
pub async fn follow(host: &mut Host, recipient: Option<&str>, screen: &mut Screen) -> Outcome {
    let drive = host.store.drive().as_str().to_owned();
    let mut clones = Clones::default();
    let mut bolts = Bolts::default();
    let mut told: BTreeMap<String, Told> = BTreeMap::new();
    let mut fixes: Vec<LiveFix> = Vec::new();
    let mut has_passed = false;
    let mut wait = SOON;
    loop {
        let made = match pass(host, recipient, &mut clones, &mut bolts).await {
            Ok(made) => made,
            // What runs goes on while flume does not answer, so a later
            // pass is made again as a look is.
            Err(Unmade::Unread(why)) if has_passed => {
                say(screen, &unread(&mut told, why));
                wait = next_look(wait, false);
                if screen.stopped_within(wait).await {
                    return Ok(stopped(host));
                }
                continue;
            }
            Err(unmade) => return Err(unmade.refused()),
        };
        has_passed = true;
        wait = SOON;
        say(screen, &ended(&mut fixes, &bolts));
        say(screen, &passed(&made, &mut told));
        if turned(&made, &bolts) {
            continue;
        }
        let mut cursor = made.last;
        loop {
            let pieces = running(&made, &bolts, &mut clones, &*host.run);
            if pieces.is_empty() {
                return over(host, &made, &bolts);
            }
            let looked = look(&*host.run, &pieces, &mut told, &mut fixes);
            say(screen, &looked.said);
            wait = next_look(wait, !looked.said.is_empty());
            if screen.stopped_within(wait).await {
                return Ok(stopped(host));
            }
            match flume::launches(&*host.run, &drive, cursor) {
                Ok(read) if read.records.is_empty() => cursor = read.last,
                Ok(read) => {
                    bolts.places.take(&read.records);
                    break;
                }
                // flume's host can be starting again, and the next look
                // asks it once more.
                Err(why) => say(screen, &unread(&mut told, why)),
            }
            // The last pass did not know that nobody asked for the merge,
            // and the next one asks.
            if looked.is_unsubmitted {
                break;
            }
        }
    }
}

/// The record that flume's store was not read because of `why`, said once.
fn unread(told: &mut BTreeMap<String, Told>, why: String) -> Vec<Change> {
    let change = Change::of("", "flume's store", What::NotRecorded);
    once(
        told.entry(String::new()).or_default(),
        change.with_words(why),
    )
}

/// A fix of a bolt that a look found live.
struct LiveFix {
    piece: Piece,
    /// Its name in flume's store.
    name: String,
    /// The bolt's branch, which it lands on.
    base: String,
    /// Whether its end was said: the bolt's status can name it live for a
    /// moment more.
    is_over: bool,
}

/// The end of each of `fixes` that the records which `bolts` holds end,
/// said once.
fn ended(fixes: &mut [LiveFix], bolts: &Bolts) -> Vec<Change> {
    let mut said = Vec::new();
    for fix in fixes.iter_mut().filter(|fix| !fix.is_over) {
        let Some(end) = bolts
            .places
            .end_on(&fix.piece.repository, &fix.base, &fix.name)
        else {
            continue;
        };
        fix.is_over = true;
        match end.outcome.as_str() {
            "landed" => said.push(Change {
                branch: Some(fix.base.clone()),
                commit: end.commit.clone(),
                ..fix.piece.change(What::Landed)
            }),
            "dropped" => said.push(fix.piece.change(What::Dropped)),
            // The bolt's place then waits, with flume's words.
            _ => {}
        }
    }
    said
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
fn passed(made: &Made, told: &mut BTreeMap<String, Told>) -> Vec<Change> {
    let mut said = Vec::new();
    let mut bolts = made.pass.bolts.iter().peekable();
    let mut of_bolts = |moved: usize, said: &mut Vec<Change>| {
        while let Some((_, id, change)) = bolts.next_if(|(at, _, _)| *at <= moved) {
            match change.change {
                What::Started | What::MergeRequested | What::Landed => said.push(change.clone()),
                _ => said.extend(once(told.entry(id.clone()).or_default(), change.clone())),
            }
        }
    };
    for (at, moved) in made.pass.moved.iter().enumerate() {
        of_bolts(at, &mut said);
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
    of_bolts(usize::MAX, &mut said);
    let units = made.pass.not_started.iter().map(|(unit, why)| {
        let change = Change::of(&unit.repository, &unit.name, What::NotStarted);
        (&unit.unit, change, why)
    });
    let unrecorded = made.pass.unrecorded.iter().map(|each| {
        let change = Change::of(&each.unit.repository, &each.unit.name, What::NotRecorded);
        (&each.unit.unit, change, &each.why)
    });
    for (id, change, why) in units.chain(unrecorded) {
        let change = Change {
            command: flume::unlocked(why),
            ..change.with_words(why)
        };
        said.extend(once(told.entry(id.clone()).or_default(), change));
    }
    said
}

/// Whether something is due that the pass did not try: its last read freed
/// it.
fn turned(made: &Made, bolts: &Bolts) -> bool {
    let named = |unit: &str| {
        let mut refused = made.pass.not_started.iter();
        let mut unrecorded = made.pass.unrecorded.iter();
        refused.any(|(each, _)| each.unit == unit) || unrecorded.any(|each| each.unit.unit == unit)
    };
    let standing = &made.plan.standing;
    let mut closes = bolts
        .closes(standing, &made.plan.runs.entered)
        .into_iter()
        .filter(|(bolt, _)| !bolts.refused.contains_key(&bolt.bolt));
    closes.next().is_some()
        || made.plan.due(&made.places).iter().any(|next| match next {
            Due::StartUnit(unit) => !named(unit),
            Due::StartBolt(bolt) | Due::RequestMerge(bolt) => !bolts.refused.contains_key(bolt),
        })
}

/// A place that the loop looks at, by its unit's or its bolt's id.
struct Running {
    id: String,
    piece: Result<Piece, Change>,
}

/// The places of the plan that run: each started unit's that has not ended, and that of each
/// bolt whose merge was asked for.
fn running(made: &Made, bolts: &Bolts, clones: &mut Clones, run: &dyn Run) -> Vec<Running> {
    let mut of = |id: &str, repository: &str, name: String, place: String, at: &str| {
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
        }
    };
    let standing = &made.plan.standing;
    let mut running = Vec::new();
    let is_over = |id: &str| made.pass.unrecorded.iter().any(|each| each.is_end_of(id));
    for (id, started) in &made.plan.runs.started {
        // Nothing more comes of a place that ended.
        if is_over(id) {
            continue;
        }
        if let Some(unit) = standing.plan.unit(id) {
            let place = flume::place_name(&unit.kind, &unit.name);
            let name = unit.name.clone();
            running.push(of(id, &unit.repository, name, place, &started.place));
        }
    }
    for place in &made.places {
        let asked = matches!(
            place.stage,
            BoltStage::MergeRequested | BoltStage::MergeFailed
        );
        let bolt = standing.plan.bolt(&place.bolt).filter(|_| asked);
        let Some(bolt) = bolt else { continue };
        if let Some(at) = bolts.places.live(standing, &made.plan.runs.entered, bolt) {
            let name = flume::place_name("bolt", &bolt.name);
            running.push(of(
                &bolt.bolt,
                &bolt.repository,
                branch(&bolt.name),
                name,
                at,
            ));
        }
    }
    running
}

/// What a look found.
#[derive(Default)]
struct Looked {
    said: Vec<Change>,
    /// Whether nobody asked for the merge of a bolt that it looked at.
    is_unsubmitted: bool,
}

/// Reads the status of each of `pieces`, and of each live fix that a bolt's
/// names, which it adds to `fixes`, and gives what changed.
fn look(
    run: &dyn Run,
    pieces: &[Running],
    told: &mut BTreeMap<String, Told>,
    fixes: &mut Vec<LiveFix>,
) -> Looked {
    let mut looked = Looked::default();
    for Running { id, piece } in pieces {
        let piece = match piece {
            Ok(piece) => piece,
            Err(change) => {
                let told = told.entry(id.clone()).or_default();
                looked.said.extend(once(told, change.clone()));
                continue;
            }
        };
        let told_of = told.entry(id.clone()).or_default();
        let Some(place) = read(run, piece, told_of, &mut looked.said) else {
            continue;
        };
        looked.is_unsubmitted |= place.is_unsubmitted();
        for fix in place.fixes.iter().filter(|fix| fix.ended == "live") {
            let of_fix = Piece {
                name: format!("fix/{}", fix.name),
                place: fix.place.clone(),
                id: None,
                ..piece.clone()
            };
            let told = told.entry(fix.place.clone()).or_default();
            read(run, &of_fix, told, &mut looked.said);
            if !fixes.iter().any(|each| each.piece == of_fix) {
                fixes.push(LiveFix {
                    piece: of_fix,
                    name: fix.name.clone(),
                    base: piece.name.clone(),
                    is_over: false,
                });
            }
        }
    }
    looked
}

/// Reads the status of `piece`, and adds to `said` what changed; none where
/// flume gives no place of it.
fn read(run: &dyn Run, piece: &Piece, told: &mut Told, said: &mut Vec<Change>) -> Option<Place> {
    let place = match flume::status(run, &piece.folder, &piece.place) {
        // Where it is none, its end is the next record of flume's store.
        Ok(place) => place?,
        Err(why) => {
            let change = piece.change(What::NotRecorded).with_words(why);
            said.extend(once(told, change));
            return None;
        }
    };
    if piece.id.is_some() && place.store_id.is_some() && place.store_id != piece.id {
        return None;
    }
    said.extend(changes(told, piece, &place));
    Some(place)
}

/// The answer once nothing of the plan runs: that nothing is left, or,
/// refused, each piece that is and why it does not run.
fn over(host: &Host, made: &Made, bolts: &Bolts) -> Outcome {
    let standing = &made.plan.standing;
    let ended = made.pass.unrecorded.iter();
    let ended = ended.filter(|each| each.is_end_of(&each.unit.unit));
    let mut left: Vec<String> = ended
        .map(|each| format!("{}: {}", each.unit.name, each.why))
        .collect();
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
            None if bolt.is_some_and(|bolt| bolts.refused.contains_key(&bolt.bolt)) => {
                "its bolt does not go on".to_owned()
            }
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
    let mut of_bolt = |change: &Change| {
        let command = change
            .command
            .as_deref()
            .map(|command| format!(": {command}"));
        left.push(format!(
            "{}: {}{}",
            change.piece,
            change.words.as_deref().unwrap_or_default(),
            command.unwrap_or_default()
        ));
    };
    bolts.refused.values().for_each(&mut of_bolt);
    for place in &made.places {
        let bolt = standing.plan.bolt(&place.bolt);
        if let Some(bolt) = bolt.filter(|bolt| waits_for_approval(&standing.plan, bolt, place)) {
            let head = place.head_commit.as_deref();
            let refused = &made.plan.runs.refused_approvals;
            let is_refused = refused.contains_key(&bolt.bolt);
            of_bolt(&approval_awaited(host, bolt, head, is_refused));
        }
    }
    let held = |bolt: &&Bolt| bolt.is_open() && bolt.held;
    for bolt in standing.plan.bolts.iter().filter(held) {
        let words = "it is held, so nothing of it starts or lands until a member releases it";
        of_bolt(&change_of(bolt, What::Waits).with_words(words));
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
    use weir_bounded::Halt;
    use weir_resident::children::{Call, Ended};

    use super::*;
    use crate::commands::support::ROLLWAY;

    /// The first fix of the bolt `the-bolt`, as the bolt's status names it.
    pub(in crate::commands) const FIX: &str = "/places/fix--the-bolt-1";

    /// What the next look at a place finds.
    #[derive(Clone)]
    pub(in crate::commands) enum Step {
        /// The place stands so.
        Is(Value),
        /// It landed at this commit.
        Lands(&'static str),
        Drops,
        /// It ended done, which is no unit's end.
        Done,
        /// It ended before this look.
        Gone,
        /// flume launches the first fix of the bolt `the-bolt`, whose place
        /// stands so.
        Fixes(Value),
        /// Before the merge of a bolt's place is asked for, flume refuses
        /// the look with these words, or gives a place that waits on
        /// nothing.
        Unasked(Option<&'static str>),
    }

    #[derive(Default)]
    pub(in crate::commands) struct State {
        /// flume's records, whose numbers go up from 1.
        pub(in crate::commands) records: Vec<Value>,
        /// The bolts' places whose merge was asked for. One that was not
        /// says so, and goes by its steps from the ask on.
        asked: Vec<String>,
        /// The steps that each place has left, the last of which stays.
        steps: BTreeMap<String, Vec<Step>>,
        /// Each call's words.
        pub(in crate::commands) calls: Vec<Vec<String>>,
        /// The repository that flume gives of a launch, or none.
        pub(in crate::commands) no_repository: bool,
        /// Whether flume finds nobody to answer a launch.
        pub(in crate::commands) nobody: bool,
        /// Whether no lock records Rollway's kinds.
        pub(in crate::commands) unlocked: bool,
        /// A kind that flume does not know.
        pub(in crate::commands) unknown: Option<&'static str>,
        /// The read of the records that flume does not answer, by its
        /// number from 1.
        pub(in crate::commands) slow: Option<usize>,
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
        pub(in crate::commands) fn end(
            &mut self,
            place: &str,
            outcome: &str,
            commit: Option<&str>,
        ) {
            let number = self.records.len() + 1;
            self.records
                .push(json!({"number": number, "place": id_of(place), "end": {
                    "outcome": outcome,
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
                    let reads = self.calls.iter().filter(|call| call[0] == "launches");
                    if self.slow == Some(reads.count() + 1) {
                        return Err("the store is held".into());
                    }
                    let after = after("--after").unwrap().parse().unwrap();
                    Ok(json!({"launches": {
                        "launches": self.records.iter().skip(after).collect::<Vec<_>>(),
                        "last": self.records.len(),
                    }}))
                }
                "launch" => {
                    let kind = after("--kind").unwrap();
                    if self.unknown == Some(&*kind) {
                        return Err(format!("flume knows no kind {kind}"));
                    }
                    if self.unlocked && kind.starts_with("rollway/") {
                        return Err(format!(
                            "the kind {kind}@1 is recorded in no lock: record it"
                        ));
                    }
                    if self.nobody && after("--recipient").is_none() {
                        return Err(
                            "the launch finds no one to answer it: it names no --recipient".into(),
                        );
                    }
                    let launch = json!({
                        "name": after("--name").unwrap(),
                        "kind": match after("--kind").unwrap() {
                            kind if kind.contains('/') => format!("{kind}@1"),
                            kind => format!("flume/{kind}@5"),
                        },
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
                    if place.starts_with("bolt--") && !self.asked.contains(&place) {
                        let steps = self.steps.entry(place).or_default();
                        if let Some(Step::Unasked(why)) = steps.first().cloned() {
                            steps.remove(0);
                            let still = json!({"status": {"places": [{}]}});
                            return why.map_or(Ok(still), |why| Err(why.into()));
                        }
                        let waits = json!({"act": "retry", "why": "unsubmitted"});
                        return Ok(json!({"status": {"places": [{"waiting_on": waits}]}}));
                    }
                    let steps = self.steps.entry(place.clone()).or_default();
                    let step = match steps.len() {
                        0 => Step::Is(json!({})),
                        1 => steps[0].clone(),
                        _ => steps.remove(0),
                    };
                    match step {
                        Step::Is(status) => Ok(json!({"status": {"places": [status]}})),
                        Step::Fixes(status) => {
                            let number = self.records.len() + 1;
                            self.records.push(
                                json!({"number": number, "place": id_of(FIX), "launch": {
                                    "name": "the-bolt-1",
                                    "kind": "flume/fix@1",
                                    "repository": ROLLWAY,
                                    "base": "bolt/the-bolt",
                                    "launched_at": "2026-12-12T10:30:00Z",
                                }}),
                            );
                            Ok(json!({"status": {"places": [status]}}))
                        }
                        Step::Unasked(_) => panic!("the merge of {place} was asked for"),
                        Step::Lands(_) | Step::Drops | Step::Done => {
                            let (outcome, commit) = match step {
                                Step::Lands(commit) => ("landed", Some(commit)),
                                Step::Drops => ("dropped", None),
                                _ => ("done", None),
                            };
                            self.steps.insert(place.clone(), vec![Step::Gone]);
                            self.end(&place, outcome, commit);
                            Err(format!("no place {place} stands on this host"))
                        }
                        Step::Gone => Err(format!("no place {place} stands on this host")),
                    }
                }
                "retry" => {
                    self.asked.push(arguments[1].clone());
                    Ok(json!({"acted": {}}))
                }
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
        fn output(&self, call: Call, _: &Halt) -> io::Result<Ended> {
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

    use serde_json::Value;
    use weir_resident::kit::{self, Kit, Setup};

    use super::world::{queued, screen, works, Step, World, FIX};
    use super::*;
    use crate::commands::support::{self, approved, id, made_bolt, no_bolt, unit};
    use crate::flume::Launch;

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

    /// Approves the bolt `the-bolt` with `first` alone.
    async fn one_unit(host: &Host) {
        let bolt = id(0xb1);
        let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
        approved(host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
    }

    /// What a follow says, as text, and its outcome.
    async fn followed(host: &mut Host) -> (String, Outcome) {
        let (mut screen, told) = screen(pending());
        // One that never ends fails at once, on the kit's own clock.
        let day = Duration::from_secs(86_400);
        let follow = follow(host, None, &mut screen);
        let outcome = tokio::time::timeout(day, follow).await.unwrap();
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
            world.goes("bolt--the-bolt", &[tested(), Step::Lands(C)]);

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
                 merging   bolt/the-bolt  each unit has ended, so Sluice is asked to merge it\n\
                 checks    bolt/the-bolt  Sluice tests it\n\
                 landed    bolt/the-bolt  ccccccc on main\n"
            );
            done(outcome);
            assert_eq!(world.calls("retry").len(), 1, "one ask for the merge");
            assert_eq!(
                world.launched(),
                ["bolt--the-bolt", "change--first", "change--second"]
            );
            let shown = super::super::plan::plan(&mut host).await.unwrap();
            let merged = "  bolt the-bolt   merged   ccccccc on main\n";
            assert!(shown.text.contains(merged), "{}", shown.text);
            assert_eq!(shown.json["repositories"][0]["merged"][0]["commit"], C);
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

    /// A piece whose first submission fails is sent back with Sluice's
    /// words, and lands on its second.
    #[test]
    fn a_piece_sent_back_that_lands() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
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
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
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
            let pieces = [no_bolt(&id(0xc1), "asks"), no_bolt(&id(0xc2), "tidy")];
            approved(&host, id(0xa1), &[], &pieces).await;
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

    /// The same bolt by `rollway run` alone, or by a follow that is stopped
    /// at each of its looks: every step is done once.
    #[test]
    fn a_bolt_by_passes_that_each_stop() {
        for follows in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                two_units(&host).await;
                world.goes("change--first", &[works(1), Step::Lands(A)]);
                world.goes("change--second", &[works(1), Step::Lands(B)]);
                let tested = queued("1", json!("under_test"));
                world.goes("bolt--the-bolt", &[tested.clone(), tested, Step::Lands(C)]);
                for _ in 0..12 {
                    if follows {
                        let (mut screen, _) = screen(async {});
                        follow(&mut host, None, &mut screen).await.unwrap();
                    } else {
                        super::super::run::run(&mut host, None).await.unwrap();
                        // Each place goes on between two passes.
                        for place in world.launched() {
                            let _ = flume::status(&world, "/clones/rollway".as_ref(), &place);
                        }
                    }
                }
                assert_eq!(
                    world.launched(),
                    ["bolt--the-bolt", "change--first", "change--second"]
                );
                assert_eq!(world.calls("retry").len(), 1, "follows: {follows}");
                let logged = support::logged(&kit).await;
                let closes = logged.iter().filter(|name| *name == "v1.BoltClosed");
                assert_eq!(closes.count(), 1, "{logged:?}");
            });
        }
    }

    /// A bolt whose place stands already is given no second one, and its
    /// units start from its branch.
    #[test]
    fn a_bolt_whose_place_stands() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            let launch = Launch {
                kind: "bolt".into(),
                name: "the-bolt".into(),
                ..Launch::default()
            };
            flume::launch(&world, &launch).unwrap();
            super::super::run::run(&mut host, None).await.unwrap();
            assert_eq!(world.launched(), ["bolt--the-bolt", "change--first"]);
        });
    }

    /// A bolt whose units were all dropped is asked for no merge, and the
    /// follow ends.
    #[test]
    fn a_bolt_whose_units_were_all_dropped() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_unit(&host).await;
            world.goes("change--first", &[Step::Drops]);
            let (said, outcome) = followed(&mut host).await;
            assert!(said.ends_with("dropped   first\n"), "{said}");
            done(outcome);
            assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());
        });
    }

    /// A bolt that Sluice sends back is said with its words, by the follow
    /// and by the plan, with the command that flume waits for.
    #[test]
    fn a_bolt_sent_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            let words = "#3 failed on main: sh check.sh.";
            let failed = Step::Is(json!({
                "submission": {"read": {"found": {"submission": {
                    "id": "3", "state": {"failed": {"words": words}},
                }}}},
                "waiting_on": {"act": "retry", "why": "refused", "words": "past its fixes"},
            }));
            let steps = [failed.clone(), failed.clone(), failed, Step::Lands(C)];
            world.goes("bolt--the-bolt", &steps);
            let mut shown = String::new();
            for _ in 0..6 {
                super::super::run::run(&mut host, None).await.unwrap();
                for place in &world.launched()[1..] {
                    let _ = flume::status(&world, "/clones/rollway".as_ref(), place);
                }
                shown = super::super::plan::plan(&mut host).await.unwrap().text;
                if shown.contains("sent back") {
                    break;
                }
            }
            let retry = "flume retry bolt--the-bolt --submission --repository /clones/rollway";
            for part in ["sent back bolt/the-bolt", words, retry] {
                assert!(shown.contains(part), "{part}: {shown}");
            }
            let (said, outcome) = followed(&mut host).await;
            assert!(said.contains(words) && said.contains(retry), "{said}");
            assert!(
                said.ends_with("landed    bolt/the-bolt  ccccccc on main\n"),
                "{said}"
            );
            done(outcome);
            assert_eq!(world.calls("retry").len(), 1);
        });
    }

    /// The bolt `the-bolt` whose merge failed and whose first fix has
    /// `ended` so, and which waits on its caller for `why`.
    fn mended(ended: &str, why: Option<&str>) -> Value {
        json!({
            "submission": {"read": {"found": {"submission": {
                "id": "3", "state": {"failed": {"words": "#3 failed on main."}},
            }}}},
            "fixes": [{
                "number": 1, "name": "the-bolt-1", "place": FIX,
                "cause": {"failed": {"submission": "3"}}, "ended": ended,
            }],
            "waiting_on": why.map(|why| json!({"act": "retry", "why": why})),
        })
    }

    /// A bolt that Sluice sends back is mended by the fix that flume
    /// launches: the fix is followed as a piece, its question among its
    /// lines, and once it has landed the merge is asked for again.
    #[test]
    fn a_bolt_sent_back_that_its_fix_mends() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_unit(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            let live = Step::Is(mended("live", None));
            let steps = [
                Step::Fixes(mended("live", None)),
                live.clone(),
                live.clone(),
                live,
                Step::Is(mended("landed", Some("unsubmitted"))),
                queued("4", json!("under_test")),
                Step::Lands(C),
            ];
            world.goes("bolt--the-bolt", &steps);
            let asks = Step::Is(json!({"waiting_on": {
                "act": "retry", "stage": "fix", "why": "answer", "words": "Which one holds?",
            }}));
            world.goes(FIX, &[asks, works(2), Step::Lands(B)]);

            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   bolt/the-bolt  from main\n\
                 started   first  from bolt/the-bolt\n\
                 landed    first  aaaaaaa on bolt/the-bolt\n\
                 merging   bolt/the-bolt  each unit has ended, so Sluice is asked to merge it\n\
                 sent back bolt/the-bolt  #3 failed on main.\n\
                 waits     fix/the-bolt-1  at fix  Which one holds?: \
                 flume retry /places/fix--the-bolt-1 --stage fix --words \"<your answer>\" --repository /clones/rollway\n\
                 code      fix/the-bolt-1  a Claude works\n\
                 landed    fix/the-bolt-1  bbbbbbb on bolt/the-bolt\n\
                 merging   bolt/the-bolt  each unit has ended, so Sluice is asked to merge it\n\
                 checks    bolt/the-bolt  Sluice tests it\n\
                 landed    bolt/the-bolt  ccccccc on main\n"
            );
            done(outcome);
            assert_eq!(world.calls("retry").len(), 2);
        });
    }

    /// Where the pass after the last unit's landing does not learn that
    /// nobody asked for the bolt's merge, the look that learns it leads to
    /// the ask.
    #[test]
    fn a_merge_that_a_pass_did_not_know_of() {
        for why in [Some("flume status took too long"), None] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                one_unit(&host).await;
                world.goes("change--first", &[Step::Lands(A)]);
                world.goes("bolt--the-bolt", &[Step::Unasked(why), Step::Lands(C)]);
                let follow = followed(&mut host);
                let hour = Duration::from_secs(3600);
                let (said, outcome) = tokio::time::timeout(hour, follow).await.unwrap();
                assert!(
                    said.ends_with("landed    bolt/the-bolt  ccccccc on main\n"),
                    "{said}"
                );
                done(outcome);
                assert_eq!(world.calls("retry").len(), 1);
            });
        }
    }

    /// A read of flume's records that fails at the start of a later pass is
    /// said once, and the follow goes on; at the first pass it ends it.
    #[test]
    fn a_later_pass_that_cannot_read_flume() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.goes("chore--tidy", &[Step::Lands(A)]);
            world.0.lock().unwrap().slow = Some(1);
            let (said, outcome) = followed(&mut host).await;
            assert_eq!((said.as_str(), outcome.is_err()), ("", true));

            // The first pass reads twice, and the look after it once.
            world.0.lock().unwrap().slow = Some(5);
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   tidy  from main\n\
                 not recorded flume's store  the store is held\n\
                 landed    tidy  aaaaaaa on main\n"
            );
            done(outcome);
        });
    }

    /// A bolt whose kind no lock records starts nothing: the follow ends
    /// and names the command that locks it.
    #[test]
    fn a_bolt_whose_kind_is_not_locked() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            world.0.lock().unwrap().unlocked = true;
            let (_, outcome) = followed(&mut host).await;
            let Err(Refused::Words(words)) = outcome else {
                panic!("{outcome:?}");
            };
            let lock = "flume kinds lock --host rollway/plan@2 rollway/bolt@1";
            assert!(words.contains(lock), "{words}");
            assert_eq!(world.launched(), Vec::<String>::new());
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

    /// A manual bolt whose head moved after its yes asks for a new yes, of
    /// the head that it has now.
    #[test]
    fn a_manual_bolt_whose_head_moved_after_its_yes() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            let policy = json!({"bolt": id(0xb1), "policy": "manual", "by": support::PLACE, "at": support::AT});
            support::write(&host, "v2.BoltPolicySet", policy).await;
            let yes = json!({
                "bolt": id(0xb1), "artifact": A, "approver": "mbr-ada", "at": support::AT,
            });
            let yes = support::signed_by(&support::a_key(), yes);
            support::write(&host, "v2.BoltApproved", yes).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            let words = left(followed(&mut host).await.1);
            let yes = format!("rollway approve --bolt the-bolt --artifact {B}");
            assert!(words.contains(&yes), "{words}");
            assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());
        });
    }

    /// A yes that does not verify, of a unit in a new bolt: a follow asks
    /// for no place, ends and names the unit.
    #[test]
    fn a_unit_whose_approval_does_not_verify() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let (proposal, bolt) = (id(0xa1), id(0xb1));
            let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
            support::made(&host, &proposal, &[made_bolt(&bolt, "the-bolt")], &units).await;
            let mut yes = support::yes_of(&host, &proposal, &support::a_key()).await;
            yes["notes"] = json!("Another's.");
            support::commit(&kit, "v5.ProposalAnswered", yes).await;
            let words = left(followed(&mut host).await.1);
            assert!(words.contains("does not verify"), "{words}");
            assert_eq!(world.calls("launch"), Vec::<Vec<String>>::new());
        });
    }

    /// A yes that does not verify drops a bolt's last queued unit: the merge
    /// is not asked for, and the follow names the bolt.
    #[test]
    fn a_bolt_that_a_yes_which_does_not_verify_changed() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            let mut second = unit(&id(0xc2), Some(&id(0xb1)), "second", &[&id(0xc1)]);
            second["does"] = json!("drop");
            let proposal = id(0xa2);
            support::made(&host, &proposal, &[], &[second]).await;
            let mut yes = support::yes_of(&host, &proposal, &support::a_key()).await;
            yes["notes"] = json!("Another's.");
            support::commit(&kit, "v5.ProposalAnswered", yes).await;
            let words = left(followed(&mut host).await.1);
            assert!(words.contains("ask for its merge yourself"), "{words}");
            assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());
        });
    }

    /// The words of a follow that ends with something left.
    fn left(outcome: Outcome) -> String {
        match outcome {
            Err(Refused::Words(words)) => words,
            outcome => panic!("{outcome:?}"),
        }
    }

    /// A held bolt whose units have landed is still open: the follow does
    /// not end done, and names it.
    #[test]
    fn a_held_bolt_whose_units_have_landed() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_unit(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            super::super::run::run(&mut host, None).await.unwrap();
            let _ = flume::status(&world, "/clones/rollway".as_ref(), "change--first");
            let held = json!({"bolt": id(0xb1), "by": support::PLACE, "at": support::AT});
            support::write(&host, "v1.BoltHeld", held).await;
            let words = left(followed(&mut host).await.1);
            assert!(words.contains("bolt/the-bolt: it is held"), "{words}");
        });
    }

    /// A started unit whose place ended done is said by each pass after,
    /// with what to do, and a follow ends and names it, however often it is
    /// started, though later runs moved Rollway's position past the end.
    #[test]
    fn a_unit_whose_place_ended_done() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let pieces = [no_bolt(&id(0xc1), "asks"), no_bolt(&id(0xc2), "tidy")];
            approved(&host, id(0xa1), &[], &pieces).await;
            world.goes("chore--asks", &[Step::Done]);
            world.goes("chore--tidy", &[works(1), works(1), Step::Lands(A)]);
            let todo = "propose its work again under another name";
            for _ in 0..2 {
                let (said, outcome) = followed(&mut host).await;
                assert_eq!(said.matches("not recorded asks").count(), 1, "{said}");
                let words = left(outcome);
                for part in ["asks: its place ended done", todo] {
                    assert!(words.contains(part), "{part}: {words}");
                }
            }
            let answer = super::super::run::run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["unrecorded"][0]["name"], "asks");
            assert!(answer.text.contains(todo), "{}", answer.text);
        });
    }

    /// The command that starts a bolt's dropped place again runs in any
    /// folder: it names the repository, the drive and the recipient.
    #[test]
    fn a_bolt_whose_place_was_dropped() {
        for (given, named) in [(None, "rollway"), (Some("a/role"), "a/role")] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                one_unit(&host).await;
                super::super::run::run(&mut host, None).await.unwrap();
                world
                    .0
                    .lock()
                    .unwrap()
                    .end("bolt--the-bolt", "dropped", None);
                let answer = super::super::run::run(&mut host, given).await.unwrap();
                let command = format!(
                    "flume launch --kind rollway/bolt --name the-bolt \
                     --repository /clones/rollway --drive local --recipient {named}"
                );
                assert_eq!(answer.json["bolts"][0]["command"], command);
            });
        }
    }

    /// A plan with nothing to run, beside a proposal that waits: the follow
    /// ends and names the command that shows it.
    #[test]
    fn a_proposal_that_still_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = host(&kit);
            support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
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
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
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
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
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
