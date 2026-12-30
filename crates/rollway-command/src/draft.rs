//! An agent's draft of a proposal, which names each bolt and unit by its
//! name and never an id, resolved into the store's events against the plan as
//! the host's copy holds it
//! (an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name).
//!
//! A draft is split by its repositories
//! (a-repository-is-in-at-most-one-waiting-proposal). Those that no waiting
//! proposal covers go into one new proposal, a `v1.ProposalMade`. What the
//! draft gives for the others joins the proposal that waits for each, as the
//! `v1.ProposalChanged` that [`joining`] asks for. Each proposal then takes
//! its `v1.ProposalPartsSet`, in which what a draft gives is in the part of no
//! owner, since a draft names no intent
//! (a-unit-is-in-the-part-of-each-owner-of-its-intents).
//!
//! Rollway gives each new bolt and unit its id. In a new proposal a unit's
//! bolt names a bolt of the draft in its repository, else an open bolt of the
//! plan there, which the proposal then names as not new; null puts it in no
//! bolt. A wait names a unit of the draft in its repository, else a queued or
//! started unit of the plan there: the draft's name comes first, as the rules
//! refuse a draft's name that a unit in work holds
//! (an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository).

use std::collections::{BTreeMap, BTreeSet};

use livestore_schema::Event as _;
use rollway_rules::joining::{
    self, ChangeMaker, Drafted, DraftedBolt, DraftedUnit, LeftUnit, Makers, TakenOut,
};
use rollway_rules::signed::{made as act_made, Maker};
use rollway_rules::{judge, parts_to_set, Act, Change, Plan, Proposal, Refusal, Standing};
use serde::{Deserialize, Deserializer};
use serde_json::error::Category;
use serde_json::{json, Value};

use crate::commands::command_on;
use crate::events::{v1, Event};
use crate::sheet::{words_over, BOLT_WORDS};
use crate::store::open::DriveId;
use crate::store::tables::{ProposalColumns, Reason as Due};

/// A draft, as an agent writes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    #[serde(default)]
    reasons: Vec<Reason>,
    bolts: Vec<NewBolt>,
    units: Vec<NewUnit>,
    #[serde(default)]
    take_out: Vec<Out>,
}

/// A unit of a waiting proposal to take out.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Out {
    repository: String,
    name: String,
}

/// Why the proposal is due.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reason {
    why: String,
    #[serde(deserialize_with = "present")]
    link: Option<String>,
}

/// A new bolt.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewBolt {
    repository: String,
    name: String,
    goal: String,
}

/// A new unit, in a bolt by its name, or in no bolt.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewUnit {
    repository: String,
    #[serde(deserialize_with = "present")]
    bolt: Option<String>,
    name: String,
    kind: String,
    words: String,
    points: u32,
    #[serde(default)]
    claims: Vec<String>,
    #[serde(default)]
    waits: Vec<String>,
}

/// Reads a field that may be null but must be there.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(deserializer)
}

/// What a draft is resolved against: the standing at the head of the
/// host's copy, what its next unsigned act gives, whose number is how many
/// events the store's log holds, the proposals' own columns, the place that
/// proposes, the moment in RFC 3339, and the source of ids.
pub struct Against<'a> {
    pub standing: &'a Standing,
    pub maker: &'a Maker,
    /// The drive that the command named, which a command that a refusal
    /// prints then names, or none.
    pub named: Option<&'a DriveId>,
    pub columns: &'a [ProposalColumns],
    pub place: Option<&'a str>,
    pub at: &'a str,
    pub ids: &'a mut dyn FnMut() -> Result<String, String>,
}

/// What a draft gives, not written yet.
#[derive(Debug)]
pub struct Resolved {
    /// Every event of the draft, which one write takes, up to the first that
    /// the rules refuse.
    pub events: Vec<Event>,
    /// The standing that the events leave of the one that the draft was
    /// resolved against, or why the rules refuse one of them there.
    pub after: Result<Standing, Refusal>,
    /// Each proposal that the draft makes or joins, in the order in which
    /// the draft names their repositories first.
    pub proposals: Vec<Given>,
    /// Each unit that the draft names and that stays as a member made it.
    pub left: Vec<LeftUnit>,
}

