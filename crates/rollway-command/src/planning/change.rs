//! What a planning run's second session changes in the plan, `plan.json`,
//! and its check: new bolts and pieces, pieces that wait changed, moved or
//! dropped, rules named on open pieces, and an answer for each open bolt
//! that a due rule touches. Code refuses an order that Rollway can't keep,
//! and gives the work that the run's acts are composed from
//! (a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model;
//! a-changed-claim-reaches-work-in-flight-as-an-amendment).

use std::collections::{BTreeMap, BTreeSet};

use rollway_brief::Brief;
use rollway_rules::{Change, Standing};
use serde::{Deserialize, Deserializer, Serialize};

use super::answers::{Checked, NewBolt, NewUnit, Placement, Reshaped, Touched, Wait, Work};
use super::find::{same_rule, Found};
use super::given::unit_name;
use super::open::{BoltStands, MembersChange, OpenPlan, OpenUnit, UnitStands};
use super::paths::shares;
use super::pieces::{
    is_name, missing_refused, reason_refused, words_refused, MadeBy, Missing, NoWork, WorkFile,
};

/// What `plan.json` holds, and `planned.json` once it is written.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct PlanFile {
    pub new_bolts: Vec<MadeBolt>,
    pub pieces: Vec<NewPiece>,
    pub changes: Vec<ChangedPiece>,
    pub made: Vec<MadeBy>,
    pub none: Vec<NoWork>,
    pub bolts: Vec<BoltAnswer>,
    pub stops: Vec<Stop>,
    pub beside: Vec<Beside>,
    pub missing: Vec<Missing>,
}

/// A new bolt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MadeBolt {
    pub repository: String,
    pub bolt: String,
    pub goal: String,
    pub why: String,
}

/// A new piece, in a bolt by its name or in none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewPiece {
    pub repository: String,
    pub piece: String,
    #[serde(deserialize_with = "present")]
    pub bolt: Option<String>,
    pub outcome: String,
    pub kind: String,
    pub points: u32,
    pub rules: Vec<String>,
    #[serde(default)]
    pub waits: Vec<String>,
    pub paths: Vec<String>,
    pub why: String,
}

/// What becomes of a piece that waits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangedPiece {
    pub repository: String,
    pub piece: String,
    /// Whether it is dropped, and nothing else of it changes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drop: bool,
    /// The bolt that it moves to, or none where it stays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bolt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    pub why: String,
}

/// What becomes of an open bolt that a due rule or the plan touches.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoltAnswer {
    pub repository: String,
    pub bolt: String,
    pub answer: Becomes,
    /// The paths that its open pieces will change, as far as can be told.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    pub why: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Becomes {
    Keep,
    Amend,
    Split,
    Cancel,
}

/// A piece that runs and that the person may want to stop.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stop {
    pub repository: String,
    pub piece: String,
    pub why: String,
}

/// Why two bolts that touch the same paths do each other no harm.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beside {
    pub repository: String,
    pub bolts: Vec<String>,
    pub paths: Vec<String>,
    pub why: String,
}

/// Reads a field that may be null but must be there.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(deserializer)
}

/// What the plan's file is checked against.
pub struct Against<'a> {
    pub brief: &'a Brief,
    pub standing: &'a Standing,
    pub found: &'a Found,
    pub plans: &'a [OpenPlan],
    /// The work's file, where a session cut the work.
    pub work: Option<&'a WorkFile>,
    pub members: &'a [MembersChange],
}

