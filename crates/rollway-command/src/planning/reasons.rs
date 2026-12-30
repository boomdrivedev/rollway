//! Why a planning run's plan is as it is, `planned.json`, and its words:
//! each rule that needs no work, under each bolt's goal where each new unit
//! goes and what becomes of the bolt, then what a member decides, and what is
//! missing for work that has begun. The run says them, and so does the
//! sheet that an ask prints, which gives what a unit lacks above the unit
//! (a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none).

use rollway_brief::Brief;
use serde::{Deserialize, Serialize};
use weir_terminal::{Page, Weight};

use super::answered::Answered;
use super::answers::{Checked, Placement};
use super::change::{Becomes, PlanFile};
use super::find::{Due, Held};
use super::open::{OpenPlan, UnitStands};
use super::walk::record_name;
use crate::pages;
use crate::sheet::{title, title_of, titled_goal};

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
    /// Each started unit that the run kept or amended.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amended: Vec<Amended>,
    /// Each started unit that changed since the find, so that the run wrote
    /// nothing of it. Its rules wait for another run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left: Vec<Left>,
    /// Each question of the run that a person answered, with the rule proposed
    /// from the answer or why it needs none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answered: Vec<Answered>,
}

/// A started unit that the run kept or amended, by its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Amended {
    pub repository: String,
    pub unit: String,
    /// Each rule's new version, with the version that the unit rested on.
    pub claims: Vec<Replaces>,
    /// Whether its work stays as it is.
    pub is_kept: bool,
    pub words: String,
    /// What its agent is to change.
    pub change: String,
}

/// A rule's new version and the version whose place it takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Replaces {
    pub claim: String,
    pub replaces: String,
}

