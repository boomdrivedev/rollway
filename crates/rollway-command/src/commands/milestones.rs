//! `rollway milestones`: the drive's milestones, the open ones in the drive's
//! order and then the reached ones, each with its targets and what is known of
//! each. `rollway status` takes the first open one from here
//! (a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once;
//! a-milestones-state-is-worked-out-and-only-its-reaching-is-stored).
//!
//! The rules decide each state ([`Standing::target_step`]). This module gives
//! them what they ask for, and only for a target that the plan does not decide:
//! Boom's rules for a repository, and then whether the version at a place holds
//! the work. timber says which version is there, and git whether the commit that
//! the version's tag names holds each landing. What that commit lacks can still
//! be in the version through what it pins, which timber does not say, so a
//! target then reads as not known and never as not met
//! (timber-answers-what-runs-where-and-rollways-rules-take-the-answer). On a
//! drive with the cloud no place is asked for. Before that it has the amendments
//! judged that would put a unit on a target's claim
//! ([`super::amendments::amended_to`]). Nothing here writes an event.

use std::collections::{BTreeMap, BTreeSet};

use rollway_rules::plan::intent_name;
use rollway_rules::{
    Amended, Milestone, MilestoneState, NoWork, Runs, Standing, Stands, Step, Target, TargetState,
    Unit, Why,
};
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};
use weir_terminal::{Heading, Item, Page, State, Weight, Words};

use super::amendments::amended_to;
use super::bolts::Bolts;
use super::run::Clones;
use super::{moment, next_command, Answer, Host, Outcome, Refused};
use crate::boom;
use crate::commits;
use crate::pages;
use crate::passed;
use crate::store::drive_store::{MergedBolt, MergedUnit};
use crate::store::tables::MilestoneTimes;
use crate::timber::{plain, Answer as Said};

/// The command that makes a milestone from a file.
pub(crate) const MAKE: &str = "rollway milestone make <file>";

/// How many columns the words of a target stand in, under its name.
const UNDER: usize = 4;

/// The milestones of the host's store: for a person one page, and as JSON each
/// with its targets whole, and then each act on them that the store passed over. A
/// drive with none says so with the command that makes one.
pub async fn milestones(host: &mut Host) -> Outcome {
    let read = host.store.reading(|reading| {
        Ok((
            reading.standing()?,
            reading.merged()?,
            reading.merged_units()?,
            reading.milestone_times()?,
            reading.passed_over()?,
            reading.client().to_owned(),
        ))
    });
    let (standing, merged, landed, times, over, client) = read.await.map_err(Refused::Words)?;
    let (mut clones, mut bolts) = (Clones::default(), Bolts::default());
    let given = Given::new(&standing, &merged, &landed, &times);
    let found = found(host, given, Which::Each, &mut clones, &mut bolts).await?;
    let page = if found.is_empty() {
        let make = next_command(host, MAKE);
        pages::one(pages::command("No milestone yet. Make one: ", &make))
    } else {
        page(&found, host.offset)
    };
    let listed = found.iter().map(|each| each.json(&standing, host.offset));
    let over = over.iter().filter(|act| passed::on_milestones(act));
    let over = passed::section(over, Some(&standing.plan), &client);
    let json = json!({
        "milestones": listed.collect::<Vec<_>>(),
        "passed_over": over.json,
    });
    let mut answer = Answer::new(page, json);
    answer.then(over.page);
    Ok(answer)
}

/// The first open milestone of the drive's order, as the line of `rollway status`
/// and as its JSON, or none where no milestone is open. `clones` and `bolts` are
/// those of the whole command, which then reads flume's records once.
pub(super) async fn next(
    host: &Host,
    given: Given<'_>,
    clones: &mut Clones,
    bolts: &mut Bolts,
) -> Result<Option<(String, Value)>, Refused> {
    let mut found = found(host, given, Which::Next, clones, bolts).await?;
    Ok(found.pop().map(|found| found.line()))
}

/// What the facts are found from.
pub(super) struct Given<'a> {
    standing: &'a Standing,
    /// Each bolt that merged, the newest last.
    merged: &'a [MergedBolt],
    /// Each unit that merged, the newest last.
    landed: &'a [MergedUnit],
    times: &'a MilestoneTimes,
    /// What the amendments say of the targets that are looked at.
    amended: Amended,
}