/// Reads `text`, the plan's file, and checks it: what it asks for in each
/// due repository, with the file as `planned.json` holds it, or each
/// refusal.
pub fn checked(text: &str, against: &Against<'_>) -> Result<(Checked, PlanFile), Vec<String>> {
    let mut file: PlanFile = serde_json::from_str(text)
        .map_err(|error| vec![format!("the file does not read: {error}")])?;
    let mut refused = Vec::new();
    let is_due = |repository: &str| {
        against
            .plans
            .iter()
            .any(|plan| plan.repository == repository)
    };
    let of = [
        file.new_bolts
            .iter()
            .map(|one| &one.repository)
            .collect::<Vec<_>>(),
        file.pieces.iter().map(|one| &one.repository).collect(),
        file.changes.iter().map(|one| &one.repository).collect(),
        file.made.iter().map(|one| &one.repository).collect(),
        file.none.iter().map(|one| &one.repository).collect(),
        file.bolts.iter().map(|one| &one.repository).collect(),
        file.stops.iter().map(|one| &one.repository).collect(),
        file.beside.iter().map(|one| &one.repository).collect(),
    ];
    let of: BTreeSet<&String> = of.into_iter().flatten().collect();
    for repository in of {
        if !is_due(repository) {
            refused.push(format!("nothing is due in {repository}, which the file names"));
        }
    }
    let mut checked = Checked::default();
    for plan in against.plans {
        let mut one = One {
            against,
            file: &file,
            plan,
            refused: Vec::new(),
        };
        checked.work.push(one.work());
        refused.append(&mut one.refused);
    }
    refused.extend(missing_refused(&file.missing, against.found));
    if !refused.is_empty() {
        return Err(refused);
    }
    // What the first session found missing stands too.
    let cut = against.work.map_or(&[][..], |work| &work.missing);
    for missing in cut {
        if !file.missing.iter().any(|held| held.rule == missing.rule) {
            file.missing.push(missing.clone());
        }
    }
    Ok((checked, file))
}

/// The check of one repository's part of the file.
struct One<'a> {
    against: &'a Against<'a>,
    file: &'a PlanFile,
    plan: &'a OpenPlan,
    refused: Vec<String>,
}

/// A piece as the plan would leave it.
struct After {
    /// Its bolt by name, or none.
    bolt: Option<String>,
    waits: Vec<String>,
    claims: Vec<String>,
}

impl<'a> One<'a> {
    fn say(&mut self, words: impl Into<String>) {
        self.refused.push(words.into());
    }

    fn is_mine(&self, repository: &str) -> bool {
        repository == self.plan.repository
    }