/// A started unit that the run left as it is, by its name, with the changed
/// rules, each by its new version, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Left {
    pub repository: String,
    pub unit: String,
    pub rules: Vec<String>,
    pub why: String,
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
                        .any(|(unit, _)| unit.claims.contains(rule))
                    || work
                        .to_amend
                        .iter()
                        .any(|unit| unit.rules.iter().any(|one| one.claim == *rule));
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

    /// The lines of each started unit that the run kept or amended: its title
    /// with the rules' new versions, and under it its words and what its agent
    /// is to change.
    fn of_amended(&self) -> Lines {
        let mut lines = Lines::new();
        for one in &self.amended {
            let unit = self.unit(&one.repository, &one.unit);
            // A rule that took the place of two versions is said once.
            let mut rules: Vec<&str> = Vec::new();
            for each in &one.claims {
                if !rules.contains(&each.claim.as_str()) {
                    rules.push(&each.claim);
                }
            }
            lines.push((2, format!("{unit}, for {}", rules.join(" and "))));
            let words = one.words.trim();
            if one.is_kept {
                lines.push((4, format!("its work stays as it is: {words}")));
            } else {
                lines.push((4, format!("its words now: {words}")));
                lines.push((4, format!("to change: {}", one.change.trim())));
            }
        }
        lines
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

    /// The bolt `name` of `repository` by its goal's title, as the sheet names it.
    fn bolt(&self, repository: &str, name: &str) -> String {
        let new = self.new.iter().flat_map(|new| &new.plan.new_bolts);
        let mut new = new.filter(|bolt| bolt.repository == repository && bolt.bolt == name);
        let goal = new.next().map(|bolt| bolt.goal.trim());
        goal.or_else(|| said(&self.goals, repository, name))
            .map_or_else(|| title(name), |goal| titled_goal(goal).0.to_owned())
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

    /// The reasons as a page, each heading with a line for each under it, or
    /// none where the run has none.
    pub fn page(&self) -> Option<Page> {
        let (mut why, mut decide) = (Lines::new(), Lines::new());
        let quoted = |goal: String| format!("\"{}\"", goal.trim_end_matches('.'));
        if let Some(file) = &self.new {
            for (heading, lines) in self.of_bolts(file) {
                why.push((2, heading));
                why.extend(lines.into_iter().map(|line| (4, line)));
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
                why.push((2, line));
            }
            for bolt in &file.plan.bolts {
                let does = match bolt.answer {
                    Becomes::Split => "could be split",
                    Becomes::Cancel => "could be cancelled",
                    Becomes::Keep | Becomes::Amend => continue,
                };
                let goal = quoted(self.bolt(&bolt.repository, &bolt.bolt));
                decide.push((2, format!("{goal} {does}: {}", bolt.why.trim())));
            }
        }
        for one in &self.moved {
            let unit = self.unit(&one.repository, &one.unit);
            let bolt = quoted(self.bolt(&one.repository, &one.bolt));
            let line = format!("{unit} moves to {bolt}: {}", one.why);
            why.push((2, line));
        }
        for held in &self.held {
            why.push((2, format!("{}: {}", record_name(&held.rule), held.why)));
        }
        let untold = self.untold.iter().map(|one| {
            let unit = self.unit(&one.repository, &one.name);
            (2, format!("{unit}: {}", one.says))
        });
        let begun = self.begun.iter().map(|one| {
            let unit = self.unit(&one.repository, &one.unit);
            let by = if one.by.is_empty() {
                "a member".to_owned()
            } else {
                one.by.join(" and ")
            };
            (
                2,
                format!("{unit}: asked of by {by}, who sent the part back"),
            )
        });
        let left = self.left.iter().map(|one| {
            let unit = self.unit(&one.repository, &one.unit);
            let rules = one.rules.join(" and ");
            (2, format!("{unit}: {}, so {rules} waits again", one.why))
        });
        let mut page = None;
        let mut add = |weight: Weight, inset: usize, text: &str| {
            pages::add(page.get_or_insert_default(), weight, inset, text);
        };
        for none in &self.nothing_to_build {
            add(Weight::Bold, 0, &format!("Nothing to build: {}", none.why));
            add(Weight::Plain, 2, &format!("the rule {}", none.rule));
            if !none.intents.is_empty() {
                let intents = format!("for {}", none.intents.join(" and "));
                add(Weight::Plain, 2, &intents);
            }
        }
        let answered = self.answered.iter().map(|one| (2, one.says()));
        for (heading, lines) in [
            ("What became of your answers:", answered.collect()),
            ("Why the plan is so:", why),
            ("Told to work that has begun:", self.of_amended()),
            ("Left for another run:", left.collect()),
            ("For you to decide:", decide),
            ("Not moved, since its work has begun:", begun.collect()),
            (
                "Missing for work that has begun, whose agent is not told:",
                untold.collect(),
            ),
        ] {
            if !lines.is_empty() {
                add(Weight::Bold, 0, heading);
            }
            for (inset, line) in lines {
                add(Weight::Plain, inset, &line);
            }
        }
        page
    }
}

/// Lines of a page, each with its inset.
type Lines = Vec<(usize, String)>;

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::commands::support::{flat, plain};

    /// Each amended unit is said by its title with its rules, its new words and
    /// what to change, one that was kept by its words alone, and each unit that
    /// was left with why. A file of an older Rollway, with neither, still reads.
    #[test]
    fn the_words_of_amended_and_left_units() {
        const ROLLWAY: &str = "boomdrivedev/rollway";
        const NEWER: &str = "a-greeting@222222222222";
        let amended = |unit: &str, is_kept: bool| Amended {
            repository: ROLLWAY.to_owned(),
            unit: unit.to_owned(),
            claims: vec![Replaces {
                claim: NEWER.to_owned(),
                replaces: "a-greeting@111111111111".to_owned(),
            }],
            is_kept,
            words: format!("The words of {unit}."),
            change: "Greet by the first name.".to_owned(),
        };
        let planned = Planned {
            amended: vec![amended("greet", false), amended("greet-again", true)],
            left: vec![Left {
                repository: ROLLWAY.to_owned(),
                unit: "greet-aloud".to_owned(),
                rules: vec![NEWER.to_owned()],
                why: "it is not at work any more".to_owned(),
            }],
            ..Planned::default()
        };
        let text = plain(&[planned.page().unwrap()]);
        for says in [
            format!("Told to work that has begun: greet, for {NEWER} its words now: The words of greet. to change: Greet by the first name."),
            format!("greet again, for {NEWER} its work stays as it is: The words of greet-again."),
            format!("Left for another run: greet aloud: it is not at work any more, so {NEWER} waits again"),
        ] {
            assert!(flat(&text).contains(&flat(&says)), "{says}: {text}");
        }

        let kept = json!(planned);
        assert_eq!(kept["amended"][0]["claims"][0]["claim"], NEWER);
        assert_eq!(serde_json::from_value::<Planned>(kept).unwrap(), planned);
        let older = json!({"new": null, "held": []});
        let older: Planned = serde_json::from_value(older).unwrap();
        assert_eq!(older, Planned::default());
        let kept = json!(older);
        assert_eq!((kept.get("amended"), kept.get("left")), (None, None));
    }
}