impl<'a> Given<'a> {
    /// What the store says, where no amendment is judged yet.
    pub(super) fn new(
        standing: &'a Standing,
        merged: &'a [MergedBolt],
        landed: &'a [MergedUnit],
        times: &'a MilestoneTimes,
    ) -> Given<'a> {
        Given {
            standing,
            merged,
            landed,
            times,
            amended: Amended::default(),
        }
    }

    /// The commit that `unit` landed as: that of its bolt, or its own where it
    /// is in none.
    fn landing(&self, unit: &Unit) -> Option<&str> {
        match &unit.bolt {
            Some(bolt) => {
                let last = self.merged.iter().rev().find(|merge| merge.bolt == *bolt);
                last.map(|merge| merge.revision.as_str())
            }
            None => {
                let last = self.landed.iter().rev().find(|merge| merge.unit == unit.id);
                last.map(|merge| merge.revision.as_str())
            }
        }
    }
}

/// Which milestones to look at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Which {
    /// The open ones and then the reached ones.
    Each,
    /// The first open one alone.
    Next,
}

/// A milestone with what is known of it.
#[derive(Clone, Debug)]
struct Found<'a> {
    milestone: &'a Milestone,
    /// How many of its targets are not met.
    left: usize,
    reached_at: Option<&'a str>,
    targets: Vec<Known<'a>>,
}

/// A target with what is known of it.
#[derive(Clone, Debug)]
struct Known<'a> {
    target: &'a Target,
    state: TargetState,
    why: Why<'a>,
    /// The units that count for its claim.
    units: Vec<&'a Unit>,
    /// Those for its claim that a member dropped, by themselves or with their bolt.
    dropped: Vec<&'a Unit>,
    /// Those of which nobody here can tell whether they count, each with why.
    not_judged: Vec<(&'a Unit, String)>,
    /// Planning's reason why a repository needs no work for it, one for each.
    no_work: Vec<&'a NoWork>,
    ended_at: Option<&'a str>,
}

/// What is known of the milestones that `which` names. Each thing that it asks
/// is asked once.
async fn found<'a>(
    host: &Host,
    mut given: Given<'a>,
    which: Which,
    clones: &mut Clones,
    bolts: &mut Bolts,
) -> Result<Vec<Found<'a>>, Refused> {
    let held = &given.standing.milestones;
    let open = held.iter().filter(|each| each.is_open());
    let looked_at: Vec<&'a Milestone> = match which {
        Which::Next => open.take(1).collect(),
        Which::Each => {
            let is_reached = |each: &&Milestone| each.state == MilestoneState::Reached;
            open.chain(held.iter().filter(is_reached)).collect()
        }
    };
    let targets = looked_at.iter().flat_map(|each| &each.targets);
    let wanted: BTreeSet<String> = targets
        .filter_map(|target| target.claim().map(str::to_owned))
        .collect();
    let amended = amended_to((&host.store, &*host.run), &wanted, clones, bolts);
    given.amended = amended.await.map_err(Refused::Words)?;
    let mut asks = Asks {
        host,
        stands: Stands::new(),
        versions: BTreeMap::new(),
        clones,
    };
    let found = looked_at.into_iter();
    Ok(found
        .map(|milestone| asks.milestone(&given, milestone))
        .collect())
}

/// What a command asks of Boom, timber and flume, each answer kept for its
/// length.
struct Asks<'h> {
    host: &'h Host,
    stands: Stands,
    /// timber's answer on each repository.
    versions: BTreeMap<String, Said>,
    clones: &'h mut Clones,
}

