//! `rollway planning walk` and `rollway planning propose`, a planning run's
//! command stages, and those of its version 3: `find`, which writes all that
//! the run's models are given and says which runs next, and `change`, which
//! checks the session's new work and the small model's answers and proposes
//! both. Each is on the brief that its launch gives as its parameters' file
//! (a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets;
//! a-planning-launch-reads-the-drive-only-through-its-brief). Each takes
//! its drive from the brief alone, reads the drive's store once, and
//! commits its one file in the folder that it runs in. The run's place is
//! the brief's, else the one that flume names for the run
//! (a-command-stage-is-given-its-places-id). A run ends short where the
//! store holds an act that nothing can judge, and says why: it neither joins
//! work to what may be approved nor says that nothing is to build.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use livestore_schema::Event as _;
use rollway_brief::Brief;
use rollway_rules::Change;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use time::OffsetDateTime;
use weir_resident::children::Run;
use weir_resident::store::DriveId;

use super::{moment, Answer, Outcome, Refused};
use crate::boom;
use crate::draft::is_id;
use crate::events::{v1, Event};
use crate::flume;
use crate::pages;
use crate::planning::acts::{self, Acts, Against, Amending, Composed, Failed};
use crate::planning::answered::{self, Answered, ANSWERED};
use crate::planning::answers::{self, Checked, Clash, Kind};
use crate::planning::change::{self as plan_change, PlanFile, Refusals};
use crate::planning::commit::{
    self, ANSWERS, CLASHES, FOUND, GIVEN, PLAN, PLANNED, PROPOSED, QUESTIONS, REFUSED, SETTLED,
};
use crate::planning::find::{self, Changed, Found, Next, Sorted, Supersedes};
use crate::planning::given::{self, Drive, Giving};
use crate::planning::kinds::Runs;
use crate::planning::open::{MembersChange, OpenPlan};
use crate::planning::reasons::{self, Left, Planned};
use crate::planning::started::{self, resting, Started};
use crate::planning::walk::{self, record_name, Questions};
use crate::store::drive_store::{Reading, WriteError};
use crate::store::DriveStore;

/// The variable in which flume gives a command stage's run its place's id
/// (a-command-stage-is-given-its-places-id).
pub const FLUME_PLACE_ID: &str = "FLUME_PLACE_ID";

/// What a planning command reads from the host beside its brief.
pub struct Planning {
    /// The folder that the command runs in, the place's tree.
    pub folder: PathBuf,
    /// The store of the drive that a brief names, made once the brief
    /// reads, or why the computer has no such drive.
    pub stores: Box<dyn Fn(DriveId) -> Result<DriveStore, Refused>>,
    /// The clock: the moment now, in UTC.
    pub clock: Box<dyn Fn() -> OffsetDateTime>,
    /// The source of the ids that Rollway gives.
    pub ids: Box<dyn FnMut() -> Result<String, String>>,
    /// The git that commits a run's file.
    pub git: PathBuf,
    /// The value of [`FLUME_PLACE_ID`], the run's place where its brief
    /// names none, an empty one passed over.
    pub place: Option<String>,
    /// The call that runs `boom`, from which version 3 reads each due rule
    /// whole, and `flume`, which says the kinds that can run.
    pub run: Box<dyn Run>,
}

/// The brief of the file `file`, with the run's place that flume gives where
/// it names none, and the store of the drive that it names. A place of
/// flume's that is no id is refused before the store is made.
fn briefed(planning: &Planning, file: &Path) -> Result<(Brief, DriveStore), Refused> {
    let text = std::fs::read_to_string(file).map_err(|error| {
        Refused::InvalidInput(format!("the brief {} is not read: {error}", file.display()))
    })?;
    let mut brief = rollway_brief::read(&text).map_err(Refused::InvalidInput)?;
    if brief.place.is_none() {
        brief.place = planning.place.clone().filter(|place| !place.is_empty());
        if let Some(place) = brief.place.as_ref().filter(|place| !is_id(place)) {
            return Err(Refused::InvalidInput(format!(
                "{FLUME_PLACE_ID} is {place:?}, not a place's id of 32 lowercase hexadecimal digits"
            )));
        }
    }
    let drive = DriveId::new(&brief.drive)
        .map_err(|error| Refused::InvalidInput(format!("the brief's drive: {error}")))?;
    let store = (planning.stores)(drive)?;
    Ok((brief, store))
}

/// `count` of `one`, with its plural where it is not 1.
fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// Walks the brief of the file `file` over the plan that its drive's store
/// holds, and commits the questions, the next elaborations, the claims
/// unplanned and the units in flight to `.rollway-planning/questions.json`.
pub async fn walk(planning: &mut Planning, file: &Path) -> Outcome {
    let (brief, store) = briefed(planning, file)?;
    let (standing, count, answers) = store
        .reading(|reading| {
            reading.judged()?;
            Ok((
                reading.standing()?,
                reading.count()?,
                reading.part_answers()?,
            ))
        })
        .await
        .map_err(Refused::Words)?;
    let walked = walk::walk(&brief, &standing, count, &answers);
    let asked = counted(walked.questions.len(), "question", "questions");
    let committed = commit::committed(
        &planning.git,
        &planning.folder,
        QUESTIONS,
        &walked,
        &format!("ask {asked} of the plan"),
    )
    .map_err(Refused::Words)?;

    let mut text = String::new();
    let mut repositories = Vec::new();
    for repository in &brief.repositories {
        let name = &repository.repository;
        let asked = walked
            .questions
            .iter()
            .filter(|question| question.repository == *name)
            .count();
        text.push_str(&format!(
            "asked {} of {name}\n",
            counted(asked, "question", "questions")
        ));
        repositories.push(json!({"repository": name, "questions": asked}));
    }
    for due in &walked.elaborations {
        text.push_str(&format!(
            "next elaboration of {}, run as {}: {}\n",
            due.intents.join(" and "),
            due.kind,
            due.subject
        ));
    }
    for unplanned in &walked.unplanned {
        text.push_str(&format!(
            "unplanned in {}: {}, as {}\n",
            unplanned.repository, unplanned.claim, unplanned.why
        ));
    }
    for unit in &walked.in_flight {
        text.push_str(&format!(
            "in flight in {}: unit {} names {}, not {}\n",
            unit.repository, unit.unit, unit.names, unit.claim
        ));
    }
    text.push_str(&format!("committed {committed}\n"));
    Ok(Answer::new(
        pages::plain(&text),
        json!({
            "repositories": repositories,
            "elaborations": walked.elaborations,
            "unplanned": walked.unplanned,
            "in_flight": walked.in_flight,
            "committed": committed,
        }),
    ))
}

/// What a run proposed or wrote: the proposal, each change joined to a
/// waiting proposal, each new bolt's owner, each proposal's parts set, each
/// started unit's amendment, and each next elaboration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposed {
    /// The proposal made, by its id, or none.
    pub proposal: Option<String>,
    /// Each change joined to a waiting proposal.
    pub changes: Vec<Joined>,
    /// Each new bolt's owner set.
    #[serde(default)]
    pub owners: Vec<ProposedOwner>,
    /// Each parts set, by its proposal and the change that it follows.
    #[serde(default)]
    pub parts: Vec<ProposedParts>,
    /// Each amendment of a started unit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amendments: Vec<WrittenAmendment>,
    /// Each next elaboration proposed.
    pub elaborations: Vec<ProposedElaboration>,
}

/// A new bolt's owner set: the bolt, the member or none, where it came
/// from, and its intent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposedOwner {
    pub bolt: String,
    pub owner: Option<String>,
    pub from: String,
    pub intent: Option<String>,
}

/// A change joined to a waiting proposal, by the proposal and its number.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Joined {
    pub proposal: String,
    pub number: u64,
}

/// A proposal's parts set, by the proposal and the change that it follows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposedParts {
    pub proposal: String,
    pub change: u64,
}

/// An amendment of a started unit, by its id, with the unit and the launch of
/// the attempt that it is of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WrittenAmendment {
    pub unit: String,
    pub launch: String,
    pub amendment: String,
}

/// A next elaboration proposed, with its subject, its intents and its kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposedElaboration {
    pub elaboration: String,
    pub subject: String,
    pub intents: Vec<String>,
    pub kind: String,
}

impl Proposed {
    /// Takes the written event `event` into what was proposed.
    fn take(&mut self, event: &Event) {
        let args = event.args();
        let text = |field: &str| args[field].as_str().unwrap_or_default().to_owned();
        match event.name() {
            v1::ProposalMade::NAME => self.proposal = Some(text("proposal")),
            v1::ProposalChanged::NAME => self.changes.push(Joined {
                proposal: text("proposal"),
                number: args["number"].as_u64().unwrap_or_default(),
            }),
            v1::ProposalPartsSet::NAME => self.parts.push(ProposedParts {
                proposal: text("proposal"),
                change: args["change"].as_u64().unwrap_or_default(),
            }),
            v1::WorkAttemptAmended::NAME => self.amendments.push(WrittenAmendment {
                unit: text("unit"),
                launch: text("launch"),
                amendment: args["amendment"]["id"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            }),
            v1::BoltOwnerSet::NAME => self.owners.push(ProposedOwner {
                bolt: text("bolt"),
                owner: args["owner"].as_str().map(str::to_owned),
                from: text("from"),
                intent: args["intent"].as_str().map(str::to_owned),
            }),
            v1::ElaborationProposed::NAME => self.elaborations.push(ProposedElaboration {
                elaboration: text("elaboration"),
                subject: text("subject"),
                intents: args["intents"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|intent| intent.as_str().map(str::to_owned))
                    .collect(),
                kind: text("kind"),
            }),
            _ => {}
        }
    }

    /// What was proposed, in words.
    fn words(&self) -> String {
        let mut parts = Vec::new();
        if self.proposal.is_some() {
            parts.push("1 proposal".to_owned());
        }
        if !self.changes.is_empty() {
            parts.push(counted(
                self.changes.len(),
                "joined change",
                "joined changes",
            ));
        }
        if !self.owners.is_empty() {
            parts.push(counted(self.owners.len(), "bolt's owner", "bolts' owners"));
        }
        if !self.parts.is_empty() {
            parts.push(counted(self.parts.len(), "parts set", "parts sets"));
        }
        if !self.amendments.is_empty() {
            let count = self.amendments.len();
            parts.push(counted(count, "amendment", "amendments"));
        }
        if !self.elaborations.is_empty() {
            parts.push(counted(
                self.elaborations.len(),
                "next elaboration",
                "next elaborations",
            ));
        }
        match parts.as_slice() {
            [] => "nothing".to_owned(),
            [one] => one.clone(),
            [first @ .., last] => format!("{} and {last}", first.join(", ")),
        }
    }
}

/// What `clashes.json` holds: each clash, and what the run wrote before a
/// refusal by the store.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clashed {
    pub clashes: Vec<Clash>,
    pub written: Proposed,
}

/// The walk's questions of this run, of the drive that `brief` names.
fn questions(planning: &Planning, brief: &Brief) -> Result<Questions, Refused> {
    let walked: Questions = run_json(&planning.folder, QUESTIONS)?.ok_or_else(|| {
        Refused::InvalidInput(format!(
            "{} is not there: the walk commits it before the run proposes",
            commit::path(QUESTIONS)
        ))
    })?;
    of_the_drive(&walked.drive, QUESTIONS, brief)?;
    Ok(walked)
}

/// Refuses the run's file `file` where it is of another drive, `drive`, than
/// `brief`.
fn of_the_drive(drive: &str, file: &str, brief: &Brief) -> Result<(), Refused> {
    if drive == brief.drive {
        return Ok(());
    }
    Err(Refused::InvalidInput(format!(
        "{} is of the drive {drive}, and the brief names {}",
        commit::path(file),
        brief.drive
    )))
}

/// A run's proposal composed against the drive's store as one read gave
/// it: the acts to write, or the clashes.
pub struct Composition {
    store: DriveStore,
    composed: Result<Acts, Vec<Clash>>,
}