/// A proposal that a draft makes or joins, with how many units the draft
/// adds, changes and takes out of it.
#[derive(Clone, Debug)]
pub struct Given {
    /// Its own columns, as the store will hold them.
    pub columns: ProposalColumns,
    pub is_new: bool,
    pub added: usize,
    pub changed: usize,
    pub taken_out: usize,
}

/// What the draft `text` gives against `against`: read, split by its
/// repositories, resolved, and held to its versions' schema. Refused in words
/// where the draft does not read or resolve, where the schema refuses it, in
/// weir's words, or where it would take out the last unit of a proposal.
pub fn resolved(text: &str, against: Against<'_>) -> Result<Resolved, String> {
    let draft = read(text, against.place)?;
    let mut taking = Taking::new(against);
    let mut free: Vec<&str> = Vec::new();
    let mut joined: Vec<(&Proposal, Vec<&str>)> = Vec::new();
    // Each proposal that the draft goes to, in the order of its repositories:
    // none for the new one.
    let mut order: Vec<Option<&str>> = Vec::new();
    for repository in draft.repositories() {
        let mut proposals = taking.against.standing.proposals.iter();
        let waiting = proposals.find(|each| each.waits() && each.covers(repository));
        let to = waiting.map(|waiting| waiting.proposal.as_str());
        if !order.contains(&to) {
            order.push(to);
        }
        let Some(waiting) = waiting else {
            free.push(repository);
            continue;
        };
        match joined
            .iter_mut()
            .find(|(each, _)| each.proposal == waiting.proposal)
        {
            Some((_, repositories)) => repositories.push(repository),
            None => joined.push((waiting, vec![repository])),
        }
    }
    for to in order {
        match joined
            .iter()
            .find(|(each, _)| Some(each.proposal.as_str()) == to)
        {
            Some((waiting, repositories)) => taking.join(&draft, waiting, repositories)?,
            None => taking.make(&draft, &free)?,
        }
    }
    Ok(taking.taken())
}

/// The one new proposal that the draft `text` gives against `against`,
/// whatever waits: the rules refuse one for a repository of a proposal that
/// waits.
pub fn proposal(text: &str, against: Against<'_>) -> Result<Resolved, String> {
    let draft = read(text, against.place)?;
    let mut taking = Taking::new(against);
    taking.make(&draft, &draft.repositories())?;
    Ok(taking.taken())
}

/// The draft `text` of the place `place`, where it reads and names nothing
/// twice.
fn read(text: &str, place: Option<&str>) -> Result<Draft, String> {
    let draft: Draft = serde_json::from_str(text).map_err(|error| match error.classify() {
        Category::Data => format!("the draft does not read: {error}"),
        Category::Io | Category::Syntax | Category::Eof => {
            format!("the draft is not JSON: {error}")
        }
    })?;
    if let Some(place) = place {
        if !is_id(place) {
            return Err(format!(
                "the place {place:?} is not 32 lowercase hexadecimal digits"
            ));
        }
    }
    if draft.repositories().is_empty() {
        return Err("the draft names no repository: it gives no bolt and no unit".to_owned());
    }
    let bolts = draft.bolts.iter();
    once(bolts.map(|bolt| (&bolt.repository, &bolt.name)), "bolts")?;
    let units = draft.units.iter();
    once(units.map(|unit| (&unit.repository, &unit.name)), "units")?;
    let out = draft.take_out.iter();
    once(
        out.map(|out| (&out.repository, &out.name)),
        "units to take out",
    )?;
    Ok(draft)
}

impl Draft {
    /// Each repository of its bolts, its units and its units to take out,
    /// once, in that order.
    fn repositories(&self) -> Vec<&str> {
        let bolts = self.bolts.iter().map(|bolt| &bolt.repository);
        let units = self.units.iter().map(|unit| &unit.repository);
        let out = self.take_out.iter().map(|out| &out.repository);
        let mut repositories: Vec<&str> = Vec::new();
        for repository in bolts.chain(units).chain(out) {
            if !repositories.contains(&repository.as_str()) {
                repositories.push(repository);
            }
        }
        repositories
    }

