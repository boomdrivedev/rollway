//! Why a planning run's plan is as it is, `planned.json`, and its words:
//! each rule that needs no work, under each bolt's goal where each new unit
//! goes and what becomes of the bolt, then what a member decides, and what is
//! missing for work that has begun. The run says them, and so does the
//! sheet that an ask prints, which gives what a piece lacks above the piece
//! (a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none).

use rollway_brief::Brief;
use serde::{Deserialize, Serialize};

use super::change::{Becomes, PlanFile};
use super::find::Held;
use super::open::OpenPlan;
use super::walk::record_name;
use crate::sheet::{title, title_of, under};

/// What `planned.json` holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Planned {
    /// The session's file, or none where no new work was due.
    pub new: Option<PlanFile>,
    /// Each piece that stays on another version of a due rule.
    pub held: Vec<Held>,
    /// The goal of each open bolt of the due repositories.
    #[serde(default)]
    pub goals: Vec<Says>,
    /// The title of each open piece of them.
    #[serde(default)]
    pub titles: Vec<Says>,
    /// What is missing for each piece that has started, which no plan
    /// changes, so its agent is not told. A new proposal keeps it in its
    /// reasons, and one that waited already can't take it.
    #[serde(default)]
    pub untold: Vec<Says>,
    /// Each due rule that needs no work, with the intents that it serves.
    #[serde(default)]
    nothing_to_build: Vec<NothingToBuild>,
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

/// What a bolt or a piece of a repository, by its name, says to a person.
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
    /// What `new` and `held` leave of the plan, over `plans`, the plan of
    /// each due repository of `brief`.
    pub fn of(
        brief: &Brief,
        new: Option<PlanFile>,
        held: Vec<Held>,
        plans: &[OpenPlan],
    ) -> Planned {
        let none = new.iter().flat_map(|new| &new.work.none);
        let none = none.map(|none| {
            let due = brief.repositories.iter();
            let claims = due
                .filter(|due| due.repository == none.repository)
                .flat_map(|due| &due.claims);
            let intents = claims
                .filter(|claim| claim.claim == none.rule)
                .flat_map(|claim| &claim.intents);
            NothingToBuild {
                repository: none.repository.clone(),
                rule: none.rule.clone(),
                intents: intents.map(|intent| intent.intent.clone()).collect(),
                why: none.why.trim().to_owned(),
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
            for open in plan.units.iter().filter(|open| open.covers()) {
                let unit = &open.unit;
                let title = title_of(&unit.words, &unit.name);
                planned.titles.push(says(&unit.name, title));
                if open.is_waiting() {
                    continue;
                }
                let lacks = new.iter().flat_map(|new| &new.work.missing);
                let lacks = lacks.filter(|one| {
                    one.repository == plan.repository && one.pieces.contains(&unit.name)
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

    /// The bolt `name` of `repository` by its goal, as the sheet names it.
    fn bolt(&self, repository: &str, name: &str) -> String {
        let new = self.new.iter().flat_map(|new| &new.plan.new_bolts);
        let mut new = new.filter(|bolt| bolt.repository == repository && bolt.bolt == name);
        let goal = new.next().map(|bolt| bolt.goal.trim());
        goal.or_else(|| said(&self.goals, repository, name))
            .map_or_else(|| title(name), str::to_owned)
    }

    /// The piece `name` of `repository` by its title, as the sheet names it.
    fn piece(&self, repository: &str, name: &str) -> String {
        let new = self.new.iter().flat_map(|new| &new.work.pieces);
        let mut new = new.filter(|piece| piece.repository == repository && piece.piece == name);
        let new = new.next().map(|piece| title_of(&piece.outcome, name));
        new.or_else(|| said(&self.titles, repository, name).map(str::to_owned))
            .unwrap_or_else(|| title(name))
    }

    /// Each bolt that the plan makes or answers for, once, the new ones
    /// first, and then the pieces in no bolt: its heading, and a line for
    /// each reason. The reasons of a bolt's pieces say why it takes them.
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
                    let piece = self.piece(repository, &place.piece);
                    lines.push(format!("{piece}: {}", place.why.trim()));
                }
            }
            if !lines.is_empty() {
                sections.push((self.bolt(repository, name), lines));
            }
        }
        let alone = plan.places.iter().filter(|place| place.bolt.is_none());
        let alone: Vec<String> = alone
            .map(|place| {
                let piece = self.piece(&place.repository, &place.piece);
                format!("{piece}: {}", place.why.trim())
            })
            .collect();
        if !alone.is_empty() {
            sections.push(("In no bolt".to_owned(), alone));
        }
        let made = work.made.iter().map(|made| {
            let piece = self.piece(&made.repository, &made.by);
            let rule = record_name(&made.rule);
            format!("{rule}, by {piece}: {}", made.why.trim())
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
                    let is_piece = file.plan.places.iter().any(|place| {
                        place.repository == beside.repository
                            && place.piece == *name
                            && place.bolt.is_none()
                    });
                    if is_piece {
                        quoted(self.piece(&beside.repository, name))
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
        for held in &self.held {
            let line = format!("{}: {}", record_name(&held.rule), held.why);
            why.push_str(&under("  ", &line, width));
        }
        let mut untold = String::new();
        for one in &self.untold {
            let piece = self.piece(&one.repository, &one.name);
            untold.push_str(&under("  ", &format!("{piece}: {}", one.says), width));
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