/// Reads the brief of the file `file`, the walk's questions, the answers
/// and the settled answers of the run's folder, and the store of the
/// brief's drive once, and composes and judges the acts that the answers
/// give.
pub async fn compose(planning: &mut Planning, file: &Path) -> Result<Composition, Refused> {
    let (brief, store) = briefed(planning, file)?;
    let walked = questions(planning, &brief)?;
    let read = |name: &str| commit::read(&planning.folder, name).map_err(Refused::Words);
    let answers = read(ANSWERS)?;
    let settled = read(SETTLED)?;
    let (standing, acts, part_answers) = store
        .reading(|reading| {
            reading.judged()?;
            Ok((
                reading.standing()?,
                reading.acts()?,
                reading.part_answers()?,
            ))
        })
        .await
        .map_err(Refused::Words)?;
    let composed = match answers::checked(
        &brief,
        &walked,
        answers.as_deref(),
        settled.as_deref(),
        &standing,
        None,
        &BTreeSet::new(),
    ) {
        Err(clashes) => Err(clashes),
        Ok(checked) => {
            let at = moment((planning.clock)());
            let against = Against {
                standing: &standing,
                maker: &acts.maker(None),
                at: &at,
                ids: &mut *planning.ids,
            };
            match acts::composed(&brief, &walked, &checked, against) {
                Ok(composed) => {
                    let plans = brief.repositories.iter();
                    let plans = plans
                        .map(|due| OpenPlan::of(&standing, &due.repository, &part_answers))
                        .collect::<Vec<_>>();
                    let none = Supersedes::new();
                    let (due, unplanned) =
                        find::due(&brief, &plans, (&[], &BTreeSet::new()), &none);
                    let whole = find::planned_whole(&brief, &due, &unplanned, &walked, &[]);
                    Ok(with_planned(composed, whole, &brief, &at))
                }
                Err(Failed::Clashes(clashes)) => Err(clashes),
                Err(Failed::Words(words)) => return Err(Refused::Words(words)),
            }
        }
    };
    Ok(Composition { store, composed })
}

/// `composed` with the event of the repositories that `whole` names, planned
/// to its entry of Boom's store. It is the last act of the run's last write,
/// or a write by itself where the run proposes nothing, so the store holds it
/// only once it holds all that the run proposed.
fn with_planned(
    mut acts: Acts,
    whole: Option<(u64, Vec<String>)>,
    brief: &Brief,
    at: &str,
) -> Acts {
    let Some((point, repositories)) = whole else {
        return acts;
    };
    let composed = &mut acts.composed;
    let event = v1::RepositoriesPlanned {
        at: at.to_owned().into(),
        // A brief that reads gives no greater one.
        boom_point: i64::try_from(point).unwrap_or(i64::MAX).into(),
        no_work: Vec::new(),
        place: brief.place.clone(),
        repositories: repositories.into_iter().map(Into::into).collect(),
    };
    composed.push(Composed {
        event: event.into(),
        questions: Vec::new(),
        write: composed.last().map_or(0, |last| last.write),
    });
    acts
}

/// The writes of `composed`, in order: the acts of each write that the
/// composition gives them, so that a new proposal, its bolts' owners and
/// its parts set are one write, all of one waiting proposal's joined
/// changes, their bolts' owners and its parts set are one write, the amendments
/// of started units are one, and each next elaboration a write of its own
/// (a-planning-run-gives-each-new-bolt-its-owner-as-it-proposes-it;
/// a-unit-is-in-the-part-of-each-owner-of-its-intents).
fn writes(composed: &[Composed]) -> Vec<&[Composed]> {
    let mut writes: Vec<&[Composed]> = Vec::new();
    let mut start = 0;
    for (at, act) in composed.iter().enumerate() {
        if at > start && act.write != composed[start].write {
            writes.push(&composed[start..at]);
            start = at;
        }
    }
    if start < composed.len() {
        writes.push(&composed[start..]);
    }
    writes
}

/// The run's files that its acts are composed from.
const FROM: [&str; 5] = [FOUND, QUESTIONS, ANSWERS, SETTLED, PLAN];

/// What `proposed.json` holds: what the run proposed, and each write of it,
/// so that the step run again ends what it began and proposes nothing twice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Kept {
    #[serde(flatten)]
    proposed: Proposed,
    /// The hash of each file that the acts were composed from.
    from: BTreeMap<String, String>,
    /// The acts, those of one write of the store together.
    writes: Vec<Vec<KeptAct>>,
    /// One line for each elaboration that waits or is open by the name of a
    /// due one, which the run then left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    already_there: Vec<String>,
}

/// An act of a run, with the numbers of the questions that it answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct KeptAct {
    name: String,
    args: Value,
    questions: Vec<u32>,
}

impl Kept {
    /// The events of each write, with each event's questions.
    #[allow(clippy::type_complexity)]
    fn events(&self) -> Result<Vec<(Vec<Event>, Vec<Vec<u32>>)>, String> {
        let event = |act: &KeptAct| {
            Event::write(&act.name, act.args.clone())
                .map_err(|why| format!("{} holds no {}: {why}", commit::path(PROPOSED), act.name))
        };
        let writes = self.writes.iter().map(|acts| {
            let events = acts.iter().map(event).collect::<Result<_, _>>()?;
            Ok((
                events,
                acts.iter().map(|act| act.questions.clone()).collect(),
            ))
        });
        writes.collect()
    }
}

/// What this run proposed from the same files before, or none where it
/// proposed nothing yet: a run that failed before its first write reached the
/// store composes its acts again, over the plan as it stands now.
async fn kept(planning: &Planning, store: &DriveStore) -> Result<Option<Kept>, Refused> {
    let Some(text) = commit::read(&planning.folder, PROPOSED).map_err(Refused::Words)? else {
        return Ok(None);
    };
    // One of an older Rollway names no files and no writes.
    let Ok(kept) = serde_json::from_str::<Kept>(&text) else {
        return Ok(None);
    };
    let from = commit::hashes(&planning.git, &planning.folder, &FROM).map_err(Refused::Words)?;
    if kept.from != from {
        return Ok(None);
    }
    let writes = kept.events().map_err(Refused::InvalidInput)?;
    let Some((first, _)) = writes.first() else {
        return Ok(Some(kept));
    };
    let is_begun = store.reading(|reading| reading.holds(&first[0])).await;
    Ok(is_begun.map_err(Refused::Words)?.then_some(kept))
}

/// Writes the acts of `composition` through the drive's store, each write
/// judged again at the head and committed whole, and commits
/// `proposed.json`; or, where the answers clash or the store refuses an
/// act, commits `clashes.json`, naming the refused act and what the run
/// wrote before it, and exits 3. A next elaboration whose name another run took
/// meanwhile is left out of its write, and the rest is written.
pub async fn write(planning: &mut Planning, composition: Composition) -> Outcome {
    let Acts {
        composed,
        already_there,
    } = match composition.composed {
        Err(clashes) => return clashed(planning, clashes, Proposed::default(), None),
        Ok(acts) => acts,
    };
    let kept_act = |act: &Composed| KeptAct {
        name: act.event.name().to_owned(),
        args: act.event.args(),
        questions: act.questions.clone(),
    };
    let writes = writes(&composed).into_iter();
    let kept = Kept {
        proposed: Proposed::default(),
        from: commit::hashes(&planning.git, &planning.folder, &FROM).map_err(Refused::Words)?,
        writes: writes
            .map(|acts| acts.iter().map(kept_act).collect())
            .collect(),
        already_there,
    };
    // On the disk before the store takes an act, so that a run which stops
    // between the two finds its own acts.
    commit::put(&planning.folder, PROPOSED, &commit::pretty(&kept)).map_err(Refused::Words)?;
    write_kept(planning, &composition.store, kept).await
}

/// The events of one write that the store of `reading` does not hold, by their
/// places in it. A write is in the store whole or not at all, and an amendment
/// is known by its own id, so that none is there twice.
fn missing(reading: &Reading<'_>, events: &[Event]) -> Result<Vec<usize>, String> {
    let id = |event: &Event| {
        let is_amendment = event.name() == v1::WorkAttemptAmended::NAME;
        let id = is_amendment.then(|| event.args()["amendment"]["id"].clone())?;
        id.as_str().map(str::to_owned)
    };
    if id(&events[0]).is_none() {
        let is_held = reading.holds(&events[0])?;
        return Ok((0..events.len()).filter(|_| !is_held).collect());
    }
    let held = reading.amendments()?;
    let mut missing = Vec::new();
    for (at, event) in events.iter().enumerate() {
        let is_held = match id(event) {
            Some(id) => held.iter().any(|held| held.amendment.id == id),
            None => reading.holds(event)?,
        };
        if !is_held {
            missing.push(at);
        }
    }
    Ok(missing)
}

/// Writes those of `events`, one write, that the store does not hold. A
/// refusal names the refused event by its place in `events`.
async fn write_missing(store: &DriveStore, events: &[Event]) -> Result<(), WriteError> {
    let missing = store.reading(|reading| missing(reading, events)).await;
    let missing = missing.map_err(WriteError::Failed)?;
    if missing.is_empty() {
        return Ok(());
    }
    let to_write: Vec<Event> = missing.iter().map(|at| events[*at].clone()).collect();
    match store.write_all(&to_write).await {
        Ok(_) => Ok(()),
        Err(WriteError::Refused { event, refusal }) => Err(WriteError::Refused {
            event: missing[event],
            refusal,
        }),
        Err(failed) => Err(failed),
    }
}

/// Writes each write of `kept` that the store does not hold, and commits
/// what the run proposed, as [`write`] says.
async fn write_kept(planning: &Planning, store: &DriveStore, mut kept: Kept) -> Outcome {
    let mut written = Proposed::default();
    let mut refused = Vec::new();
    let writes = kept.events().map_err(Refused::InvalidInput)?;
    'writes: for (number, (mut events, mut questions)) in writes.into_iter().enumerate() {
        while !events.is_empty() {
            match write_missing(store, &events).await {
                Ok(()) => {
                    for event in &events {
                        written.take(event);
                    }
                    break;
                }
                Err(WriteError::Refused { event, refusal })
                    if acts::is_already_there(events[event].name(), &refusal) =>
                {
                    let standing = store.reading(|reading| reading.standing()).await;
                    let standing = standing.map_err(Refused::Words)?;
                    let line = acts::already_there(&standing, &events[event].args(), &refusal);
                    if !kept.already_there.contains(&line) {
                        kept.already_there.push(line);
                    }
                    events.remove(event);
                    questions.remove(event);
                    kept.writes[number].remove(event);
                }
                Err(WriteError::Refused { event, refusal }) => {
                    refused.push(Clash {
                        clash: Kind::Refused,
                        questions: questions[event].clone(),
                        act: Some(events[event].name().to_owned()),
                        rule: Some(acts::rule_word(&refusal)),
                        words: format!("the store refuses it at its head: {}", refusal.words),
                    });
                    break 'writes;
                }
                Err(WriteError::Failed(words)) => {
                    return Err(Refused::Words(format!(
                        "{} is not written: {words}; the run wrote {} before it",
                        events[0].name(),
                        written.words()
                    )));
                }
            }
        }
    }
    kept.writes.retain(|acts| !acts.is_empty());
    kept.proposed = written.clone();
    if refused.is_empty() {
        proposed(planning, &kept)
    } else {
        clashed(planning, refused, written, Some(&kept))
    }
}

/// Commits `kept`, what the run proposed, and says it.
fn proposed(planning: &Planning, kept: &Kept) -> Outcome {
    let written = &kept.proposed;
    let committed = commit::committed(
        &planning.git,
        &planning.folder,
        PROPOSED,
        kept,
        &format!("propose {}", written.words()),
    )
    .map_err(Refused::Words)?;
    let mut text = String::new();
    if let Some(proposal) = &written.proposal {
        text.push_str(&format!("proposal {proposal} is made\n"));
    }
    for joined in &written.changes {
        text.push_str(&format!(
            "change {} of proposal {} is made\n",
            joined.number, joined.proposal
        ));
    }
    for owner in &written.owners {
        match &owner.owner {
            Some(member) => text.push_str(&format!(
                "bolt {} is owned by {member}, from {}\n",
                owner.bolt, owner.from
            )),
            None => text.push_str(&format!(
                "bolt {} has no owner, from {}\n",
                owner.bolt, owner.from
            )),
        }
    }
    for set in &written.parts {
        text.push_str(&format!(
            "the parts of proposal {} are set at change {}\n",
            set.proposal, set.change
        ));
    }
    for one in &written.amendments {
        text.push_str(&format!(
            "the amendment {} of the unit {} is written\n",
            one.amendment, one.unit
        ));
    }
    for elaboration in &written.elaborations {
        text.push_str(&format!(
            "next elaboration {} of {} waits, to run as {}: {}\n",
            elaboration.elaboration,
            elaboration.intents.join(" and "),
            elaboration.kind,
            elaboration.subject
        ));
    }
    for line in &kept.already_there {
        text.push_str(&format!("{line}\n"));
    }
    text.push_str(&format!("committed {committed}\n"));
    let mut json = json!(written);
    json["committed"] = json!(committed);
    if !kept.already_there.is_empty() {
        json["already_there"] = json!(kept.already_there);
    }
    Ok(Answer::new(pages::plain(&text), json))
}

