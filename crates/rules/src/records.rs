//! Which record of flume's store belongs to which unit or bolt of the plan: the
//! unit that an end ends and how, and where a bolt's launch stands, not held,
//! live, landed or ended with nothing merged, so that the bolt comes back.
//! Each is found by the id of the launch that the start in the plan names, and
//! never by a name, a kind, a repository or a time
//! (a-launch-belongs-to-the-unit-whose-start-names-its-id). The plan holds that
//! start before flume is asked for the launch
//! (a-unit-starts-in-the-plan-before-its-launch-is-asked-for). It says too
//! where each canceled launch of a unit stands, which a member took back before
//! flume answered for it. It reads the plan and flume's records as its caller gives
//! them, and calls nothing. The caller words each answer.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::plan::{Bolt, Standing, Unit, UnitState};
use crate::tries::TryEnd;

/// One launch or end, by its number in flume's store of the drive, with the
/// place that it is of.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Record {
    pub number: i64,
    pub place: String,
    #[serde(flatten)]
    pub fact: Fact,
}

/// What a record says of its place.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fact {
    Launch(Launched),
    End(End),
    /// A record of a form that Rollway does not read, and why.
    #[serde(skip)]
    Unread {
        /// The id of the launch that it is of, where it gives one.
        launch_id: Option<String>,
        /// Whether it is a launch, and no end.
        is_launch: bool,
        why: String,
    },
}

/// A place's launch, as flume's store holds it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Launched {
    pub name: String,
    /// The kind, `<source>/<name>@<version>`.
    pub kind: String,
    /// The repository, `<owner>/<name>`, or none where its clone's origin
    /// is no such address, such as a folder.
    pub repository: Option<String>,
    /// The branch that the place makes, where the record gives it.
    #[serde(default)]
    pub branch: Option<String>,
    /// The branch that the place was cut from.
    pub base: String,
    /// When it was launched, in RFC 3339.
    pub launched_at: String,
    /// The priority that the launch gave, the higher number first, or none
    /// where it gave none.
    #[serde(default)]
    pub priority: Option<i64>,
    /// The id that its caller gave the launch, or none where it gave none or
    /// the record is older than the ids.
    #[serde(default)]
    pub launch_id: Option<String>,
}

/// A place's end, as flume's store holds it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct End {
    /// `landed`, `dropped`, `done` or `refused`.
    pub outcome: String,
    /// The commit that landed, or none.
    pub commit: Option<String>,
    /// When it ended, in RFC 3339.
    pub ended_at: String,
    /// Why it ended, in flume's words, where the outcome does not say all.
    #[serde(default)]
    pub reason: Option<String>,
    /// The head of the branch that flume kept, where it kept one.
    #[serde(default)]
    pub head: Option<String>,
}

/// Where a unit runs or ran, as its start names it: by its launch, or by its
/// place where a `v1.UnitStarted` started it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    /// The launch, by its id.
    pub launch: Option<String>,
    /// flume's place, by its id.
    pub place: Option<String>,
    /// The branch that it started from.
    pub branch: String,
}

/// How a place's end ends the unit that runs in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitEnd<'a> {
    /// It merged into `branch` as `commit`.
    Merged { branch: &'a str, commit: &'a str },
    /// It ended with nothing left to do: its work was there already.
    Done,
    /// It ended with nothing merged, so the unit comes back.
    CameBack(TryEnd),
    /// The place landed, and its end names no commit.
    NoCommit,
    /// The place ended with this outcome, which Rollway does not know.
    Other(&'a str),
}

/// Where the launch of a bolt's start, or a unit's canceled one, stands in
/// flume's store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OfLaunch<'a> {
    /// flume's store holds no such launch.
    NotHeld,
    /// Its place, by its id in flume's store.
    Live(&'a str),
    /// It landed at this commit, by this end.
    Landed { commit: &'a str, end: &'a End },
    /// It ended with nothing merged, by the record of this number.
    CameBack {
        outcome: TryEnd,
        number: i64,
        end: &'a End,
    },
    /// It ended in a way that the plan cannot hold, by the record of this
    /// number, and why.
    Other { number: i64, why: String },
}

