//! `rollway ask`: a member's ask for work in one repository, by the
//! accepted claims to make hold there
//! (a-member-asks-for-work-by-naming-a-repository-and-the-claims-to-make-hold).
//! It takes each claim at its accepted version from `boom`, asks `flume`
//! which kinds can run in the repository, composes the
//! brief of a planning run by the crate that the cloud composes it by
//! (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run),
//! and asks `flume` to launch the kind `rollway/plan` with the brief's text
//! as the launch's parameters. So a drive with no cloud gets work planned
//! (no-open-source-tool-needs-the-cloud).
//!
//! The run that it launches reads the plan. The ask reads Rollway's store
//! before that only for the amendments that were refused, on a drive with no
//! cloud, since it composes the brief that names them
//! ([`super::amendments::asked_in`]), and it makes no store. Once the run is
//! launched, [`super::taken`] says which of the claims were planned already.
//! [`wait`] then follows the run by its status, says each of its stages and
//! what its agent does as a follow says a unit's, with the last line of a
//! terminal and the same wait for a slow flume ([`super::follow`]), and reads
//! Rollway's store once the run ends, for the proposal that it made. Each
//! program runs through weir-resident's child call
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call).

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use rollway_brief::Brief;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::time::Instant;
use weir_bounded::{span, Halt, TRY_FOR};
use weir_resident::children::{Call, Run};
use weir_resident::store::DriveId;
use weir_terminal::{Weight, Words};

use super::follow::{
    changed, next_look, not_given, say, silence, Change, Followed, Given, Screen, Silence, Told,
    Waited,
};
use super::planned::proposal_of;
use super::show::show;
use super::{last_digits, next_command, Answer, Host, Outcome, Refused, WAITING};
use crate::boom;
use crate::drive::LOCAL;
use crate::flume;
use crate::new_work::{self, AskNewWork};
use crate::pages;
use crate::planning::commit::{self, PLANNED};
use crate::planning::kinds::Runs;
use crate::planning::reasons::Planned;
use crate::planning::walk::unplanned_in;
use crate::programs;

/// The kind that an ask launches, at the version that flume's locks give.
pub(super) const KIND: &str = "rollway/plan";

/// Gives, of the repository that it is given, the amendments of its started
/// units that were refused, by their ids, or why they do not read.
pub type Refusals<'a> = dyn Fn(&str) -> Result<Amendments, String> + 'a;

/// What an ask reads of the amendments of a repository's units.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Amendments {
    /// The id of each that was refused.
    pub refused: Vec<String>,
    /// The rules, by their names, for whose plan a unit waits before it starts
    /// ([`crate::planning::walk::awaited`]).
    pub awaited: BTreeSet<String>,
    /// Why nobody knows of some unit whether it waits, in Boom's words, where Boom
    /// does not say what is in force of each version that the units name.
    pub unread: Option<String>,
}

/// What an ask takes from the host.
pub struct Asking<'a> {
    /// The drive that the ask is of, in flume, in the brief and, but for
    /// `local`, in Boom ([`boom::drive_options`]).
    pub drive: DriveId,
    /// The call that runs `boom` and `flume`, each on `PATH`.
    pub run: Box<dyn Run>,
    /// The source of the ids that Rollway gives.
    pub ids: Box<dyn FnMut() -> Result<String, String>>,
    /// What says whether new work may start in the drive.
    pub new_work: AskNewWork,
    /// What gives the amendments of a repository's units.
    pub refused: Box<Refusals<'a>>,
}

/// What a member asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// The repository, as `owner/name` on its forge.
    pub repository: String,
    /// Each claim to make hold there, by its name or its version.
    pub claims: Vec<String>,
    /// The folder of the repository, else the host's clone of it.
    pub folder: Option<PathBuf>,
    /// The kinds that a unit may name, else each that can run in the
    /// repository.
    pub kinds: Vec<String>,
    /// The recipient of the run's ends, else the one that flume finds,
    /// else Rollway itself.
    pub recipient: Option<String>,
    /// The priority of the run's launch, or none for flume's own.
    pub priority: Option<i64>,
}

/// What `boom query` gives, of which an ask reads each claim that stands
/// for the repository, at its accepted version.
#[derive(Deserialize)]
struct Standing {
    claims: Vec<StandingClaim>,
}

#[derive(Deserialize)]
struct StandingClaim {
    name: String,
    kind: String,
    version: String,
    statement: String,
}

/// What `flume clone` gives: the folder of the host's clone, or none.
#[derive(Deserialize)]
struct Cloned {
    clone: ClonedFolder,
}

#[derive(Deserialize)]
struct ClonedFolder {
    folder: Option<PathBuf>,
}

/// What `flume launch` gives: the place that it made.
#[derive(Deserialize)]
struct Launched {
    launched: LaunchedPlace,
}

#[derive(Deserialize)]
struct LaunchedPlace {
    place: Place,
}

/// A place of flume's: its location, its id, and its kind at its version.
#[derive(Deserialize)]
struct Place {
    place: String,
    store_id: String,
    identity: String,
    /// Why flume refused the launch's priority, where it made the place
    /// without one.
    #[serde(skip)]
    no_priority: Option<String>,
}

/// Asks for the work that `asked` names: composes the brief, finds the
/// repository's folder and launches a planning run in it. It gives its
/// answer, and the run as a person follows it. It is refused before any of that while
/// the drive joins a cloud, since a planning run is new work.
pub fn ask(asking: &mut Asking, asked: &Asked) -> Result<(Answer, Followed), Refused> {
    if let Some(why) = new_work::refusal(&(asking.new_work)(&asking.drive)) {
        return Err(Refused::Words(why));
    }
    let (due, elaborations) = claimed(asking, asked)?;
    let folder = match &asked.folder {
        Some(folder) => folder.clone(),
        None => cloned(asking, &asked.repository)?,
    };
    let kinds = kinds(asking, asked, &folder)?;
    // What does not read refuses nothing: the run takes each amendment to count.
    let (amended, unread) = match (asking.refused)(&asked.repository) {
        Ok(amended) => (amended, None),
        Err(why) => (Amendments::default(), Some(why)),
    };
    let text = composed(asking, asked, (&due, &kinds), &amended.refused)?;
    let brief = rollway_brief::read(&text).map_err(Refused::InvalidInput)?;
    let not_known = unread.as_deref().or(amended.unread.as_deref());
    is_planned(asking, &brief, &amended.awaited, not_known)?;
    let claims = claims(&brief);
    let (name, place) = launched(asking, asked, &claims, &folder, &text)?;

    let mut page = pages::plain(&format!(
        "asked for work in {}, to make hold:",
        asked.repository
    ));
    for claim in &claims {
        page.push(Words::new(Weight::Plain, claim).inset(2));
    }
    page.push(Words::new(
        Weight::Plain,
        format!(
            "launched {} at {}, place {}",
            place.identity, place.place, place.store_id
        ),
    ));
    let mut answer = Answer::new(
        page,
        json!({
            "repository": asked.repository,
            "claims": claims,
            "kind": place.identity,
            "place": place.place,
            "id": place.store_id,
            "brief": brief,
        }),
    );
    if !elaborations.is_empty() {
        answer.json["elaborations"] = json!(elaborations);
    }
    if let Some((priority, why)) = asked.priority.zip(place.no_priority) {
        let words = format!("flume refuses it, so the launch went without one: {why}");
        answer.pages.extend(
            not_given(&format!("priority {priority}"), &words)
                .answer()
                .pages,
        );
        answer.json["priority_refused"] = json!(why);
    }
    if let Some(why) = unread {
        answer.then(pages::plain(&format!(
            "it is not known which amendments were refused, so the run takes each to count: {why}"
        )));
        answer.json["refused_unread"] = json!(why);
    }
    let run = Followed {
        repository: asked.repository.clone(),
        place: flume::place_name(KIND, &name),
        name: "planning".to_owned(),
        title: String::new(),
        heading: Some(HEADING.to_owned()),
        id: Some(place.store_id),
        folder,
        given: Some(Given {
            plans: true,
            claims,
        }),
        drop_command: None,
    };
    Ok((answer, run))
}

/// What stands above the records of a planning run in a terminal.
const HEADING: &str = "Your plan is being made";

/// Waits until the proposal of the planning run `run` stands, says each
/// stage of the run, what its agent does and what it asks of the person on
/// `screen`, and gives the proposal's sheet, or why there is nothing to
/// build. It is refused in the run's own words where the run ends with
/// neither, and where flume stays silent.
/// A person who stops the waiting stops that alone.
pub async fn wait(host: &mut Host, screen: &mut Screen, run: &Followed) -> Outcome {
    let mut told = Told::default();
    let mut failed = None;
    let mut unread: Option<String> = None;
    let mut look = Duration::ZERO;
    let begun = Instant::now();
    let mut silence = Silence::new();
    loop {
        let mut said: Vec<Change> = Vec::new();
        let status = flume::status(&*host.run, &run.folder, &run.place);
        if matches!(&status, Err(why) if flume::is_slow(why)) {
            match silence.wait(screen, &host.clock).await {
                Waited::Over => continue,
                Waited::Stopped => return Ok(stopped(host)),
                Waited::Silent => return Err(silent(host)),
            }
        }
        silence.is_broken();
        match status {
            Ok(place) => match ended(place.as_ref()) {
                Ended::No => {
                    failed = None;
                    said =
                        place.map_or_else(Vec::new, |place| changed(host, run, &mut told, &place));
                }
                // flume can be about to take a stage that failed to the
                // next, so a failure counts once two looks find it.
                Ended::Failed(words) if failed.as_ref() != Some(&words) => failed = Some(words),
                Ended::Failed(words) => {
                    let folder = place.and_then(|place| place.place);
                    return made(host, run, folder.as_deref(), &words, false).await;
                }
                Ended::Over(words) => {
                    let folder = place.and_then(|place| place.place);
                    return made(host, run, folder.as_deref(), &words, true).await;
                }
            },
            Err(why) if unread.as_ref() != Some(&why) => {
                let words = format!("flume does not give the run: {why}");
                screen.says(&Answer::new(pages::plain(&words), json!({"words": why})));
                unread = Some(why);
            }
            Err(_) => {}
        }
        say(screen, &host.clock, &said);
        look = next_look(look, !said.is_empty() || look.is_zero());
        let line = || {
            let told = failed.is_none().then_some(&told);
            told.and_then(|told| told.now().line((host.clock)(), begun.elapsed()))
        };
        if screen.stopped_within(look, &line).await {
            return Ok(stopped(host));
        }
    }
}

