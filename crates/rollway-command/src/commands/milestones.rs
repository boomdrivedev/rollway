//! `rollway milestones`: the drive's milestones, the open ones in the drive's
//! order and then the reached ones, each with its targets and what is known of
//! each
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
//! drive with the cloud no place is asked for. Nothing here writes an event.

use std::collections::BTreeMap;

use rollway_rules::{
    Milestone, MilestoneState, Runs, Standing, Stands, Step, Target, TargetState, Unit, Why,
};
use serde_json::Value;

use super::run::Clones;
use super::Host;
use crate::boom;
use crate::commits;
use crate::store::drive_store::{MergedBolt, MergedUnit};
use crate::store::tables::MilestoneTimes;
use crate::timber::{plain, Answer as Said};

/// What the facts are found from.
pub(super) struct Given<'a> {
    pub(super) standing: &'a Standing,
    /// Each bolt that merged, the newest last.
    pub(super) merged: &'a [MergedBolt],
    /// Each unit that merged, the newest last.
    pub(super) landed: &'a [MergedUnit],
    pub(super) times: &'a MilestoneTimes,
}

impl Given<'_> {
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
    ended_at: Option<&'a str>,
}

/// What is known of the milestones that `which` names. Each thing that it asks
/// is asked once.
fn found<'a>(host: &Host, given: &Given<'a>, which: Which) -> Vec<Found<'a>> {
    let held = &given.standing.milestones;
    let open = held.iter().filter(|each| each.is_open());
    let looked_at: Vec<&Milestone> = match which {
        Which::Next => open.take(1).collect(),
        Which::Each => {
            let is_reached = |each: &&Milestone| each.state == MilestoneState::Reached;
            open.chain(held.iter().filter(is_reached)).collect()
        }
    };
    let mut asks = Asks {
        host,
        stands: Stands::new(),
        versions: BTreeMap::new(),
        clones: Clones::default(),
    };
    let found = looked_at.into_iter();
    found
        .map(|milestone| asks.milestone(given, milestone))
        .collect()
}

/// What a command asks of Boom, timber and flume, each answer kept for its
/// length.
struct Asks<'h> {
    host: &'h Host,
    stands: Stands,
    /// timber's answer on each repository.
    versions: BTreeMap<String, Said>,
    clones: Clones,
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
        let standing = given.standing;
        let mut runs = None;
        let (state, why) = loop {
            match standing.target_step(milestone, target, &self.stands, runs.as_ref()) {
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
        let claim = target.claim();
        let units = claim.map_or_else(Vec::new, |claim| standing.work_of(claim).units);
        let of = (milestone.milestone.clone(), target.id().to_owned());
        Known {
            target,
            state,
            why,
            units,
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

/// How many units there are, in words.
fn counted(units: usize) -> String {
    match units {
        1 => "1 unit".to_owned(),
        more => format!("{more} units"),
    }
}

#[cfg(test)]
mod tests;