/// The branch of the bolt named `name`.
pub fn branch(name: &str) -> String {
    format!("bolt/{name}")
}

/// The branch that `unit` starts from, its bolt's, or none where it has
/// no bolt: it starts from its repository's default branch, which flume names.
pub fn base(standing: &Standing, unit: &Unit) -> Option<String> {
    let bolt = standing.plan.bolt(unit.bolt.as_deref()?)?;
    Some(branch(&bolt.name))
}

/// Whether the launch's kind `launched`, `<source>/<name>@<version>`, is the
/// unit's kind `named`: of its name, of its source where `named` gives one,
/// and at any version.
fn is_kind(named: &str, launched: &str) -> bool {
    fn unversioned(kind: &str) -> &str {
        kind.split_once('@').map_or(kind, |(kind, _)| kind)
    }
    let (named, launched) = (unversioned(named), unversioned(launched));
    if named.contains('/') {
        named == launched
    } else {
        launched.rsplit('/').next() == Some(named)
    }
}

/// The unit of `started` that runs in `place`, with where it runs.
fn in_place<'a>(
    standing: &'a Standing,
    started: &'a BTreeMap<String, Started>,
    places: &Places,
    place: &str,
) -> Option<(&'a Unit, &'a Started)> {
    let mut runs = started.iter();
    let (id, started) = runs.find(|(_, started)| places.place_of(started) == Some(place))?;
    Some((standing.plan.unit(id)?, started))
}

/// The unit of `started` that `end`, the end of `place`, ends, and how; none
/// where no unit runs in the place. `places` says which place a launch made,
/// so it holds the launches of the read that gives the end. A landing also merges a unit that came
/// back since, or that runs in a later try: `earlier` holds where each try
/// that ended ran, with its unit's id
/// (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged).
pub fn ended_unit<'a>(
    standing: &'a Standing,
    started: &'a BTreeMap<String, Started>,
    earlier: &'a [(String, Started)],
    places: &Places,
    place: &str,
    end: &'a End,
) -> Option<(&'a Unit, UnitEnd<'a>)> {
    let (unit, started) = in_place(standing, started, places, place).or_else(|| {
        let mut tries = earlier.iter();
        let (id, ran) = tries.find(|(_, ran)| places.place_of(ran) == Some(place))?;
        let unit = standing.plan.unit(id).filter(|unit| unit.in_work())?;
        (end.outcome == "landed").then_some((unit, ran))
    })?;
    let how = match (end.outcome.as_str(), &end.commit) {
        ("landed", Some(commit)) => UnitEnd::Merged {
            branch: &started.branch,
            commit,
        },
        ("landed", None) => UnitEnd::NoCommit,
        ("done", _) => UnitEnd::Done,
        ("dropped", _) => UnitEnd::CameBack(TryEnd::Dropped),
        ("refused", _) => UnitEnd::CameBack(TryEnd::Refused),
        ("canceled", _) => UnitEnd::CameBack(TryEnd::Canceled),
        (outcome, _) => UnitEnd::Other(outcome),
    };
    Some((unit, how))
}

/// The unit of `started` that a record of `place` that does not read is of:
/// the one that runs in the place. Any other record is another place's.
pub fn unread_unit<'a>(
    standing: &'a Standing,
    started: &'a BTreeMap<String, Started>,
    places: &Places,
    place: &str,
) -> Option<&'a Unit> {
    in_place(standing, started, places, place).map(|(unit, _)| unit)
}

