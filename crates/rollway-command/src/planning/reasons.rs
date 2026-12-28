//! Why a planning run's plan is as it is, `planned.json`, and its words:
//! each rule that needs no work, under each bolt's goal where each new unit
//! goes and what becomes of the bolt, then what a member decides, and what is
//! missing for work that has begun. The run says them, and so does the
//! sheet that an ask prints, which gives what a unit lacks above the unit
//! (a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none).

use rollway_brief::Brief;
use serde::{Deserialize, Serialize};

use super::answers::{Checked, Placement};
use super::change::{Becomes, PlanFile};
use super::find::{Due, Held};
use super::open::{OpenPlan, UnitStands};
use super::walk::record_name;
use crate::sheet::{title, title_of, under};

/// What `planned.json` holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Planned {
    /// The session's file, or none where no new work was due.
    pub new: Option<PlanFile>,
    /// Each unit that stays on another version of a due rule.
    pub held: Vec<Held>,
    /// The goal of each open bolt of the due repositories.
    #[serde(default)]
    pub goals: Vec<Says>,
    /// The title of each open unit of them.
    #[serde(default)]
    pub titles: Vec<Says>,
    /// What is missing for each unit that has started, which no plan
    /// changes, so its agent is not told. A new proposal keeps it in its
    /// reasons, and one that waited already can't take it.
    #[serde(default)]
    pub untold: Vec<Says>,
    /// Each due rule that needs no work, with the intents that it serves.
    #[serde(default)]
    nothing_to_build: Vec<NothingToBuild>,
    /// Each due rule that a unit which has started makes hold, as `new` says
    /// with why. Nothing changes such a unit, so it doesn't name the rule.
    #[serde(default)]
    made_already: Vec<Made>,
    /// Each planned unit that an answer puts into another bolt, with why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub moved: Vec<MovedTo>,
    /// Each unit that a part sent back holds, or that its note asks to move,
    /// and that stays as it is, since its work has begun.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub begun: Vec<HasBegun>,
}

/// A planned unit that goes into another bolt, each by its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovedTo {
    pub repository: String,
    pub unit: String,
    pub bolt: String,
    pub why: String,
}

/// A unit whose work has begun, by its name, with each member who sent back
/// the part that asks of it, where that is known.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HasBegun {
    pub repository: String,
    pub unit: String,
    pub by: Vec<String>,
}

/// A due rule of a repository, by its version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Made {
    repository: String,
    rule: String,
}

/// A due rule that lost its unit by a cancel, with why it needs no work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cancelled {
    pub repository: String,
    pub rule: String,
    pub why: String,
}

/// Each rule of `due` that lost its unit by a cancel of `checked`, with the
/// cancel's reason, but one that another unit of the run names, and one that
/// a unit of `held` keeps for later.
pub fn cancelled(checked: &Checked, due: &[Due], held: &[Held]) -> Vec<Cancelled> {
    let mut all: Vec<Cancelled> = Vec::new();
    for work in &checked.work {
        let repository = &work.repository;
        for (touched, why) in &work.cancelled {
            for rule in &touched.claims {
                let mut due = due.iter();
                let is_due = due.any(|due| due.repository == *repository && due.rule == *rule);
                let has_unit = work.units.iter().any(|unit| unit.claims.contains(rule))
                    || work.named.iter().any(|named| named.claims.contains(rule))
                    || work
                        .amended
                        .iter()
                        .any(|(unit, _)| unit.claims.contains(rule));
                let mut held = held.iter();
                let is_held = held.any(|held| held.repository == *repository && held.rule == *rule);
                let mut said = all.iter();
                let is_said = said.any(|one| one.repository == *repository && one.rule == *rule);
                if is_due && !has_unit && !is_held && !is_said {
                    all.push(Cancelled {
                        repository: repository.clone(),
                        rule: rule.clone(),
                        why: why.clone(),
                    });
                }
            }
        }
    }
    all
}

/// A due rule of a repository that needs no work there, by its version, with
/// the intents that it serves, each by its version, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NothingToBuild {
    pub repository: String,
    pub rule: String,
    pub intents: Vec<String>,
    pub why: String,
}

