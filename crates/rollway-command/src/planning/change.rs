//! What a planning run's session writes for the new work, `plan.json`, and
//! its check. Its first part is the work: the units, in any number for any
//! number of rules, and each rule that an open unit makes hold or that
//! needs no work, with why. Its second part is the plan: the bolt that each
//! unit goes into, one that waits, one in progress or a new one, and an
//! answer for each open bolt that a new rule touches. Code refuses an order
//! that Rollway can't keep, and gives the work that the run's acts are
//! composed from
//! (a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets;
//! a-claim-becomes-any-number-of-units-and-a-unit-makes-any-number-of-claims-hold;
//! a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none).

use std::collections::{BTreeMap, BTreeSet};

use rollway_brief::Brief;
use rollway_rules::secret::first_in_json;
use rollway_rules::{missing, with_missing, Change, Standing, MISSING};
use serde::{Deserialize, Deserializer, Serialize};

use super::answered::Answered;
use super::answers::{Begun, Checked, Named, NewBolt, NewUnit, Placement, Wait, Work};
use super::find::{Found, Is};
use super::given::unit_name;
use super::kinds::why_left_out;
use super::open::{BoltStands, MembersChange, OpenPlan, UnitStands};
use super::paths::shares;
use crate::sheet::{opened, title_of, words_over, BOLT_WORDS, MISSING_FOR};

/// The most characters that a unit's words have, beside what they say is
/// missing.
pub const LONGEST: usize = 400;

/// How many characters `words` have beside what they say is missing, where
/// they are over `longest`.
pub fn over(words: &str, longest: usize) -> Option<usize> {
    let count = missing(words).1.trim().chars().count();
    (count > longest).then_some(count)
}

/// What `plan.json` holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanFile {
    pub work: NewWork,
    pub plan: Placed,
}

/// The new work: what makes each new rule hold.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct NewWork {
    pub units: Vec<Unit>,
    pub made: Vec<MadeBy>,
    pub none: Vec<NoWork>,
    pub missing: Vec<Missing>,
    /// Each question that a person answered, with what became of the answer.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub answered: Vec<Answered>,
}

/// Where the new work goes in the plan.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Placed {
    pub new_bolts: Vec<MadeBolt>,
    pub places: Vec<Place>,
    pub bolts: Vec<BoltAnswer>,
    pub beside: Vec<Beside>,
    /// Each unit that the note of a part sent back asks to move and whose
    /// work has begun, so that it stays.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub begun: Vec<Stays>,
}

/// A unit of the plan whose work has begun, by its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stays {
    pub repository: String,
    pub unit: String,
}

/// A new unit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unit {
    pub repository: String,
    pub unit: String,
    pub outcome: String,
    pub kind: String,
    pub points: u32,
    /// Each new rule that it helps to hold.
    pub rules: Vec<String>,
    /// The paths that it will change, as far as can be told.
    pub paths: Vec<String>,
    /// Each unit that it needs first, of this file or of the plan.
    #[serde(default)]
    pub waits: Vec<String>,
}

/// A new rule that an open unit makes hold already.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MadeBy {
    pub repository: String,
    pub rule: String,
    /// The unit of the plan.
    pub by: String,
    pub why: String,
}

/// A new rule that needs no work.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoWork {
    pub repository: String,
    pub rule: String,
    pub why: String,
}

/// What the builder of a unit, or of several, needs to know and nobody has
/// said yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Missing {
    pub repository: String,
    /// Each unit that needs it, of this file or of the plan.
    pub units: Vec<String>,
    /// The due rule that leaves it open, or none where no rule asks for it.
    #[serde(default)]
    pub rule: Option<String>,
    /// One sentence.
    pub missing: String,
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

/// The bolt that a new unit goes into, by its name, or none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub repository: String,
    pub unit: String,
    #[serde(deserialize_with = "present")]
    pub bolt: Option<String>,
    pub why: String,
}

/// What becomes of an open bolt that a new rule or a new unit touches.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoltAnswer {
    pub repository: String,
    pub bolt: String,
    pub answer: Becomes,
    /// The paths that its open units will change, as far as can be told.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    /// None is needed where it takes work: the reasons of that work say it.
    #[serde(default)]
    pub why: String,
}