/// Commits `clashes` with what the run wrote before them, and `kept`, its
/// acts, where the store refused one of them, and says each: exit 3.
fn clashed(
    planning: &Planning,
    clashes: Vec<Clash>,
    written: Proposed,
    kept: Option<&Kept>,
) -> Outcome {
    let clashed = Clashed { clashes, written };
    let mut files = vec![(CLASHES, commit::pretty(&clashed))];
    files.extend(kept.map(|kept| (PROPOSED, commit::pretty(kept))));
    let count = counted(clashed.clashes.len(), "clash", "clashes");
    commit::committed_all(
        &planning.git,
        &planning.folder,
        &files,
        &format!("name {count} of the answers"),
    )
    .map_err(Refused::Words)?;
    let committed = commit::path(CLASHES);
    let mut text =
        format!("rollway: the answers clash, as {committed} names for the larger model:\n");
    for clash in &clashed.clashes {
        let kind = serde_json::to_value(clash.clash).unwrap_or_default();
        let questions: Vec<String> = clash.questions.iter().map(u32::to_string).collect();
        text.push_str(&format!(
            "  {} (questions {}): {}\n",
            kind.as_str().unwrap_or_default(),
            if questions.is_empty() {
                "none".to_owned()
            } else {
                questions.join(", ")
            },
            clash.words
        ));
    }
    if clashed.written != Proposed::default() {
        text.push_str(&format!(
            "the run wrote {} before the store refused an act\n",
            clashed.written.words()
        ));
    }
    let mut json = json!(clashed);
    json["committed"] = json!(committed);
    Err(Refused::Clashes { words: text, json })
}

/// What version 3's commands read of the drive's store at once.
struct Held {
    standing: rollway_rules::Standing,
    point: u64,
    answers: Vec<crate::store::tables::PartAnswerColumns>,
    acts: rollway_rules::signed::Maker,
    members: Vec<MembersChange>,
    /// Each amendment of a unit's attempt that the store holds.
    amended: Vec<v1::WorkAttemptAmended>,
    /// Each unit's last start, by the unit's id.
    starts: BTreeMap<String, rollway_rules::records::Started>,
    /// What a person answered each run whose proposal keeps it, in words, by
    /// the proposal's id.
    answered: Vec<(String, String)>,
}

impl Held {
    async fn read(store: &DriveStore) -> Result<Held, Refused> {
        let read = |reading: &Reading<'_>| {
            reading.judged()?;
            let standing = reading.standing()?;
            let mut members = Vec::new();
            for proposal in standing.proposals.iter().filter(|each| each.waits()) {
                let id = &proposal.proposal;
                for args in reading.events(v1::ProposalChanged::NAME, "proposal", id)? {
                    // A run's change names its place.
                    if args["place"].is_string() {
                        continue;
                    }
                    let change: Change = serde_json::from_value(args["change"].clone())
                        .map_err(|error| format!("a change of {id} does not read: {error}"))?;
                    members.push(MembersChange {
                        proposal: id.clone(),
                        change,
                    });
                }
            }
            let acts = reading.acts()?;
            let mut answered = Vec::new();
            for made in reading.proposals()? {
                let links = made.reasons.iter().filter_map(|one| one.link.as_deref());
                let says = links.filter_map(|link| link.strip_prefix(ANSWERED));
                answered.extend(says.map(|says| (made.proposal.clone(), says.to_owned())));
            }
            Ok(Held {
                answered,
                standing,
                point: reading.count()?,
                answers: acts.signed(reading.part_answers()?),
                acts: acts.maker(None),
                members,
                amended: reading.amendments()?,
                starts: reading.starts()?,
            })
        };
        store.reading(read).await.map_err(Refused::Words)
    }

    /// The plan of each due repository of `brief`, in its order.
    fn plans(&self, brief: &Brief) -> Vec<OpenPlan> {
        self.plans_of(brief, &self.standing)
    }

    /// The same of `standing`, the plan with its started units as their
    /// attempts leave them.
    fn plans_of(&self, brief: &Brief, standing: &rollway_rules::Standing) -> Vec<OpenPlan> {
        let due = brief.repositories.iter();
        due.map(|due| OpenPlan::of(standing, &due.repository, &self.answers))
            .collect()
    }

    /// What a person answered earlier runs on a due repository of `brief`, each
    /// once, whatever became of the proposal that keeps it.
    fn answered(&self, brief: &Brief) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        for (proposal, says) in &self.answered {
            let is_due = self.standing.proposal(proposal).is_some_and(|made| {
                let mut due = brief.repositories.iter();
                due.any(|due| made.repositories.contains(&due.repository))
            });
            if is_due && !all.contains(says) {
                all.push(says.clone());
            }
        }
        all
    }

    /// Each started unit as its attempt leaves it, where the brief names each
    /// amendment that was refused.
    fn started(&self, brief: &Brief) -> Vec<Started> {
        let refused = brief.refused_amendments.iter().cloned().collect();
        started::started(
            &brief.drive,
            (&self.standing, &self.starts),
            &self.amended,
            &refused,
        )
    }

    /// The plan with each amendment of an ended try that planning has not answered
    /// for, where the brief names each that was refused.
    fn known(&self, brief: &Brief) -> rollway_rules::Standing {
        let refused = brief.refused_amendments.iter().cloned().collect();
        let amended = self.standing.amended_tries(&self.amended, &refused);
        self.standing.with_amended(&amended)
    }
}

/// The run's file `file` of `folder` read as `T`, or none where it is not
/// there.
fn run_json<T: serde::de::DeserializeOwned>(
    folder: &Path,
    file: &str,
) -> Result<Option<T>, Refused> {
    let Some(text) = commit::read(folder, file).map_err(Refused::Words)? else {
        return Ok(None);
    };
    serde_json::from_str(&text).map(Some).map_err(|error| {
        Refused::InvalidInput(format!("{} does not read: {error}", commit::path(file)))
    })
}

/// What the find of this run found, of the drive that `brief` names.
fn found(planning: &Planning, brief: &Brief) -> Result<Found, Refused> {
    let found: Found = run_json(&planning.folder, FOUND)?.ok_or_else(|| {
        Refused::InvalidInput(format!(
            "{} is not there: the find commits it before a session starts",
            commit::path(FOUND)
        ))
    })?;
    of_the_drive(&found.drive, FOUND, brief)?;
    Ok(found)
}

/// Commits what code refuses of the session's file, which takes the run back
/// to the session once: the exit is 4 the first time, and 1 the second, so
/// that the place waits for its caller.
fn refused(planning: &Planning, refusals: Vec<String>) -> Refused {
    let is_again = match commit::read(&planning.folder, REFUSED) {
        Ok(held) => held.is_some(),
        Err(why) => return Refused::Words(why),
    };
    let refused = Refusals {
        file: commit::path(PLAN),
        refusals,
    };
    let count = counted(refused.refusals.len(), "refusal", "refusals");
    if let Err(why) = commit::committed_all(
        &planning.git,
        &planning.folder,
        &[(REFUSED, commit::pretty(&refused))],
        &format!("name {count} of {PLAN}"),
    ) {
        return Refused::Words(why);
    }
    let committed = commit::path(REFUSED);
    let mut text = format!("{} is refused, as {committed} says:\n", refused.file);
    for refusal in &refused.refusals {
        text.push_str(&format!("  {refusal}\n"));
    }
    if is_again {
        return Refused::Words(text);
    }
    let mut json = json!(refused);
    json["committed"] = json!(committed);
    Refused::Goes {
        words: text,
        json,
        exit: 4,
    }
}

/// What Boom gives of the drive's constitution and context map, and of each
/// due rule of `found` with its narratives, and of each rule that a question
/// of `packets` gives. One of these rules that Boom does not give whole stops
/// the run, which names it.
fn from_boom(
    run: &dyn Run,
    brief: &Brief,
    due: &[find::Due],
    plans: &[OpenPlan],
    packets: &Questions,
) -> Result<Drive, String> {
    let of = brief.drive.as_str();
    let mut drive = Drive::default();
    let (needed, of_units) = find::cited(due, plans, packets);
    for cited in needed {
        let whole = boom::whole(run, &cited, of).map_err(|why| {
            format!("the run stops, since Boom does not give the rule {cited} whole: {why}")
        })?;
        drive.read.insert(cited, whole);
    }
    for cited in of_units {
        // One that Boom does not give marks nothing.
        if let Ok(whole) = boom::whole(run, &cited, of) {
            drive.read.insert(cited, whole);
        }
    }

    for (cited, _) in given::served(brief, due) {
        let whole = boom::intent(run, cited, of).map_err(|why| {
            format!("the run stops, since Boom does not give the intent {cited} whole, which a due rule serves: {why}")
        })?;
        drive.intents.insert(cited.to_owned(), whole);
    }

    let mut stands: Vec<boom::Stands> = Vec::new();
    for repository in &brief.repositories {
        let repository = &repository.repository;
        let names = boom::registered(run, of)?.names_of(repository);
        let [name] = names.as_slice() else {
            return Err(format!(
                "Boom registers {repository} by {} names, and a run reads it by one: `boom repo show` gives them",
                names.len()
            ));
        };
        for claim in boom::standing(run, name, of)? {
            if !stands.contains(&claim) {
                stands.push(claim);
            }
        }
    }
    stands.sort_by(|a, b| (&a.kind, &a.name).cmp(&(&b.kind, &b.name)));
    let mut narratives = Vec::new();
    for claim in stands {
        let cited = format!("{}@{}", claim.name, claim.version);
        let into = match claim.kind.as_str() {
            "constitution" => &mut drive.constitution,
            "context" | "relationship" => &mut drive.map,
            "narrative" => &mut narratives,
            _ => continue,
        };
        into.push(cited.clone());
        let whole = boom::whole(run, &cited, of).map_err(|why| {
            format!("the run stops, since Boom does not give {cited} whole: {why}")
        })?;
        drive.read.insert(cited, whole);
    }
    for due in due {
        let Some(rule) = drive.read.get(&due.rule) else {
            continue;
        };
        let name = record_name(&due.rule);
        let goes_with = narratives.iter().filter(|cited| {
            let includes = drive.read.get(*cited);
            rule.names(record_name(cited)) || includes.is_some_and(|whole| whole.includes(name))
        });
        let goes_with = goes_with.cloned().collect();
        drive.narratives.push((due.rule.clone(), goes_with));
    }
    Ok(drive)
}

/// What each rule of `brief` superseded, where a unit in work of `plans` names a
/// claim of another name. The run stops where Boom does not say it: the rule would
/// pass for a new or a planned one beside the unit that made the older claim hold.
fn supersedes(run: &dyn Run, brief: &Brief, plans: &[OpenPlan]) -> Result<Supersedes, String> {
    let rules = find::may_supersede(brief, plans).into_iter();
    rules
        .map(|rule| {
            let older = boom::superseded(run, rule, &brief.drive).map_err(|why| {
                format!("the run stops, since Boom does not say which claims the rule {rule} superseded: {why}")
            })?;
            Ok((rule.to_owned(), older))
        })
        .collect()
}

/// The paths that the branch of each bolt in progress has changed, from the
/// clone that the run's place is a tree of, and each bolt whose branch is not
/// in it.
fn changed(planning: &Planning, plans: &[OpenPlan]) -> (Vec<Changed>, Vec<(String, String)>) {
    let git = |args: &[&str]| commit::printed(&planning.git, &planning.folder, args);
    let remote = git(&["remote", "get-url", "origin"]).unwrap_or_default();
    let (mut changed, mut unread) = (Vec::new(), Vec::new());
    for plan in plans {
        let repository = &plan.repository;
        let is_here = plans.len() == 1 || boom::is_remote_of(remote.trim(), repository);
        for bolt in find::begun(plan) {
            let refs = [
                format!("refs/remotes/origin/bolt/{bolt}"),
                format!("refs/heads/bolt/{bolt}"),
            ];
            let of = |branch: &String| {
                let since = format!("HEAD...{branch}");
                git(&["diff", "--name-only", &since])
            };
            let paths = if is_here {
                refs.iter().find_map(of)
            } else {
                None
            };
            match paths {
                Some(paths) => changed.push(Changed {
                    repository: repository.clone(),
                    bolt: bolt.to_owned(),
                    paths: paths.lines().map(str::to_owned).collect(),
                }),
                None => unread.push((repository.clone(), bolt.to_owned())),
            }
        }
    }
    (changed, unread)
}