    /// Why a proposal that it makes is due, as the store keeps it.
    fn due(&self) -> Vec<Due> {
        let reasons = self.reasons.iter().map(|reason| Due {
            why: reason.why.clone(),
            link: reason.link.clone(),
        });
        reasons.collect()
    }
}

/// A draft as its events are made and judged in turn.
struct Taking<'a> {
    against: Against<'a>,
    events: Vec<Event>,
    /// The standing that the events before leave, or the first refusal.
    trial: Result<Standing, Refusal>,
    proposals: Vec<Given>,
    left: Vec<LeftUnit>,
}

impl<'a> Taking<'a> {
    fn new(against: Against<'a>) -> Taking<'a> {
        Taking {
            events: Vec::new(),
            trial: Ok(against.standing.clone()),
            proposals: Vec::new(),
            left: Vec::new(),
            against,
        }
    }

    fn taken(self) -> Resolved {
        Resolved {
            events: self.events,
            after: self.trial,
            proposals: self.proposals,
            left: self.left,
        }
    }

    /// Takes the event `name` with the arguments that `args` gives of the
    /// trial standing, where the rules took each event before it. `what` is
    /// what the schema refuses, where it does.
    fn take(
        &mut self,
        name: &str,
        what: &str,
        args: impl FnOnce(&Standing) -> Result<Value, String>,
    ) -> Result<(), String> {
        let Ok(trial) = &mut self.trial else {
            return Ok(());
        };
        let event = Event::write(name, args(trial)?)
            .map_err(|refused| format!("{what} is refused: {refused}"))?;
        let act = Act::from_event(event.name(), event.args())
            .map_err(|unreadable| unreadable.to_string())?;
        self.events.push(event);
        if let Err(refusal) = judge(trial, &act) {
            self.trial = Err(refusal);
        }
        Ok(())
    }

    /// Takes the parts set of the proposal `proposal` as its last change
    /// leaves it, where it touches a unit.
    fn set_parts(&mut self, proposal: &str) -> Result<(), String> {
        let Ok(trial) = &self.trial else {
            return Ok(());
        };
        let parts = parts_to_set(trial, proposal, &BTreeMap::new(), |_| Vec::new());
        if parts.is_empty() {
            return Ok(());
        }
        let at = self.against.at;
        self.take(
            v1::ProposalPartsSet::NAME,
            "the proposal's parts",
            |trial| {
                let change = trial.proposal(proposal).map(Proposal::last_change);
                Ok(json!({"proposal": proposal, "change": change, "parts": parts, "at": at}))
            },
        )
    }

    /// Takes the new proposal that `draft` gives for `repositories`, in which
    /// no name finds anything of a proposal that waits.
    fn make(&mut self, draft: &Draft, repositories: &[&str]) -> Result<(), String> {
        let is_here = |repository: &str| repositories.contains(&repository);
        if let Some(out) = draft.take_out.iter().find(|out| is_here(&out.repository)) {
            return Err(format!(
                "the draft takes out unit {} of {}, and no plan waits for {}",
                out.name, out.repository, out.repository
            ));
        }
        let args = made(draft, repositories, &mut self.against)?;
        let id = args["proposal"].as_str().unwrap_or_default().to_owned();
        let units = args["units"].as_array().map_or(0, Vec::len);
        self.take(v1::ProposalMade::NAME, "the proposal", |_| Ok(args))?;
        self.set_parts(&id)?;
        self.proposals.push(Given {
            columns: ProposalColumns {
                proposal: id,
                place: self.against.place.map(str::to_owned),
                point: i64::try_from(self.against.maker.read_up_to.number).ok(),
                reasons: draft.due(),
                ..ProposalColumns::default()
            },
            is_new: true,
            added: units,
            changed: 0,
            taken_out: 0,
        });
        Ok(())
    }

    /// Takes the changes by which what `draft` gives for `repositories`
    /// joins `waiting`, the proposal that covers them.
    fn join(
        &mut self,
        draft: &Draft,
        waiting: &Proposal,
        repositories: &[&str],
    ) -> Result<(), String> {
        let id = waiting.proposal.as_str();
        let columns = self.against.columns.iter();
        let columns = columns.clone().find(|columns| columns.proposal == id);
        let mut columns = columns.cloned().unwrap_or_default();
        let drafted = drafted(draft, repositories, &mut self.against)?;
        let makers = Makers {
            place: columns.place.as_deref(),
            changes: &columns.makers,
        };
        let joining = joining::joined(self.against.standing, id, makers, &drafted)?;
        let (place, at, maker) = (self.against.place, self.against.at, self.against.maker);
        let is_joined = !joining.changes.is_empty();
        for change in &joining.changes {
            if let Change::NewBolt {
                repository, name, ..
            } = change
            {
                short(repository, name)?;
            }
        }
        for (number, change) in (waiting.last_change() + 1..).zip(joining.changes) {
            let own = json!({
                "proposal": id,
                "number": number,
                "change": change,
                "place": place,
                "at": at,
            });
            self.take(
                v1::ProposalChanged::NAME,
                "a change of the plan that waits",
                |trial| act_made(trial, "ProposalChanged", own, maker),
            )?;
            columns.makers.push(ChangeMaker {
                number,
                place: place.map(str::to_owned),
                signed: false,
            });
        }
        if let (Ok(trial), true) = (&self.trial, joining.taken_out > 0) {
            let last = trial.proposal(id).map_or(0, Proposal::last_change);
            let left = trial.proposed(id, last);
            if left.is_some_and(|left| left.units.is_empty()) {
                let drop = command_on(self.against.named, &format!("rollway drop {id}"));
                return Err(format!(
                    "the draft takes out the last unit of the plan that waits, which has nothing else in it: change that unit, or a member turns the plan down with {drop}"
                ));
            }
        }
        if is_joined {
            self.set_parts(id)?;
        }
        self.left.extend(joining.left);
        self.proposals.push(Given {
            columns,
            is_new: false,
            added: joining.added,
            changed: joining.changed,
            taken_out: joining.taken_out,
        });
        Ok(())
    }
}

/// What `draft` gives for `repositories`, as the rules read what joins a
/// proposal, each new bolt and then each unit with an id that it takes where
/// it is new.
fn drafted(
    draft: &Draft,
    repositories: &[&str],
    against: &mut Against<'_>,
) -> Result<Drafted, String> {
    let is_here = |repository: &String| repositories.contains(&repository.as_str());
    let mut drafted = Drafted {
        place: against.place.map(str::to_owned),
        ..Drafted::default()
    };
    for bolt in draft.bolts.iter().filter(|bolt| is_here(&bolt.repository)) {
        drafted.bolts.push(DraftedBolt {
            id: (against.ids)()?,
            repository: bolt.repository.clone(),
            name: bolt.name.clone(),
            goal: bolt.goal.clone(),
        });
    }
    for unit in draft.units.iter().filter(|unit| is_here(&unit.repository)) {
        drafted.units.push(DraftedUnit {
            id: (against.ids)()?,
            repository: unit.repository.clone(),
            bolt: unit.bolt.clone(),
            name: unit.name.clone(),
            kind: unit.kind.clone(),
            words: unit.words.clone(),
            points: unit.points,
            claims: unit.claims.clone(),
            waits: unit.waits.clone(),
        });
    }
    let out = draft.take_out.iter().filter(|out| is_here(&out.repository));
    drafted.take_out = out
        .map(|out| TakenOut {
            repository: out.repository.clone(),
            name: out.name.clone(),
        })
        .collect();
    Ok(drafted)
}

/// The arguments of the `v1.ProposalMade` that `draft` gives for
/// `repositories` against `against`, or why it does not resolve. Each new
/// bolt takes its id first, in the draft's order, then each new unit, then the
/// proposal.
fn made(draft: &Draft, repositories: &[&str], against: &mut Against<'_>) -> Result<Value, String> {
    let is_here = |repository: &String| repositories.contains(&repository.as_str());
    let drafted_units = || draft.units.iter().filter(|unit| is_here(&unit.repository));
    let ids = &mut *against.ids;
    let mut bolts = Vec::new();
    let mut new_bolts: BTreeMap<(&str, &str), String> = BTreeMap::new();
    for bolt in draft.bolts.iter().filter(|bolt| is_here(&bolt.repository)) {
        short(&bolt.repository, &bolt.name)?;
        let id = ids()?;
        new_bolts.insert((&bolt.repository, &bolt.name), id.clone());
        bolts.push(json!({
            "bolt": id,
            "repository": bolt.repository,
            "name": bolt.name,
            "goal": bolt.goal,
            "new": true,
        }));
    }
    let mut new_units: BTreeMap<(&str, &str), String> = BTreeMap::new();
    for unit in drafted_units() {
        new_units.insert((&unit.repository, &unit.name), ids()?);
    }

    let plan = &against.standing.plan;
    let mut named_open = BTreeSet::new();
    let mut units = Vec::new();
    for unit in drafted_units() {
        let repository = unit.repository.as_str();
        let bolt = match &unit.bolt {
            None => None,
            Some(name) => Some(match new_bolts.get(&(repository, name.as_str())) {
                Some(id) => id.clone(),
                None => {
                    let open = open_named(plan, repository, name).ok_or_else(|| {
                        format!(
                            "unit {} of {repository} is in the bolt {name}, which is no bolt of the draft and no open bolt of {repository}",
                            unit.name
                        )
                    })?;
                    if named_open.insert(open.bolt.clone()) {
                        bolts.push(json!({
                            "bolt": open.bolt,
                            "repository": open.repository,
                            "name": open.name,
                            "goal": open.goal,
                            "new": false,
                        }));
                    }
                    open.bolt.clone()
                }
            }),
        };
        let mut waits = Vec::new();
        for wait in &unit.waits {
            let id = match new_units.get(&(repository, wait.as_str())) {
                Some(id) => id.clone(),
                None => in_work(plan, repository, wait).ok_or_else(|| {
                    format!(
                        "unit {} of {repository} waits for {wait}, which is no unit of the draft and no queued or started unit of {repository}",
                        unit.name
                    )
                })?,
            };
            waits.push(json!({"type": "merged", "unit": id}));
        }
        units.push(json!({
            "does": "add",
            "id": new_units[&(repository, unit.name.as_str())],
            "repository": unit.repository,
            "bolt": bolt,
            "name": unit.name,
            "kind": unit.kind,
            "words": unit.words,
            "points": unit.points,
            "claims": unit.claims,
            "waits": waits,
        }));
    }
    let reasons: Vec<Value> = draft
        .reasons
        .iter()
        .map(|reason| json!({"why": reason.why, "link": reason.link}))
        .collect();
    Ok(json!({
        "proposal": ids()?,
        "repositories": repositories,
        "place": against.place,
        "point": against.maker.read_up_to.number,
        "no_work": [],
        "milestones": {"new": [], "places": []},
        "reasons": reasons,
        "bolts": bolts,
        "units": units,
        "at": against.at,
    }))
}

/// Whether `text` is an id: 32 lowercase hexadecimal digits.
pub fn is_id(text: &str) -> bool {
    text.len() == 32 && text.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

/// That no two of `named`, each a repository and a name, are one, refused
/// naming the name, the repository and what they are.
fn once<'a>(
    named: impl Iterator<Item = (&'a String, &'a String)>,
    what: &str,
) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for (repository, name) in named {
        if !seen.insert((repository, name)) {
            return Err(format!(
                "the draft gives two {what} of {repository} named {name}"
            ));
        }
    }
    Ok(())
}

/// That `name`, a new bolt's of `repository`, has [`BOLT_WORDS`] words at most.
/// A bolt that the plan or a waiting proposal holds keeps the name that it has.
fn short(repository: &str, name: &str) -> Result<(), String> {
    match words_over(name) {
        None => Ok(()),
        Some(count) => Err(format!(
            "the name of the new bolt {name} of {repository} has {count} words: it is at most {BOLT_WORDS}, and its goal says the rest"
        )),
    }
}

/// The open bolt of `repository` named `name`.
fn open_named<'a>(plan: &'a Plan, repository: &str, name: &str) -> Option<&'a rollway_rules::Bolt> {
    plan.bolts
        .iter()
        .find(|open| open.is_open() && open.repository == repository && open.name == name)
}

/// The id of the queued or started unit of `repository` named `name`.
fn in_work(plan: &Plan, repository: &str, name: &str) -> Option<String> {
    plan.units
        .iter()
        .find(|unit| unit.in_work() && unit.repository == repository && unit.name == name)
        .map(|unit| unit.id.clone())
}