/// The answer to a person who stopped the waiting.
fn stopped(host: &Host) -> Answer {
    let next = next_command(host, WAITING);
    let words = "stopped waiting: the planning run goes on. Its proposal comes in: ";
    let page = pages::one(pages::command(words, &next));
    Answer::new(page, json!({"next": [next]}))
}

/// The refusal of a wait that flume answers nothing.
fn silent(host: &Host) -> Refused {
    Refused::Words(format!(
        "{}, so the wait ends. The planning run goes on. Its proposal comes in: {}",
        silence(),
        next_command(host, WAITING)
    ))
}

/// Whether a planning run ended, with why it made nothing.
pub(super) enum Ended {
    No,
    /// Each of its regions reached its end, or its place is gone.
    Over(String),
    /// It waits for a retry of a stage that failed.
    Failed(String),
}

/// Whether the run whose place is `place` ended.
pub(super) fn ended(place: Option<&flume::Place>) -> Ended {
    let Some(place) = place else {
        return Ended::Over("its place is gone".to_owned());
    };
    let waits = place.waiting_on.as_ref();
    if place.statechart.as_ref().is_some_and(|chart| chart.over) {
        return Ended::Over(printed_last(place).unwrap_or_else(|| "it gave no reason".to_owned()));
    }
    match waits {
        Some(waits) if waits.act == "retry" && waits.why != "answer" => {
            let words = waits.words.clone().unwrap_or_else(|| waits.why.clone());
            Ended::Failed(printed_last(place).unwrap_or(words))
        }
        _ => Ended::No,
    }
}

/// What the last command stage of `place` that ended printed, or none.
fn printed_last(place: &flume::Place) -> Option<String> {
    let stages = place.stages.iter().rev();
    let ran = stages.filter_map(|stage| stage.end.as_ref()?.ran.as_ref());
    let printed = std::fs::read(&ran.into_iter().next()?.output).ok()?;
    let words = shown(&printed);
    let words = words.strip_prefix("rollway: ").unwrap_or(&words);
    (!words.is_empty()).then(|| words.to_owned())
}

/// The sheet of the proposal that the ended planning run `run` made or
/// changed, with the reason of each choice that it left in `folder`, its
/// place's. Where it made none, a run that is over answers with what it did
/// instead and why: it found that a rule needs no work, or that a unit of a part
/// sent back has begun, or it amended a started unit or left one for another
/// run. Another is refused with `why`.
async fn made(
    host: &mut Host,
    run: &Followed,
    folder: Option<&Path>,
    why: &str,
    is_over: bool,
) -> Outcome {
    let place = run.id.clone().unwrap_or_default();
    let proposal = host
        .store
        .reading(|reading| proposal_of(reading, &place))
        .await
        .map_err(Refused::Words)?;
    match proposal {
        Some(proposal) => {
            let mut sheet = show(host, Some(&proposal), false).await?;
            if let Some(mut planned) = folder.and_then(planned) {
                // The sheet gives what the proposal's reasons keep.
                let kept = sheet.json["reasons"].to_string();
                let is_kept = |says: &str| {
                    let says = json!(says).to_string();
                    kept.contains(says.trim_matches('"'))
                };
                planned.untold.retain(|one| !is_kept(&one.says));
                planned.answered.retain(|one| !is_kept(&one.says()));
                if let Some(mut words) = planned.page() {
                    words.blank();
                    sheet.first(words);
                }
                sheet.json["nothing_to_build"] = json!(planned.nothing_to_build());
                sheet.json["planned"] = json!(planned);
            }
            let mut here = pages::plain("the plan is here:");
            here.blank();
            sheet.first(here);
            Ok(sheet)
        }
        None => {
            let planned = folder.filter(|_| is_over).and_then(planned);
            let says_why = |planned: &Planned| {
                !planned.nothing_to_build().is_empty()
                    || !planned.begun.is_empty()
                    || !planned.amended.is_empty()
                    || !planned.left.is_empty()
            };
            match planned.filter(says_why) {
                Some(planned) => Ok(Answer::new(
                    planned.page().unwrap_or_default(),
                    json!({
                        "nothing_to_build": planned.nothing_to_build(),
                        "planned": planned,
                    }),
                )),
                None => Err(Refused::Words(format!(
                    "the planning run ended with no proposal: {why}"
                ))),
            }
        }
    }
}

/// Each claim that `asked` names, as the brief gives it, at the version and
/// in the words that Boom accepts, with the intents that the version names
/// (everything-done-for-an-intent-names-it-by-version); and each elaboration
/// that proposed one of them, `<repository>/<name>`, once.
fn claimed(asking: &Asking, asked: &Asked) -> Result<(Vec<Value>, Vec<String>), Refused> {
    if !rollway_brief::is_repository(&asked.repository) {
        return Err(Refused::InvalidInput(format!(
            "{:?} is not a repository: owner/name on its forge",
            asked.repository
        )));
    }
    let name = registered(asking, &asked.repository)?;
    let standing: Standing = boom_answers(asking, &["query", "--repository", &name])?;
    let shows = boom_command(asking, &["query", "--repository", &name]);
    let mut elaborations: Vec<String> = Vec::new();
    let claims = asked.claims.iter();
    let claims = claims
        .map(|claim| {
            let claim = accepted(&standing, claim, &asked.repository, &shows)?;
            let cited = format!("{}@{}", claim.name, claim.version);
            let shown: Shown = boom_answers(asking, &["show", &cited])?;
            for elaboration in shown.origin.iter().filter_map(boom::Origin::elaboration) {
                if !elaborations.contains(&elaboration) {
                    elaborations.push(elaboration);
                }
            }
            let intents = intents(&shown, &cited)?;
            Ok(json!({
                "claim": cited,
                "statement": claim.statement,
                "held": false,
                "intents": intents,
            }))
        })
        .collect::<Result<Vec<Value>, Refused>>()?;
    Ok((claims, elaborations))
}

/// What `boom show` gives of a claim's version, of which an ask reads the
/// intents and where the version came from.
#[derive(Deserialize)]
struct Shown {
    intents: Vec<boom::NamedIntent>,
    #[serde(default)]
    origin: Vec<boom::Origin>,
}

/// The intents that the claim `claim`, by its version, names in `shown`, as a
/// brief gives them. Boom names an intent's maker by their name in Boom,
/// which is no member's id, so the brief gives none as its owner. An intent
/// that was rejected or split ended with no work of its own, so it reads
/// `canceled`, the one word that a brief has for that.
fn intents(shown: &Shown, claim: &str) -> Result<Vec<Value>, Refused> {
    let intents = shown.intents.iter().map(|each| {
        let cited = each.cited();
        let state = match each.state.as_deref() {
            Some("in_progress") => "in-progress",
            Some("rejected" | "split") => "canceled",
            Some(state) => state,
            None => {
                return Err(Refused::Words(format!(
                    "`boom show {claim}` names the intent {cited} and gives no state of it"
                )))
            }
        };
        Ok(json!({"intent": cited, "state": state, "owner": null}))
    });
    intents.collect()
}

/// That planning plans one claim of `brief` or more, by the states of their
/// intents (an-intents-state-steers-what-planning-plans), or since a unit waits
/// for the plan of one that `awaited` names. An ask of none is refused before
/// anything is launched, naming why of each and the command that shows each
/// intent, and `unread`, why nobody knows whether a unit waits, where that is so.
fn is_planned(
    asking: &Asking,
    brief: &Brief,
    awaited: &BTreeSet<String>,
    unread: Option<&str>,
) -> Result<(), Refused> {
    let repositories = brief.repositories.iter();
    let claims = repositories.flat_map(|each| each.claims.iter().map(move |claim| (each, claim)));
    let mut lines = Vec::new();
    for (repository, claim) in claims {
        let Some(why) = unplanned_in(repository, awaited, claim) else {
            return Ok(());
        };
        lines.push(format!("  {}: {why}", claim.claim));
        for intent in &claim.intents {
            let shows = boom::intent_command(&intent.intent, asking.drive.as_str());
            lines.push(format!("    `{shows}` gives {}", intent.intent));
        }
    }
    if let Some(why) = unread {
        lines.push(format!(
            "  it is not known whether a unit waits for the plan of one: {why}"
        ));
    }
    Err(Refused::Words(format!(
        "nothing was launched, since planning plans the rules of intents in progress:\n{}",
        lines.join("\n")
    )))
}

/// The kinds that a unit of `asked` may name: those that it names, else
/// each that flume can run in `folder` and land, but Rollway's own, which no
/// unit names. It is refused, before anything is launched, with flume's
/// words for each kind that can't run.
fn kinds(asking: &Asking, asked: &Asked, folder: &Path) -> Result<Vec<String>, Refused> {
    let runs = Runs::of(&*asking.run, folder, &asked.repository, &asked.kinds);
    let runs = runs.map_err(Refused::Words)?;
    if let Some(unheld) = runs.left_out.iter().find(|one| !one.is_held) {
        return Err(Refused::InvalidInput(unheld.why.clone()));
    }
    let is_refused = !asked.kinds.is_empty() && !runs.left_out.is_empty();
    if is_refused || runs.kinds.is_empty() {
        return Err(Refused::Words(format!(
            "nothing was launched, since {}",
            runs.no_work()
        )));
    }
    Ok(runs.kinds)
}

/// The text of the brief of `asked`: its repository, due because a member
/// asked, with `claims`, `kinds`, no member for its new bolts, no intent
/// whose next elaboration is due, and the amendments `refused`.
fn composed(
    asking: &Asking,
    asked: &Asked,
    (claims, kinds): (&[Value], &[String]),
    refused: &[String],
) -> Result<String, Refused> {
    let due = json!({
        "drive": asking.drive.as_str(),
        "kinds": kinds,
        "repositories": [{
            "repository": asked.repository,
            "owner": null,
            "reasons": [{"why": "asked", "link": null}],
            "claims": claims,
        }],
        "intents": [],
        "refused_amendments": refused,
    });
    rollway_brief::compose(&due.to_string()).map_err(Refused::InvalidInput)
}