/// The kinds of `brief` that flume on this host would run in each of
/// `repositories`: in the run's own tree where that is the repository's, else
/// in the host's clone. A run stops where flume does not say, and where no
/// kind is left in one of them.
fn able(planning: &Planning, brief: &Brief, repositories: &[&str]) -> Result<Vec<Runs>, Refused> {
    let remote = ["remote", "get-url", "origin"];
    let remote = commit::printed(&planning.git, &planning.folder, &remote).unwrap_or_default();
    let runs = repositories.iter().map(|repository| {
        let is_here =
            brief.repositories.len() == 1 || boom::is_remote_of(remote.trim(), repository);
        let folder = if is_here {
            Ok(planning.folder.clone())
        } else {
            flume::clone(&*planning.run, repository).and_then(|folder| {
                folder.ok_or_else(|| format!("the host keeps no clone of {repository}"))
            })
        };
        let runs = folder
            .and_then(|folder| Runs::of(&*planning.run, &folder, repository, &brief.kinds))
            .map_err(|why| {
                Refused::Words(format!(
                    "the run stops, since flume does not say which kinds can run in {repository}: {why}"
                ))
            })?;
        if runs.kinds.is_empty() {
            return Err(Refused::Words(format!(
                "nothing was planned, since {}",
                runs.no_work()
            )));
        }
        Ok(runs)
    });
    runs.collect()
}

/// Finds all that is due by the brief of the file `file` over the whole
/// plan, commits what the run's models are given, what it sorted and
/// marked, and the packets of changed work, and says by its exit which
/// stage runs next.
pub async fn find(planning: &mut Planning, file: &Path) -> Outcome {
    let (brief, store) = briefed(planning, file)?;
    let held = Held::read(&store).await?;
    let started = held.started(&brief);
    let known = held.known(&brief);
    let again = find::asked_of_each(&known);
    let mut standing = resting(&known, &started);
    // What the rules superseded says which units wait for them, and the plans then
    // say it.
    let plans = held.plans_of(&brief, &standing);
    let supersedes = supersedes(&*planning.run, &brief, &plans).map_err(Refused::Words)?;
    standing.newest = Some(find::newest(&brief, &standing, &supersedes));
    let plans = held.plans_of(&brief, &standing);
    let (due, unplanned) = find::due(&brief, &plans, (&started, &again), &supersedes);
    let sorted = Sorted {
        due: &due,
        started: &started,
        supersedes: &supersedes,
    };
    let mut packets = find::packets(&brief, &standing, held.point, &held.answers, &sorted);
    let drive = if due.is_empty() {
        Drive::default()
    } else {
        from_boom(&*planning.run, &brief, &due, &plans, &packets).map_err(Refused::Words)?
    };
    find::compare(&mut packets, &due, &drive.read);
    let (changed, unread) = changed(planning, &plans);
    let kinds = able(planning, &brief, &find::planned_in(&due, &packets))?;
    find::narrow(&mut packets, &kinds);
    let next = Next::of(&due, &packets);
    let marked = find::marked(&due, &plans, &drive.read, &changed);
    let found = Found {
        drive: brief.drive.clone(),
        point: held.point,
        held: find::held(&due, &packets),
        due,
        marked,
        changed,
        elaborations: packets.elaborations.clone(),
        unplanned,
        kinds,
    };
    let given = if found.due.is_empty() {
        "# What this run is given\n\nNothing is due.\n".to_owned()
    } else {
        given::text(&Giving {
            brief: &brief,
            standing: &standing,
            plans: &plans,
            found: &found,
            drive: &drive,
            members: &held.members,
            unread: &unread,
            answered: &held.answered(&brief),
        })
    };
    let rules = counted(found.due.len(), "due rule", "due rules");
    let committed = commit::committed_all(
        &planning.git,
        &planning.folder,
        &[
            (GIVEN, given),
            (FOUND, commit::pretty(&found)),
            (QUESTIONS, commit::pretty(&packets)),
        ],
        &format!("find {rules}"),
    )
    .map_err(Refused::Words)?;

    let mut text = String::new();
    for due in &found.due {
        let is = match due.is {
            find::Is::New => "new",
            find::Is::Changed => "changed",
        };
        text.push_str(&format!("{is} in {}: {}\n", due.repository, due.rule));
    }
    for held in &found.held {
        text.push_str(&format!("held in {}: {}\n", held.repository, held.why));
    }
    for unplanned in &found.unplanned {
        text.push_str(&format!(
            "unplanned in {}: {}, as {}\n",
            unplanned.repository, unplanned.claim, unplanned.why
        ));
    }
    for marked in &found.marked {
        text.push_str(&format!(
            "marked in {}: bolt {}, as {}\n",
            marked.repository,
            marked.bolt,
            marked.why.join("; ")
        ));
    }
    text.push_str(&format!("{}\n", next.words()));
    let mut json = json!(found);
    json["next"] = json!(next.words());
    json["committed"] = json!(committed);
    match next.exit() {
        0 => Ok(Answer::new(pages::plain(&text), json)),
        exit => Err(Refused::Goes {
            words: text,
            json,
            exit,
        }),
    }
}

/// Checks the new work that the run's session wrote, `plan.json`, where new
/// work is due, and the answers to the packets, where planned work changed,
/// and writes both as the acts of one run, with the reason of each choice.
/// What it refuses of the session's file it commits, with exit 4, and the
/// answers that clash, or that do not fit the new work, with exit 3: it then
/// writes nothing to the store. A second refusal of either exits 1. Where
/// nothing is due and nothing changed, it says so, and proposes the due
/// elaborations alone. A due elaboration whose name one that waits or is open
/// has is left out, and the run says which one. A started unit that an answer keeps or amends gets an
/// amendment beside the acts, which no yes waits for. Run again on the same
/// files, it proposes nothing twice.
pub async fn change(planning: &mut Planning, file: &Path) -> Outcome {
    let (brief, store) = briefed(planning, file)?;
    let found = found(planning, &brief)?;
    let walked = questions(planning, &brief)?;
    let next = Next::of(&found.due, &walked);
    let has_clashed = commit::read(&planning.folder, CLASHES)
        .map_err(Refused::Words)?
        .is_some();
    let (planned, outcome) = if let Some(kept) = kept(planning, &store).await? {
        let planned = run_json(&planning.folder, PLANNED)?.unwrap_or_default();
        (planned, write_kept(planning, &store, kept).await)
    } else {
        let (planned, composed) = changing(planning, &brief, found, &walked, &store, next).await?;
        (
            planned,
            write(planning, Composition { store, composed }).await,
        )
    };
    let mut answer = match outcome {
        Err(Refused::Clashes { words, .. }) if has_clashed => {
            return Err(Refused::Words(words));
        }
        outcome => outcome?,
    };
    let words = planned.page().or_else(|| {
        let nothing = "nothing is due and nothing changed: the plan stays as it is";
        (next == Next::Propose).then(|| pages::plain(nothing))
    });
    if let Some(words) = words {
        answer.first(words);
    }
    answer.json["nothing_to_build"] = json!(planned.nothing_to_build());
    answer.json["planned"] = json!(planned);
    Ok(answer)
}

/// The run's plan with its reasons, which it commits where nothing clashes,
/// and the acts that the plan and the packets' answers give, or each clash.
async fn changing(
    planning: &mut Planning,
    brief: &Brief,
    found: Found,
    walked: &Questions,
    store: &DriveStore,
    next: Next,
) -> Result<(Planned, Result<Acts, Vec<Clash>>), Refused> {
    let held = Held::read(store).await?;
    let at = moment((planning.clock)());
    // A unit that is not as the find read it is left as it is.
    let is_any = walked.questions.iter().any(|question| question.begun);
    let started = if is_any {
        held.started(brief)
    } else {
        Vec::new()
    };
    let (numbers, left): (BTreeSet<u32>, Vec<Left>) =
        started::left(walked, &started).into_iter().unzip();

    let (new, file) = if matches!(next, Next::Plan | Next::Both) {
        match new_work(planning, brief, &found, &held, walked, &at)? {
            Ok((new, file)) => (new, Some(file)),
            Err(refusals) => return Err(refused(planning, refusals)),
        }
    } else {
        (Checked::default(), None)
    };
    let read = |name: &str| commit::read(&planning.folder, name).map_err(Refused::Words);
    let mut answered = file
        .as_ref()
        .map_or_else(Vec::new, |file| file.work.answered.clone());
    let (answers, settled) = if walked.questions.is_empty() {
        (None, None)
    } else {
        (read(ANSWERS)?, read(SETTLED)?)
    };
    let (answers, settled) = (answers.as_deref(), settled.as_deref());
    let of_packets = answers::answered(answers, settled);
    let refusals = unfit(planning, brief, &of_packets);
    answered.extend(of_packets);
    let packets = if !refusals.is_empty() {
        let clash = |words| Clash {
            clash: Kind::Unreadable,
            questions: Vec::new(),
            act: None,
            rule: None,
            words,
        };
        Err(refusals.into_iter().map(clash).collect())
    } else if walked.questions.len() == numbers.len() {
        Ok(Checked::default())
    } else {
        let longest = Some(plan_change::LONGEST);
        let standing = &held.standing;
        answers::checked(brief, walked, answers, settled, standing, longest, &numbers)
    };
    let merged = packets.and_then(|packets| new.with(packets));
    let merged = merged.map(|mut checked| {
        for work in &mut checked.work {
            let mine = answered.iter();
            let mine = mine.filter(|one| one.repository == work.repository);
            work.answered = mine.map(Answered::link).collect();
        }
        checked
    });
    let (composed, cancelled, checked) = match merged {
        Err(clashes) => (Err(clashes), Vec::new(), Checked::default()),
        Ok(checked) => (
            composed(planning, brief, walked, &checked, &held, &at)?,
            reasons::cancelled(&checked, &found.due, &found.held),
            checked,
        ),
    };
    let amending = Amending {
        started: &started,
        host: store.host_id(),
        at: &at,
        ids: &mut *planning.ids,
    };
    let (composed, amendments) = match acts::amendments(brief, &checked, amending) {
        Ok(amendments) => {
            let with = |acts: Acts| Acts {
                composed: acts::with_amendments(acts.composed, &amendments),
                ..acts
            };
            (composed.map(with), amendments)
        }
        Err(Failed::Clashes(more)) => {
            let mut clashes = composed.err().unwrap_or_default();
            clashes.extend(more);
            (Err(clashes), Vec::new())
        }
        Err(Failed::Words(words)) => return Err(Refused::Words(words)),
    };
    let whole = find::planned_whole(brief, &found.due, &found.unplanned, walked, &left);
    let composed = composed.map(|composed| with_planned(composed, whole, brief, &at));
    let plans = held.plans(brief);
    let planned = Planned::of(brief, file, found.held, &cancelled, &plans);
    let mut planned = planned.with_moves(&checked, &plans);
    planned.amended = amendments.into_iter().map(|one| one.says).collect();
    planned.left = left;
    planned.answered = answered;
    if composed.is_ok() {
        commit::committed_all(
            &planning.git,
            &planning.folder,
            &[(PLANNED, commit::pretty(&planned))],
            "keep the reason of each choice",
        )
        .map_err(Refused::Words)?;
    }
    Ok((planned, composed))
}

/// What is wrong with `answered`, what a person answered a stage of the run.
fn unfit(planning: &Planning, brief: &Brief, answered: &[Answered]) -> Vec<String> {
    let due = brief.repositories.iter();
    let due: Vec<&str> = due.map(|due| due.repository.as_str()).collect();
    answered::refusals(answered, &due, &*planning.run, &brief.drive)
}

/// The new work of the session's file, checked and judged alone, with the
/// file; or each refusal, which goes back to the session.
#[allow(clippy::type_complexity)]
fn new_work(
    planning: &mut Planning,
    brief: &Brief,
    found: &Found,
    held: &Held,
    walked: &Questions,
    at: &str,
) -> Result<Result<(Checked, PlanFile), Vec<String>>, Refused> {
    let Some(text) = commit::read(&planning.folder, PLAN).map_err(Refused::Words)? else {
        return Ok(Err(vec!["the file is not there".to_owned()]));
    };
    let plans = held.plans(brief);
    let against = plan_change::Against {
        brief,
        standing: &held.standing,
        found,
        plans: &plans,
        members: &held.members,
    };
    let (new, file) = match plan_change::checked(&text, &against) {
        Ok(checked) => checked,
        Err(refusals) => return Ok(Err(refusals)),
    };
    let refusals = unfit(planning, brief, &file.work.answered);
    if !refusals.is_empty() {
        return Ok(Err(refusals));
    }
    let composed = composed(planning, brief, walked, &new, held, at)?;
    Ok(match composed {
        Ok(_) => Ok((new, file)),
        Err(clashes) => Err(clashes.into_iter().map(|clash| clash.words).collect()),
    })
}