impl Asks<'_> {
    fn milestone<'a>(&mut self, given: &Given<'a>, milestone: &'a Milestone) -> Found<'a> {
        let targets = milestone.targets.iter();
        let targets: Vec<Known<'a>> = targets
            .map(|target| self.target(given, milestone, target))
            .collect();
        let met = targets
            .iter()
            .filter(|known| known.state == TargetState::Met);
        let met = met.map(|known| known.target.id().to_owned()).collect();
        // The ids of the targets are of this milestone alone, and so is what is
        // read of the answer.
        let mut standings = given.standing.milestone_standings(&met).into_iter();
        let own = standings.find(|each| each.milestone == milestone.milestone);
        let reached_at = given.times.reached.get(&milestone.milestone);
        Found {
            milestone,
            left: own.map_or(0, |own| own.left),
            reached_at: reached_at.map(String::as_str),
            targets,
        }
    }

    fn target<'a>(
        &mut self,
        given: &Given<'a>,
        milestone: &Milestone,
        target: &'a Target,
    ) -> Known<'a> {
        let (standing, amended) = (given.standing, &given.amended);
        let mut runs = None;
        let (state, why) = loop {
            match standing.target_step(milestone, target, amended, &self.stands, runs.as_ref()) {
                Step::Is { state, why } => break (state, why),
                Step::AskBoom { repositories } => {
                    for repository in repositories {
                        let drive = self.host.store.drive().as_str();
                        let rules = boom::rules_for(&*self.host.run, repository, drive);
                        let rules = rules.map_err(|why| {
                            let why = part(&why);
                            format!("Boom does not say which rules stand for {repository}: {why}")
                        });
                        self.stands.insert(repository.to_owned(), rules);
                    }
                }
                Step::AskPlace { units } => {
                    runs = Some(match self.version(given, target, &units) {
                        Ok(version) => Runs::Holds { version },
                        Err(why) => Runs::NotKnown { why },
                    });
                }
            }
        };
        let work = target.claim().map(|claim| standing.work_of(claim, amended));
        let (units, dropped, not_judged, no_work) = work.map_or_else(Default::default, |work| {
            let not_judged = work.not_judged.into_iter();
            let not_judged = not_judged.map(|(unit, why)| (unit, part(&why)));
            (work.units, work.dropped, not_judged.collect(), work.no_work)
        });
        let of = (milestone.milestone.clone(), target.id().to_owned());
        Known {
            target,
            state,
            why,
            units,
            dropped,
            not_judged,
            no_work,
            ended_at: given.times.ended.get(&of).map(String::as_str),
        }
    }

    /// The version at the place of `target`, which holds the landing of each of
    /// `units`, or as a sentence why nobody can tell.
    fn version(
        &mut self,
        given: &Given<'_>,
        target: &Target,
        units: &[&Unit],
    ) -> Result<String, String> {
        let landed = |why: &str| {
            let units = counted(units.len());
            format!("Its {units} landed, and {}", part(why))
        };
        let host = self.host;
        if host.store.syncing().is_some() {
            let run = if units.len() == 1 {
                "it runs"
            } else {
                "they run"
            };
            return Err(landed(&format!("the cloud knows where {run}")));
        }
        let place = Place::of(target).ok_or_else(|| landed("it names no place"))?;
        let repository = place.repository;
        // Another repository's work reaches the place only through a pin.
        if let Some(other) = units.iter().find(|unit| unit.repository != repository) {
            return Err(format!(
                "{} holds work of it, and timber does not say what a version pins",
                other.repository
            ));
        }
        let asked = self.versions.entry(repository.to_owned());
        let drive = host.store.drive().as_str();
        let at = match asked.or_insert_with(|| host.timber.versions(drive, repository)) {
            Said::Given(value) => version_at(value, target),
            Said::Absent(why) | Said::Unread(why) => Err(why.clone()),
        };
        let at = at.map_err(|why| landed(&why))?;
        let landings: Option<Vec<&str>> = units.iter().map(|unit| given.landing(unit)).collect();
        let landings =
            landings.ok_or_else(|| landed("the plan does not hold the commit of each"))?;
        let folder = self.clones.folder(&*host.run, repository);
        let folder = folder.map_err(|why| landed(&why))?;
        let tag = format!("refs/tags/{}", at.tag);
        match commits::holds(&*host.run, &folder, &tag, &landings) {
            Some(true) => Ok(at.version),
            Some(false) => Err(format!(
                "{} is on {}, its own commit lacks this work, and timber does not say what it pins",
                at.version,
                place.words()
            )),
            None => Err(landed(&format!(
                "this computer's clone does not hold the tag {}",
                at.tag
            ))),
        }
    }
}

/// Where a target asks the work of its claim to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Place<'a> {
    repository: &'a str,
    component: &'a str,
    /// The channel or the installation.
    name: &'a str,
}