/// What a bolt or a unit of a repository, by its name, says to a person.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Says {
    pub repository: String,
    pub name: String,
    pub says: String,
}

fn said<'a>(all: &'a [Says], repository: &str, name: &str) -> Option<&'a str> {
    let mut all = all.iter();
    let found = all.find(|one| one.repository == repository && one.name == name);
    found
        .map(|one| one.says.trim())
        .filter(|says| !says.is_empty())
}

impl Planned {
    /// This, with where the answers of `checked` move planned units, and with
    /// each unit that a part sent back asks of and whose work has begun, over
    /// `plans`, the plan of each due repository.
    pub fn with_moves(mut self, checked: &Checked, plans: &[OpenPlan]) -> Planned {
        for plan in plans {
            let repository = &plan.repository;
            let work = checked.work.iter();
            for work in work.filter(|work| work.repository == *repository) {
                self.goals.extend(work.bolts.iter().map(|bolt| Says {
                    repository: repository.clone(),
                    name: bolt.name.clone(),
                    says: bolt.goal.clone(),
                }));
                self.moved.extend(work.moved.iter().map(|one| MovedTo {
                    repository: repository.clone(),
                    unit: plan.unit_name(&one.unit),
                    bolt: match &one.to {
                        Placement::New(name) => name.clone(),
                        Placement::Open(id) => plan.bolt_name(id),
                        Placement::NoBolt => String::new(),
                    },
                    why: one.why.clone(),
                }));
                for one in &work.begun {
                    self.has_begun(repository, &one.unit, &one.by);
                }
            }
            for part in &plan.back {
                for unit in &part.touched {
                    let mut held = plan.until_then.iter();
                    let held = held.find(|held| held.unit.id == unit.id);
                    let begun = |stands| matches!(stands, UnitStands::Started | UnitStands::Merged);
                    if let Some(held) = held.filter(|held| begun(held.stands)) {
                        let by: Vec<String> = part.whole.by.iter().cloned().collect();
                        self.has_begun(repository, &held.unit.name, &by);
                    }
                }
            }
        }
        self
    }

    /// Takes the begun unit `unit`, which `by` ask of, once.
    fn has_begun(&mut self, repository: &str, unit: &str, by: &[String]) {
        let mut held = self.begun.iter_mut();
        let held = held.find(|one| one.repository == repository && one.unit == unit);
        let Some(held) = held else {
            self.begun.push(HasBegun {
                repository: repository.to_owned(),
                unit: unit.to_owned(),
                by: by.to_vec(),
            });
            return;
        };
        for member in by {
            if !held.by.contains(member) {
                held.by.push(member.clone());
            }
        }
    }

    /// What `new`, `held` and the rules of `cancelled` leave of the plan, over
    /// `plans`, the plan of each due repository of `brief`.
    pub fn of(
        brief: &Brief,
        new: Option<PlanFile>,
        held: Vec<Held>,
        cancelled: &[Cancelled],
        plans: &[OpenPlan],
    ) -> Planned {
        let none = new.iter().flat_map(|new| &new.work.none);
        let none = none.map(|none| (&none.repository, &none.rule, &none.why));
        let cancelled = cancelled.iter();
        let cancelled = cancelled.map(|one| (&one.repository, &one.rule, &one.why));
        let none = none.chain(cancelled).map(|(repository, rule, why)| {
            let due = brief.repositories.iter();
            let claims = due
                .filter(|due| due.repository == *repository)
                .flat_map(|due| &due.claims);
            let intents = claims
                .filter(|claim| claim.claim == *rule)
                .flat_map(|claim| &claim.intents);
            NothingToBuild {
                repository: repository.clone(),
                rule: rule.clone(),
                intents: intents.map(|intent| intent.intent.clone()).collect(),
                why: why.trim().to_owned(),
            }
        });
        let mut planned = Planned {
            nothing_to_build: none.collect(),
            held,
            ..Planned::default()
        };
        for plan in plans {
            let says = |name: &str, says: String| Says {
                repository: plan.repository.clone(),
                name: name.to_owned(),
                says,
            };
            let goals = plan.bolts.iter();
            let goals = goals.map(|bolt| says(&bolt.name, bolt.goal.clone()));
            planned.goals.extend(goals);
            let made = new.iter().flat_map(|new| &new.work.made);
            let made = made.filter(|made| {
                let by = plan.unit_named(&made.by);
                made.repository == plan.repository && by.is_some_and(|by| !by.is_waiting())
            });
            planned.made_already.extend(made.map(|made| Made {
                repository: made.repository.clone(),
                rule: made.rule.clone(),
            }));
            for open in plan.units.iter().filter(|open| open.covers()) {
                let unit = &open.unit;
                let title = title_of(&unit.words, &unit.name);
                planned.titles.push(says(&unit.name, title));
                if open.is_waiting() {
                    continue;
                }
                let lacks = new.iter().flat_map(|new| &new.work.missing);
                let lacks = lacks.filter(|one| {
                    one.repository == plan.repository && one.units.contains(&unit.name)
                });
                let lacks = lacks.map(|one| says(&unit.name, one.missing.trim().to_owned()));
                planned.untold.extend(lacks);
            }
        }
        planned.new = new;
        planned
    }