/// Each launch of a unit of `standing` that ended `canceled`, by its id, with its
/// unit and where it stands in `places` now, whatever became of the unit since.
/// flume can still make a place for a launch that a member took back before flume
/// answered for it
/// (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged).
pub fn canceled_launches<'a>(
    standing: &'a Standing,
    places: &'a Places,
) -> Vec<(&'a Unit, &'a str, OfLaunch<'a>)> {
    let units = standing.plan.units.iter();
    let tries = units.flat_map(|unit| standing.tries(&unit.id).iter().map(move |ran| (unit, ran)));
    let canceled = tries.filter(|(_, ran)| ran.outcome == TryEnd::Canceled);
    canceled
        .map(|(unit, ran)| (unit, ran.launch.as_str(), places.of_launch(&ran.launch)))
        .collect()
}

/// The places of a drive as flume's records give them, of which some are the
/// bolts'.
#[derive(Default)]
pub struct Places {
    /// Each launch with its end, in flume's order.
    places: Vec<(String, Launched, Option<End>)>,
    /// The place of each launch that has an id, by that id, also where its
    /// record does not read.
    launches: BTreeMap<String, String>,
    /// The number and the time of the own record of each launch that has an
    /// id, by that id, or why that record does not read.
    made: BTreeMap<String, Result<(i64, String), String>>,
    /// Each record that is no launch, in flume's order: a started unit's
    /// end that no run holds is taken again in each pass.
    ends: Vec<Record>,
}

/// What flume says now of the branch of a bolt whose units have ended.
#[derive(Clone, Copy, Debug, Default)]
pub struct Said<'a> {
    /// The commit at which the branch stands.
    pub head: Option<&'a str>,
    /// The commit at which the newest take of the branch's base landed.
    pub taken: Option<&'a str>,
    /// Whether a take of the base is under way, so that an earlier one is
    /// not told any more, and the branch moves once it lands.
    pub is_taking: bool,
    /// The head of the newest ask for the merge, which was judged before.
    pub asked: Option<&'a str>,
}

/// The head that a bolt's branch has now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Head {
    /// A landing on the branch or a take of its base left it there.
    At(String),
    /// flume names nothing that left the branch there, so it can hold work
    /// that the plan does not know.
    Unknown(String),
    /// The base is being taken into the branch, which moves once that lands.
    Taking,
    /// flume does not say it yet.
    Unsaid,
}

/// Whether a unit of `bolt` is in `state`.
pub fn has(standing: &Standing, bolt: &Bolt, state: UnitState) -> bool {
    let mut units = standing.plan.units.iter();
    units.any(|unit| unit.bolt.as_ref() == Some(&bolt.bolt) && unit.state == state)
}

impl Places {
    /// Takes `records`, each once, however often it is read.
    pub fn take(&mut self, records: &[Record]) {
        for record in records {
            let (launch_id, is_launch) = match &record.fact {
                Fact::Launch(launch) => (launch.launch_id.as_ref(), true),
                Fact::End(_) => (None, false),
                Fact::Unread {
                    launch_id,
                    is_launch,
                    ..
                } => (launch_id.as_ref(), *is_launch),
            };
            if let Some(launch) = launch_id {
                self.launches.insert(launch.clone(), record.place.clone());
                let made = match &record.fact {
                    Fact::Launch(launch) => Some(Ok((record.number, launch.launched_at.clone()))),
                    Fact::Unread { why, .. } if is_launch => Some(Err(why.clone())),
                    _ => None,
                };
                if let Some(made) = made {
                    self.made.insert(launch.clone(), made);
                }
            }
            let is_held = self.ends.iter().any(|held| held.number == record.number);
            if !is_launch && !is_held {
                self.ends.push(record.clone());
            }
            let held = self.places.iter().position(|each| each.0 == record.place);
            match (&record.fact, held) {
                (Fact::Launch(launch), None) => {
                    self.places
                        .push((record.place.clone(), launch.clone(), None));
                }
                (Fact::End(end), Some(at)) => {
                    self.places[at].2.get_or_insert_with(|| end.clone());
                }
                _ => {}
            }
        }
    }