    /// The file's pieces of this repository, and so for each other list.
    fn pieces(&self) -> Vec<&'a NewPiece> {
        let all = self.file.pieces.iter();
        all.filter(|one| self.is_mine(&one.repository)).collect()
    }

    fn changes(&self) -> Vec<&'a ChangedPiece> {
        let all = self.file.changes.iter();
        all.filter(|one| self.is_mine(&one.repository)).collect()
    }

    fn made(&self) -> Vec<&'a MadeBy> {
        let all = self.file.made.iter();
        all.filter(|one| self.is_mine(&one.repository)).collect()
    }

    fn answers(&self) -> Vec<&'a BoltAnswer> {
        let all = self.file.bolts.iter();
        all.filter(|one| self.is_mine(&one.repository)).collect()
    }

    fn new_bolts(&self) -> Vec<&'a MadeBolt> {
        let all = self.file.new_bolts.iter();
        all.filter(|one| self.is_mine(&one.repository)).collect()
    }

    fn due_rule(&self, rule: &str) -> bool {
        let mut due = self.against.found.due.iter();
        due.any(|due| self.is_mine(&due.repository) && due.rule == rule)
    }

    /// The work that the file asks for here, each refusal said.
    fn work(&mut self) -> Work {
        let bolts = self.bolts();
        for piece in self.pieces() {
            self.piece(piece);
        }
        let touched = self.touched();
        let after = self.after(&touched);
        self.rules(&after);
        self.waits(&after);
        self.needs();
        self.on_started(&after);
        self.answered(&touched);
        self.stops();
        self.members(&touched);
        self.side_by_side(&after);

        let mut work = Work {
            repository: self.plan.repository.clone(),
            bolts,
            ..Work::default()
        };
        for piece in self.pieces() {
            let placement = self.placement(piece.bolt.as_deref());
            work.units.push(NewUnit {
                name: piece.piece.clone(),
                placement,
                kind: piece.kind.clone(),
                words: piece.outcome.trim().to_owned(),
                points: piece.points,
                waits: self.resolved(&piece.waits),
                claims: piece.rules.clone(),
                questions: Vec::new(),
            });
        }
        for (name, change) in &touched {
            let Some(held) = self.plan.unit_named(name) else {
                continue;
            };
            let unit = &held.unit;
            if change.iter().any(|change| change.drop) {
                work.cancelled.push(Touched {
                    unit: unit.id.clone(),
                    claims: unit.claims.clone(),
                    question: 0,
                });
                continue;
            }
            let Some(left) = after.get(name) else {
                continue;
            };
            let outcome = change.iter().find_map(|change| change.outcome.as_ref());
            let points = change.iter().find_map(|change| change.points);
            work.reshaped.push(Reshaped {
                unit: unit.id.clone(),
                placement: self.placement(left.bolt.as_deref()),
                words: outcome.map_or_else(|| unit.words.clone(), |one| one.trim().to_owned()),
                points: points.unwrap_or(unit.points),
                claims: left.claims.clone(),
                waits: self.resolved(&left.waits),
            });
        }
        work
    }

    fn placement(&self, bolt: Option<&str>) -> Placement {
        match bolt {
            None => Placement::NoBolt,
            Some(name) => match self.plan.bolt_named(name) {
                Some(open) => Placement::Open(open.id.clone()),
                None => Placement::New(name.to_owned()),
            },
        }
    }

    /// `waits`, each a new piece or one of the plan, by name.
    fn resolved(&self, waits: &[String]) -> Vec<Wait> {
        let mut resolved = Vec::new();
        for wait in waits {
            let one = if self.pieces().iter().any(|piece| piece.piece == *wait) {
                Wait::New(wait.clone())
            } else if let Some(held) = self.plan.unit_named(wait) {
                Wait::Plan(held.unit.id.clone())
            } else if self.against.standing.plan.unit(wait).is_some() {
                // A merged piece of a closed bolt, which the plan names by
                // its id alone.
                Wait::Plan(wait.clone())
            } else {
                continue;
            };
            if !resolved.contains(&one) {
                resolved.push(one);
            }
        }
        resolved
    }

    fn bolts(&mut self) -> Vec<NewBolt> {
        let mut made: Vec<NewBolt> = Vec::new();
        for bolt in self.new_bolts() {
            let name = &bolt.bolt;
            if !is_name(name) {
                self.say(format!("the new bolt {name:?} is not named in kebab case"));
            }
            if self.plan.bolt_named(name).is_some() || made.iter().any(|one| one.name == *name) {
                self.say(format!("a bolt {name} is there already"));
            }
            if bolt.goal.trim().is_empty() {
                self.say(format!("the new bolt {name} has no goal"));
            }
            let reason = reason_refused(&format!("the new bolt {name}"), &bolt.why);
            self.refused.extend(reason);
            let goes_in = |bolt: Option<&String>| bolt == Some(name);
            let is_used = self
                .pieces()
                .iter()
                .any(|piece| goes_in(piece.bolt.as_ref()))
                || self
                    .changes()
                    .iter()
                    .any(|change| goes_in(change.bolt.as_ref()));
            if !is_used {
                self.say(format!("the new bolt {name} holds no piece"));
            }
            made.push(NewBolt {
                name: name.clone(),
                goal: bolt.goal.trim().to_owned(),
                questions: Vec::new(),
            });
        }
        made
    }

    /// The check of a bolt that a piece goes into, `what` naming the piece.
    fn goes_into(&mut self, what: &str, bolt: &str) {
        let is_new = self.new_bolts().iter().any(|one| one.bolt == bolt);
        match self.plan.bolt_named(bolt) {
            None if !is_new => self.say(format!(
                "{what} goes into the bolt {bolt}, which is no open bolt of {} and no new bolt of the file",
                self.plan.repository
            )),
            Some(open) if open.stands == BoltStands::MergeAskedFor => self.say(format!(
                "{what} goes into the bolt {bolt}, whose merge is asked for, so it takes no new piece"
            )),
            _ => {}
        }
    }

    fn piece(&mut self, piece: &NewPiece) {
        let name = &piece.piece;
        let what = format!("the piece {name}");
        if !is_name(name) {
            self.say(format!("{what} is not named in kebab case"));
        }
        let same = |one: &&&NewPiece| one.piece == *name;
        if self.pieces().iter().filter(same).count() > 1 {
            self.say(format!("two new pieces are named {name}"));
        }
        let held = self.plan.unit_named(name).is_some_and(OpenUnit::covers);
        let dropped = |one: &&ChangedPiece| one.piece == *name && one.drop;
        if held && !self.changes().iter().any(dropped) {
            self.say(format!(
                "the plan has a piece {name} already: change it in `changes`, or name the new one another"
            ));
        }
        self.refused.extend(words_refused(name, &piece.outcome));
        let reason = reason_refused(&what, &piece.why);
        self.refused.extend(reason);
        if !self.against.brief.kinds.contains(&piece.kind) {
            self.say(format!(
                "{what} has the kind {:?}: the kinds are {}",
                piece.kind,
                self.against.brief.kinds.join(", ")
            ));
        }
        if !rollway_rules::plan::on_scale(piece.points) {
            self.say(format!(
                "{what} has {} points: a piece has 1, 2, 3, 5, 8, 13, 21, 34, 55 or 89",
                piece.points
            ));
        }
        if piece.rules.is_empty() {
            self.say(format!("{what} names no rule"));
        }
        for rule in &piece.rules {
            if !self.due_rule(rule) {
                self.say(format!(
                    "{what} names {rule}, which is not due in {} by that version",
                    self.plan.repository
                ));
            }
        }
        if let Some(bolt) = &piece.bolt {
            self.goes_into(&what, bolt);
        }
    }

    /// Each piece of the plan that changes, by name, with its changes: none
    /// where a rule is only named on it.
    fn touched(&mut self) -> BTreeMap<String, Vec<&'a ChangedPiece>> {
        let mut touched: BTreeMap<String, Vec<&'a ChangedPiece>> = BTreeMap::new();
        for change in self.changes() {
            let name = &change.piece;
            let what = format!("the change of {name}");
            let reason = reason_refused(&what, &change.why);
            self.refused.extend(reason);
            match self.plan.unit_named(name) {
                None => {
                    self.say(format!("{what} names no piece of the plan"));
                    continue;
                }
                Some(held) if held.stands == UnitStands::SentBack => {
                    self.say(format!(
                        "{name} was sent back: place its rules again as new pieces, and it goes"
                    ));
                    continue;
                }
                Some(held) if !held.is_waiting() => {
                    self.say(format!(
                        "{name} has {}, and no message reaches it: keep it, add a piece to its bolt that waits for it, or put its stop to the person in `stops`",
                        held.stands.words()
                    ));
                    continue;
                }
                Some(_) => {}
            }
            let own = [
                change.bolt.is_some(),
                change.outcome.is_some(),
                change.points.is_some(),
                change.rules.is_some(),
                change.waits.is_some(),
            ];
            let changes = own.contains(&true);
            if change.drop && changes {
                self.say(format!("{what} drops it and changes it too"));
            }
            if !change.drop && !changes {
                self.say(format!("{what} changes nothing"));
            }
            if touched.contains_key(name) {
                self.say(format!("the file changes {name} twice"));
            }
            if let Some(outcome) = &change.outcome {
                self.refused.extend(words_refused(name, outcome));
            }
            if let Some(points) = change.points {
                if !rollway_rules::plan::on_scale(points) {
                    self.say(format!("{what} gives {points} points, which is off the scale"));
                }
            }
            if let Some(bolt) = &change.bolt {
                self.goes_into(&what, bolt);
            }
            touched.entry(name.clone()).or_default().push(change);
        }
        for made in self.made() {
            let by = self.plan.unit_named(&made.by);
            match by {
                Some(held) if held.is_waiting() => {
                    touched.entry(made.by.clone()).or_default();
                }
                Some(held) if held.stands == UnitStands::Started => {}
                _ => self.say(format!(
                    "{} is made by {}, which is no open piece of {}",
                    made.rule, made.by, self.plan.repository
                )),
            }
            if !self.due_rule(&made.rule) {
                self.say(format!("`made` names {}, which is not due", made.rule));
            }
            let reason = reason_refused(&made.rule, &made.why);
            self.refused.extend(reason);
        }
        touched
    }

    /// Each piece that covers a rule once the file is written, by name.
    fn after(
        &mut self,
        touched: &BTreeMap<String, Vec<&'a ChangedPiece>>,
    ) -> BTreeMap<String, After> {
        let mut after = BTreeMap::new();
        for held in self.plan.units.iter().filter(|held| held.covers()) {
            let unit = &held.unit;
            let bolt = unit.bolt.as_ref().map(|bolt| self.plan.bolt_name(bolt));
            let mut left = After {
                bolt,
                waits: unit.waits.iter().map(|id| self.plan.unit_name(id)).collect(),
                claims: unit.claims.clone(),
            };
            let changes = touched.get(&unit.name).map_or(&[][..], Vec::as_slice);
            if changes.iter().any(|change| change.drop) {
                continue;
            }
            for change in changes {
                if let Some(bolt) = &change.bolt {
                    left.bolt = Some(bolt.clone());
                }
                if let Some(waits) = &change.waits {
                    left.waits.clone_from(waits);
                }
                match &change.rules {
                    Some(rules) => {
                        for rule in rules {
                            if !self.due_rule(rule) && !unit.claims.contains(rule) {
                                self.say(format!(
                                    "the change of {} names {rule}, which is not due and which the piece does not name",
                                    unit.name
                                ));
                            }
                        }
                        left.claims.clone_from(rules);
                    }
                    // New words are written against the rules as they are.
                    None if change.outcome.is_some() => {
                        for claim in &mut left.claims {
                            let mut due = self.against.found.due.iter();
                            let now = due.find(|due| {
                                self.is_mine(&due.repository) && same_rule(&due.rule, claim)
                            });
                            if let Some(now) = now {
                                claim.clone_from(&now.rule);
                            }
                        }
                    }
                    None => {}
                }
            }
            if held.is_waiting() {
                for made in self.made() {
                    if made.by == unit.name && !left.claims.contains(&made.rule) {
                        left.claims.retain(|claim| !same_rule(claim, &made.rule));
                        left.claims.push(made.rule.clone());
                    }
                }
            }
            after.insert(unit.name.clone(), left);
        }
        for piece in self.pieces() {
            after.insert(
                piece.piece.clone(),
                After {
                    bolt: piece.bolt.clone(),
                    waits: piece.waits.clone(),
                    claims: piece.rules.clone(),
                },
            );
        }
        after
    }

    /// Each due rule stands in a piece or has a reason.
    fn rules(&mut self, after: &BTreeMap<String, After>) {
        for none in &self.file.none {
            if !self.is_mine(&none.repository) {
                continue;
            }
            if !self.due_rule(&none.rule) {
                self.say(format!("`none` names {}, which is not due", none.rule));
            }
            if after.values().any(|left| left.claims.contains(&none.rule)) {
                self.say(format!(
                    "{} needs no work by `none`, and a piece names it",
                    none.rule
                ));
            }
            let reason = reason_refused(&none.rule, &none.why);
            self.refused.extend(reason);
        }
        for due in &self.against.found.due {
            if !self.is_mine(&due.repository) {
                continue;
            }
            let is_named = after.values().any(|left| left.claims.contains(&due.rule));
            let is_made = self.made().iter().any(|made| made.rule == due.rule);
            let has_reason = self
                .file
                .none
                .iter()
                .any(|none| self.is_mine(&none.repository) && none.rule == due.rule);
            // A changed rule is answered by the bolts of its pieces.
            let answers = self.answers();
            let is_answered = !due.on.is_empty()
                && due.on.iter().all(|on| {
                    let bolt = on.bolt.as_ref();
                    bolt.is_some_and(|bolt| answers.iter().any(|one| one.bolt == *bolt))
                });
            if !is_named && !is_made && !has_reason && !is_answered {
                self.say(format!(
                    "{} is due in {}, and the file gives it no piece and no reason",
                    due.rule, due.repository
                ));
            }
        }
    }

    /// Each wait is on a piece beside it, or on one that has merged.
    fn waits(&mut self, after: &BTreeMap<String, After>) {
        for (name, left) in after {
            for wait in &left.waits {
                let is_merged = |held: &OpenUnit| held.stands == UnitStands::Merged;
                let Some(waited) = after.get(wait) else {
                    let held = self.plan.unit_named(wait);
                    let in_plan = self.against.standing.plan.unit(wait).is_some();
                    if !held.is_some_and(is_merged) && !in_plan {
                        self.say(format!(
                            "the piece {name} waits for {wait}, which the plan does not hold once the file is written"
                        ));
                    }
                    continue;
                };
                if waited.bolt.is_none() || waited.bolt != left.bolt {
                    let of = waited.bolt.as_deref().map_or_else(
                        || "stands in no bolt".to_owned(),
                        |bolt| format!("is of the bolt {bolt}"),
                    );
                    self.say(format!(
                        "the piece {name} waits for {wait}, which {of} and has not merged: a piece waits only for one of its own bolt, so put {name} into that bolt"
                    ));
                }
            }
        }
    }

    /// Each need of the work's file is a wait of its piece.
    fn needs(&mut self) {
        let Some(work) = self.against.work else {
            return;
        };
        for cut in &work.pieces {
            if !self.is_mine(&cut.repository) {
                continue;
            }
            let pieces = self.pieces();
            let Some(piece) = pieces.iter().find(|piece| piece.piece == cut.piece) else {
                continue;
            };
            for need in &cut.needs {
                let is_new = pieces.iter().any(|piece| piece.piece == *need);
                let is_open = self.plan.unit_named(need).is_some_and(OpenUnit::covers);
                if (is_new || is_open) && !piece.waits.contains(need) {
                    self.say(format!(
                        "the piece {} needs {need} first, as work.json says, and does not wait for it: put it into the bolt of {need}, waiting for it",
                        piece.piece
                    ));
                }
            }
        }
    }

    /// A new piece that brings a changed rule to a started piece is of its
    /// bolt and waits for it.
    fn on_started(&mut self, after: &BTreeMap<String, After>) {
        for due in &self.against.found.due {
            let [on] = due.on.as_slice() else {
                continue;
            };
            if !self.is_mine(&due.repository) || !on.started {
                continue;
            }
            for piece in self.pieces() {
                if !piece.rules.contains(&due.rule) {
                    continue;
                }
                let left = after.get(&piece.piece);
                let waits = left.is_some_and(|left| left.waits.contains(&on.piece));
                if piece.bolt != on.bolt || !waits {
                    self.say(format!(
                        "the piece {} brings {} to {}, which has started: put it into the same bolt, waiting for {}",
                        piece.piece, due.rule, on.piece, on.piece
                    ));
                }
            }
        }
    }

    /// Each marked bolt, and each open bolt that the file changes, has one
    /// answer that the changes bear out.
    fn answered(&mut self, touched: &BTreeMap<String, Vec<&'a ChangedPiece>>) {
        let mut added: BTreeSet<String> = BTreeSet::new();
        let mut changed: BTreeSet<String> = BTreeSet::new();
        let mut left: BTreeSet<String> = BTreeSet::new();
        let mut named: BTreeSet<String> = BTreeSet::new();
        added.extend(self.pieces().iter().filter_map(|piece| piece.bolt.clone()));
        for (name, changes) in touched {
            let held = self.plan.unit_named(name);
            let bolt = held.and_then(|held| held.unit.bolt.as_ref());
            let Some(bolt) = bolt.map(|bolt| self.plan.bolt_name(bolt)) else {
                added.extend(changes.iter().filter_map(|change| change.bolt.clone()));
                continue;
            };
            if changes.is_empty() {
                named.insert(bolt);
                continue;
            }
            for change in changes {
                if let Some(to) = change.bolt.as_ref().filter(|to| **to != bolt) {
                    added.insert(to.clone());
                    left.insert(bolt.clone());
                }
            }
            changed.insert(bolt);
        }
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for answer in self.answers() {
            let bolt = answer.bolt.as_str();
            let what = format!("the bolt {bolt}");
            let reason = reason_refused(&what, &answer.why);
            self.refused.extend(reason);
            if !seen.insert(bolt) {
                self.say(format!("{what} has two answers"));
            }
            let Some(open) = self.plan.bolt_named(bolt) else {
                self.say(format!(
                    "{what} has an answer, and is no open bolt of {}",
                    self.plan.repository
                ));
                continue;
            };
            let changes = added.contains(bolt) || changed.contains(bolt);
            match answer.answer {
                Becomes::Keep if changes => self.say(format!(
                    "the answer of {what} is keep, and the file changes it: answer amend"
                )),
                Becomes::Amend if !changes && !named.contains(bolt) => self.say(format!(
                    "the answer of {what} is amend, and the file changes nothing of it: answer keep, or change it"
                )),
                Becomes::Split if !left.contains(bolt) => self.say(format!(
                    "the answer of {what} is split, and no piece of it moves to another bolt"
                )),
                Becomes::Cancel => {
                    for held in self.plan.units_of(&open.id) {
                        let name = &held.unit.name;
                        let changes = touched.get(name).map_or(&[][..], Vec::as_slice);
                        let goes = changes.iter().any(|change| {
                            change.drop || change.bolt.as_deref().is_some_and(|to| to != bolt)
                        });
                        let mut stops = self.file.stops.iter();
                        let is_put = stops
                            .any(|stop| self.is_mine(&stop.repository) && stop.piece == *name);
                        if held.is_waiting() && !goes {
                            self.refused.push(format!(
                                "the answer of {what} is cancel, and its piece {name} stays: drop it or move it"
                            ));
                        } else if held.stands == UnitStands::Started && !is_put {
                            self.refused.push(format!(
                                "the answer of {what} is cancel, and its piece {name} has started: put its stop to the person in `stops`"
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        let mut need: BTreeSet<&str> = BTreeSet::new();
        let marked = self.against.found.marked.iter();
        need.extend(
            marked
                .filter(|marked| self.is_mine(&marked.repository))
                .map(|marked| marked.bolt.as_str()),
        );
        need.extend(added.iter().chain(&changed).map(String::as_str));
        for bolt in need {
            if self.plan.bolt_named(bolt).is_some() && !seen.contains(bolt) {
                self.say(format!(
                    "the bolt {bolt} has no answer: say keep, amend, split or cancel in `bolts`, with why"
                ));
            }
        }
    }

    fn stops(&mut self) {
        for stop in &self.file.stops {
            if !self.is_mine(&stop.repository) {
                continue;
            }
            let held = self.plan.unit_named(&stop.piece);
            if !held.is_some_and(|held| held.stands == UnitStands::Started) {
                self.say(format!(
                    "`stops` names {}, which is no piece that has started",
                    stop.piece
                ));
            }
            let reason = reason_refused(&format!("the stop of {}", stop.piece), &stop.why);
            self.refused.extend(reason);
        }
    }

    /// No change undoes one that a member made to the waiting proposal.
    fn members(&mut self, touched: &BTreeMap<String, Vec<&'a ChangedPiece>>) {
        let standing = self.against.standing;
        for made in self.against.members {
            if self.plan.proposal.as_ref() != Some(&made.proposal) {
                continue;
            }
            let name_of = |id: &str| unit_name(standing, self.plan, &made.proposal, id);
            let changes = |name: &str| touched.get(name).map_or(&[][..], Vec::as_slice);
            let undoes = |name: &str, field: fn(&ChangedPiece) -> bool| {
                changes(name).iter().any(|one| one.drop || field(one))
            };
            let undone = match &made.change {
                Change::Move { unit, .. } => {
                    let name = name_of(unit);
                    undoes(&name, |one| one.bolt.is_some()).then(|| format!("moved {name}"))
                }
                Change::Points { unit, .. } => {
                    let name = name_of(unit);
                    let set = undoes(&name, |one| one.points.is_some());
                    set.then(|| format!("set the points of {name}"))
                }
                Change::Waits { unit, waits } => {
                    let name = name_of(unit);
                    let waits: Vec<String> = waits.iter().map(|id| name_of(id)).collect();
                    let loses = changes(&name).iter().any(|one| {
                        let given = one.waits.as_ref();
                        one.drop
                            || given.is_some_and(|given| {
                                waits.iter().any(|wait| !given.contains(wait))
                            })
                    });
                    loses.then(|| format!("set what {name} waits for"))
                }
                Change::RenameUnit { name, .. } => {
                    undoes(name, |_| false).then(|| format!("named {name}"))
                }
                Change::Kind { unit, .. } => {
                    let name = name_of(unit);
                    undoes(&name, |_| false).then(|| format!("set the kind of {name}"))
                }
                Change::Add { unit } => {
                    undoes(&unit.name, |_| false).then(|| format!("added {}", unit.name))
                }
                Change::Drop { unit } => {
                    let name = name_of(unit);
                    let is_back = self.pieces().iter().any(|piece| piece.piece == name);
                    is_back.then(|| format!("dropped {name}"))
                }
                Change::NewBolt { .. } | Change::RenameBolt { .. } => None,
            };
            if let Some(undone) = undone {
                self.say(format!(
                    "a member {undone} in the waiting proposal, and the file undoes it: leave it as the member made it"
                ));
            }
        }
    }

    /// No two open bolts touch one path, but where `beside` says why it
    /// does no harm.
    fn side_by_side(&mut self, after: &BTreeMap<String, After>) {
        let mut touch: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
        let mut take = |bolt: Option<&str>, piece: &str, paths: &'a [String]| {
            let bolt = bolt.map_or_else(|| format!("the piece {piece}"), str::to_owned);
            let held = touch.entry(bolt).or_default();
            held.extend(paths.iter().map(String::as_str));
        };
        for piece in self.pieces() {
            take(piece.bolt.as_deref(), &piece.piece, &piece.paths);
        }
        for change in self.changes() {
            if let Some(left) = after.get(&change.piece) {
                take(left.bolt.as_deref(), &change.piece, &change.paths);
            }
        }
        for answer in self.answers() {
            if answer.answer != Becomes::Cancel {
                take(Some(&answer.bolt), "", &answer.paths);
            }
        }
        for changed in &self.against.found.changed {
            if self.is_mine(&changed.repository) {
                take(Some(&changed.bolt), "", &changed.paths);
            }
        }
        let beside: Vec<&Beside> = self
            .file
            .beside
            .iter()
            .filter(|one| self.is_mine(&one.repository))
            .collect();
        for one in &beside {
            let what = format!("`beside` of {}", one.bolts.join(" and "));
            let reason = reason_refused(&what, &one.why);
            self.refused.extend(reason);
        }
        let bolts: Vec<(&String, &BTreeSet<&str>)> = touch.iter().collect();
        for (at, (one, paths)) in bolts.iter().enumerate() {
            for (other, others) in &bolts[at + 1..] {
                for path in *paths {
                    let Some(shared) = others.iter().find(|other| shares(path, other)) else {
                        continue;
                    };
                    let is_said = beside.iter().any(|said| {
                        let names = |bolt: &str| {
                            let bolt = bolt.strip_prefix("the piece ").unwrap_or(bolt);
                            said.bolts.iter().any(|named| named == bolt)
                        };
                        let covers = |path: &str| said.paths.iter().any(|one| shares(one, path));
                        names(one) && names(other) && covers(path) && covers(shared)
                    });
                    if !is_said {
                        self.refused.push(format!(
                            "{one} and {other} can run side by side, and both touch {shared}: put the work into one bolt, or say in `beside` why it does no harm"
                        ));
                    }
                }
            }
        }
    }
}