/// The acts that `checked` gives, judged over what `held` read, or each
/// clash.
fn composed(
    planning: &mut Planning,
    brief: &Brief,
    walked: &Questions,
    checked: &Checked,
    held: &Held,
    at: &str,
) -> Result<Result<Acts, Vec<Clash>>, Refused> {
    let against = Against {
        standing: &held.standing,
        maker: &held.acts,
        at,
        ids: &mut *planning.ids,
    };
    match acts::composed(brief, walked, checked, against) {
        Ok(composed) => Ok(Ok(composed)),
        Err(Failed::Clashes(clashes)) => Ok(Err(clashes)),
        Err(Failed::Words(words)) => Err(Refused::Words(words)),
    }
}

/// Proposes from the answers to the walk's questions of the brief of the
/// file `file`: the acts composed and judged against one read of the
/// drive's store, then each written at the head, and `proposed.json`
/// committed with exit 0; or `clashes.json` committed with exit 3. Run again
/// on the same files, it proposes nothing twice.
pub async fn propose(planning: &mut Planning, file: &Path) -> Outcome {
    let (_, store) = briefed(planning, file)?;
    if let Some(kept) = kept(planning, &store).await? {
        return write_kept(planning, &store, kept).await;
    }
    let composition = compose(planning, file).await?;
    write(planning, composition).await
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::process::Command;
    use std::rc::Rc;

    use weir_resident::kit::{self, Kit, Scripted, Setup};

    use super::*;
    use crate::commands::printed;
    use crate::commands::support::flat;
    use crate::commands::support::{self, NOW};
    use crate::drive;
    use crate::store::open::tests::build;

    /// The runs of version 3.
    mod whole;

    const ROLLWAY: &str = "boomdrivedev/rollway";
    const SIGNS: &str = "members-sign-every-act@0c1d2e3f4a5b";
    const TRUSTS: &str = "a-drive-trusts-its-acts@5e6f7a8b9c0d";
    /// The subject of the next elaboration of [`TRUSTS`].
    const TRUST: &str = "How a drive trusts an act";
    /// The member who owns `TRUSTS`.
    const SAM: &str = "mbr-7a2c6e1b-8d40-4e8b-9f3d-0b6f4d2e5c1a";

    /// Runs `git` with `args` in `folder`, and gives what it printed.
    fn git(folder: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    /// A scratch git worktree in the kit's state folder, with one commit,
    /// whose own settings name its committer and sign nothing.
    fn worktree(kit: &Kit) -> PathBuf {
        let folder = kit.state().join("place");
        std::fs::create_dir_all(&folder).unwrap();
        git(&folder, &["init", "--quiet", "--initial-branch=plan"]);
        for (key, value) in [
            ("user.name", "Rollway's tests"),
            ("user.email", "tests@rollway.invalid"),
            ("commit.gpgsign", "false"),
        ] {
            git(&folder, &["config", key, value]);
        }
        git(
            &folder,
            &["commit", "--quiet", "--allow-empty", "-m", "chore: start"],
        );
        folder
    }

    /// How many commits the worktree's branch holds.
    fn commits(folder: &Path) -> u32 {
        git(folder, &["rev-list", "--count", "HEAD"])
            .trim()
            .parse()
            .unwrap()
    }

    /// The files of the branch's last commit.
    fn last_files(folder: &Path) -> Vec<String> {
        git(folder, &["show", "--name-only", "--format=", "HEAD"])
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// The planning host of a test: the worktree `folder`, each drive's
    /// store in the kit's data folder or state folder, counting how many it
    /// made, the tests' clock and ids from a counter from `0xe0`.
    fn planning(kit: &Kit, folder: &Path, made: Rc<Cell<u32>>) -> Planning {
        let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
        let counter = Rc::new(Cell::new(0xe0u32));
        Planning {
            folder: folder.to_path_buf(),
            stores: Box::new(move |drive| {
                made.set(made.get() + 1);
                let store = DriveStore::new(
                    Some(data.clone()),
                    Some(state.clone()),
                    drive,
                    None,
                    build(),
                );
                let members = crate::ledger::given::Given::members();
                Ok(store.by_ledger(std::sync::Arc::new(members)))
            }),
            clock: Box::new(|| {
                OffsetDateTime::parse(NOW, &time::format_description::well_known::Rfc3339).unwrap()
            }),
            ids: Box::new(move || {
                let n = counter.get();
                counter.set(n + 1);
                Ok(format!("{n:032x}"))
            }),
            git: PathBuf::from("git"),
            place: None,
            run: Box::new(Scripted::default()),
        }
    }

    /// A brief of the drive `local` with one due repository, `ROLLWAY`,
    /// whose new bolts the drive gives to no member, with one claim that no
    /// unit names, which serves `TRUSTS`, that `SAM` owns, and one intent
    /// due.
    fn brief() -> Value {
        json!({
            "drive": "local",
            "place": support::PLACE,
            "kinds": ["change", "chore"],
            "repositories": [{
                "repository": ROLLWAY,
                "owner": null,
                "reasons": [{"why": "not-holding", "link": SIGNS}],
                "claims": [{
                    "claim": SIGNS,
                    "statement": "Each act of a member is signed by their key.",
                    "held": false,
                    "intents": [{"intent": TRUSTS, "state": "in-progress", "owner": SAM}],
                }],
            }],
            "intents": [{
                "intent": TRUSTS, "state": "in-progress", "kind": "research", "subject": TRUST,
            }],
        })
    }

    /// Writes `brief` as the launch's parameters' file in the kit's state
    /// folder, beside the worktree.
    fn params(kit: &Kit, brief: &Value) -> PathBuf {
        let file = kit.state().join("params.json");
        std::fs::write(&file, brief.to_string()).unwrap();
        file
    }

    /// The walk in a git worktree on a brief with one due repository: one
    /// new commit, which holds `.rollway-planning/questions.json` alone,
    /// the questions that it holds, and exit 0.
    #[test]
    fn the_questions_committed() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let made = Rc::new(Cell::new(0));
            let mut host = planning(&kit, &folder, made.clone());
            let file = params(&kit, &brief());
            let outcome = walk(&mut host, &file).await;
            let shown = printed(&outcome, false);
            assert_eq!(shown.exit, 0, "{shown:?}");
            assert_eq!(
                shown.stdout(),
                format!(
                    " asked 1 question of {ROLLWAY}\n \
                     next elaboration of {TRUSTS}, run as research: How a drive trusts\n \
                     an act\n \
                     committed .rollway-planning/questions.json\n"
                )
            );
            assert_eq!(made.get(), 1);
            assert_eq!(commits(&folder), 2);
            assert_eq!(last_files(&folder), [".rollway-planning/questions.json"]);
            let subject = git(&folder, &["log", "-1", "--format=%s"]);
            assert_eq!(
                subject.trim(),
                "chore(planning): ask 1 question of the plan"
            );
            let questions: Questions = serde_json::from_str(
                &std::fs::read_to_string(folder.join(".rollway-planning/questions.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(questions.drive, "local");
            assert_eq!(questions.questions.len(), 1);
            assert_eq!(questions.questions[0].claim.as_deref(), Some(SIGNS));
            assert_eq!(questions.elaborations.len(), 1);
            assert_eq!(git(&folder, &["status", "--porcelain"]), "");
        });
    }

    /// A brief that names no drive: exit 1 naming `drive`, no store made,
    /// and no new commit.
    #[test]
    fn a_brief_that_names_no_drive() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let made = Rc::new(Cell::new(0));
            let mut host = planning(&kit, &folder, made.clone());
            let mut nameless = brief();
            nameless.as_object_mut().unwrap().remove("drive");
            let file = params(&kit, &nameless);
            let outcome = walk(&mut host, &file).await;
            let shown = printed(&outcome, false);
            assert_eq!(shown.exit, 1);
            assert!(flat(&shown.stderr).contains("`drive`"), "{}", shown.stderr);
            assert_eq!(made.get(), 0);
            assert_eq!(commits(&folder), 1);
            assert!(!folder.join(".rollway-planning").exists());
        });
    }

    /// A brief's file that is not there, a brief that is not JSON and one of
    /// no drive's form, a `FLUME_PLACE_ID` that is no id, and a questions'
    /// file that is not there, that does not read and that is of another
    /// drive: each of kind `invalid_input`, with no command that helps.
    #[test]
    fn a_brief_or_questions_that_do_not_read() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let mut host = planning(&kit, &folder, Rc::new(Cell::new(0)));
            let invalid = ("invalid_input".to_owned(), json!([]));

            let absent = kit.state().join("no-brief.json");
            assert_eq!(support::kind(walk(&mut host, &absent).await), invalid);
            let file = kit.state().join("params.json");
            std::fs::write(&file, "no brief").unwrap();
            assert_eq!(support::kind(walk(&mut host, &file).await), invalid);
            let mut formless = brief();
            formless["drive"] = json!("a/b");
            let file = params(&kit, &formless);
            assert_eq!(support::kind(walk(&mut host, &file).await), invalid);

            let mut placeless = brief();
            placeless["place"] = Value::Null;
            let file = params(&kit, &placeless);
            host.place = Some("a/b".to_owned());
            assert_eq!(support::kind(walk(&mut host, &file).await), invalid);
            host.place = None;

            let file = params(&kit, &brief());
            assert_eq!(support::kind(propose(&mut host, &file).await), invalid);
            walk(&mut host, &file).await.unwrap();
            let mut questions = run_file(&folder, "questions.json");
            questions["drive"] = json!("d2");
            let written = folder.join(".rollway-planning/questions.json");
            for text in ["no questions", &questions.to_string()] {
                std::fs::write(&written, text).unwrap();
                assert_eq!(support::kind(propose(&mut host, &file).await), invalid);
            }
        });
    }

    /// A place that flume names, other than the brief's `support::PLACE`.
    const FLUMES: &str = "7c1e09b47c1e09b47c1e09b47c1e09b4";

    /// The proposal that a whole run on `brief`, with `FLUME_PLACE_ID`
    /// naming `FLUMES`, leaves in the drive's store, by the place that it
    /// names.
    async fn proposed_from(kit: &Kit, brief: &Value) -> Option<String> {
        let folder = worktree(kit);
        let mut host = planning(kit, &folder, Rc::new(Cell::new(0)));
        host.place = Some(FLUMES.to_owned());
        let file = params(kit, brief);
        walk(&mut host, &file).await.unwrap();
        let answer = placed(1, "sign-each-act", "acts-are-signed", "Each act is signed.");
        answered(&folder, vec![answer]);
        propose(&mut host, &file).await.unwrap();
        let (standing, _) = support::store(kit).read().await.unwrap();
        assert_eq!(standing.proposals.len(), 1);
        let proposal = standing.proposals[0].proposal.clone();
        let made = support::store(kit)
            .reading(|reading| reading.event(v1::ProposalMade::NAME, "proposal", &proposal))
            .await
            .unwrap()
            .expect("the proposal is logged");
        made["place"].as_str().map(str::to_owned)
    }

    /// A brief of a null place, as an ask composes it: the proposal names
    /// the place that flume gives.
    #[test]
    fn the_runs_place_from_flume() {
        kit::run(Setup::default(), |kit| async move {
            let mut asked = brief();
            asked["place"] = Value::Null;
            assert_eq!(proposed_from(&kit, &asked).await.as_deref(), Some(FLUMES));
        });
    }

    /// A brief that names its place keeps it, whatever flume gives.
    #[test]
    fn the_runs_place_that_the_brief_names() {
        kit::run(Setup::default(), |kit| async move {
            let place = proposed_from(&kit, &brief()).await;
            assert_eq!(place.as_deref(), Some(support::PLACE));
        });
    }

    /// The host's copy holds a queued unit that names a claim of the brief at
    /// another version, and the cloud's broker starts it after: the walk
    /// takes it as in flight, and asks nothing of it (drive-store, "A
    /// planning run's look").
    #[test]
    fn a_walk_begins_from_what_the_cloud_holds() {
        const BEFORE: &str = "members-sign-every-act@9f8e7d6c5b4a";
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let mut host = planning(&kit, &folder, Rc::default());
            let mut by_hand = support::host(&kit, "");
            let (store, cloud) = support::synced(&kit).await;
            by_hand.store = store.clone();
            host.stores = Box::new(move |_| Ok(store.clone().from_source()));
            let unit = support::id(0xc1);
            let mut planned = support::no_bolt(&unit, "sign-acts");
            planned["claims"] = json!([BEFORE]);
            support::approved(&by_hand, support::id(0xa1), &[], &[planned]).await;
            cloud.write(
                "v1.UnitStarted",
                json!({
                    "unit": unit, "place": support::PLACE, "branch": "main", "at": support::AT, "seq": 1,
                }),
            );
            let walked = walk(&mut host, &params(&kit, &brief())).await.unwrap();
            assert_eq!(
                walked.json["in_flight"][0]["unit"], "sign-acts",
                "{walked:?}"
            );
        });
    }

    /// The cloud answers no pull: the walk is refused saying why, and commits
    /// nothing, so that no later stage plans from an older plan (drive-store,
    /// "A planning run while the cloud does not answer").
    #[test]
    fn a_walk_while_the_cloud_does_not_answer() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let mut host = planning(&kit, &folder, Rc::default());
            let (store, cloud) = support::synced(&kit).await;
            cloud.hold_pulls_of(weir_resident::kit::cloud::TOKEN);
            let store = store.pulling(std::time::Duration::from_millis(500));
            host.stores = Box::new(move |_| Ok(store.clone().from_source()));
            match walk(&mut host, &params(&kit, &brief())).await {
                Err(Refused::Words(why)) => {
                    assert!(why.contains("rollway_local has not caught up"), "{why}");
                }
                other => panic!("the walk answered {other:?}"),
            }
            assert_eq!(commits(&folder), 1);
        });
    }

    /// A brief of the drive `d9`, which no `host.toml` of the computer lists,
    /// and one that names a listed drive by its name: the step is refused
    /// naming it, no store is made and nothing is committed. A listed drive
    /// of a brief is given as a named one.
    #[test]
    fn a_brief_of_a_drive_that_no_file_lists() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let made = Rc::new(Cell::new(0));
            let mut host = planning(&kit, &folder, made.clone());
            let lists = kit.state().join("flume");
            std::fs::create_dir_all(&lists).unwrap();
            let own = "format = \"weir-host-drives/1\"\ndefault_drive = \"d1\"\n[[drives]]\nid = \"d1\"\nname = \"work\"\n";
            std::fs::write(lists.join("host.toml"), own).unwrap();
            let stores = host.stores;
            let given = Rc::new(RefCell::new(None));
            let named = Rc::clone(&given);
            host.stores = Box::new(move |drive| {
                let taken = drive::of_brief(&lists, &drive)?;
                named.replace(taken.named().cloned());
                stores(taken.drive)
            });
            for named in ["d9", "work"] {
                let mut asked = brief();
                asked["drive"] = json!(named);
                match walk(&mut host, &params(&kit, &asked)).await {
                    Err(Refused::NotFound { words, .. }) => {
                        assert!(words.contains(&format!("`{named}`")), "{words}");
                    }
                    other => panic!("the walk answered {other:?}"),
                }
            }
            assert_eq!(made.get(), 0);
            assert_eq!(commits(&folder), 1);

            let mut asked = brief();
            asked["drive"] = json!("d1");
            walk(&mut host, &params(&kit, &asked)).await.unwrap();
            assert_eq!(made.get(), 1);
            assert_eq!(given.take(), Some(DriveId::new("d1").unwrap()));
        });
    }

    /// `FLUME_PLACE_ID` set to `a/b`: exit 1 naming the variable, no store
    /// made and no new commit; and an empty one is passed over.
    #[test]
    fn the_runs_place_of_another_form() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let made = Rc::new(Cell::new(0));
            let mut host = planning(&kit, &folder, made.clone());
            let mut asked = brief();
            asked["place"] = Value::Null;
            let file = params(&kit, &asked);
            host.place = Some("a/b".to_owned());
            let shown = printed(&walk(&mut host, &file).await, false);
            assert_eq!(shown.exit, 1);
            assert!(
                flat(&shown.stderr).contains(FLUME_PLACE_ID),
                "{}",
                shown.stderr
            );
            assert!(flat(&shown.stderr).contains("\"a/b\""), "{}", shown.stderr);
            assert_eq!(made.get(), 0);
            assert_eq!(commits(&folder), 1);

            host.place = Some(String::new());
            let (brief, _) = briefed(&host, &file).unwrap_or_else(|_| panic!("it is refused"));
            assert_eq!(brief.place, None);
        });
    }

    const BOOM: &str = "boomdrivedev/boom";
    const KEEPS: &str = "a-store-keeps-each-claim@2b3c4d5e6f70";

    /// A brief of the drive `local` with `repositories` due and `intents`.
    fn brief_of(repositories: Vec<Value>, intents: Vec<Value>) -> Value {
        json!({
            "drive": "local",
            "place": support::PLACE,
            "kinds": ["change", "chore"],
            "repositories": repositories,
            "intents": intents,
        })
    }

    /// A due repository with one reason and `claims`, each of no intent.
    fn due(repository: &str, claims: &[&str]) -> Value {
        let claims: Vec<Value> = claims
            .iter()
            .map(|claim| {
                json!({
                    "claim": claim,
                    "statement": format!("The words of {claim}."),
                    "held": false,
                    "intents": [],
                })
            })
            .collect();
        json!({
            "repository": repository,
            "owner": null,
            "reasons": [{"why": "asked", "link": null}],
            "claims": claims,
        })
    }

    /// A place answer to `question`: the unit `unit` in the new bolt
    /// `bolt` with `goal`.
    fn placed(question: u32, unit: &str, bolt: &str, goal: &str) -> Value {
        json!({
            "question": question,
            "unit": unit,
            "bolt": bolt,
            "goal": goal,
            "kind": "change",
            "words": format!("Make {unit} hold."),
            "points": 3,
            "waits": [],
        })
    }

    /// Commits `answers` as the small model's answers, as the stage
    /// `answer` does.
    fn answered(folder: &Path, answers: Vec<Value>) {
        wrote(folder, "answers.json", &json!({"answers": answers}));
    }

    /// Commits `value` as the run's file `file`, as an agent's stage does.
    fn wrote(folder: &Path, file: &str, value: &Value) {
        let path = format!(".rollway-planning/{file}");
        std::fs::write(folder.join(&path), value.to_string()).unwrap();
        git(folder, &["add", "--", &path]);
        let says = "chore(planning): answer";
        git(folder, &["commit", "--quiet", "--allow-empty", "-m", says]);
    }

    /// The JSON of the run's file `file` of `folder`.
    fn run_file(folder: &Path, file: &str) -> Value {
        serde_json::from_str(
            &std::fs::read_to_string(folder.join(".rollway-planning").join(file)).unwrap(),
        )
        .unwrap()
    }

    /// `rollway planning propose` in `folder`, its worktree, on answers that
    /// give one new bolt two goals, with the commits that the branch held
    /// before it.
    async fn two_goals(kit: &Kit, folder: &Path) -> (Outcome, u32) {
        let mut host = planning(kit, folder, Rc::new(Cell::new(0)));
        let file = params(kit, &brief_of(vec![due(ROLLWAY, &[SIGNS, KEEPS])], vec![]));
        walk(&mut host, &file).await.unwrap();
        answered(
            folder,
            vec![
                placed(1, "sign-each-act", "acts-are-kept", "Each act is signed."),
                placed(2, "keep-each-claim", "acts-are-kept", "Each claim is kept."),
            ],
        );
        let before = commits(folder);
        (propose(&mut host, &file).await, before)
    }

    /// `rollway planning propose` on answers that give one new bolt two
    /// goals: one new commit, of `.rollway-planning/clashes.json` alone,
    /// naming the bolt; the store holds the events that it held; exit 3.
    #[test]
    fn a_clash_committed() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let (outcome, before) = two_goals(&kit, &folder).await;
            let shown = printed(&outcome, false);
            assert_eq!(shown.exit, 3, "{shown:?}");
            assert!(
                flat(&shown.stderr).contains("bolt-differs"),
                "{}",
                shown.stderr
            );
            assert_eq!(commits(&folder), before + 1);
            assert_eq!(last_files(&folder), [".rollway-planning/clashes.json"]);
            let clashed = run_file(&folder, "clashes.json");
            assert_eq!(clashed["clashes"][0]["clash"], "bolt-differs");
            assert_eq!(clashed["clashes"][0]["questions"], json!([1, 2]));
            let words = clashed["clashes"][0]["words"].as_str().unwrap();
            assert!(words.contains("acts-are-kept"), "{words}");
            assert_eq!(clashed["written"]["proposal"], Value::Null);
            assert_eq!(support::logged(&kit).await, Vec::<String>::new());
        });
    }

    /// The same with `--json`: an `error` of kind `conflict` alone on
    /// standard output, with the text's reason, no command that helps, and
    /// what the run committed; exit 3; and the committed file holds
    /// `clashes` and `written` at its top, as it does with no `--json`.
    #[test]
    fn clashes_printed_as_json() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let (outcome, _) = two_goals(&kit, &folder).await;
            let shown = printed(&outcome, true);
            assert_eq!((shown.exit, shown.stderr.as_str()), (3, ""));
            let file = run_file(&folder, "clashes.json");
            let members: Vec<&String> = file.as_object().unwrap().keys().collect();
            assert_eq!(members, ["clashes", "written"]);
            assert_eq!(file["clashes"].as_array().unwrap().len(), 1);
            assert_eq!(file["clashes"][0]["clash"], "bolt-differs");
            let path = ".rollway-planning/clashes.json";
            assert_eq!(last_files(&folder), [path]);
            let value: Value = serde_json::from_str(&shown.stdout()).unwrap();
            assert_eq!(
                value,
                json!({"error": {
                    "kind": "conflict",
                    "message": format!(
                        "the answers clash, as {path} names for the larger model:\n  \
                         bolt-differs (questions 1, 2): {}",
                        file["clashes"][0]["words"].as_str().unwrap()
                    ),
                    "next": [],
                    "clashes": file["clashes"],
                    "written": file["written"],
                    "committed": path,
                }})
            );
        });
    }

    /// A run that stopped after the first of its two writes: run again, it
    /// writes the second alone, with the ids that it gave, and then nothing.
    #[test]
    fn a_run_that_stopped_between_two_writes() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let mut host = planning(&kit, &folder, Rc::new(Cell::new(0)));
            let file = params(&kit, &brief());
            for _ in 0..2 {
                walk(&mut host, &file).await.unwrap();
            }
            let answer = placed(1, "sign-each-act", "acts-are-signed", "Each act is signed.");
            answered(&folder, vec![answer]);
            let composed = compose(&mut host, &file).await.unwrap();
            let composed = composed.composed.unwrap().composed;
            let act = |act: &Composed| KeptAct {
                name: act.event.name().to_owned(),
                args: act.event.args(),
                questions: act.questions.clone(),
            };
            let all = writes(&composed);
            let kept = Kept {
                proposed: Proposed::default(),
                from: commit::hashes(&host.git, &folder, &FROM).unwrap(),
                writes: all
                    .iter()
                    .map(|acts| acts.iter().map(act).collect())
                    .collect(),
                already_there: Vec::new(),
            };
            commit::put(&folder, PROPOSED, &commit::pretty(&kept)).unwrap();
            let first: Vec<Event> = all[0].iter().map(|act| act.event.clone()).collect();
            support::store(&kit).write_all(&first).await.unwrap();

            for _ in 0..2 {
                let answer = propose(&mut host, &file).await.unwrap();
                let elaboration = &answer.json["elaborations"][0];
                assert_eq!(elaboration["subject"], TRUST);
                assert_eq!(elaboration["intents"], json!([TRUSTS]));
                let (standing, _) = support::store(&kit).read().await.unwrap();
                assert_eq!(
                    answer.json["proposal"],
                    json!(standing.proposals[0].proposal)
                );
                assert_eq!(
                    support::logged(&kit).await,
                    [
                        "v1.ProposalMade",
                        "v1.BoltOwnerSet",
                        "v1.ProposalPartsSet",
                        "v1.ElaborationProposed"
                    ]
                );
                assert_eq!(git(&folder, &["status", "--porcelain"]), "");
            }
        });
    }

    /// `rollway planning propose` on answers that clash nowhere: one new
    /// commit, of `.rollway-planning/proposed.json` alone, naming the
    /// proposal that the store holds, its new bolt's owner, `SAM` from
    /// `TRUSTS`, on the bolt's branch, and its parts set at change 0, with
    /// `SAM`'s part, each written with it in one write, and the next
    /// elaboration; exit 0.
    #[test]
    fn a_run_that_proposes() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let mut host = planning(&kit, &folder, Rc::new(Cell::new(0)));
            let file = params(&kit, &brief());
            walk(&mut host, &file).await.unwrap();
            answered(
                &folder,
                vec![placed(
                    1,
                    "sign-each-act",
                    "acts-are-signed",
                    "Each act is signed.",
                )],
            );
            let before = commits(&folder);
            let composition = compose(&mut host, &file).await.unwrap();
            let grouped: Vec<Vec<&str>> = writes(&composition.composed.as_ref().unwrap().composed)
                .iter()
                .map(|acts| acts.iter().map(|act| act.event.name()).collect())
                .collect();
            assert_eq!(
                grouped,
                [
                    vec!["v1.ProposalMade", "v1.BoltOwnerSet", "v1.ProposalPartsSet"],
                    vec!["v1.ElaborationProposed"],
                ]
            );
            let outcome = write(&mut host, composition).await;
            let shown = printed(&outcome, false);
            assert_eq!(shown.exit, 0, "{shown:?}");
            assert_eq!(commits(&folder), before + 1);
            assert_eq!(last_files(&folder), [".rollway-planning/proposed.json"]);
            assert_eq!(
                support::logged(&kit).await,
                [
                    "v1.ProposalMade",
                    "v1.BoltOwnerSet",
                    "v1.ProposalPartsSet",
                    "v1.ElaborationProposed"
                ]
            );
            let (standing, _) = support::store(&kit).read().await.unwrap();
            let proposal = &standing.proposals[0];
            assert!(proposal.waits());
            assert_eq!(proposal.repositories, [ROLLWAY]);
            assert_eq!(proposal.units[0].claims, [SIGNS]);
            let bolt = proposal.bolts[0].bolt.clone();
            let owned = support::store(&kit)
                .reading(|reading| reading.event(v1::BoltOwnerSet::NAME, "bolt", &bolt))
                .await
                .unwrap()
                .expect("the bolt's owner is logged");
            assert_eq!(owned["repository"], ROLLWAY);
            assert_eq!(owned["branch"], "bolt/acts-are-signed");
            assert_eq!(owned["owner"], SAM);
            assert_eq!(owned["from"], "intent");
            assert_eq!(owned["intent"], TRUSTS);
            assert_eq!(owned["at"], NOW);
            assert_eq!(
                standing.owners,
                [rollway_rules::Owner {
                    bolt: bolt.clone(),
                    owner: Some(SAM.to_owned()),
                    from: rollway_rules::OwnerSource::Intent,
                    intent: Some(TRUSTS.to_owned()),
                }]
            );
            let unit = proposal.units[0].id.clone();
            assert_eq!(
                proposal.parts,
                [rollway_rules::PartsSet {
                    change: 0,
                    parts: vec![rollway_rules::Part {
                        owner: Some(SAM.to_owned()),
                        intents: vec![TRUSTS.to_owned()],
                        bolts: vec![bolt.clone()],
                        units: vec![unit],
                    }],
                }]
            );
            let set = support::store(&kit)
                .reading(|reading| {
                    reading.event(v1::ProposalPartsSet::NAME, "proposal", &proposal.proposal)
                })
                .await
                .unwrap()
                .expect("the parts set is logged");
            assert_eq!(set["change"], 0);
            assert_eq!(set["at"], NOW);
            let proposed = run_file(&folder, "proposed.json");
            assert_eq!(proposed["proposal"], json!(proposal.proposal));
            assert_eq!(
                proposed["owners"],
                json!([{"bolt": bolt, "owner": SAM, "from": "intent", "intent": TRUSTS}])
            );
            assert_eq!(
                proposed["parts"],
                json!([{"proposal": proposal.proposal, "change": 0}])
            );
            assert_eq!(
                proposed["elaborations"][0]["elaboration"],
                json!(standing.elaborations[0].elaboration)
            );
            assert_eq!(standing.elaborations[0].subject, TRUST);
            assert_eq!(standing.elaborations[0].intents, [TRUSTS]);
            assert_eq!(
                shown.stdout(),
                format!(
                    " proposal {} is made\n \
                     bolt {bolt} is owned by {SAM},\n \
                     from intent\n \
                     the parts of proposal {} are set at change 0\n \
                     next elaboration {} of {TRUSTS}\n \
                     waits, to run as research: {TRUST}\n \
                     committed .rollway-planning/proposed.json\n",
                    proposal.proposal, proposal.proposal, standing.elaborations[0].elaboration
                )
            );
            let subject = git(&folder, &["log", "-1", "--format=%s"]);
            assert_eq!(
                subject.trim(),
                "chore(planning): propose 1 proposal, 1 bolt's owner, 1 parts set and 1 next elaboration"
            );
        });
    }

    /// The elaboration of a test that the store holds before the run.
    const HELD: u8 = 0xd1;

    /// An elaboration `subject` of `intents`, by another run.
    fn elaboration(subject: &str, intents: &[&str]) -> Value {
        json!({
            "elaboration": support::id(HELD), "subject": subject, "intents": intents,
            "kind": "research", "based_on": [], "place": support::PLACE, "at": support::AT,
        })
    }

    /// Commits `proposed`, an elaboration, which then waits, and a member's
    /// `answer` to it where one is given.
    async fn held(kit: &Kit, proposed: Value, answer: Option<&str>) {
        support::commit(kit, "v1.ElaborationProposed", proposed).await;
        if let Some(answer) = answer {
            let answered = json!({
                "elaboration": support::id(HELD), "answer": answer, "notes": "",
                "signature": support::SIGNATURE, "at": support::AT,
            });
            support::commit(kit, "v1.ElaborationAnswered", answered).await;
        }
    }

    /// The end of the elaboration of [`held`], by a member.
    async fn closed(kit: &Kit) {
        let ended = json!({
            "elaboration": support::id(HELD), "launch": null, "boom_entry": 0,
            "closed_by": {"by": "member", "member": SAM}, "at": support::AT,
        });
        support::commit(kit, "v1.ElaborationEnded", ended).await;
    }

    /// The walk of `brief`, and the answer that makes its one rule hold.
    async fn walked(kit: &Kit, brief: &Value) -> (PathBuf, Planning, PathBuf) {
        let folder = worktree(kit);
        let mut host = planning(kit, &folder, Rc::new(Cell::new(0)));
        let file = params(kit, brief);
        walk(&mut host, &file).await.unwrap();
        let answer = placed(1, "sign-each-act", "acts-are-signed", "Each act is signed.");
        answered(&folder, vec![answer]);
        (folder, host, file)
    }

    /// That a run on `brief` writes its proposal and proposes no elaboration
    /// beside the one of [`held`], which it names in one line with `is`; and
    /// that it says the same where it runs again.
    async fn leaves_it_out(kit: &Kit, brief: &Value, is: &str) {
        let before = support::logged(kit).await;
        let (_, mut host, file) = walked(kit, brief).await;
        let shown = printed(&propose(&mut host, &file).await, false);
        assert_eq!(shown.exit, 0, "{shown:?}");
        let (standing, _) = support::store(kit).read().await.unwrap();
        assert!(standing.proposals[0].waits());
        assert_eq!(standing.elaborations.len(), 1);
        let said = flat(&shown.stdout());
        let held = support::id(HELD);
        assert_eq!(said.matches("no second elaboration").count(), 1, "{said}");
        assert!(said.contains(&held), "{said}");
        assert!(said.contains(&format!("{is} already")), "{said}");
        let logged = support::logged(kit).await;
        assert_eq!(
            logged[before.len()..],
            ["v1.ProposalMade", "v1.BoltOwnerSet", "v1.ProposalPartsSet"]
        );
        let again = printed(&propose(&mut host, &file).await, false);
        assert_eq!((again.exit, again.stdout()), (0, shown.stdout()));
        assert_eq!(support::logged(kit).await, logged);
    }

    /// An elaboration of the brief's name that waits or is open, which covers
    /// the intent at an older version: the plan is written, and no second one.
    #[test]
    fn an_elaboration_of_the_name_is_there() {
        for (answer, is) in [(None, "waits"), (Some("approved"), "is open")] {
            kit::run(Setup::default(), move |kit| async move {
                let older = "a-drive-trusts-its-acts@0a1b2c3d4e5f";
                held(&kit, elaboration(TRUST, &[older]), answer).await;
                leaves_it_out(&kit, &brief(), is).await;
            });
        }
    }

    /// A run of two intents that one open elaboration covers names it once.
    #[test]
    fn one_elaboration_of_two_intents_is_there() {
        kit::run(Setup::default(), |kit| async move {
            const WELCOME: &str = "a-reader-feels-welcome@5e6f7a8b9c0d";
            let both = elaboration(TRUST, &[TRUSTS, WELCOME]);
            held(&kit, both, Some("approved")).await;
            let mut brief = brief();
            let mut second = brief["intents"][0].clone();
            second["intent"] = json!(WELCOME);
            brief["intents"].as_array_mut().unwrap().push(second);
            leaves_it_out(&kit, &brief, "is open").await;
        });
    }

    /// One that waits or is open by another name, and one of the name that was
    /// dropped, sent back or closed: the run proposes the new one.
    #[test]
    fn an_elaboration_that_leaves_the_name_free() {
        let cases = [
            ("Who signs what", None, false),
            ("Who signs what", Some("approved"), false),
            (TRUST, Some("dropped"), false),
            (TRUST, Some("sent-back"), false),
            (TRUST, Some("approved"), true),
        ];
        for (subject, answer, is_closed) in cases {
            kit::run(Setup::default(), move |kit| async move {
                held(&kit, elaboration(subject, &[TRUSTS]), answer).await;
                if is_closed {
                    closed(&kit).await;
                }
                let (_, mut host, file) = walked(&kit, &brief()).await;
                let shown = printed(&propose(&mut host, &file).await, false);
                assert_eq!(shown.exit, 0, "{shown:?}");
                let (standing, _) = support::store(&kit).read().await.unwrap();
                assert!(standing.proposals[0].waits());
                let all = standing.elaborations.iter();
                let new: Vec<_> = all
                    .filter(|one| one.elaboration != support::id(HELD))
                    .collect();
                assert_eq!(new.len(), 1, "{subject} {answer:?}");
                assert_eq!(new[0].subject, TRUST);
                assert!(new[0].waits());
            });
        }
    }

    /// Another run proposes the name between this run's read of the store and
    /// its writes: the plan and the repositories planned are written, with no
    /// second elaboration, and a run again says the same.
    #[test]
    fn an_elaboration_of_the_name_comes_before_the_write() {
        kit::run(Setup::default(), |kit| async move {
            let mut brief = brief();
            brief["repositories"][0]["boom_point"] = json!(4725);
            let (folder, mut host, file) = walked(&kit, &brief).await;
            let composition = compose(&mut host, &file).await.unwrap();
            let acts = composition.composed.as_ref().unwrap();
            let last = writes(&acts.composed).pop().unwrap();
            let last: Vec<&str> = last.iter().map(|act| act.event.name()).collect();
            assert_eq!(last, ["v1.ElaborationProposed", "v1.RepositoriesPlanned"]);
            held(&kit, elaboration(TRUST, &[TRUSTS]), None).await;

            let shown = printed(&write(&mut host, composition).await, false);
            assert_eq!(shown.exit, 0, "{shown:?}");
            let said = flat(&shown.stdout());
            assert!(said.contains(&support::id(HELD)), "{said}");
            assert!(said.contains("waits already"), "{said}");
            let logged = support::logged(&kit).await;
            assert_eq!(
                logged,
                [
                    "v1.ElaborationProposed",
                    "v1.ProposalMade",
                    "v1.BoltOwnerSet",
                    "v1.ProposalPartsSet",
                    "v1.RepositoriesPlanned",
                ]
            );
            assert!(!folder.join(".rollway-planning/clashes.json").exists());
            let again = printed(&propose(&mut host, &file).await, false);
            assert_eq!((again.exit, again.stdout()), (0, shown.stdout()));
            assert_eq!(support::logged(&kit).await, logged);
        });
    }

    /// A waiting proposal of `ROLLWAY` that holds one change, and answers
    /// that put a claim of `ROLLWAY` in a new bolt: the store holds the
    /// change numbered 2, which makes the new bolt, then the bolt's owner,
    /// the change numbered 3, which adds the unit in it, and the proposal's
    /// parts set at change 3, all in one write; `proposed.json` names each;
    /// exit 0.
    #[test]
    fn a_new_bolt_that_joins_a_waiting_proposal() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let mut host = planning(&kit, &folder, Rc::new(Cell::new(0)));
            let (first, bolt, unit) = (support::id(0xa1), support::id(0xb1), support::id(0xc1));
            support::commit(
                &kit,
                "v1.ProposalMade",
                support::proposal_made(
                    &first,
                    &[support::made_bolt(&bolt, "the-bolt")],
                    &[support::unit(&unit, Some(&bolt), "first", &[])],
                ),
            )
            .await;
            support::commit(
                &kit,
                "v1.ProposalChanged",
                json!({
                    "proposal": first,
                    "number": 1,
                    "change": {"act": "points", "unit": unit, "points": 5},
                    "place": support::PLACE,
                    "signature": null,
                    "at": support::AT,
                }),
            )
            .await;
            let file = params(&kit, &brief_of(vec![due(ROLLWAY, &[SIGNS])], vec![]));
            walk(&mut host, &file).await.unwrap();
            answered(
                &folder,
                vec![placed(
                    1,
                    "sign-each-act",
                    "acts-are-signed",
                    "Each act is signed.",
                )],
            );
            let composition = compose(&mut host, &file).await.unwrap();
            let grouped: Vec<Vec<&str>> = writes(&composition.composed.as_ref().unwrap().composed)
                .iter()
                .map(|acts| acts.iter().map(|act| act.event.name()).collect())
                .collect();
            assert_eq!(
                grouped,
                [vec![
                    "v1.ProposalChanged",
                    "v1.BoltOwnerSet",
                    "v1.ProposalChanged",
                    "v1.ProposalPartsSet",
                ]]
            );
            let outcome = write(&mut host, composition).await;
            let shown = printed(&outcome, false);
            assert_eq!(shown.exit, 0, "{shown:?}");
            assert_eq!(
                support::logged(&kit).await,
                [
                    "v1.ProposalMade",
                    "v1.ProposalChanged",
                    "v1.ProposalChanged",
                    "v1.BoltOwnerSet",
                    "v1.ProposalChanged",
                    "v1.ProposalPartsSet",
                ]
            );
            let (standing, _) = support::store(&kit).read().await.unwrap();
            let changes = &standing.proposal(&first).unwrap().changes;
            let numbers: Vec<u64> = changes.iter().map(|change| change.number).collect();
            assert_eq!(numbers, [1, 2, 3]);
            let rollway_rules::Change::NewBolt { bolt: made, .. } = &changes[1].change else {
                panic!("change 2 makes no bolt: {changes:?}");
            };
            let rollway_rules::Change::Add { unit: added } = &changes[2].change else {
                panic!("change 3 adds no unit: {changes:?}");
            };
            assert_eq!(added.bolt.as_ref(), Some(made));
            let owned = support::store(&kit)
                .reading(|reading| reading.event(v1::BoltOwnerSet::NAME, "bolt", made))
                .await
                .unwrap()
                .expect("the bolt's owner is logged");
            assert_eq!(owned["branch"], "bolt/acts-are-signed");
            assert_eq!(owned["owner"], Value::Null);
            assert_eq!(owned["from"], "intent");
            let proposed = run_file(&folder, "proposed.json");
            assert_eq!(proposed["proposal"], Value::Null);
            assert_eq!(
                proposed["changes"],
                json!([{"proposal": first, "number": 2}, {"proposal": first, "number": 3}])
            );
            assert_eq!(
                proposed["owners"],
                json!([{"bolt": made, "owner": null, "from": "intent", "intent": null}])
            );
            assert_eq!(proposed["parts"], json!([{"proposal": first, "change": 3}]));
            let sets = &standing.proposal(&first).unwrap().parts;
            assert_eq!(sets.len(), 1, "{sets:?}");
            assert_eq!(sets[0].change, 3);
            let mut units: Vec<&str> = sets[0]
                .parts
                .iter()
                .flat_map(|part| part.units.iter().map(String::as_str))
                .collect();
            units.sort_unstable();
            let mut touched = vec![unit.as_str(), added.id.as_str()];
            touched.sort_unstable();
            assert_eq!(units, touched);
        });
    }

    /// A waiting proposal of `ROLLWAY` whose one part, `ADA`'s, adds a
    /// unit that makes hold `SIGNS` in a new bolt and is sent back with
    /// notes, beside an open bolt of the plan: the walk asks where the
    /// claim's unit goes, giving `ADA`, the unit's name and the notes, and
    /// on answers that place it in the open bolt, the run writes the drop of
    /// the sent-back unit, the new unit added in the open bolt and the
    /// proposal's parts set in one write, and `ADA`'s part then waits on a
    /// member.
    #[test]
    fn a_sent_back_part_placed_again() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let mut host = planning(&kit, &folder, Rc::new(Cell::new(0)));
            let ada = "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40";
            let notes = "Make it a unit of the parser's bolt.";
            let (open, kept) = (support::id(0xa0), support::id(0xc1));
            let (proposal, bolt, sent) = (support::id(0xa1), support::id(0xb9), support::id(0xc9));
            support::commit(
                &kit,
                "v1.ProposalMade",
                support::proposal_made(
                    &open,
                    &[support::made_bolt(&support::id(0xb1), "a-member-signs")],
                    &[support::unit(
                        &kept,
                        Some(&support::id(0xb1)),
                        "keep-each-act",
                        &[],
                    )],
                ),
            )
            .await;
            support::commit(
                &kit,
                "v1.ProposalAnswered",
                json!({
                    "proposal": open,
                    "answer": "approved",
                    "changes": 0,
                    "units": [{"unit": kept, "claims": [support::CLAIM]}],
                    "notes": "",
                    "signature": support::SIGNATURE,
                    "at": support::AT,
                }),
            )
            .await;
            let mut added = support::unit(&sent, Some(&bolt), "sign-each-act", &[]);
            added["claims"] = json!([SIGNS]);
            support::commit(
                &kit,
                "v1.ProposalMade",
                support::proposal_made(
                    &proposal,
                    &[support::made_bolt(&bolt, "acts-are-signed")],
                    &[added],
                ),
            )
            .await;
            support::commit(
                &kit,
                "v1.ProposalPartsSet",
                json!({
                    "proposal": proposal,
                    "change": 0,
                    "parts": [{"owner": ada, "intents": [TRUSTS], "bolts": [bolt], "units": [sent]}],
                    "at": support::AT,
                }),
            )
            .await;
            support::commit(
                &kit,
                "v1.ProposalPartAnswered",
                json!({
                    "proposal": proposal,
                    "owner": ada,
                    "answer": "sent-back",
                    "changes": 0,
                    "units": [],
                    "notes": notes,
                    "signature": support::SIGNATURE,
                    "at": support::AT,
                }),
            )
            .await;
            let repository = json!({
                "repository": ROLLWAY,
                "owner": null,
                "reasons": [{"why": "proposal-back", "link": null}],
                "claims": [{
                    "claim": SIGNS,
                    "statement": "Each act of a member is signed by their key.",
                    "held": false,
                    "intents": [{"intent": TRUSTS, "state": "in-progress", "owner": ada}],
                }],
            });
            let file = params(&kit, &brief_of(vec![repository], vec![]));
            walk(&mut host, &file).await.unwrap();
            let questions = run_file(&folder, "questions.json");
            assert_eq!(questions["questions"][0]["ask"], "place");
            assert_eq!(
                questions["questions"][0]["back"],
                json!([{"owner": ada, "units": ["sign-each-act"], "notes": notes}])
            );
            answered(
                &folder,
                vec![json!({
                    "question": 1,
                    "unit": "sign-each-act",
                    "bolt": "a-member-signs",
                    "goal": null,
                    "kind": "change",
                    "words": "Make sign-each-act hold in the bolt of the signing.",
                    "points": 3,
                    "waits": [],
                })],
            );
            let composition = compose(&mut host, &file).await.unwrap();
            let grouped: Vec<Vec<&str>> = writes(&composition.composed.as_ref().unwrap().composed)
                .iter()
                .map(|acts| acts.iter().map(|act| act.event.name()).collect())
                .collect();
            assert_eq!(
                grouped,
                [vec![
                    "v1.ProposalChanged",
                    "v1.ProposalChanged",
                    "v1.ProposalPartsSet",
                ]]
            );
            let outcome = write(&mut host, composition).await;
            let shown = printed(&outcome, false);
            assert_eq!(shown.exit, 0, "{shown:?}");
            let (standing, passed) = support::store(&kit).read().await.unwrap();
            assert_eq!(passed, []);
            let held = standing.proposal(&proposal).unwrap();
            assert!(held.waits());
            let changes: Vec<&rollway_rules::Change> =
                held.changes.iter().map(|change| &change.change).collect();
            assert_eq!(changes.len(), 2, "{changes:?}");
            assert_eq!(
                changes[0],
                &rollway_rules::Change::Drop { unit: sent.clone() }
            );
            let rollway_rules::Change::Add { unit: placed } = changes[1] else {
                panic!("change 2 adds no unit: {changes:?}");
            };
            assert_eq!(placed.bolt.as_deref(), Some(support::id(0xb1).as_str()));
            let parts = standing.part_standings(&proposal, 2).unwrap();
            assert_eq!(parts.len(), 1, "{parts:?}");
            assert_eq!(parts[0].part.owner.as_deref(), Some(ada));
            assert_eq!(parts[0].state, rollway_rules::PartState::Waiting);
            let units: Vec<&str> = parts[0]
                .part
                .units
                .iter()
                .map(|unit| unit.id.as_str())
                .collect();
            assert_eq!(units, [placed.id.as_str()]);
        });
    }

    /// A run whose acts are a proposal for `BOOM` and a change joined to
    /// the proposal of `ROLLWAY` that waits, where, between the run's read
    /// of the store and its writes, a member sends that proposal back and
    /// another agent's proposal of `ROLLWAY` is committed: the store takes
    /// the first write, the proposal with its bolt's owner and its parts
    /// set, and refuses the joined change under `proposal-not-waiting`, and
    /// the run commits that clash, naming the proposal that it wrote, and
    /// exits 3. Run again, it says the same and proposes nothing twice.
    #[test]
    fn a_second_act_that_the_store_refuses() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let mut host = planning(&kit, &folder, Rc::new(Cell::new(0)));
            let (first, second) = (support::id(0xa1), support::id(0xa2));
            let (bolt, other) = (support::id(0xb1), support::id(0xb2));
            support::commit(
                &kit,
                "v1.ProposalMade",
                support::proposal_made(
                    &first,
                    &[support::made_bolt(&bolt, "the-bolt")],
                    &[support::unit(&support::id(0xc1), Some(&bolt), "first", &[])],
                ),
            )
            .await;
            let file = params(
                &kit,
                &brief_of(vec![due(BOOM, &[KEEPS]), due(ROLLWAY, &[SIGNS])], vec![]),
            );
            walk(&mut host, &file).await.unwrap();
            answered(
                &folder,
                vec![
                    placed(
                        1,
                        "keep-each-claim",
                        "claims-are-kept",
                        "Each claim is kept.",
                    ),
                    placed(2, "sign-each-act", "acts-are-signed", "Each act is signed."),
                ],
            );
            let composition = compose(&mut host, &file).await.unwrap();

            support::commit(
                &kit,
                "v1.ProposalAnswered",
                json!({
                    "proposal": first,
                    "answer": "sent-back",
                    "changes": 0,
                    "units": [],
                    "notes": "",
                    "signature": support::SIGNATURE,
                    "at": support::AT,
                }),
            )
            .await;
            support::commit(
                &kit,
                "v1.ProposalMade",
                support::proposal_made(
                    &second,
                    &[support::made_bolt(&other, "the-other-bolt")],
                    &[support::unit(
                        &support::id(0xc2),
                        Some(&other),
                        "second",
                        &[],
                    )],
                ),
            )
            .await;

            let before = commits(&folder);
            let outcome = write(&mut host, composition).await;
            let shown = printed(&outcome, false);
            assert_eq!(shown.exit, 3, "{shown:?}");
            assert_eq!(commits(&folder), before + 1);
            assert_eq!(
                last_files(&folder),
                [
                    ".rollway-planning/clashes.json",
                    ".rollway-planning/proposed.json"
                ]
            );
            let clashed = run_file(&folder, "clashes.json");
            let logged = support::logged(&kit).await;
            let again = printed(&propose(&mut host, &file).await, false);
            assert_eq!((again.exit, again.stderr), (3, shown.stderr));
            assert_eq!(run_file(&folder, "clashes.json"), clashed);
            assert_eq!(support::logged(&kit).await, logged);
            let clash = &clashed["clashes"][0];
            assert_eq!(clash["clash"], "refused");
            assert_eq!(clash["act"], "v1.ProposalChanged");
            assert_eq!(clash["rule"], "proposal-not-waiting");
            assert_eq!(clash["questions"], json!([2]));
            assert_eq!(
                support::logged(&kit).await,
                [
                    "v1.ProposalMade",
                    "v1.ProposalAnswered",
                    "v1.ProposalMade",
                    "v1.ProposalMade",
                    "v1.BoltOwnerSet",
                    "v1.ProposalPartsSet",
                ]
            );
            let (standing, _) = support::store(&kit).read().await.unwrap();
            let written = clashed["written"]["proposal"].as_str().unwrap();
            let made = standing.proposal(written).unwrap();
            assert_eq!(made.repositories, [BOOM]);
            assert!(made.waits());
        });
    }
}