/// The name by which Boom registers `repository`: the one whose remote
/// ends in `/<owner>/<name>`. `boom query` answers for a name that Boom
/// does not register too, so an ask reads the name first.
fn registered(asking: &Asking, repository: &str) -> Result<String, Refused> {
    let registered: boom::Registered = boom_answers(asking, &["repo", "show"])?;
    let mut names = registered.names_of(repository);
    let next = vec![boom_command(asking, &["repo", "show"])];
    let drive = match asking.drive.as_str() {
        LOCAL => "drive that it reads by default".to_owned(),
        drive => format!("drive {drive}"),
    };
    match names.len() {
        1 => Ok(names.remove(0)),
        0 => Err(Refused::NotFound {
            words: format!(
                "boom registers no repository with the remote of {repository} on the {drive}: `boom repo add` registers it"
            ),
            next,
        }),
        _ => Err(Refused::Ambiguous {
            words: format!(
                "boom registers {repository} by {} names on the {drive}, {}: an ask takes a repository of one name",
                names.len(),
                names.join(", ")
            ),
            next,
        }),
    }
}

/// The claim that `named` names, a claim's name or its version, taken from
/// what `standing` gives for `repository`:
/// refused where it is no decision or invariant there, or where Boom
/// accepts another version. `shows` is the command that shows what Boom
/// holds for the repository.
fn accepted<'a>(
    standing: &'a Standing,
    named: &str,
    repository: &str,
    shows: &str,
) -> Result<&'a StandingClaim, Refused> {
    let (name, version) = match named.split_once('@') {
        Some((name, version)) => (name, Some(version)),
        None => (named, None),
    };
    let Some(claim) = standing.claims.iter().find(|claim| claim.name == name) else {
        return Err(Refused::NotFound {
            words: format!(
                "boom gives no decision or invariant {name:?} that stands for {repository}"
            ),
            next: vec![shows.to_owned()],
        });
    };
    if !boom::is_asked_for(&claim.kind) {
        return Err(Refused::InvalidInput(format!(
            "{name} is of the kind {} in Boom: an ask names decisions and invariants",
            claim.kind
        )));
    }
    let accepted = format!("{name}@{}", claim.version);
    if version.is_some_and(|version| version != claim.version) {
        return Err(Refused::InvalidInput(format!(
            "{named} is not the version that Boom accepts, {accepted}"
        )));
    }
    Ok(claim)
}

/// The reasons that a planning run left in `folder`; none where it left
/// none, as a run of an older version.
pub(super) fn planned(folder: &Path) -> Option<Planned> {
    let text = commit::read(folder, PLANNED).ok()??;
    serde_json::from_str(&text).ok()
}

/// Each claim of `brief`, by its version, once.
fn claims(brief: &Brief) -> Vec<String> {
    brief
        .repositories
        .iter()
        .flat_map(|repository| &repository.claims)
        .map(|claim| claim.claim.clone())
        .collect()
}

/// The folder of the host's clone of `repository`, as flume gives it.
fn cloned(asking: &Asking, repository: &str) -> Result<PathBuf, Refused> {
    let cloned: Cloned = answered(asking, "flume", &["clone", repository], &["--json"])?;
    cloned.clone.folder.ok_or_else(|| Refused::NotFound {
        words: format!(
            "flume knows no clone of {repository} on this host: name its folder with --folder"
        ),
        next: Vec::new(),
    })
}

/// Launches a planning run of `asked` in `folder`, whose parameters are
/// `text`, and gives its name and its place. Where the ask names no
/// recipient and flume finds none, the launch names Rollway itself. Where
/// flume refuses the ask's priority, the launch goes without one. flume
/// reads the parameters' file once, whole, so the file goes once flume has
/// answered. The launch may take an hour, [`flume::LAUNCH_FOR`]: flume
/// readies the place before it answers and ends that setup at 55 minutes, so
/// the limit ends no launch that still goes on, which could leave a place
/// that the member never hears of.
fn launched(
    asking: &mut Asking,
    asked: &Asked,
    claims: &[String],
    folder: &Path,
    text: &str,
) -> Result<(String, Place), Refused> {
    let id = (asking.ids)().map_err(Refused::Words)?;
    let unwritten = |error: std::io::Error| {
        Refused::Words(format!(
            "the brief is not written for flume to read: {error}"
        ))
    };
    let mut file = tempfile::Builder::new()
        .prefix("rollway-ask-")
        .suffix(".json")
        .tempfile()
        .map_err(unwritten)?;
    file.write_all(text.as_bytes()).map_err(unwritten)?;
    file.flush().map_err(unwritten)?;

    let name = format!("ask-{}", last_digits(&id));
    let words = format!(
        "Plan work in {} to make hold: {}.",
        asked.repository,
        claims.join(", ")
    );
    let arguments: [&OsStr; 14] = [
        "launch".as_ref(),
        "--json".as_ref(),
        "--kind".as_ref(),
        KIND.as_ref(),
        "--name".as_ref(),
        name.as_ref(),
        "--repository".as_ref(),
        folder.as_ref(),
        "--drive".as_ref(),
        asking.drive.as_str().as_ref(),
        "--params-file".as_ref(),
        file.path().as_ref(),
        "--brief".as_ref(),
        words.as_ref(),
    ];
    let launch = |recipient: Option<&str>, priority: Option<&str>| {
        let mut arguments = arguments.to_vec();
        if let Some(recipient) = recipient {
            arguments.extend(["--recipient".as_ref(), OsStr::new(recipient)]);
        }
        if let Some(priority) = priority {
            arguments.extend(["--priority".as_ref(), OsStr::new(priority)]);
        }
        ran(
            asking,
            "flume",
            "flume launch",
            &arguments,
            flume::LAUNCH_FOR,
        )
    };
    let mut recipient = asked.recipient.as_deref();
    let mut priority = asked.priority.map(|priority| priority.to_string());
    let mut no_priority = None;
    let printed = loop {
        let printed = launch(recipient, priority.as_deref());
        let Err(Refused::Words(words)) = &printed else {
            break printed;
        };
        if recipient.is_none() && flume::finds_no_recipient(words) {
            recipient = Some(flume::RECIPIENT);
            continue;
        }
        no_priority = priority.take().and_then(|_| flume::refuses_priority(words));
        if no_priority.is_none() {
            break printed;
        }
    };
    let printed = printed.map_err(|refused| match refused {
        Refused::Words(words) => match flume::unlocked(&words) {
            Some(lock) => Refused::NotFound {
                words: format!(
                    "nothing was launched, since no lock of this host holds the planning kind: run `{lock}`, then ask again"
                ),
                next: vec![lock],
            },
            None => Refused::Words(words),
        },
        refused => refused,
    })?;
    let launched: Launched = serde_json::from_slice(&printed).map_err(|error| {
        Refused::Words(format!(
            "flume launched the run, and its answer does not read: {error}: it printed {}",
            shown(&printed)
        ))
    })?;
    let place = Place {
        no_priority,
        ..launched.launched.place
    };
    Ok((name, place))
}

/// What `boom` answers to `subcommand` for the ask's drive.
fn boom_answers<T: DeserializeOwned>(asking: &Asking, subcommand: &[&str]) -> Result<T, Refused> {
    let mut options = boom::drive_options(asking.drive.as_str());
    options.push("--json");
    answered(asking, "boom", subcommand, &options)
}

/// The command that shows a person what `boom` answers to `subcommand` for
/// the ask's drive.
fn boom_command(asking: &Asking, subcommand: &[&str]) -> String {
    let options = boom::drive_options(asking.drive.as_str());
    [&["boom"], subcommand, &options].concat().join(" ")
}

/// What `program` answers, as JSON, to the subcommand and its words
/// `subcommand` with `options`, within the family's limit for a try.
fn answered<T: DeserializeOwned>(
    asking: &Asking,
    program: &str,
    subcommand: &[&str],
    options: &[&str],
) -> Result<T, Refused> {
    let called = format!("{program} {}", subcommand.join(" "));
    let arguments: Vec<&OsStr> = subcommand.iter().chain(options).map(OsStr::new).collect();
    let printed = ran(asking, program, &called, &arguments, TRY_FOR)?;
    serde_json::from_slice(&printed)
        .map_err(|error| Refused::Words(format!("the answer of `{called}` does not read: {error}")))
}

/// What `program` printed on standard output for `arguments`, run to its
/// end or to `limit`: refused in words that name the call `called` and give
/// the program's own reason where it does not run, does not end in time or
/// exits other than 0.
fn ran(
    asking: &Asking,
    program: &str,
    called: &str,
    arguments: &[&OsStr],
    limit: Duration,
) -> Result<Vec<u8>, Refused> {
    let mut command = Command::new(program);
    command.args(arguments);
    let ended = asking
        .run
        .output(Call::new(called, command, limit), &Halt::default())
        .map_err(|error| Refused::Words(format!("{program} does not run: {error}")))?;
    if ended.stopped.is_some() {
        return Err(Refused::Words(format!(
            "`{called}` was still going after {}, and was stopped",
            span(limit)
        )));
    }
    match ended.status {
        Some(status) if status.success() => Ok(ended.stdout),
        status => Err(Refused::Words(format!(
            "`{called}` did not answer: {}",
            reason(&ended.stdout, &ended.stderr).unwrap_or_else(|| match status {
                Some(status) => format!("it gave no reason, {status}"),
                None => "it gave no reason".to_owned(),
            })
        ))),
    }
}

/// The reason that a program gave for a refusal: the one of its JSON, in
/// each form that [`programs::reason`] reads, else what it printed on standard error, else
/// on standard output.
fn reason(stdout: &[u8], stderr: &[u8]) -> Option<String> {
    let answer: Value = serde_json::from_slice(stdout).unwrap_or_default();
    programs::reason(&answer).map(str::to_owned).or_else(|| {
        [stderr, stdout]
            .into_iter()
            .map(shown)
            .find(|text| !text.is_empty())
    })
}