    /// Whether flume's store holds the launch `launch`, by its id.
    pub fn holds(&self, launch: &str) -> bool {
        self.launches.contains_key(launch)
    }

    /// The place, by its id in flume's store, that `ran` ran in: the one that
    /// it names, or that of its launch, or none where flume's store holds no
    /// such launch.
    pub fn place_of<'a>(&'a self, ran: &'a Started) -> Option<&'a str> {
        let of_launch = || self.made_by(ran.launch.as_deref()?);
        ran.place.as_deref().or_else(of_launch)
    }

    /// The place, by its id in flume's store, that the launch `launch` made, or
    /// none where flume's store holds no such launch.
    pub fn made_by(&self, launch: &str) -> Option<&str> {
        self.launches.get(launch).map(String::as_str)
    }

    /// The number and the time of the record of the launch `launch`, which made a
    /// place; none where flume's store holds no such launch or refused it, or why
    /// the record does not say.
    pub fn made(&self, launch: &str) -> Result<Option<(i64, &str)>, String> {
        let of_launch = self.of_launch(launch);
        if let OfLaunch::NotHeld
        | OfLaunch::CameBack {
            outcome: TryEnd::Refused,
            ..
        } = of_launch
        {
            return Ok(None);
        }
        match self.made.get(launch) {
            Some(Ok((number, at))) => Ok(Some((*number, at))),
            Some(Err(why)) => Err(format!("flume's record of its launch does not read: {why}")),
            None => Err("flume's store gives no record of its launch, only of its end".to_owned()),
        }
    }