/// An answer for an open bolt. A split and a cancel change nothing: they
/// are put to a member, with why.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Becomes {
    Keep,
    /// A new unit goes into it, or a new rule is named on a unit of it.
    Amend,
    Split,
    Cancel,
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

/// What code refuses of the session's file, which `refused.json` holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusals {
    /// The file that was refused.
    pub file: String,
    pub refusals: Vec<String>,
}

/// What the file is checked against.
pub struct Against<'a> {
    pub brief: &'a Brief,
    pub standing: &'a Standing,
    pub found: &'a Found,
    pub plans: &'a [OpenPlan],
    pub members: &'a [MembersChange],
}

/// Reads `text`, the session's file, and checks it: the new work of each due
/// repository, with the file, or each refusal.
pub fn checked(text: &str, against: &Against<'_>) -> Result<(Checked, PlanFile), Vec<String>> {
    // First, since the words for a file that does not read can repeat a value,
    // and the run commits them.
    if let Some(found) = first_in_json(text) {
        return Err(vec![found.words()]);
    }
    let file: PlanFile = serde_json::from_str(text)
        .map_err(|error| vec![format!("the file does not read: {error}")])?;
    let mut refused = Vec::new();
    let PlanFile { work, plan } = &file;
    let named = [
        work.units
            .iter()
            .map(|one| &one.repository)
            .collect::<Vec<_>>(),
        work.made.iter().map(|one| &one.repository).collect(),
        work.none.iter().map(|one| &one.repository).collect(),
        work.missing.iter().map(|one| &one.repository).collect(),
        plan.new_bolts.iter().map(|one| &one.repository).collect(),
        plan.places.iter().map(|one| &one.repository).collect(),
        plan.bolts.iter().map(|one| &one.repository).collect(),
        plan.beside.iter().map(|one| &one.repository).collect(),
        plan.begun.iter().map(|one| &one.repository).collect(),
    ];
    for repository in named.into_iter().flatten().collect::<BTreeSet<_>>() {
        if !against
            .plans
            .iter()
            .any(|plan| plan.repository == *repository)
        {
            refused.push(format!(
                "nothing is due in {repository}, which the file names"
            ));
        }
    }
    let mut checked = Checked::default();
    for plan in against.plans {
        let mut one = One::of(against, &file, plan);
        checked.work.push(one.work());
        refused.append(&mut one.refused);
    }
    if refused.is_empty() {
        Ok((checked, file))
    } else {
        Err(refused)
    }
}

/// Whether `name` is in kebab case.
pub(super) fn is_name(name: &str) -> bool {
    let is_word = |word: &str| {
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
        !word.is_empty() && word.chars().all(plain)
    };
    name.split('-').all(is_word)
}

/// The words of `text` alone, in lower case, with one space around each.
fn bare(text: &str) -> String {
    let words = text.split(|c: char| !c.is_alphanumeric());
    let words = words.filter(|word| !word.is_empty());
    let words: Vec<String> = words.map(str::to_lowercase).collect();
    format!(" {} ", words.join(" "))
}

/// The part of the file that is of one repository, and its check.
struct One<'a> {
    against: &'a Against<'a>,
    plan: &'a OpenPlan,
    units: Vec<&'a Unit>,
    made: Vec<&'a MadeBy>,
    none: Vec<&'a NoWork>,
    missing: Vec<&'a Missing>,
    new_bolts: Vec<&'a MadeBolt>,
    /// The bolt of each new unit, by the unit's name.
    places: BTreeMap<&'a str, Option<&'a str>>,
    given_places: Vec<&'a Place>,
    bolts: Vec<&'a BoltAnswer>,
    beside: Vec<&'a Beside>,
    begun: Vec<&'a Stays>,
    refused: Vec<String>,
}