    /// Each due rule that needs no work.
    pub fn nothing_to_build(&self) -> &[NothingToBuild] {
        &self.nothing_to_build
    }

    /// Whether the run found that `rule` needs no new work in `repository`,
    /// with a reason.
    pub fn needs_none(&self, repository: &str, rule: &str) -> bool {
        let mut none = self.nothing_to_build.iter();
        let mut made = self.made_already.iter();
        none.any(|one| one.repository == repository && one.rule == rule)
            || made.any(|one| one.repository == repository && one.rule == rule)
    }

    /// The bolt `name` of `repository` by its goal, as the sheet names it.
    fn bolt(&self, repository: &str, name: &str) -> String {
        let new = self.new.iter().flat_map(|new| &new.plan.new_bolts);
        let mut new = new.filter(|bolt| bolt.repository == repository && bolt.bolt == name);
        let goal = new.next().map(|bolt| bolt.goal.trim());
        goal.or_else(|| said(&self.goals, repository, name))
            .map_or_else(|| title(name), str::to_owned)
    }

    /// The unit `name` of `repository` by its title, as the sheet names it.
    fn unit(&self, repository: &str, name: &str) -> String {
        let new = self.new.iter().flat_map(|new| &new.work.units);
        let mut new = new.filter(|unit| unit.repository == repository && unit.unit == name);
        let new = new.next().map(|unit| title_of(&unit.outcome, name));
        new.or_else(|| said(&self.titles, repository, name).map(str::to_owned))
            .unwrap_or_else(|| title(name))
    }

    /// Each bolt that the plan makes or answers for, once, the new ones
    /// first, and then the units in no bolt: its heading, and a line for
    /// each reason. The reasons of a bolt's units say why it takes them.
    fn of_bolts(&self, file: &PlanFile) -> Vec<(String, Vec<String>)> {
        let PlanFile { work, plan } = file;
        let mut bolts: Vec<(&str, &str, Vec<String>)> = Vec::new();
        for new in &plan.new_bolts {
            let why = format!("new: {}", new.why.trim());
            bolts.push((&new.repository, &new.bolt, vec![why]));
        }
        for bolt in &plan.bolts {
            let lines = match bolt.answer {
                Becomes::Keep => vec![format!("stays as it is: {}", bolt.why.trim())],
                _ => Vec::new(),
            };
            bolts.push((&bolt.repository, &bolt.bolt, lines));
        }
        let mut sections = Vec::new();
        for (repository, name, mut lines) in bolts {
            for place in &plan.places {
                if place.repository == repository && place.bolt.as_deref() == Some(name) {
                    let unit = self.unit(repository, &place.unit);
                    lines.push(format!("{unit}: {}", place.why.trim()));
                }
            }
            if !lines.is_empty() {
                sections.push((self.bolt(repository, name), lines));
            }
        }
        let alone = plan.places.iter().filter(|place| place.bolt.is_none());
        let alone: Vec<String> = alone
            .map(|place| {
                let unit = self.unit(&place.repository, &place.unit);
                format!("{unit}: {}", place.why.trim())
            })
            .collect();
        if !alone.is_empty() {
            sections.push(("In no bolt".to_owned(), alone));
        }
        let made = work.made.iter().map(|made| {
            let unit = self.unit(&made.repository, &made.by);
            let rule = record_name(&made.rule);
            format!("{rule}, by {unit}: {}", made.why.trim())
        });
        let made: Vec<String> = made.collect();
        if !made.is_empty() {
            sections.push(("Kept by work that is planned already".to_owned(), made));
        }
        sections
    }