impl<'a> Place<'a> {
    /// The place of `target`, or none where it is in words.
    fn of(target: &'a Target) -> Option<Place<'a>> {
        let (repository, component, name) = match target {
            Target::Channel {
                repository,
                component,
                channel,
                ..
            } => (repository, component, channel),
            Target::Installation {
                repository,
                component,
                installation,
                ..
            } => (repository, component, installation),
            Target::Words { .. } => return None,
        };
        Some(Place {
            repository,
            component,
            name,
        })
    }

    fn words(&self) -> String {
        format!("{}/{}", self.component, self.name)
    }

    /// Its words on a page that names `places`, with its repository where
    /// another one has a place of the same words there.
    fn among(&self, places: &[Place<'_>]) -> String {
        let is_shared = places
            .iter()
            .any(|other| other.words() == self.words() && other.repository != self.repository);
        if is_shared {
            format!("{} of {}", self.words(), self.repository)
        } else {
            self.words()
        }
    }
}

/// A version at a place, and the tag of its commit.
#[derive(Clone, Debug, PartialEq, Eq)]
struct At {
    version: String,
    tag: String,
}

/// The version at the place of `target` by `value`, timber's answer on the
/// versions of its repository, or why it does not say one. A field that is
/// missing is none that timber said, and one that is not read here is passed
/// over.
fn version_at(value: &Value, target: &Target) -> Result<At, String> {
    let none = || "timber on this computer knows of no version there".to_owned();
    let entry = &value["repositories"][0];
    let of = |list: &str, component: &str| {
        let list = entry[list].as_array().into_iter().flatten();
        let own = list.filter(|each| each["component"] == component);
        own.cloned().collect::<Vec<Value>>()
    };
    let text = |value: &Value| value.as_str().map(plain);
    let (version, tag) = match target {
        Target::Channel {
            component, channel, ..
        } => {
            let channels = of("channels", component);
            let own = channels.iter().find(|each| each["channel"] == **channel);
            let head = ok(&own.ok_or_else(none)?["head"])?;
            let versions = of("versions", component);
            let held = versions
                .iter()
                .find(|each| each["index"].is_string() && each["index"] == head["index"]);
            (
                text(&head["version"]),
                held.and_then(|held| text(&held["tag"])),
            )
        }
        Target::Installation {
            component,
            installation,
            ..
        } => {
            let mut unread = None;
            let versions = of("versions", component);
            let held = versions.iter().find(|each| match ok(&each["runs"]) {
                Ok(runs) => {
                    let mut runs = runs.as_array().into_iter().flatten();
                    runs.any(|run| run["installation"] == **installation)
                }
                Err(why) => {
                    unread.get_or_insert(why);
                    false
                }
            });
            let held = held.ok_or_else(|| unread.unwrap_or_else(none))?;
            (text(&held["version"]), text(&held["tag"]))
        }
        Target::Words { .. } => return Err(none()),
    };
    let version = version.ok_or_else(none)?;
    let tag = tag.ok_or_else(|| format!("timber on this computer gives no tag of {version}"))?;
    Ok(At { version, tag })
}

/// The value of `answer`, a part of timber's answer in its one form, or why
/// there is none.
fn ok(answer: &Value) -> Result<&Value, String> {
    if answer["answer"] == "ok" {
        return Ok(&answer["value"]);
    }
    let why = answer["error"]["message"].as_str();
    Err(why.map_or_else(
        || "timber on this computer does not say which version is there".to_owned(),
        plain,
    ))
}

/// `words` of Boom, timber, flume or git as the last part of a sentence, which
/// control no terminal.
fn part(words: &str) -> String {
    plain(words.trim()).trim_end_matches('.').to_owned()
}

impl Found<'_> {
    /// How many of its targets are not known.
    fn not_known(&self) -> usize {
        let states = self.targets.iter().map(|known| known.state);
        states
            .filter(|state| *state == TargetState::NotKnown)
            .count()
    }

    /// How far it is, as the line of `rollway status` and as its JSON.
    fn line(&self) -> (String, Value) {
        let (name, of) = (&self.milestone.name, self.targets.len());
        let (left, not_known) = (self.left, self.not_known());
        let how = match (left, not_known) {
            (0, _) => "each target is met, and nobody has written it as reached yet".to_owned(),
            (left, 0) => format!("{left} of {of} targets left"),
            (left, not_known) => {
                format!("{left} of {of} targets left, {not_known} of them not known")
            }
        };
        let json = json!({
            "milestone": self.milestone.milestone,
            "name": name,
            "targets": of,
            "left": left,
            "not_known": not_known,
        });
        (format!("milestone  {name}: {how}"), json)
    }

    /// How far it is, as its heading says it.
    fn note(&self, offset: Option<UtcOffset>) -> String {
        match (self.milestone.state, self.reached_at) {
            (MilestoneState::Reached, Some(at)) => format!("reached on {}", day(at, offset)),
            (MilestoneState::Reached, None) => "reached".to_owned(),
            _ => {
                let of = self.targets.len();
                format!("{} of {of} met", of - self.left)
            }
        }
    }

    fn json(&self, standing: &Standing, offset: Option<UtcOffset>) -> Value {
        let targets = self.targets.iter();
        let targets = targets.map(|known| known.json(standing, offset));
        json!({
            "milestone": self.milestone.milestone,
            "name": self.milestone.name,
            "says": self.milestone.says,
            "state": self.milestone.state,
            "left": self.left,
            "not_known": self.not_known(),
            "reached_at": self.reached_at.map(utc),
            "targets": targets.collect::<Vec<_>>(),
        })
    }
}

impl Known<'_> {
    /// Its state in words.
    fn note(&self) -> &'static str {
        match self.state {
            TargetState::Met => "met",
            TargetState::Left => "left",
            TargetState::NoWork => "no work planned",
            TargetState::NotKnown => "not known",
        }
    }

    /// Why it is in its state, as a sentence with no point at its end.
    fn why(&self, offset: Option<UtcOffset>) -> String {
        match (self.target, &self.why) {
            (Target::Words { by, .. }, Why::Reached | Why::Ended) => {
                let on = self.ended_at.map(|at| format!(" on {}", day(at, offset)));
                format!("{by} ended it{}", on.unwrap_or_default())
            }
            (_, Why::Reached) => "Its milestone was reached".to_owned(),
            (_, Why::Ended) => "It ended".to_owned(),
            (_, Why::WaitsForWord { by }) => format!("Ends by the word of {by}"),
            (_, Why::Proposal) => "A proposal waits for its answer".to_owned(),
            (_, Why::Landed { landed, of }) => format!("{landed} of {of} units landed"),
            (_, Why::NotJudged) => self.whether_they_count().join(". "),
            (_, Why::NoWork { other_versions }) => {
                let said = self.no_work_planned(*other_versions);
                match (said.is_empty(), self.dropped.is_empty()) {
                    (false, _) => said.join(". "),
                    (true, false) => "No unit is left for it".to_owned(),
                    (true, true) => "No unit names it".to_owned(),
                }
            }
            (_, Why::Planning { repositories }) => {
                let needs = match repositories.len() {
                    0 => return "Planning has not said whether it needs more work".to_owned(),
                    1 => "needs",
                    _ => "need",
                };
                let repositories = together(repositories);
                format!("Planning has not said whether {repositories} {needs} work for it")
            }
            (_, Why::Holds { version }) => {
                format!("{version} holds its {}", counted(self.units.len()))
            }
            (_, Why::NotKnown { why }) => why.clone(),
        }
    }

    /// What is known where no unit counts, as sentences with no point at their
    /// ends: planning's reason for each repository that needs no work, and how many
    /// units are for another version.
    fn no_work_planned(&self, other_versions: usize) -> Vec<String> {
        let reasons = self.no_work.iter().map(|reason| {
            let why = part(&reason.why);
            format!("{} needs no work for it: {why}", reason.repository)
        });
        let others = match other_versions {
            0 => None,
            1 => Some("1 unit is for another version of it".to_owned()),
            more => Some(format!("{more} units are for another version of it")),
        };
        reasons.chain(others).collect()
    }

    /// That nobody here can tell whether a unit counts, one sentence for each, with
    /// no point at its end.
    fn whether_they_count(&self) -> Vec<String> {
        let each = self.not_judged.iter();
        each.map(|(unit, why)| format!("Whether {} counts is not known: {why}", unit.name))
            .collect()
    }

    /// What does not count for it, or can: the units that a member dropped, and those
    /// that nobody here can judge. Nothing where there is none.
    fn does_not_count(&self) -> String {
        let dropped: Vec<&str> = self.dropped.iter().map(|unit| unit.name.as_str()).collect();
        let dropped = (!dropped.is_empty()).then(|| {
            let dropped = together(&dropped);
            format!("A member dropped {dropped}")
        });
        let said = dropped.into_iter().chain(self.whether_they_count());
        said.map(|sentence| format!(" {sentence}.")).collect()
    }

    /// What stands under its name, where `place` is its place in words.
    fn words(&self, place: Option<&str>, offset: Option<UtcOffset>) -> String {
        let why = self.why(offset);
        let Some(place) = place else {
            return format!("{why}.");
        };
        let is_said = match self.why {
            // The heading says it already.
            Why::Reached => true,
            // The note says it already, and the names of what was dropped.
            Why::NoWork { other_versions } => self.no_work_planned(other_versions).is_empty(),
            // The sentences after it say it.
            Why::NotJudged => true,
            _ => false,
        };
        let words = match self.why {
            _ if is_said => format!("On {place}."),
            Why::Holds { .. } => format!("On {place}, where {why}."),
            _ => format!("On {place}. {why}."),
        };
        words + &self.does_not_count()
    }

    fn json(&self, standing: &Standing, offset: Option<UtcOffset>) -> Value {
        let units = self.units.iter().map(|unit| {
            json!({
                "unit": unit.id,
                "repository": unit.repository,
                "name": unit.name,
                "state": unit.state,
                "landed": standing.plan.has_landed(unit),
            })
        });
        let named = |unit: &Unit| {
            json!({
                "unit": unit.id,
                "repository": unit.repository,
                "name": unit.name,
            })
        };
        let dropped = self.dropped.iter().map(|unit| named(unit));
        let not_judged = self.not_judged.iter().map(|(unit, why)| {
            let mut unit = named(unit);
            unit["why"] = json!(why);
            unit
        });
        json!({
            "target": self.target,
            "state": self.state,
            "met": self.state == TargetState::Met,
            "why": self.why(offset),
            "units": units.collect::<Vec<_>>(),
            "dropped": dropped.collect::<Vec<_>>(),
            "not_judged": not_judged.collect::<Vec<_>>(),
            "ended_at": self.ended_at.map(utc),
        })
    }
}