/// What a program printed, as text with no space around it.
fn shown(printed: &[u8]) -> String {
    String::from_utf8_lossy(printed).trim().to_owned()
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::sync::{Arc, Mutex};

    use rollway_rules::NewWork;
    use weir_resident::kit::{self, Scripted};

    use super::*;
    use crate::commands::follow::world::{self, screen, Step, World};
    use crate::commands::support::flat;
    use crate::commands::{printed, support};
    use crate::drive::local;

    const REPOSITORY: &str = "boomdrivedev/trial-repo";
    const GREETS: &str = "the-greeting-names-its-reader";
    const GREETS_ACCEPTED: &str = "the-greeting-names-its-reader@3a91c0d2e8f4";
    const FALLS_BACK: &str = "a-greeting-falls-back-to-friend";
    const FALLS_BACK_ACCEPTED: &str = "a-greeting-falls-back-to-friend@77c1d4e09b2a";
    /// A narrative that stands for the repository.
    const TOLD: &str = "how-a-reader-is-greeted";

    /// The intent that `GREETS` names, by its version.
    const WELCOME: &str = "each-reader-feels-welcome@5e6f7a8b9c0d";

    /// The arguments of the first two reads of Boom.
    const SHOW: [&str; 3] = ["repo", "show", "--json"];
    const QUERY: [&str; 4] = ["query", "--repository", "trial", "--json"];

    /// The host of a test, whose programs `run` answers for, with ids of
    /// one minute: their first digits are the same, and a counter is their
    /// last.
    fn asking(run: impl Run + 'static) -> Asking<'static> {
        let counter = Cell::new(0xe0u32);
        Asking {
            drive: local(),
            run: Box::new(run),
            ids: Box::new(move || {
                counter.set(counter.get() + 1);
                Ok(format!("019b5f3a{:024x}", counter.get()))
            }),
            new_work: Arc::new(|_| NewWork::Starts),
            refused: Box::new(|_| Ok(Amendments::default())),
        }
    }

    /// An ask of `claims` in `REPOSITORY`.
    fn asked(claims: &[&str]) -> Asked {
        Asked {
            repository: REPOSITORY.to_owned(),
            claims: claims.iter().map(|claim| (*claim).to_owned()).collect(),
            ..Asked::default()
        }
    }

    /// `value` printed by a program that exits 0.
    fn gives(value: &Value) -> kit::Answer {
        kit::Answer::code(0).stdout(value.to_string())
    }

    /// A Boom that registers `REPOSITORY` as `trial` beside another whose
    /// remote ends alike, and gives two claims and a narrative for it: the
    /// one claim names the intent `WELCOME`, in progress, and the other none.
    fn boom() -> Scripted {
        let scripted = Scripted::default();
        gives_claims(&scripted);
        scripted
    }

    /// Scripts what [`boom`] gives in `scripted`, after what it holds: the
    /// first answer scripted for a call is the one that the call gets.
    fn gives_claims(scripted: &Scripted) {
        scripted.script(
            "boom",
            &SHOW,
            gives(&json!({"format": "boom-repo/1", "repositories": [
                {"name": "other", "remote": "github.com/other-boomdrivedev/trial-repo"},
                {"name": "none", "remote": null},
                {"name": "trial", "remote": "github.com/boomdrivedev/trial-repo.git"},
            ]})),
        );
        let claim = |name: &str, kind: &str, version: &str, statement: &str| {
            json!({
                "name": name,
                "kind": kind,
                "version": version,
                "statement": statement,
                "contexts": [],
            })
        };
        scripted.script(
            "boom",
            &QUERY,
            gives(
                &json!({"format": "boom-query/3", "repository": "trial", "claims": [
                    claim(FALLS_BACK, "invariant", "77c1d4e09b2a", "With no name, the greeting says friend."),
                    claim(GREETS, "decision", "3a91c0d2e8f4", "The greeting names its reader."),
                    claim(TOLD, "narrative", "0c1d2e3f4a5b", "How a reader is greeted"),
                ]}),
            ),
        );
        names(scripted, GREETS_ACCEPTED, &[(WELCOME, "in_progress")]);
        names(scripted, FALLS_BACK_ACCEPTED, &[]);
    }

    /// Scripts that the claim `claim` names `intents` in `boom`, each by its
    /// version and in its state.
    fn names(boom: &Scripted, claim: &str, intents: &[(&str, &str)]) {
        let intents = intents.iter().map(|(intent, state)| {
            let (name, version) = intent.split_once('@').unwrap();
            json!({"intent": name, "version": version, "subject": "Welcome.", "state": state})
        });
        let answer = json!({
            "format": "boom-show/3",
            "statement": "The words of a claim.",
            "intents": intents.collect::<Vec<Value>>(),
        });
        boom.script("boom", &["show", claim, "--json"], gives(&answer));
    }

    /// What `outcome` refuses, printed with exit 1.
    fn refused<T>(outcome: Result<T, Refused>) -> String {
        let Err(refused) = outcome else {
            panic!("it is not refused");
        };
        let shown = printed(&Err(refused), false);
        assert_eq!(shown.exit, 1);
        flat(&shown.stderr) + "\n"
    }

    /// What flume says of the kinds of a repository, each at its version
    /// with why it would not run.
    fn bound(kinds: &[(&str, Option<&str>)]) -> kit::Answer {
        let kinds: Vec<Value> = kinds
            .iter()
            .map(|(kind, refused)| match refused {
                Some(refused) => json!({"kind": kind, "lands": true, "refused": refused}),
                None => json!({"kind": kind, "lands": !kind.contains("spike")}),
            })
            .collect();
        gives(&json!({"status": {
            "places": [],
            "repositories": [{"repository": "/clones/trial-repo", "kinds": kinds}],
        }}))
    }

    /// The brief of `asked` with the kinds `change` and `chore`.
    fn briefed(asking: &Asking, asked: &Asked) -> Result<String, Refused> {
        let (claims, _) = claimed(asking, asked)?;
        let kinds = ["change", "chore"].map(str::to_owned);
        composed(asking, asked, (&claims, &kinds), &[])
    }

    /// An ask on a drive that joins a cloud, or of which nobody knows that, is refused in
    /// the words of a start, before `boom` or `flume` is called.
    #[test]
    fn joining_refuses_an_ask_before_any_call() {
        for (new_work, words) in [
            (
                support::joining(),
                "This drive is joining a cloud. New work starts there.",
            ),
            (
                support::not_known(),
                "It is not known whether this drive is joining a cloud, so nothing new starts: \
                 host.toml does not read.",
            ),
        ] {
            let boom = boom();
            let mut asking = asking(boom.clone());
            asking.new_work = Arc::new(move |_| new_work.clone());
            asking.refused = Box::new(|_| panic!("the store is not read"));
            let told = refused(ask(&mut asking, &asked(&[GREETS])));
            assert_eq!(told, format!("rollway: refused: {words}\n"));
            assert_eq!(boom.calls().len(), 0);
        }
    }

    mod brief {
        use super::*;

        /// The brief that `claims` compose, and the calls that it took.
        fn composed_of(asked: &Asked) -> (Result<String, Refused>, Vec<kit::Called>) {
            let boom = boom();
            (briefed(&asking(boom.clone()), asked), boom.calls())
        }

        /// The words of a refused ask of `claim`, for which no program but
        /// boom was called.
        fn refused_claim(claim: &str) -> String {
            let boom = boom();
            let words = refused(ask(&mut asking(boom.clone()), &asked(&[claim])));
            assert!(boom.calls().iter().all(|call| call.program == "boom"));
            words
        }

        /// Two claims of one elaboration are both due and name it once, and
        /// an origin that is a file names none.
        #[test]
        fn claims_of_one_elaboration() {
            let boom = Scripted::default();
            for claim in [GREETS_ACCEPTED, FALLS_BACK_ACCEPTED] {
                let shown = json!({"intents": [], "origin": [
                    {"file": "design.md", "fingerprint": "8d1fccacdeb3"},
                    {"repository": "trial", "elaboration": "greet", "reference": "elaboration:trial/greet"},
                ]});
                boom.script("boom", &["show", claim, "--json"], gives(&shown));
            }
            gives_claims(&boom);
            let named = claimed(&asking(boom), &asked(&[GREETS, FALLS_BACK]));
            let (due, elaborations) = named.unwrap_or_else(|_| panic!("it is refused"));
            let due: Vec<&Value> = due.iter().map(|claim| &claim["claim"]).collect();
            assert_eq!(due, [GREETS_ACCEPTED, FALLS_BACK_ACCEPTED]);
            assert_eq!(elaborations, ["trial/greet"]);
        }

        #[test]
        fn a_claim_by_its_name_alone() {
            let (text, _) = composed_of(&asked(&[GREETS]));
            let brief = rollway_brief::read(&text.unwrap()).unwrap();
            let claim = &brief.repositories[0].claims[0];
            assert_eq!(claim.claim, GREETS_ACCEPTED);
            assert_eq!(claim.statement, "The greeting names its reader.");
        }

        #[test]
        fn a_version_that_is_not_the_accepted_one() {
            let older = format!("{GREETS}@0a0a0a0a0a0a");
            let words = refused_claim(&older);
            assert!(words.contains(&older), "{words}");
            assert!(words.contains(GREETS_ACCEPTED), "{words}");
        }

        #[test]
        fn a_name_that_boom_does_not_give_and_a_narrative() {
            let words = refused_claim("a-greeting-is-loud");
            assert!(words.contains("a-greeting-is-loud"), "{words}");
            let words = refused_claim(TOLD);
            assert!(words.contains(TOLD), "{words}");
            assert!(words.contains("narrative"), "{words}");
        }

        /// A repository of no remote of Boom's, though another's remote
        /// ends in the same name: refused before a claim is read. One that
        /// Boom registers twice is refused too, and a text that is no
        /// repository before Boom is asked.
        #[test]
        fn a_repository_that_boom_does_not_register() {
            let unknown = Asked {
                repository: "boomdrivedev/unknown".to_owned(),
                ..asked(&[GREETS])
            };
            let (outcome, calls) = composed_of(&unknown);
            let words = refused(outcome);
            assert!(words.contains("boomdrivedev/unknown"), "{words}");
            assert!(words.contains("`boom repo add`"), "{words}");
            assert_eq!(calls.len(), 1);
            assert_eq!(calls[0].arguments, SHOW);

            let twice = Scripted::default();
            let remote = format!("github.com/{REPOSITORY}");
            twice.script(
                "boom",
                &SHOW,
                gives(&json!({"repositories": [
                    {"name": "trial", "remote": remote},
                    {"name": "trial-again", "remote": remote},
                ]})),
            );
            let words = refused(briefed(&asking(twice.clone()), &asked(&[GREETS])));
            assert!(words.contains(REPOSITORY), "{words}");
            assert!(words.contains("trial, trial-again"), "{words}");
            assert_eq!(twice.calls().len(), 1);

            let formless = Asked {
                repository: "trial-repo".to_owned(),
                ..asked(&[GREETS])
            };
            let (outcome, calls) = composed_of(&formless);
            assert!(refused(outcome).contains("\"trial-repo\""));
            assert_eq!(calls, []);
        }

        /// On the drive `local`, no read of Boom names a drive, so Boom
        /// answers from the one that it reads by default; on `d1`, each
        /// names it.
        #[test]
        fn boom_is_told_no_drive_where_rollways_is_local() {
            for (drive, options) in [("local", ""), ("d1", " --drive d1")] {
                let calls = [
                    format!("repo show{options} --json"),
                    format!("query --repository trial{options} --json"),
                    format!("show {GREETS_ACCEPTED}{options} --json"),
                ];
                let answers = [
                    json!({"repositories": [
                        {"name": "trial", "remote": format!("github.com/{REPOSITORY}")},
                    ]}),
                    json!({"claims": [{
                        "name": GREETS,
                        "kind": "decision",
                        "version": "3a91c0d2e8f4",
                        "statement": "The greeting names its reader.",
                    }]}),
                    json!({"statement": "The greeting names its reader.", "intents": []}),
                ];
                let boom = Scripted::default();
                for (call, answer) in calls.iter().zip(&answers) {
                    let arguments: Vec<&str> = call.split(' ').collect();
                    boom.script("boom", &arguments, gives(answer));
                }
                let mut asking = asking(boom.clone());
                asking.drive = DriveId::new(drive).unwrap();
                briefed(&asking, &asked(&[GREETS])).unwrap();
                let made: Vec<String> = boom
                    .calls()
                    .iter()
                    .map(|call| call.arguments.join(" "))
                    .collect();
                assert_eq!(made, calls);
            }
        }

        #[test]
        fn the_brief_of_an_ask() {
            let (text, _) = composed_of(&asked(&[GREETS_ACCEPTED]));
            let brief: Value = serde_json::from_str(&text.unwrap()).unwrap();
            assert_eq!(
                brief,
                json!({
                    "drive": "local",
                    "place": null,
                    "kinds": ["change", "chore"],
                    "repositories": [{
                        "repository": REPOSITORY,
                        "owner": null,
                        "reasons": [{"why": "asked", "link": null}],
                        "claims": [{
                            "claim": GREETS_ACCEPTED,
                            "statement": "The greeting names its reader.",
                            "held": false,
                            "intents": [{
                                "intent": WELCOME, "state": "in-progress", "owner": null,
                            }],
                        }],
                    }],
                    "intents": [],
                })
            );
        }

        /// A Boom that gives `GREETS` as the one claim of the repository.
        fn boom_of_one() -> Scripted {
            let boom = Scripted::default();
            let remote = format!("github.com/{REPOSITORY}");
            let registers = json!({"repositories": [{"name": "trial", "remote": remote}]});
            boom.script("boom", &SHOW, gives(&registers));
            let stands = json!({"claims": [{
                "name": GREETS, "kind": "decision", "version": "3a91c0d2e8f4",
                "statement": "The greeting names its reader.",
            }]});
            boom.script("boom", &QUERY, gives(&stands));
            boom
        }

        /// An intent that a person split and one that they rejected each
        /// read `canceled`, and a Boom that does not say which intents a
        /// claim names is refused, naming the claim and the field.
        #[test]
        fn the_states_of_an_asked_claims_intents() {
            let boom = boom_of_one();
            let split = "a-greeting-is-kind@0a1b2c3d4e5f";
            let states = [(WELCOME, "rejected"), (split, "split")];
            names(&boom, GREETS_ACCEPTED, &states);
            let text = briefed(&asking(boom), &asked(&[GREETS])).unwrap();
            let brief: Value = serde_json::from_str(&text).unwrap();
            let intents = brief["repositories"][0]["claims"][0]["intents"]
                .as_array()
                .unwrap();
            let given: Vec<_> = intents
                .iter()
                .map(|each| (&each["intent"], &each["state"]))
                .collect();
            let canceled = json!("canceled");
            assert_eq!(
                given,
                [(&json!(WELCOME), &canceled), (&json!(split), &canceled)]
            );

            let boom = boom_of_one();
            let says_none = gives(&json!({"statement": "The greeting names its reader."}));
            boom.script("boom", &["show", GREETS_ACCEPTED, "--json"], says_none);
            let words = refused(briefed(&asking(boom), &asked(&[GREETS])));
            assert!(words.contains(GREETS_ACCEPTED), "{words}");
            assert!(words.contains("missing field `intents`"), "{words}");
        }

        /// An ask of a claim whose one intent is done: planning would leave
        /// it unplanned, so nothing is launched, and the words say why and
        /// which command gives the intent.
        #[test]
        fn an_ask_of_a_done_intent() {
            let boom = boom_of_one();
            names(&boom, GREETS_ACCEPTED, &[(WELCOME, "done")]);
            let brief = briefed(&asking(boom.clone()), &asked(&[GREETS])).unwrap();
            let brief = rollway_brief::read(&brief).unwrap();
            let none = BTreeSet::new();
            let words = refused(is_planned(&asking(boom.clone()), &brief, &none, None));
            assert!(words.contains("nothing was launched"), "{words}");
            assert!(
                words.contains("its intents are all done or canceled"),
                "{words}"
            );
            assert!(
                words.contains("`boom intent show each-reader-feels-welcome` gives"),
                "{words}"
            );
            let asking = asking(boom);
            let words = refused(is_planned(&asking, &brief, &none, Some("no store reads")));
            assert!(words.contains("no store reads"), "{words}");

            let name = GREETS_ACCEPTED.split_once('@').unwrap().0.to_owned();
            let awaited = BTreeSet::from([name]);
            is_planned(&asking, &brief, &awaited, None).expect("a unit waits for its plan");
        }

        /// `boom` that does not start, that refuses in each form of its
        /// JSON, a kind that Rollway does not know among them, and whose
        /// answer lacks a field that the ask reads: each refusal names
        /// `boom` and why.
        #[test]
        fn boom_that_does_not_run() {
            let words = refused(briefed(&asking(Scripted::default()), &asked(&[GREETS])));
            assert!(words.contains("boom does not run: "), "{words}");

            for (answer, why) in [
                (
                    kit::Answer::code(3)
                        .stdout(r#"{"not_run": {"reason": "no store for the drive local"}}"#)
                        .stderr("boom: not run: no store for the drive local\n"),
                    "`boom repo show` did not answer: no store for the drive local\n",
                ),
                (
                    kit::Answer::code(1)
                        .stdout(r#"{"refused": {"reason": "no store for the drive local"}}"#),
                    "`boom repo show` did not answer: no store for the drive local\n",
                ),
                (
                    kit::Answer::code(1)
                        .stdout(r#"{"error": {"kind": "eclipsed", "message": "no store for the drive local", "next": ["boom init"]}}"#)
                        .stderr("boom: error\n"),
                    "`boom repo show` did not answer: no store for the drive local\n",
                ),
                (
                    gives(&json!({"repositories": [{"remote": "github.com/a/b"}]})),
                    "`boom repo show` does not read: missing field `name`",
                ),
            ] {
                let boom = Scripted::default();
                boom.script("boom", &SHOW, answer);
                let words = refused(briefed(&asking(boom), &asked(&[GREETS])));
                assert!(words.contains(why), "{words}");
            }
        }
    }

    mod launch {
        use weir_resident::kit::Setup;

        use super::*;
        use crate::store::open;

        const FOLDER: &str = "/clones/trial-repo";
        const PLACE: &str = "/places/16cfdf387d4e/plan--ask-000000e1";
        const ID: &str = "7c1e09b47c1e09b47c1e09b47c1e09b4";

        /// One launch that flume was asked: its arguments, and the text of
        /// the file that `--params-file` names, read while flume runs.
        #[derive(Clone, Debug, PartialEq, Eq)]
        struct Asks {
            arguments: Vec<String>,
            parameters: String,
        }

        /// A fake of the child call whose `flume launch` answers `launch`
        /// and keeps the parameters' text, and whose other calls the script
        /// answers.
        #[derive(Clone)]
        struct Keeping {
            scripted: Scripted,
            launch: kit::Answer,
            asks: Arc<Mutex<Vec<Asks>>>,
        }

        impl Run for Keeping {
            fn output(
                &self,
                call: Call,
                halt: &Halt,
            ) -> std::io::Result<weir_resident::children::Ended> {
                let arguments: Vec<String> = call
                    .command()
                    .get_args()
                    .map(|argument| argument.to_str().unwrap().to_owned())
                    .collect();
                if arguments.first().is_some_and(|first| first == "launch") {
                    assert_eq!(call.limit(), Duration::from_secs(3600));
                    let file = &arguments[after(&arguments, "--params-file")];
                    self.asks.lock().unwrap().push(Asks {
                        parameters: std::fs::read_to_string(file).unwrap(),
                        arguments: arguments.clone(),
                    });
                    let given: Vec<&str> = arguments.iter().map(String::as_str).collect();
                    self.scripted.script("flume", &given, self.launch.clone());
                } else {
                    assert_eq!(call.limit(), TRY_FOR);
                }
                self.scripted.output(call, halt)
            }
        }

        /// Where the value of the option `option` stands in `arguments`.
        fn after(arguments: &[String], option: &str) -> usize {
            1 + arguments.iter().position(|one| one == option).unwrap()
        }

        /// The place that flume gives for a launch.
        fn place() -> kit::Answer {
            gives(&json!({"launched": {"place": {
                "place": PLACE,
                "store_id": ID,
                "identity": "rollway/plan@9",
                "kind": "plan",
            }}}))
        }

        /// The arguments that ask flume which kinds run in `folder`.
        fn binding(folder: &str) -> [&str; 5] {
            ["status", "--binding", "--json", "--repository", folder]
        }

        /// Boom, and a flume that knows a clone of `REPOSITORY` in `folder`,
        /// runs a change and a chore there, and answers a launch with
        /// `launch`.
        fn host(folder: Option<&str>, launch: kit::Answer) -> Keeping {
            let kinds = [
                ("flume/change@12", Some("this version is over")),
                ("flume/change@13", None),
                ("flume/chore@2", None),
                ("repo/spike@1", None),
                ("rollway/bolt@1", None),
                ("repo/bolt@1", None),
            ];
            host_with(folder, launch, &kinds)
        }

        /// The same where flume says of the kinds what `kinds` gives.
        fn host_with(
            folder: Option<&str>,
            launch: kit::Answer,
            kinds: &[(&str, Option<&str>)],
        ) -> Keeping {
            let scripted = boom();
            scripted.script(
                "flume",
                &["clone", REPOSITORY, "--json"],
                gives(&json!({"clone": {
                    "repository": REPOSITORY,
                    "folder": folder,
                    "fetched": null,
                }})),
            );
            for folder in [FOLDER, "/elsewhere/trial-repo"] {
                scripted.script("flume", &binding(folder), bound(kinds));
            }
            Keeping {
                scripted,
                launch,
                asks: Arc::default(),
            }
        }

        /// The brief of an ask that names no kind gives each that can run
        /// and land there, at its newest version, and none of Rollway's
        /// own; one that names kinds gives those.
        #[test]
        fn the_kinds_of_an_ask() {
            for (kinds, expected) in [
                (vec![], vec!["change", "chore"]),
                (vec!["chore".to_owned()], vec!["chore"]),
            ] {
                let flume = host(Some(FOLDER), place());
                let work = Asked {
                    kinds,
                    ..asked(&[GREETS])
                };
                ask(&mut asking(flume.clone()), &work).unwrap();
                let parameters = flume.asks.lock().unwrap()[0].parameters.clone();
                assert_eq!(rollway_brief::read(&parameters).unwrap().kinds, expected);
            }
        }

        /// A kind that flume would refuse is refused with flume's words
        /// before anything is launched, where the ask names it, and where
        /// no other can run.
        #[test]
        fn a_kind_that_cant_run() {
            let why = "main holds no merge queue";
            let kinds = [
                ("flume/change@13", Some(why)),
                ("flume/chore@2", Some("another reason")),
            ];
            let named = Asked {
                kinds: vec!["change".to_owned()],
                ..asked(&[GREETS])
            };
            for (work, says) in [(named, 1), (asked(&[GREETS]), 2)] {
                let flume = host_with(Some(FOLDER), place(), &kinds);
                let words = refused(ask(&mut asking(flume.clone()), &work));
                assert!(
                    words.contains(&format!("flume/change@13: {why}")),
                    "{words}"
                );
                assert_eq!(words.matches("flume/").count(), says, "{words}");
                assert!(words.contains(".config/flume.toml"), "{words}");
                assert_eq!(*flume.asks.lock().unwrap(), []);
            }
        }

        /// The launch's arguments, in order, and its parameters: the text
        /// that the composition gives, byte for byte, in a file that goes
        /// once flume has answered.
        #[test]
        fn the_launch_and_its_parameters() {
            let flume = host(Some(FOLDER), place());
            let work = asked(&[GREETS, FALLS_BACK]);
            ask(&mut asking(flume.clone()), &work).unwrap();
            let asks = flume.asks.lock().unwrap().clone();
            assert_eq!(asks.len(), 1);
            let file = &asks[0].arguments[after(&asks[0].arguments, "--params-file")];
            assert_eq!(
                asks[0].arguments,
                [
                    "launch",
                    "--json",
                    "--kind",
                    "rollway/plan",
                    "--name",
                    "ask-000000e1",
                    "--repository",
                    FOLDER,
                    "--drive",
                    "local",
                    "--params-file",
                    file,
                    "--brief",
                    &format!(
                        "Plan work in {REPOSITORY} to make hold: {GREETS_ACCEPTED}, {FALLS_BACK_ACCEPTED}."
                    ),
                ]
            );
            assert_eq!(asks[0].parameters, briefed(&asking(boom()), &work).unwrap());
            assert!(!Path::new(file).exists());
        }

        /// The brief names the refused amendments of the asked repository, and
        /// has no such field where there is none. Where they do not read, the
        /// run is launched all the same, and the ask says why.
        #[test]
        fn the_refused_amendments_of_an_ask() {
            let ids = ["6".repeat(32), "7".repeat(32)];
            for (refused, named, unread) in [
                (Ok(ids.to_vec()), Some(json!(ids)), None),
                (Ok(Vec::new()), None, None),
                (
                    Err("no store reads".to_owned()),
                    None,
                    Some("no store reads"),
                ),
            ] {
                let flume = host(Some(FOLDER), place());
                let mut asking = asking(flume.clone());
                asking.refused = Box::new(move |repository| {
                    assert_eq!(repository, REPOSITORY);
                    let refused = refused.clone();
                    refused.map(|refused| Amendments {
                        refused,
                        ..Amendments::default()
                    })
                });
                let (answer, _) = ask(&mut asking, &asked(&[GREETS])).unwrap();
                let parameters = flume.asks.lock().unwrap()[0].parameters.clone();
                let brief: Value = serde_json::from_str(&parameters).unwrap();
                assert_eq!(brief.get("refused_amendments"), named.as_ref());
                let said = answer.json.get("refused_unread");
                assert_eq!(said, unread.map(|why| json!(why)).as_ref());
                assert_eq!(answer.text().contains("no store reads"), unread.is_some());
            }
        }

        #[test]
        fn two_asks_of_one_minute_with_two_names() {
            let flume = host(Some(FOLDER), place());
            let mut asking = asking(flume.clone());
            for _ in 0..2 {
                ask(&mut asking, &asked(&[GREETS])).unwrap();
            }
            let names: Vec<String> = flume
                .asks
                .lock()
                .unwrap()
                .iter()
                .map(|asks| asks.arguments[after(&asks.arguments, "--name")].clone())
                .collect();
            assert_eq!(names, ["ask-000000e1", "ask-000000e2"]);
        }

        #[test]
        fn no_clone_that_flume_knows() {
            let flume = host(None, place());
            let words = refused(ask(&mut asking(flume.clone()), &asked(&[GREETS])));
            assert!(words.contains(REPOSITORY), "{words}");
            assert!(words.contains("--folder"), "{words}");
            assert_eq!(*flume.asks.lock().unwrap(), []);
        }

        /// An ask refused at each place, with the kind of its error and the
        /// commands that help: what the ask was given that is of no form or
        /// that Boom holds otherwise, a brief that does not compose, what
        /// Boom and flume do not have, a repository of two names, and Boom
        /// or flume that refuses or does not run. The composed brief reads
        /// by the same rules as it composes, so no ask reaches the refusal
        /// of that read.
        #[test]
        fn the_kind_of_each_refusal_of_an_ask() {
            let known = || host(Some(FOLDER), place());
            let boom_gives = |answer: kit::Answer| {
                let scripted = Scripted::default();
                scripted.script("boom", &SHOW, answer);
                Keeping {
                    scripted,
                    ..known()
                }
            };
            let absent = || Keeping {
                scripted: Scripted::default(),
                ..known()
            };
            let of = |repository: &str| Asked {
                repository: repository.to_owned(),
                ..asked(&[GREETS])
            };
            let of_kind = Asked {
                kinds: vec!["change@5".to_owned()],
                ..asked(&[GREETS])
            };
            let remote = format!("github.com/{REPOSITORY}");
            let twice = gives(&json!({"repositories": [
                {"name": "trial", "remote": remote},
                {"name": "trial-again", "remote": remote},
            ]}));
            let refuses = kit::Answer::code(1).stdout(
                r#"{"error": {"kind": "not_found", "message": "why", "next": ["boom init"]}}"#,
            );
            let shows = json!(["boom repo show"]);
            let older = format!("{GREETS}@0a0a0a0a0a0a");
            for (host, work, expected, next) in [
                (known(), of("trial-repo"), "invalid_input", json!([])),
                (known(), asked(&[TOLD]), "invalid_input", json!([])),
                (known(), asked(&[&older]), "invalid_input", json!([])),
                (known(), of_kind, "invalid_input", json!([])),
                (
                    known(),
                    of("boomdrivedev/unknown"),
                    "not_found",
                    shows.clone(),
                ),
                (
                    known(),
                    asked(&["a-greeting-is-loud"]),
                    "not_found",
                    json!(["boom query --repository trial"]),
                ),
                (
                    self::host(None, place()),
                    asked(&[GREETS]),
                    "not_found",
                    json!([]),
                ),
                (boom_gives(twice), asked(&[GREETS]), "ambiguous", shows),
                (
                    boom_gives(refuses.clone()),
                    asked(&[GREETS]),
                    "failed",
                    json!([]),
                ),
                (absent(), asked(&[GREETS]), "failed", json!([])),
                (
                    self::host(Some(FOLDER), refuses),
                    asked(&[GREETS]),
                    "failed",
                    json!([]),
                ),
            ] {
                let outcome = ask(&mut asking(host), &work);
                assert_eq!(
                    support::kind(outcome),
                    (expected.to_owned(), next),
                    "{work:?}"
                );
            }
        }

        #[test]
        fn a_folder_named() {
            let flume = host(Some(FOLDER), place());
            let work = Asked {
                folder: Some(PathBuf::from("/elsewhere/trial-repo")),
                ..asked(&[GREETS])
            };
            ask(&mut asking(flume.clone()), &work).unwrap();
            let asks = flume.asks.lock().unwrap().clone();
            let folder = after(&asks[0].arguments, "--repository");
            assert_eq!(asks[0].arguments[folder], "/elsewhere/trial-repo");
            assert!(flume
                .scripted
                .calls()
                .iter()
                .all(|call| call.arguments[0] != "clone"));
        }

        /// A launch that flume refuses, in the one form and in today's: exit
        /// 1 with flume's own reason, and no store of Rollway's in the kit's folders.
        #[test]
        fn flumes_refusal_in_its_own_words() {
            kit::run(Setup::default(), |kit| async move {
                let why = "no lock records the kind rollway/plan: run flume kinds update";
                for refusal in [
                    json!({"error": {
                        "kind": "not_found",
                        "message": why,
                        "next": ["flume kinds update"],
                    }}),
                    json!({"refused": {"refusal": {"reason": why}}}),
                ] {
                    let answer = kit::Answer::code(1).stdout(refusal.to_string());
                    let flume = host(Some(FOLDER), answer);
                    let words = refused(ask(&mut asking(flume.clone()), &asked(&[GREETS])));
                    assert_eq!(
                        words,
                        format!("rollway: refused: `flume launch` did not answer: {why}\n")
                    );
                    assert_eq!(flume.asks.lock().unwrap().len(), 1);
                }
                for folder in [kit.data(), kit.state()] {
                    assert!(!open::folder(folder, &local()).exists());
                }
            });
        }

        /// An answer that names no place, with exit 0: the run is launched,
        /// which the refusal says, with what flume printed.
        #[test]
        fn an_answer_of_flumes_that_does_not_read() {
            let flume = host(Some(FOLDER), gives(&json!({"launched": {"at": PLACE}})));
            let words = refused(ask(&mut asking(flume), &asked(&[GREETS])));
            assert!(words.contains("flume launched the run"), "{words}");
            assert!(
                words.contains(&format!(r#"{{"launched":{{"at":"{PLACE}"}}}}"#)),
                "{words}"
            );
        }

        #[test]
        fn the_answer_both_ways() {
            let flume = host(Some(FOLDER), place());
            let outcome = ask(&mut asking(flume.clone()), &asked(&[GREETS, FALLS_BACK]))
                .map(|(answer, _)| answer);
            let text = printed(&outcome, false);
            assert_eq!(text.exit, 0);
            assert_eq!(
                text.stdout(),
                format!(
                    " asked for work in {REPOSITORY}, to make hold:\n   \
                     {GREETS_ACCEPTED}\n   \
                     {FALLS_BACK_ACCEPTED}\n \
                     launched rollway/plan@9 at {PLACE}, place\n \
                     {ID}\n"
                )
            );
            let answer: Value = serde_json::from_str(&printed(&outcome, true).stdout()).unwrap();
            let parameters = flume.asks.lock().unwrap()[0].parameters.clone();
            assert_eq!(
                answer,
                json!({
                    "repository": REPOSITORY,
                    "claims": [GREETS_ACCEPTED, FALLS_BACK_ACCEPTED],
                    "kind": "rollway/plan@9",
                    "place": PLACE,
                    "id": ID,
                    "brief": serde_json::from_str::<Value>(&parameters).unwrap(),
                })
            );
        }

        /// Where flume finds nobody to answer the run, the launch names
        /// `rollway`.
        #[test]
        fn a_run_that_nobody_answers() {
            let world = World::default();
            world.0.lock().unwrap().nobody = true;
            let id = "e".repeat(32);
            let asking = &mut asking(world.clone());
            asking.ids = Box::new(move || Ok(id.clone()));
            let (name, _) = launched(asking, &asked(&[GREETS]), &[], Path::new(FOLDER), "{}")
                .map_err(|refused| panic!("{refused:?}"))
                .unwrap();
            assert_eq!(name, "ask-eeeeeeee");
            let launch = world.calls("launch").pop().unwrap();
            assert_eq!(launch[launch.len() - 2..], ["--recipient", "rollway"]);
        }

        /// The launch of a planning run carries the ask's priority, and none
        /// where the ask names none. Where flume refuses it, the launch goes
        /// without, and the answer says so in one line.
        #[test]
        fn the_priority_of_a_run() {
            for (priority, is_refused) in [(None, false), (Some(5), false), (Some(5), true)] {
                let world = World::default();
                {
                    let mut state = world.0.lock().unwrap();
                    state.no_priority = is_refused;
                    state.nobody = true;
                }
                let work = Asked {
                    priority,
                    ..asked(&[GREETS])
                };
                let asking = &mut asking(world.clone());
                let (_, place) = launched(asking, &work, &[], Path::new(FOLDER), "{}")
                    .map_err(|refused| panic!("{refused:?}"))
                    .unwrap();
                let launch = world.calls("launch").pop().unwrap();
                let named = launch.windows(2).any(|pair| pair == ["--priority", "5"]);
                assert_eq!(named, priority.is_some() && !is_refused, "{launch:?}");
                let why = is_refused.then_some("unexpected argument '--priority' found");
                assert_eq!(place.no_priority.as_deref(), why);
            }
        }

        /// A planning kind that no lock records: one launch is asked, which
        /// flume refuses, and the refusal gives the whole command that locks
        /// the kind.
        #[test]
        fn a_kind_that_is_not_locked() {
            let why = "the kind rollway/plan@9 is recorded in no lock: record it by `flume kinds lock rollway/plan@9` in the repository, committed on its base, or by `flume kinds lock --host rollway/plan@9` (155; core.34)";
            let answer = json!({"refused": {"refusal": {"reason": why}}});
            let flume = host(
                Some(FOLDER),
                kit::Answer::code(1).stdout(answer.to_string()),
            );
            let outcome = ask(&mut asking(flume.clone()), &asked(&[GREETS]));
            let lock = "flume kinds lock --host rollway/plan@9 rollway/bolt@1";
            assert_eq!(
                support::kind(outcome.clone()),
                ("not_found".to_owned(), json!([lock]))
            );
            assert_eq!(
                refused(outcome),
                format!("rollway: refused: nothing was launched, since no lock of this host holds the planning kind: run `{lock}`, then ask again\n")
            );
            assert_eq!(flume.asks.lock().unwrap().len(), 1);
        }
    }

    /// The wait for the proposal of a run.
    mod waits {
        use std::future::pending;

        use weir_resident::kit::Setup;

        use super::*;
        use crate::commands::record::Scroll;
        use crate::commands::support::{id, no_bolt, records, tagged, PLACE};

        const RUN: &str = "plan--ask-1";

        fn run() -> Followed {
            Followed {
                repository: REPOSITORY.to_owned(),
                name: "planning".to_owned(),
                title: String::new(),
                heading: Some(HEADING.to_owned()),
                place: RUN.to_owned(),
                id: Some(PLACE.to_owned()),
                folder: "/clones/trial-repo".into(),
                given: Some(Given {
                    plans: true,
                    claims: vec![GREETS_ACCEPTED.to_owned()],
                }),
                drop_command: None,
            }
        }

        /// The run at the session `session` of `program`.
        fn at(session: &str, program: &str) -> Step {
            Step::Is(json!({
                "current": session,
                "stages": [{"name": session, "state": "begun", "starts": 1}],
                "agent": {"program": program, "started": "yes"},
            }))
        }

        /// The status of the run at `stages`, each by its name, its state and
        /// the head at its end, the last of which `program` works at.
        fn stages(stages: &[(&str, &str, Option<&str>)], program: &str, head: &str) -> Step {
            let stages = stages
                .iter()
                .map(|(name, state, end)| (*name, *state, 1, *end));
            let stages: Vec<_> = stages.collect();
            Step::Is(world::at(&stages, program, head))
        }

        const WROTE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        const SLOWLY: &str = "Flume is slow to answer; asked again in 30 s\n";

        /// Each stage of the run's own is one line, and the agent's start,
        /// its commit and its end one each, then the sheet of the proposal
        /// that the run made, and the command that approves it.
        #[test]
        fn a_run_that_proposes() {
            kit::run(Setup::default(), |kit| async move {
                let mut host = support::host(&kit, "");
                let world = World::default();
                world.0.lock().unwrap().branch = vec![(WROTE, "docs: answer the questions")];
                let walked = ("main.walk#1/1", "delivered", Some("base"));
                let answers = ("main.answer#1/1", "begun", None);
                let answered = ("main.answer#1/1", "delivered", Some(WROTE));
                let proposes = ("main.propose#1/1", "begun", None);
                world.goes(
                    RUN,
                    &[
                        stages(&[("main.walk#1/1", "begun", None)], "rollway", "base"),
                        stages(&[walked, answers], "claude", "base"),
                        stages(&[walked, answers], "claude", WROTE),
                        stages(&[walked, answered, proposes], "rollway", WROTE),
                        Step::Is(json!({"statechart": {"over": true}})),
                    ],
                );
                host.run = Box::new(world);
                support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                let (mut screen, told) = screen(pending());
                let answer = wait(&mut host, &mut screen, &run()).await.unwrap();
                let told = told.lock().unwrap();
                let said = records(&told);
                assert_eq!(
                    said,
                    "walk      planning  Rollway works\n\
                     answer    planning  a Claude plans, with the rule the-greeting-names-its-reader\n\
                     answer    planning  wrote: docs: answer the questions\n\
                     answer    planning  done, 1 commit in 0 s\n\
                     propose   planning  Rollway works\n"
                );
                assert!(answer.text().starts_with(&flat("the plan is here:\n\n")));
                let next = "Approve it with your key: rollway approve\n\
                            Not like this: rollway send-back, or rollway drop\n";
                assert!(answer.text().ends_with(&flat(next)), "{}", answer.text());
            });
        }

        /// A terminal with color gives the wait under one line, with the time
        /// and what is done, and names no stage of the run.
        #[test]
        fn an_ask_in_a_terminal() {
            kit::run(Setup::default(), |kit| async move {
                let mut host = support::host(&kit, "");
                let world = World::default();
                world.0.lock().unwrap().branch = vec![(WROTE, "docs: answer the questions")];
                let walked = ("main.walk#1/1", "delivered", Some("base"));
                let answers = ("main.answer#1/1", "begun", None);
                let answered = ("main.answer#1/1", "delivered", Some(WROTE));
                let proposes = ("main.propose#1/1", "begun", None);
                let steps = [
                    stages(&[("main.walk#1/1", "begun", None)], "rollway", "base"),
                    stages(&[walked, answers], "claude", "base"),
                    stages(&[walked, answered, proposes], "rollway", WROTE),
                    Step::Is(json!({"statechart": {"over": true}})),
                ];
                world.goes(RUN, &steps);
                host.run = Box::new(world);
                support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                let (mut screen, told) = screen(pending());
                wait(&mut host, &mut screen, &run()).await.unwrap();
                let mut scroll = Scroll::at(None);
                let told = told.lock().unwrap();
                let records = told.iter().filter_map(|answer| answer.record.as_ref());
                let pages: Vec<_> = records.map(|record| scroll.page(record)).collect();
                let shown = tagged(&pages, 80);
                let (first, rest) = shown.trim_start().split_once('\n').unwrap();
                assert!(first.starts_with("<dim>"), "{shown}");
                assert!(
                    first.ends_with("</>  <bold>Your plan is being made</>"),
                    "{shown}"
                );
                assert_eq!(
                    shown.matches("Your plan is being made").count(),
                    1,
                    "{shown}"
                );
                for says in [
                    "Rollway works",
                    "a Claude plans",
                    "wrote: docs:",
                    "done, 1 commit",
                ] {
                    assert!(rest.contains(says), "{says}: {shown}");
                }
                for stage in ["walk", "propose", "planning", "main."] {
                    assert!(!shown.contains(stage), "{stage}: {shown}");
                }
            });
        }

        /// A run whose agent works, and whose reads `stops` of its status get
        /// no answer in time.
        async fn slowly(
            kit: &kit::Kit,
            steps: &[Step],
            stops: std::ops::Range<usize>,
        ) -> (String, Outcome) {
            let mut host = support::host(kit, "");
            let world = World::default();
            world.goes(RUN, steps);
            world.0.lock().unwrap().stops = vec![("status", stops)];
            host.run = Box::new(world);
            support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let (mut screen, told) = screen(pending());
            let outcome = wait(&mut host, &mut screen, &run()).await;
            let told = told.lock().unwrap();
            let said = records(&told);
            (said, outcome)
        }

        const PLANS: &str =
            "answer    planning  a Claude plans, with the rule the-greeting-names-its-reader\n";

        #[test]
        fn an_ask_of_a_slow_flume_that_answers_again() {
            kit::run(Setup::default(), |kit| async move {
                let over = Step::Is(json!({"statechart": {"over": true}}));
                let steps = [at("main.answer#1/1", "claude"), over];
                let (said, outcome) = slowly(&kit, &steps, 2..3).await;
                assert_eq!(said, format!("{PLANS}{SLOWLY}"));
                let text = outcome.unwrap().text();
                assert!(
                    text.starts_with("the plan is here: Build this unit?"),
                    "{text}"
                );
            });
        }

        #[test]
        fn an_ask_of_a_slow_flume_that_stays_silent() {
            kit::run(Setup::default(), |kit| async move {
                let start = tokio::time::Instant::now();
                let steps = [at("main.answer#1/1", "claude")];
                let (said, outcome) = slowly(&kit, &steps, 2..usize::MAX).await;
                assert_eq!(said, format!("{PLANS}{SLOWLY}"));
                assert_eq!(
                    refused(outcome),
                    "rollway: refused: flume gave no answer for 30 minutes, so the wait ends. \
                     The planning run goes on. Its proposal comes in: rollway proposals\n"
                );
                assert!(start.elapsed() >= Duration::from_secs(1800));
            });
        }

        /// A run whose last proposal clashes waits for a retry: the wait is
        /// refused in the words that the run printed, with exit 1.
        #[test]
        fn a_run_that_clashes() {
            kit::run(Setup::default(), |kit| async move {
                let mut host = support::host(&kit, "");
                let world = World::default();
                let output = kit.state().join("output.log");
                std::fs::create_dir_all(kit.state()).unwrap();
                let clash = "the answers clash, as 1 question names for the larger model:\n  waits (questions 1, 2): each waits for the other";
                std::fs::write(&output, format!("rollway: {clash}\n")).unwrap();
                let failed = Step::Is(json!({
                    "current": "main.propose#2/1",
                    "stages": [{
                        "name": "main.propose#2/1", "state": "failed", "starts": 1,
                        "end": {"ran": {"exit": 3, "output": output}},
                    }],
                    "waiting_on": {"act": "retry", "stage": "main.propose#2/1", "why": "failed"},
                }));
                world.goes(RUN, &[failed]);
                host.run = Box::new(world);
                let (mut screen, _) = screen(pending());
                let outcome = wait(&mut host, &mut screen, &run()).await;
                let shown = printed(&outcome, false);
                assert_eq!(shown.exit, 1);
                assert_eq!(
                    shown.stderr,
                    " rollway: refused: the planning run ended with no proposal: the answers clash, as 1 question\n \
                     names for the larger model:\n   \
                     waits (questions 1, 2): each waits for the other\n"
                );
            });
        }

        /// A planning run is retried by nobody: the wait for one whose stage a
        /// restart cut off ends as for a stage that failed.
        #[test]
        fn a_planning_run_that_a_restart_cut_off() {
            kit::run(Setup::default(), |kit| async move {
                let mut host = support::host(&kit, "");
                let world = World::default();
                let cut_off = Step::CutOff {
                    stage: "main.answer#1/1",
                    since: 1_798_648_953,
                    by: Some("computer_stopped"),
                };
                world.goes(RUN, &[at("main.answer#1/1", "claude"), cut_off]);
                host.run = Box::new(world.clone());
                let (mut screen, told) = screen(pending());
                let outcome = wait(&mut host, &mut screen, &run()).await;
                assert_eq!(
                    refused(outcome),
                    "rollway: refused: the planning run ended with no proposal: \
                     The computer restarted while the agent was at work.\n"
                );
                assert_eq!(records(&told.lock().unwrap()), PLANS);
                assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());
            });
        }

        /// The reasons that a run left in its place come before the sheet.
        #[test]
        fn a_run_that_left_its_reasons() {
            kit::run(Setup::default(), |kit| async move {
                let mut host = support::host(&kit, "");
                let place = kit.state().join("place");
                let files = place.join(".rollway-planning");
                std::fs::create_dir_all(&files).unwrap();
                let planned = json!({
                    "new": {
                        "work": {
                            "none": [{"repository": REPOSITORY, "rule": GREETS_ACCEPTED, "why": "Each mail names its reader."}],
                            "missing": [{"repository": REPOSITORY, "units": ["greet"], "missing": "the reader's language"}],
                        },
                        "plan": {
                            "places": [{"repository": REPOSITORY, "unit": "tidy", "bolt": null, "why": "It stands alone."}],
                            "bolts": [{"repository": REPOSITORY, "bolt": "greetings", "answer": "split", "why": "It has two goals."}],
                        },
                    },
                    "held": [],
                    "goals": [{"repository": REPOSITORY, "name": "greetings", "says": "A reader is greeted."}],
                    "titles": [{"repository": REPOSITORY, "name": "greet", "says": "Greet a reader"}],
                    "untold": [{"repository": REPOSITORY, "name": "greet", "says": "the reader's language"}],
                    "nothing_to_build": [nothing()],
                });
                std::fs::write(files.join("planned.json"), planned.to_string()).unwrap();
                let world = World::default();
                let over = json!({"place": place, "statechart": {"over": true}});
                world.goes(RUN, &[Step::Is(over)]);
                host.run = Box::new(world);
                support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                let (mut screen, _) = screen(pending());
                let answer = wait(&mut host, &mut screen, &run()).await.unwrap();
                let reasons = "the plan is here:\n\n\
                     Nothing to build: Each mail names its reader.\n  \
                     the rule the-greeting-names-its-reader@3a91c0d2e8f4\n  \
                     for each-reader-feels-welcome@5e6f7a8b9c0d\n\
                     Why the plan is so:\n  \
                     In no bolt\n    \
                     tidy: It stands alone.\n\
                     For you to decide:\n  \
                     \"A reader is greeted\" could be split: It has two goals.\n\
                     Missing for work that has begun, whose agent is not told:\n  \
                     Greet a reader: the reader's language\n\n\
                     Build this unit?\n";
                assert!(
                    answer.text().starts_with(&flat(reasons)),
                    "{}",
                    answer.text()
                );
                assert_eq!(
                    answer.json["planned"]["new"]["plan"]["places"][0]["unit"],
                    "tidy"
                );
                assert_eq!(answer.json["nothing_to_build"], json!([nothing()]));
            });
        }

        /// The rule that needs no work, as a run's `planned.json` gives it.
        fn nothing() -> Value {
            json!({
                "repository": REPOSITORY, "rule": GREETS_ACCEPTED, "intents": [WELCOME],
                "why": "Each mail names its reader.",
            })
        }

        /// A run that is over and found nothing to build made no proposal:
        /// the ask answers with why.
        #[test]
        fn a_run_that_finds_nothing_to_build() {
            kit::run(Setup::default(), |kit| async move {
                let mut host = support::host(&kit, "");
                let place = kit.state().join("place");
                let files = place.join(".rollway-planning");
                std::fs::create_dir_all(&files).unwrap();
                let planned = json!({"new": null, "held": [], "nothing_to_build": [nothing()]});
                std::fs::write(files.join("planned.json"), planned.to_string()).unwrap();
                let world = World::default();
                let over = json!({"place": place, "statechart": {"over": true}});
                world.goes(RUN, &[Step::Is(over)]);
                host.run = Box::new(world);
                let (mut screen, _) = screen(pending());
                let outcome = wait(&mut host, &mut screen, &run()).await;
                assert_eq!(
                    outcome.as_ref().unwrap().json["nothing_to_build"],
                    json!([nothing()])
                );
                let shown = printed(&outcome, false);
                assert_eq!(shown.exit, 0, "{shown:?}");
                assert_eq!(
                    shown.stdout(),
                    format!(
                        " Nothing to build: Each mail names its reader.\n   the rule {GREETS_ACCEPTED}\n   for {WELCOME}\n"
                    )
                );
            });
        }

        /// The amended units of a run come before the sheet of the proposal that
        /// it made beside them, and are the whole answer where it made none.
        #[test]
        fn an_ask_whose_run_amended_a_unit() {
            for is_proposed in [true, false] {
                kit::run(Setup::default(), move |kit| async move {
                    let mut host = support::host(&kit, "");
                    let place = kit.state().join("place");
                    let files = place.join(".rollway-planning");
                    std::fs::create_dir_all(&files).unwrap();
                    let amended = |unit: &str, is_kept: bool| {
                        json!({
                            "repository": REPOSITORY, "unit": unit, "is_kept": is_kept,
                            "claims": [{"claim": GREETS_ACCEPTED, "replaces": "the-greeting-names-its-reader@111111111111"}],
                            "words": format!("The words of {unit}."), "change": "The mails too.",
                        })
                    };
                    let amended = json!([amended("greet", false), amended("greet-twice", true)]);
                    let planned = json!({"new": null, "held": [], "amended": amended});
                    std::fs::write(files.join("planned.json"), planned.to_string()).unwrap();
                    let world = World::default();
                    let over = json!({"place": place, "statechart": {"over": true}});
                    world.goes(RUN, &[Step::Is(over)]);
                    host.run = Box::new(world);
                    if is_proposed {
                        support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                    }
                    let (mut screen, _) = screen(pending());
                    let outcome = wait(&mut host, &mut screen, &run()).await;
                    assert_eq!(
                        outcome.as_ref().unwrap().json["planned"]["amended"],
                        amended
                    );
                    let shown = printed(&outcome, false);
                    assert_eq!(shown.exit, 0, "{shown:?}");
                    let text = flat(&shown.stdout());
                    let told = format!(
                        "Told to work that has begun: greet, for {GREETS_ACCEPTED} its words now: The words of greet. to change: The mails too. greet twice, for {GREETS_ACCEPTED} its work stays as it is: The words of greet-twice."
                    );
                    let at = text.find(&flat(&told));
                    assert!(at.is_some(), "{text}");
                    let sheet = text.find("Build this unit?");
                    assert_eq!(sheet.is_some(), is_proposed, "{text}");
                    assert!(sheet.is_none() || at < sheet, "{text}");
                });
            }
        }

        /// A person who stops the waiting stops that alone, and is told.
        #[test]
        fn a_wait_that_is_stopped() {
            kit::run(Setup::default(), |kit| async move {
                let mut host = support::host(&kit, "");
                let world = World::default();
                world.goes(RUN, &[at("main.answer#1/1", "claude")]);
                host.run = Box::new(world.clone());
                let (mut screen, _) = screen(async {});
                let answer = wait(&mut host, &mut screen, &run()).await.unwrap();
                assert!(answer.text().contains(&flat("the planning run goes on")));
                let calls = world.0.lock().unwrap().calls.clone();
                assert!(calls.iter().all(|call| call[0] == "status"), "{calls:?}");
            });
        }
    }
}