    /// The reasons in words within `width` columns, a heading and then a
    /// line for each, or nothing where the run has none.
    pub fn words(&self, width: usize) -> String {
        let (mut why, mut decide) = (String::new(), String::new());
        let quoted = |goal: String| format!("\"{}\"", goal.trim_end_matches('.'));
        if let Some(file) = &self.new {
            for (heading, lines) in self.of_bolts(file) {
                why.push_str(&under("  ", &heading, width));
                for line in lines {
                    why.push_str(&under("    ", &line, width));
                }
            }
            for beside in &file.plan.beside {
                let bolt = |name: &String| {
                    let is_unit = file.plan.places.iter().any(|place| {
                        place.repository == beside.repository
                            && place.unit == *name
                            && place.bolt.is_none()
                    });
                    if is_unit {
                        quoted(self.unit(&beside.repository, name))
                    } else {
                        quoted(self.bolt(&beside.repository, name))
                    }
                };
                let bolts: Vec<String> = beside.bolts.iter().map(bolt).collect();
                let line = format!(
                    "{} can go on side by side: {}",
                    bolts.join(" and "),
                    beside.why.trim()
                );
                why.push_str(&under("  ", &line, width));
            }
            for bolt in &file.plan.bolts {
                let does = match bolt.answer {
                    Becomes::Split => "could be split",
                    Becomes::Cancel => "could be cancelled",
                    Becomes::Keep | Becomes::Amend => continue,
                };
                let goal = quoted(self.bolt(&bolt.repository, &bolt.bolt));
                let line = format!("{goal} {does}: {}", bolt.why.trim());
                decide.push_str(&under("  ", &line, width));
            }
        }
        for one in &self.moved {
            let unit = self.unit(&one.repository, &one.unit);
            let bolt = quoted(self.bolt(&one.repository, &one.bolt));
            let line = format!("{unit} moves to {bolt}: {}", one.why);
            why.push_str(&under("  ", &line, width));
        }
        for held in &self.held {
            let line = format!("{}: {}", record_name(&held.rule), held.why);
            why.push_str(&under("  ", &line, width));
        }
        let mut untold = String::new();
        for one in &self.untold {
            let unit = self.unit(&one.repository, &one.name);
            untold.push_str(&under("  ", &format!("{unit}: {}", one.says), width));
        }
        let mut begun = String::new();
        for one in &self.begun {
            let unit = self.unit(&one.repository, &one.unit);
            let by = if one.by.is_empty() {
                "a member".to_owned()
            } else {
                one.by.join(" and ")
            };
            let line = format!("{unit}: asked of by {by}, who sent the part back");
            begun.push_str(&under("  ", &line, width));
        }
        let mut words = String::new();
        for none in &self.nothing_to_build {
            words.push_str(&under(
                "",
                &format!("Nothing to build: {}", none.why),
                width,
            ));
            words.push_str(&under("  ", &format!("the rule {}", none.rule), width));
            if !none.intents.is_empty() {
                let intents = format!("for {}", none.intents.join(" and "));
                words.push_str(&under("  ", &intents, width));
            }
        }
        for (heading, lines) in [
            ("Why the plan is so", why),
            ("For you to decide", decide),
            ("Not moved, since its work has begun", begun),
            (
                "Missing for work that has begun, whose agent is not told",
                untold,
            ),
        ] {
            if !lines.is_empty() {
                words.push_str(&format!("{heading}:\n{lines}"));
            }
        }
        words
    }
}