/// The heading above `open` and `reached` milestones.
pub(super) fn heading(open: usize, reached: usize) -> Heading {
    let counts = [(open, "open"), (reached, "reached")];
    let counts = counts.iter().filter(|(count, _)| *count > 0);
    let counts: Vec<String> = counts.map(|(count, of)| format!("{count} {of}")).collect();
    Heading::new("Your milestones").note(counts.join(", "))
}

/// The page of the milestones `found`.
fn page(found: &[Found<'_>], offset: Option<UtcOffset>) -> Page {
    let reached = found
        .iter()
        .filter(|each| each.milestone.state == MilestoneState::Reached);
    let reached = reached.count();
    let mut page = Page::new();
    page.push(heading(found.len() - reached, reached));

    let targets = found.iter().flat_map(|each| &each.targets);
    let places: Vec<Place<'_>> = targets
        .filter_map(|known| Place::of(known.target))
        .collect();
    for each in found {
        page.blank();
        page.push(Heading::new(&each.milestone.name).note(each.note(offset)));
        page.push(Words::new(Weight::Plain, &each.milestone.says));
        if each.milestone.is_open() && each.left == 0 {
            let words = "Each target is met. Nobody has written it as reached yet.";
            page.push(Words::new(Weight::Plain, words));
        }
        for known in &each.targets {
            let state = match known.state {
                TargetState::Met => State::Done,
                _ => State::Next,
            };
            let name = match known.target {
                Target::Words { words, .. } => words.as_str(),
                target => target.claim().map_or("", intent_name),
            };
            page.push(Item::new(state, name).note(known.note()).inset(2));
            let place = Place::of(known.target).map(|place| place.among(&places));
            let words = known.words(place.as_deref(), offset);
            page.push(Words::new(Weight::Plain, words).inset(UNDER));
        }
    }
    page
}

/// The moment of `at`, which the store holds in RFC 3339.
fn read(at: &str) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(at, &Rfc3339).ok()
}

/// The day of `at` by the computer's clock, or in UTC where it gives no offset.
fn day(at: &str, offset: Option<UtcOffset>) -> String {
    let day = read(at).map(|at| at.to_offset(offset.unwrap_or(UtcOffset::UTC)).date());
    day.map_or_else(|| at.to_owned(), |day| day.to_string())
}

/// `at` in UTC.
fn utc(at: &str) -> String {
    read(at).map_or_else(|| at.to_owned(), moment)
}

/// `names` as a sentence lists them: `a`, `a and b`, `a, b and c`.
fn together(names: &[&str]) -> String {
    match names {
        [first @ .., last] if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => names.concat(),
    }
}

/// How many units there are, in words.
fn counted(units: usize) -> String {
    match units {
        1 => "1 unit".to_owned(),
        more => format!("{more} units"),
    }
}

#[cfg(test)]
mod tests;