impl<'a> One<'a> {
    fn of(against: &'a Against<'a>, file: &'a PlanFile, plan: &'a OpenPlan) -> One<'a> {
        fn mine<'a, T>(all: &'a [T], of: fn(&T) -> &String, repository: &str) -> Vec<&'a T> {
            all.iter().filter(|one| of(one) == repository).collect()
        }
        let name = plan.repository.as_str();
        let PlanFile { work, plan: placed } = file;
        let given_places = mine(&placed.places, |one| &one.repository, name);
        One {
            against,
            plan,
            units: mine(&work.units, |one| &one.repository, name),
            made: mine(&work.made, |one| &one.repository, name),
            none: mine(&work.none, |one| &one.repository, name),
            missing: mine(&work.missing, |one| &one.repository, name),
            new_bolts: mine(&placed.new_bolts, |one| &one.repository, name),
            places: given_places
                .iter()
                .map(|place| (place.unit.as_str(), place.bolt.as_deref()))
                .collect(),
            given_places,
            bolts: mine(&placed.bolts, |one| &one.repository, name),
            beside: mine(&placed.beside, |one| &one.repository, name),
            begun: mine(&placed.begun, |one| &one.repository, name),
            refused: Vec::new(),
        }
    }

    fn say(&mut self, words: impl Into<String>) {
        self.refused.push(words.into());
    }

    /// Refuses a reason that is none, or that is more than one line; `of`
    /// names what it is the reason of.
    fn reason(&mut self, of: &str, reason: &str) {
        if reason.trim().is_empty() {
            self.say(format!("{of} has no reason: give one line in `why`"));
        } else if reason.trim().contains('\n') {
            self.say(format!("the reason of {of} is more than one line"));
        }
    }

    /// The new work here, each refusal said.
    fn work(&mut self) -> Work {
        self.new_bolts();
        self.units();
        self.places();
        self.waits();
        self.rules();
        self.missing();
        self.answers();
        self.side_by_side();
        self.begun();

        let new_bolts = self.new_bolts.iter().map(|bolt| NewBolt {
            name: bolt.bolt.clone(),
            goal: bolt.goal.trim().to_owned(),
            questions: Vec::new(),
        });
        let units = self.units.iter().map(|unit| NewUnit {
            name: unit.unit.clone(),
            placement: self.placement(&unit.unit),
            kind: unit.kind.clone(),
            words: with_missing(&self.lacks(&unit.unit), unit.outcome.trim()),
            points: unit.points,
            waits: self.resolved(&unit.waits),
            claims: unit.rules.clone(),
            questions: Vec::new(),
        });
        // Nothing changes a unit that has started: the run says that it makes
        // the rule hold, and the proposal's reasons what it lacks.
        let mut named: Vec<Named> = Vec::new();
        for held in self.plan.units.iter().filter(|held| held.is_waiting()) {
            let name = &held.unit.name;
            let made = self.made.iter().filter(|made| made.by == *name);
            let one = Named {
                unit: held.unit.id.clone(),
                claims: made.map(|made| made.rule.clone()).collect(),
                missing: self.lacks(name),
            };
            if !one.claims.is_empty() || !one.missing.is_empty() {
                named.push(one);
            }
        }
        Work {
            repository: self.plan.repository.clone(),
            bolts: new_bolts.collect(),
            units: units.collect(),
            named,
            none: self.none.iter().map(|none| none.rule.clone()).collect(),
            lacks: self.begun_lacks(),
            begun: self.asked_to_move(),
            ..Work::default()
        }
    }

    /// What the file says that the unit `unit` lacks.
    fn lacks(&self, unit: &str) -> Vec<String> {
        let of_unit = |one: &&&Missing| one.units.iter().any(|named| named == unit);
        let of_unit = self.missing.iter().filter(of_unit);
        of_unit.map(|one| one.missing.trim().to_owned()).collect()
    }

    /// What each unit that has started lacks, in words.
    fn begun_lacks(&self) -> Vec<String> {
        let units = self.plan.units.iter();
        let begun = units.filter(|held| held.covers() && !held.is_waiting());
        let said = begun.flat_map(|held| {
            let title = title_of(&held.unit.words, &held.unit.name);
            let lacks = self.lacks(&held.unit.name).into_iter();
            lacks.map(move |lacks| format!("{MISSING_FOR}{title}, which has begun: {lacks}"))
        });
        said.collect()
    }

    /// Each begun unit that a note asks to move, with who sent a part back.
    fn asked_to_move(&self) -> Vec<Begun> {
        let by = self
            .plan
            .back
            .iter()
            .filter_map(|part| part.whole.by.clone());
        let by: Vec<String> = by.collect();
        let begun = self.begun.iter().map(|one| Begun {
            unit: one.unit.clone(),
            by: by.clone(),
        });
        begun.collect()
    }

    /// Each unit of `begun` has started, and a part was sent back.
    fn begun(&mut self) {
        for one in self.begun.clone() {
            let held = self.plan.unit_named(&one.unit);
            if !held.is_some_and(|held| held.stands == UnitStands::Started) {
                self.say(format!(
                    "`begun` names {}, which is no unit of {} whose work has begun",
                    one.unit, self.plan.repository
                ));
            } else if self.plan.back.is_empty() {
                self.say(format!(
                    "`begun` names {}, and no part was sent back that asks for it",
                    one.unit
                ));
            }
        }
    }

    fn placement(&self, unit: &str) -> Placement {
        match self.places.get(unit).copied().flatten() {
            None => Placement::NoBolt,
            Some(name) => match self.plan.bolt_named(name) {
                Some(open) => Placement::Open(open.id.clone()),
                None => Placement::New(name.to_owned()),
            },
        }
    }

    /// `waits`, each a new unit or one of the plan, by name.
    fn resolved(&self, waits: &[String]) -> Vec<Wait> {
        let mut resolved = Vec::new();
        for wait in waits {
            let one = if self.units.iter().any(|unit| unit.unit == *wait) {
                Wait::New(wait.clone())
            } else if let Some(held) = self.plan.unit_named(wait) {
                Wait::Plan(held.unit.id.clone())
            } else {
                continue;
            };
            if !resolved.contains(&one) {
                resolved.push(one);
            }
        }
        resolved
    }

    fn new_bolts(&mut self) {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for bolt in self.new_bolts.clone() {
            let name = bolt.bolt.as_str();
            if !is_name(name) {
                self.say(format!("the new bolt {name:?} is not named in kebab case"));
            }
            if let Some(count) = words_over(name) {
                self.say(format!(
                    "the name of the new bolt {name} has {count} words: it is at most {BOLT_WORDS}, and its goal says the rest"
                ));
            }
            if self.plan.bolt_named(name).is_some() || !seen.insert(name) {
                self.say(format!("a bolt {name} is there already"));
            }
            if bolt.goal.trim().is_empty() {
                self.say(format!("the new bolt {name} has no goal"));
            }
            self.reason(&format!("the new bolt {name}"), &bolt.why);
            if !self.places.values().any(|into| *into == Some(name)) {
                self.say(format!("the new bolt {name} holds no unit"));
            }
        }
    }

    fn units(&mut self) {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for unit in self.units.clone() {
            let name = unit.unit.as_str();
            let what = format!("the unit {name}");
            if !is_name(name) {
                self.say(format!("the unit {name:?} is not named in kebab case"));
            }
            if !seen.insert(name) {
                self.say(format!("two new units are named {name}"));
            }
            if self.plan.unit_named(name).is_some_and(|held| held.covers()) {
                self.say(format!(
                    "the plan has a unit {name} already: say in `made` that it makes the rule hold, or name the new one another"
                ));
            }
            if unit.outcome.trim().is_empty() {
                self.say(format!("{what} has no outcome"));
            } else if self.is_only_its_rules(unit) {
                self.say(format!(
                    "the outcome of {name} is only its rules said again: say what is so in this repository once the unit is done"
                ));
            }
            if !missing(unit.outcome.trim()).0.is_empty() {
                self.say(format!(
                    "the outcome of {name} opens with `{}`: say what is missing in `missing`",
                    MISSING.trim()
                ));
            }
            if let Some(count) = over(&unit.outcome, LONGEST) {
                self.say(format!(
                    "the outcome of {name} has {count} characters: a unit's words are at most {LONGEST}, so say only what is so once it is done"
                ));
            }
            let runs = self.against.found.runs(&self.plan.repository);
            let kinds = runs.map_or(&self.against.brief.kinds, |runs| &runs.kinds);
            if !kinds.contains(&unit.kind) {
                let left_out = runs.map_or(&[][..], |runs| &runs.left_out);
                let why = why_left_out(left_out, &unit.kind);
                let why = why.map_or_else(String::new, |why| format!("{why}; "));
                self.say(format!(
                    "{what} has the kind {:?}: {why}the kinds are {}",
                    unit.kind,
                    kinds.join(", ")
                ));
            }
            if !rollway_rules::plan::on_scale(unit.points) {
                self.say(format!(
                    "{what} has {} points: a unit has 1, 2, 3, 5, 8, 13, 21, 34, 55 or 89",
                    unit.points
                ));
            }
            if unit.rules.is_empty() {
                self.say(format!("{what} names no rule"));
            }
            for rule in &unit.rules {
                self.is_new(&what, rule);
            }
            if self.is_dropped_by_a_member(name) {
                self.say(format!(
                    "a member dropped {name} from the waiting proposal, and the file brings it back: leave it as the member made it"
                ));
            }
        }
    }

    /// Whether the outcome of `unit` holds nothing but the statements of
    /// its rules, under its title where it opens with one.
    fn is_only_its_rules(&self, unit: &Unit) -> bool {
        let mut left = bare(opened(unit.outcome.trim()).1);
        let mut due = self.against.brief.repositories.iter();
        let due = due.find(|due| due.repository == self.plan.repository);
        for claim in due.into_iter().flat_map(|due| &due.claims) {
            if unit.rules.contains(&claim.claim) {
                left = left.replace(&bare(&claim.statement), " ");
            }
        }
        left.trim().is_empty()
    }

    fn is_dropped_by_a_member(&self, name: &str) -> bool {
        let mut members = self.against.members.iter();
        members.any(|made| {
            let is_here = self.plan.proposal.as_ref() == Some(&made.proposal);
            let standing = self.against.standing;
            let named = |id: &str| unit_name(standing, self.plan, &made.proposal, id);
            is_here && matches!(&made.change, Change::Drop { unit } if named(unit) == name)
        })
    }

    /// Refuses `rule` where it is not new here, `what` naming who names it.
    fn is_new(&mut self, what: &str, rule: &str) {
        let mut due = self.against.found.due.iter();
        let due = due.find(|due| due.repository == self.plan.repository && due.rule == rule);
        match due.map(|due| due.is) {
            Some(Is::New) => {}
            Some(Is::Changed) => self.say(format!(
                "{what} names {rule}, which planned work names: a packet asks what becomes of that work, so leave the rule out"
            )),
            None => self.say(format!(
                "{what} names {rule}, which is not due in {}: name a due rule by its version, as given.md gives it",
                self.plan.repository
            )),
        }
    }

    /// Each new unit goes into one bolt that takes it, or into none.
    fn places(&mut self) {
        for unit in self.units.clone() {
            let name = unit.unit.as_str();
            let of = self.given_places.iter().filter(|place| place.unit == name);
            match of.count() {
                1 => {}
                0 => self.say(format!(
                    "the unit {name} has no place: name its bolt, or null, in `places`"
                )),
                _ => self.say(format!("the unit {name} has two places")),
            }
        }
        for place in self.given_places.clone() {
            let name = place.unit.as_str();
            let what = format!("the place of {name}");
            if !self.units.iter().any(|unit| unit.unit == name) {
                self.say(format!("`places` names {name}, which is no new unit"));
            }
            self.reason(&what, &place.why);
            let Some(bolt) = place.bolt.as_deref() else {
                continue;
            };
            let is_new = self.new_bolts.iter().any(|one| one.bolt == bolt);
            match self.plan.bolt_named(bolt) {
                None if !is_new => self.say(format!(
                    "the unit {name} goes into the bolt {bolt}, which is no open bolt of {} and no new bolt of the file",
                    self.plan.repository
                )),
                Some(open) if open.stands == BoltStands::MergeAskedFor => self.say(format!(
                    "the unit {name} goes into the bolt {bolt}, whose merge is asked for, so it takes no new unit"
                )),
                _ => {}
            }
        }
    }

    /// Each wait is on a unit of the same bolt, or of one in no bolt on another. The
    /// plan of the run holds a merged unit only while its bolt is open, so its
    /// work has not landed.
    fn waits(&mut self) {
        for unit in self.units.clone() {
            let name = unit.unit.as_str();
            let bolt = self.places.get(name).copied().flatten();
            for wait in &unit.waits {
                let is_new = self.units.iter().any(|one| one.unit == *wait);
                let held = self.plan.unit_named(wait);
                let of: Option<String> = if is_new {
                    self.places
                        .get(wait.as_str())
                        .copied()
                        .flatten()
                        .map(str::to_owned)
                } else if let Some(held) = held.filter(|held| held.stands != UnitStands::SentBack) {
                    held.unit
                        .bolt
                        .as_ref()
                        .map(|bolt| self.plan.bolt_name(bolt))
                } else {
                    self.say(format!(
                        "the unit {name} waits for {wait}, which is no new unit and no open unit of the plan of {}",
                        self.plan.repository
                    ));
                    continue;
                };
                if of.as_deref() == bolt {
                    continue;
                }
                self.say(of.map_or_else(
                    || format!(
                        "the unit {name} waits for {wait}, which stands in no bolt and has not merged: a unit of a bolt waits only for one of its own bolt, so put both into one bolt or into none"
                    ),
                    |of| format!(
                        "the unit {name} waits for {wait}, which is of the bolt {of} and has not landed: outside its own bolt, a unit waits only for work that has landed, so put {name} into that bolt"
                    ),
                ));
            }
        }
    }

    /// Each new rule has a unit, an open unit that makes it hold, or a
    /// reason why it needs no work, and one of these alone.
    fn rules(&mut self) {
        for made in self.made.clone() {
            self.is_new("`made`", &made.rule);
            self.reason(&made.rule, &made.why);
            let by = self.plan.unit_named(&made.by);
            if !by.is_some_and(|held| held.covers()) {
                self.say(format!(
                    "{} is made by {}, which is no open unit of {}",
                    made.rule, made.by, self.plan.repository
                ));
            }
        }
        for none in self.none.clone() {
            self.is_new("`none`", &none.rule);
            self.reason(&none.rule, &none.why);
        }
        for due in &self.against.found.due {
            if due.repository != self.plan.repository || due.is != Is::New {
                continue;
            }
            let rule = &due.rule;
            let answers = [
                self.units.iter().any(|unit| unit.rules.contains(rule)),
                self.made.iter().any(|made| made.rule == *rule),
                self.none.iter().any(|none| none.rule == *rule),
            ];
            match answers.iter().filter(|given| **given).count() {
                1 => {}
                0 => self.refused.push(format!(
                    "{rule} has no work in {}, and no reason",
                    due.repository
                )),
                _ => self.refused.push(format!(
                    "{rule} has more than one answer in {}: a unit, an open unit that makes it hold, or a reason",
                    due.repository
                )),
            }
        }
    }

    /// Each missing thing is one line, names each unit that needs it, and
    /// names a due rule or none.
    fn missing(&mut self) {
        for one in self.missing.clone() {
            let what = one.missing.trim();
            if what.is_empty() {
                self.say("an entry of `missing` does not say what is missing");
            } else if what.contains('\n') {
                self.say(format!(
                    "`missing` says {what:?}, which is more than one line"
                ));
            }
            if one.units.is_empty() {
                self.say(format!(
                    "`missing` says {what:?} and names no unit that needs it"
                ));
            }
            for unit in &one.units {
                let is_new = self.units.iter().any(|each| each.unit == *unit);
                let held = self.plan.unit_named(unit);
                if !is_new && !held.is_some_and(|held| held.covers()) {
                    self.say(format!(
                        "`missing` names {unit}, which is no new unit and no open unit of the plan of {}",
                        self.plan.repository
                    ));
                }
            }
            let mut due = self.against.found.due.iter();
            if let Some(rule) = &one.rule {
                if !due.any(|due| due.repository == one.repository && due.rule == *rule) {
                    self.say(format!(
                        "`missing` names {rule}, which is not due in {}: leave `rule` out where no due rule leaves it open",
                        one.repository
                    ));
                }
            }
        }
    }

    /// Each open bolt that a new rule or a new unit touches has one answer,
    /// which the file bears out.
    fn answers(&mut self) {
        let into: BTreeSet<&str> = self.places.values().copied().flatten().collect();
        let mut named: BTreeSet<String> = BTreeSet::new();
        for made in &self.made {
            let by = self.plan.unit_named(&made.by);
            let bolt = by.and_then(|by| by.unit.bolt.as_ref());
            named.extend(bolt.map(|bolt| self.plan.bolt_name(bolt)));
        }
        for unit in self.missing.iter().flat_map(|one| &one.units) {
            let held = self.plan.unit_named(unit).filter(|held| held.is_waiting());
            let bolt = held.and_then(|held| held.unit.bolt.as_ref());
            named.extend(bolt.map(|bolt| self.plan.bolt_name(bolt)));
        }
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for answer in self.bolts.clone() {
            let bolt = answer.bolt.as_str();
            let what = format!("the bolt {bolt}");
            if answer.answer != Becomes::Amend || !answer.why.trim().is_empty() {
                self.reason(&what, &answer.why);
            }
            if !seen.insert(bolt) {
                self.say(format!("{what} has two answers"));
            }
            if self.plan.bolt_named(bolt).is_none() {
                self.say(format!(
                    "{what} has an answer, and is no open bolt of {}",
                    self.plan.repository
                ));
                continue;
            }
            let (takes, is_named) = (into.contains(bolt), named.contains(bolt));
            match answer.answer {
                Becomes::Keep if takes => self.say(format!(
                    "the answer of {what} is keep, and a new unit goes into it: answer amend"
                )),
                Becomes::Amend if !takes && !is_named => self.say(format!(
                    "the answer of {what} is amend, and the file changes nothing of it: answer keep"
                )),
                Becomes::Split | Becomes::Cancel if takes => self.say(format!(
                    "a member decides whether {what} is split or cancelled, and a new unit goes into it: put the unit into another bolt, or answer amend"
                )),
                _ => {}
            }
        }
        let marked = self.against.found.marked.iter();
        let marked = marked.filter(|marked| marked.repository == self.plan.repository);
        let need: BTreeSet<&str> = marked
            .map(|marked| marked.bolt.as_str())
            .chain(into)
            .collect();
        for bolt in need {
            if self.plan.bolt_named(bolt).is_some() && !seen.contains(bolt) {
                self.say(format!(
                    "the bolt {bolt} has no answer: say keep, amend, split or cancel in `bolts`, with why"
                ));
            }
        }
    }

    /// No two open bolts touch one path, but where `beside` says why it
    /// does no harm.
    fn side_by_side(&mut self) {
        let mut touch: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
        let mut take = |bolt: Option<&str>, unit: &str, paths: &'a [String]| {
            let bolt = bolt.map_or_else(|| format!("the unit {unit}"), str::to_owned);
            let held = touch.entry(bolt).or_default();
            held.extend(paths.iter().map(String::as_str));
        };
        for unit in &self.units {
            let bolt = self.places.get(unit.unit.as_str()).copied().flatten();
            take(bolt, &unit.unit, &unit.paths);
        }
        for answer in &self.bolts {
            take(Some(&answer.bolt), "", &answer.paths);
        }
        for changed in &self.against.found.changed {
            if changed.repository == self.plan.repository {
                take(Some(&changed.bolt), "", &changed.paths);
            }
        }
        let new: BTreeSet<String> = self
            .units
            .iter()
            .map(|unit| {
                let bolt = self.places.get(unit.unit.as_str()).copied().flatten();
                bolt.map_or_else(|| format!("the unit {}", unit.unit), str::to_owned)
            })
            .collect();
        for one in self.beside.clone() {
            self.reason(
                &format!("`beside` of {}", one.bolts.join(" and ")),
                &one.why,
            );
        }
        let bolts: Vec<(&String, &BTreeSet<&str>)> = touch.iter().collect();
        for (at, (one, paths)) in bolts.iter().enumerate() {
            for (other, others) in &bolts[at + 1..] {
                // Two bolts that take nothing new stand as they stood.
                if !new.contains(*one) && !new.contains(*other) {
                    continue;
                }
                for path in *paths {
                    let Some(shared) = others.iter().find(|other| shares(path, other)) else {
                        continue;
                    };
                    let is_said = self.beside.iter().any(|said| {
                        let names = |bolt: &str| {
                            let bolt = bolt.strip_prefix("the unit ").unwrap_or(bolt);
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