    /// Where the launch `launch` of a bolt's start stands, by its id alone: a
    /// place of the bolt's name that another launch made is not the bolt's
    /// (a-launch-belongs-to-the-unit-whose-start-names-its-id). The first end of
    /// its place that reads counts, and one that does not read only where no
    /// other is there.
    pub fn of_launch(&self, launch: &str) -> OfLaunch<'_> {
        let Some(place) = self.made_by(launch) else {
            return OfLaunch::NotHeld;
        };
        let ends = || self.ends.iter().filter(|end| end.place == place);
        let read = ends().find_map(|record| match &record.fact {
            Fact::End(end) => Some((record.number, end)),
            _ => None,
        });
        let Some((number, end)) = read else {
            let unread = ends().find_map(|record| match &record.fact {
                Fact::Unread { why, .. } => Some((record.number, why)),
                _ => None,
            });
            return unread.map_or(OfLaunch::Live(place), |(number, why)| OfLaunch::Other {
                number,
                why: format!("flume's record of it does not read: {why}"),
            });
        };
        let came_back = |outcome| OfLaunch::CameBack {
            outcome,
            number,
            end,
        };
        match (end.outcome.as_str(), end.commit.as_deref()) {
            ("landed", Some(commit)) => OfLaunch::Landed { commit, end },
            ("landed", None) => OfLaunch::Other {
                number,
                why: "its place landed, and the end names no commit".to_owned(),
            },
            ("dropped", _) => came_back(TryEnd::Dropped),
            ("refused", _) => came_back(TryEnd::Refused),
            ("canceled", _) => came_back(TryEnd::Canceled),
            (outcome, _) => OfLaunch::Other {
                number,
                why: format!("its place ended {outcome}, which is no bolt's end"),
            },
        }
    }

    /// The ends up to the number `position` of the places in which the units
    /// of `started` run: no run of the plan holds them.
    pub fn unheld(&self, started: &BTreeMap<String, Started>, position: i64) -> Vec<Record> {
        let runs = |place: &str| {
            let mut runs = started.values();
            runs.any(|started| self.place_of(started) == Some(place))
        };
        let ends = self.ends.iter();
        ends.filter(|end| end.number <= position && runs(&end.place))
            .cloned()
            .collect()
    }

    /// Each place of the kind `kind`, at any version, that has not ended, by
    /// its id in flume's store, with its launch.
    pub fn live_of<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = (&'a str, &'a Launched)> {
        let live = self.places.iter().filter(|(_, _, end)| end.is_none());
        live.filter(move |(_, launch, _)| is_kind(kind, &launch.kind))
            .map(|(place, launch, _)| (place.as_str(), launch))
    }

    /// Each place of the kind `kind`, at any version, live or ended, by its id
    /// in flume's store. A launch that was refused made none.
    pub fn all_of<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a str> {
        let made = self.places.iter().filter(move |(_, launch, end)| {
            let is_refused = end.as_ref().is_some_and(|end| end.outcome == "refused");
            is_kind(kind, &launch.kind) && !is_refused
        });
        made.map(|(place, _, _)| place.as_str())
    }

    /// The end of the place `place`, by its id in flume's store, or none while
    /// it is live. flume's records keep it once the place is removed.
    pub fn end_of(&self, place: &str) -> Option<&End> {
        let held = self.places.iter().find(|(held, _, _)| held == place)?;
        held.2.as_ref()
    }

    /// The head that the branch of `bolt` has now, by what flume `said` of
    /// it. The commit that flume gives counts as it is where it is a landing,
    /// also an earlier one: the ends say when flume read them, and not in
    /// which order the work landed. An ask at a commit that the branch has
    /// left is turned away, and made again once flume gives the new one. While
    /// the base is being taken in, no commit counts, also none that is named:
    /// the branch moves once that lands.
    pub fn head(&self, bolt: &Bolt, said: &Said) -> Head {
        let named = |head: &str| {
            [said.taken, said.asked].contains(&Some(head)) || self.has_landing(bolt, head)
        };
        match said.head {
            _ if said.is_taking => Head::Taking,
            Some(head) if named(head) => Head::At(head.to_owned()),
            Some(head) => Head::Unknown(head.to_owned()),
            None => Head::Unsaid,
        }
    }

    /// Whether a place landed on the branch of `bolt` at `commit`.
    fn has_landing(&self, bolt: &Bolt, commit: &str) -> bool {
        self.places.iter().any(|(_, launch, end)| {
            launch.base == branch(&bolt.name)
                && launch.repository.as_ref() == Some(&bolt.repository)
                && end.as_ref().and_then(|end| end.commit.as_deref()) == Some(commit)
        })
    }

    /// The end of the newest place named `name` on the branch `base` of
    /// `repository`, or none while it is live.
    pub fn end_on(&self, repository: &str, base: &str, name: &str) -> Option<&End> {
        let newest = self.places.iter().rev().find(|(_, launch, _)| {
            launch.name == name
                && launch.base == base
                && launch.repository.as_deref() == Some(repository)
        })?;
        newest.2.as_ref()
    }

    /// The launch of the place `place`, by its id in flume's store, or none where
    /// its record does not read.
    pub fn launch(&self, place: &str) -> Option<&Launched> {
        let held = self.places.iter().find(|(held, _, _)| held == place)?;
        Some(&held.1)
    }

    /// The branch that the place that `ran` ran in made, where flume gives it.
    pub fn branch_of(&self, ran: &Started) -> Option<&str> {
        let place = self.place_of(ran)?;
        let held = self.places.iter().find(|(id, _, _)| id == place)?;
        held.1.branch.as_deref()
    }

    /// The priority that the launch of `ran` gave, or none where it gave none
    /// or flume's store holds no such launch.
    pub fn priority_of(&self, ran: &Started) -> Option<i64> {
        let place = self.place_of(ran)?;
        let held = self.places.iter().find(|(id, _, _)| id == place)?;
        held.1.priority
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The planning runs of the drive: at each version of the kind, live or
    /// ended, and no place of another kind or that flume refused.
    #[test]
    fn the_planning_runs_of_the_records() {
        let launch = |number, place: &str, kind: &str| Record {
            number,
            place: place.to_owned(),
            fact: Fact::Launch(Launched {
                name: place.to_owned(),
                kind: kind.to_owned(),
                repository: None,
                branch: None,
                base: "main".to_owned(),
                launched_at: "2026-12-29T10:00:00Z".to_owned(),
                priority: None,
                launch_id: None,
            }),
        };
        let end = |number, place: &str, outcome: &str| Record {
            number,
            place: place.to_owned(),
            fact: Fact::End(End {
                outcome: outcome.to_owned(),
                commit: None,
                ended_at: "2026-12-29T11:00:00Z".to_owned(),
                reason: None,
                head: None,
            }),
        };
        let mut places = Places::default();
        places.take(&[
            launch(1, "live", "rollway/plan@8"),
            launch(2, "done", "rollway/plan@7"),
            launch(3, "unit", "flume/change@5"),
            launch(4, "other", "another/plan@8"),
            launch(5, "refused", "rollway/plan@8"),
            end(6, "done", "done"),
            end(7, "refused", "refused"),
        ]);
        let runs: Vec<&str> = places.all_of("rollway/plan").collect();
        assert_eq!(runs, ["live", "done"]);
        let outcome = |place| places.end_of(place).map(|end| end.outcome.as_str());
        assert_eq!(
            ["live", "done", "none"].map(outcome),
            [None, Some("done"), None]
        );
    }

    /// The head of a bolt's branch by what flume says of it: a landing or a
    /// take left it there, a copy at an earlier landing is behind the newest,
    /// any other commit is unknown, and none counts while a take is under way.
    #[test]
    fn the_head_of_a_bolts_branch() {
        let bolt: Bolt = serde_json::from_value(serde_json::json!({
            "bolt": "b1", "name": "the-bolt", "goal": "It holds.",
            "repository": "ada/shop", "state": "open",
        }))
        .unwrap();
        let on_it = |number, place: &str, commit: &str, at: &str| {
            let launch = Fact::Launch(Launched {
                name: place.to_owned(),
                kind: "flume/change@5".to_owned(),
                repository: Some("ada/shop".to_owned()),
                branch: None,
                base: "bolt/the-bolt".to_owned(),
                launched_at: "2026-12-29T10:00:00Z".to_owned(),
                priority: None,
                launch_id: None,
            });
            let end = Fact::End(End {
                outcome: "landed".to_owned(),
                commit: Some(commit.to_owned()),
                ended_at: at.to_owned(),
                reason: None,
                head: None,
            });
            let place = place.to_owned();
            let of = |number, fact| Record {
                number,
                place: place.clone(),
                fact,
            };
            [of(number, launch), of(number + 1, end)]
        };
        let mut places = Places::default();
        places.take(&on_it(1, "one", "a", "2026-12-29T11:00:00Z"));
        places.take(&on_it(3, "two", "b", "2026-12-29T12:00:00Z"));
        // These landed in one push, and their ends were read in one second.
        places.take(&on_it(5, "three", "f", "2026-12-29T13:00:00Z"));
        places.take(&on_it(7, "four", "e", "2026-12-29T13:00:00Z"));
        let at = |head: &str| Head::At(head.to_owned());
        let unknown = |head: &str| Head::Unknown(head.to_owned());
        for (head, taken, is_taking, asked, expected) in [
            (None, Some("c"), false, None, Head::Unsaid),
            (Some("b"), None, false, None, at("b")),
            (Some("a"), None, false, Some("a"), at("a")),
            (Some("e"), None, false, None, at("e")),
            (Some("f"), None, false, None, at("f")),
            (Some("b"), None, true, Some("b"), Head::Taking),
            (Some("c"), Some("c"), false, None, at("c")),
            (Some("c"), None, false, Some("c"), at("c")),
            (Some("c"), None, true, None, Head::Taking),
            (None, None, true, None, Head::Taking),
            (Some("d"), Some("c"), false, Some("b"), unknown("d")),
        ] {
            let said = Said {
                head,
                taken,
                is_taking,
                asked,
            };
            assert_eq!(places.head(&bolt, &said), expected, "{said:?}");
        }
    }
}
