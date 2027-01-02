//! What a person asks of the drive's milestones, from a file or a command's
//! arguments, and the changes that it makes of them
//! (a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once).
//!
//! The caller asks Boom which version of a claim is accepted and timber where
//! a place is, and gives the answers here. What the drive takes stays with the
//! judge: a name that two milestones share is refused here alone, since a judge
//! that refused it would leave two copies of a store with two orders.

use std::collections::{BTreeMap, BTreeSet};

use crate::milestones::{Milestone, MilestoneChange, MilestoneState, NewMilestone, Target};
use crate::plan::{intent_name, Standing};
use crate::verdict::{Refusal, Rule};

/// The command that shows the milestones, which each refusal here gives.
const SHOWS: &str = "rollway milestones";

/// What one command asks: the milestones to make, then the changes of those
/// that stand, each in the order of the file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    pub makes: Vec<Make>,
    pub changes: Vec<Change>,
}

impl Asked {
    /// Each target that it gives, in its order.
    pub fn targets(&self) -> impl Iterator<Item = &AskedTarget> {
        lists(self).flat_map(|(_, targets)| targets)
    }
}

/// A milestone to make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Make {
    pub name: String,
    pub says: String,
    pub targets: Vec<AskedTarget>,
    /// Where it stands, or none for after the one before it in the file, the
    /// first one after the drive's last.
    pub place: Option<Place>,
}

/// A change of one milestone that stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// Its name or its id.
    pub milestone: String,
    pub what: What,
}

/// What a change does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    Drop,
    /// What the milestone has from now on; none leaves a part as it stands.
    Set {
        name: Option<String>,
        says: Option<String>,
        /// Its whole list of targets.
        targets: Option<Vec<AskedTarget>>,
        place: Option<Place>,
    },
}

/// A place in the drive's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    First,
    /// After a milestone by its name, one of the file first, or by its id.
    After(String),
}

/// A target as it is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AskedTarget {
    /// That the work of a claim runs somewhere.
    Work {
        /// `<name>@<version>`, the version whole or its start.
        claim: String,
        on: On,
    },
    /// A sentence that a member ends.
    Words { words: String, by: By },
}

/// Where the work of a claim must run.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum On {
    /// A channel or an installation by its name, which timber finds.
    Named {
        component: String,
        place: String,
        repository: Option<String>,
    },
    /// A place written whole, which nobody is asked about.
    Whole(Spot),
}

/// Who ends a target in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum By {
    /// The member who signs the changes.
    Signer,
    /// A member by id.
    Member(String),
}

/// A channel or an installation of a component of a repository.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Spot {
    pub repository: String,
    pub component: String,
    pub at: At,
}

/// What a spot is, by its name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum At {
    Channel(String),
    Installation(String),
}

/// What the command found out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// Each claim as the file has it, with the claim at its accepted version
    /// whole.
    pub claims: BTreeMap<String, String>,
    /// Each [`On::Named`] with its spot.
    pub spots: BTreeMap<On, Spot>,
    /// The member who signs.
    pub signer: String,
}

/// Why a place has no spot of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoSpot {
    /// Nobody declares it.
    Nowhere,
    /// Each that is declared under its name.
    Several(Vec<Spot>),
}

fn refused(rule: Rule, words: impl Into<String>) -> Refusal {
    let mut refusal = Refusal::new(rule, words);
    refusal.next = Some(SHOWS.to_owned());
    refusal
}

/// The milestones of `standing` that are not dropped, in the drive's order.
fn held(standing: &Standing) -> impl Iterator<Item = &Milestone> {
    standing.milestones.iter().filter(|held| !held.is_dropped())
}

/// The one milestone of `standing` that `named`, an id or a name, names.
pub fn named<'a>(standing: &'a Standing, named: &str) -> Result<&'a Milestone, Refusal> {
    if let Some(found) = held(standing).find(|held| held.milestone == named) {
        return Ok(found);
    }
    let found: Vec<&Milestone> = held(standing).filter(|held| held.name == named).collect();
    match found[..] {
        [one] => Ok(one),
        [] => Err(refused(
            Rule::MilestoneUnknown,
            format!("{named} is none of the drive's milestones"),
        )),
        _ => {
            let ids: Vec<&str> = found.iter().map(|held| held.milestone.as_str()).collect();
            Err(refused(
                Rule::MilestoneUnknown,
                format!(
                    "{} milestones have the name {named}, so name one by its id: {}",
                    found.len(),
                    ids.join(", ")
                ),
            ))
        }
    }
}

/// What `after` of one entry names: a milestone that the file makes, by its
/// number there, or one that stands.
enum Anchor<'a> {
    Made(usize),
    Stands(&'a Milestone),
}

fn anchor<'a>(standing: &'a Standing, asked: &Asked, after: &str) -> Result<Anchor<'a>, Refusal> {
    match asked.makes.iter().position(|make| make.name == after) {
        Some(made) => Ok(Anchor::Made(made)),
        None => named(standing, after).map(Anchor::Stands),
    }
}

/// The milestone that `place` names, or none.
fn after(place: Option<&Place>) -> Option<&str> {
    match place {
        Some(Place::After(after)) => Some(after),
        Some(Place::First) | None => None,
    }
}

/// Each refusal that the standing alone decides, before anything is asked of
/// Boom, of timber or of a key.
pub fn may_ask(standing: &Standing, asked: &Asked) -> Result<(), Refusal> {
    let changed = each_stands(standing, asked)?;
    none_twice(asked, &changed)?;
    none_after_itself(standing, asked, &changed)?;
    for (change, held) in asked.changes.iter().zip(&changed) {
        let What::Set {
            targets: Some(_), ..
        } = &change.what
        else {
            continue;
        };
        if held.state == MilestoneState::Reached {
            return Err(refused(
                Rule::MilestoneReached,
                format!(
                    "{} was reached, once and for good, so its targets stay as they are",
                    held.name
                ),
            ));
        }
    }
    for (name, targets) in lists(asked) {
        if targets.is_empty() {
            return Err(refused(
                Rule::MilestoneWithNoTarget,
                format!("{name} is given no target: a milestone has one or more"),
            ));
        }
    }
    each_name_free(standing, asked, &changed)
}

/// The milestone of each change of `asked`, in its order, where each reference
/// of `asked` names one milestone that stands when its entry is taken.
fn each_stands<'a>(standing: &'a Standing, asked: &Asked) -> Result<Vec<&'a Milestone>, Refusal> {
    let mut changed = Vec::new();
    for change in &asked.changes {
        changed.push(named(standing, &change.milestone)?);
    }
    for (number, make) in asked.makes.iter().enumerate() {
        let Some(after) = after(make.place.as_ref()) else {
            continue;
        };
        if let Anchor::Made(made) = anchor(standing, asked, after)? {
            if made > number {
                return Err(refused(
                    Rule::MilestoneUnknown,
                    format!(
                        "{} stands after {after}, which the file makes later: write {after} before it",
                        make.name
                    ),
                ));
            }
        }
    }
    let mut dropped = BTreeSet::new();
    for (change, held) in asked.changes.iter().zip(&changed) {
        match &change.what {
            What::Drop => {
                dropped.insert(held.milestone.as_str());
            }
            What::Set { place, .. } => {
                let Some(after) = after(place.as_ref()) else {
                    continue;
                };
                if let Anchor::Stands(stands) = anchor(standing, asked, after)? {
                    if dropped.contains(stands.milestone.as_str()) {
                        return Err(refused(
                            Rule::MilestoneUnknown,
                            format!(
                                "{} stands after {after}, which the file drops before that",
                                held.name
                            ),
                        ));
                    }
                }
            }
        }
    }
    Ok(changed)
}

/// Each list of targets that `asked` gives, with the milestone as it names it.
fn lists(asked: &Asked) -> impl Iterator<Item = (&str, &[AskedTarget])> {
    let makes = asked.makes.iter();
    let makes = makes.map(|make| (make.name.as_str(), make.targets.as_slice()));
    let changes = asked
        .changes
        .iter()
        .filter_map(|change| match &change.what {
            What::Set {
                targets: Some(targets),
                ..
            } => Some((change.milestone.as_str(), targets.as_slice())),
            What::Set { .. } | What::Drop => None,
        });
    makes.chain(changes)
}

/// That no milestone is changed by two entries, and no list asks one thing
/// twice.
fn none_twice(asked: &Asked, changed: &[&Milestone]) -> Result<(), Refusal> {
    let mut ids = BTreeSet::new();
    if let Some(twice) = changed
        .iter()
        .find(|held| !ids.insert(held.milestone.as_str()))
    {
        return Err(refused(
            Rule::NamedTwice,
            format!(
                "two entries change {}: write its changes as one",
                twice.name
            ),
        ));
    }
    for (name, targets) in lists(asked) {
        for (number, target) in targets.iter().enumerate() {
            if targets[..number].iter().any(|other| is_same(other, target)) {
                return Err(refused(Rule::NamedTwice, twice(name, said(target))));
            }
        }
    }
    Ok(())
}

/// The words of a list of `milestone` that asks for `target` twice.
fn twice(milestone: &str, target: &str) -> String {
    format!("the targets of {milestone} ask for {target} twice")
}

/// The claim or the sentence of `target`.
fn said(target: &AskedTarget) -> &str {
    match target {
        AskedTarget::Work { claim, .. } => claim,
        AskedTarget::Words { words, .. } => words,
    }
}

/// Whether both ask one thing by what the file says alone. A place by its name
/// and one written whole can turn out the same, which [`changes`] sees.
fn is_same(one: &AskedTarget, other: &AskedTarget) -> bool {
    let is_whole = |target: &AskedTarget| match target {
        AskedTarget::Work { on, .. } => matches!(on, On::Whole(_)),
        AskedTarget::Words { .. } => false,
    };
    is_whole(one) == is_whole(other) && as_said(one).asks_as(&as_said(other))
}

/// `target` with what only Boom, timber or the key tells left as the file has
/// it, to compare with another one of the file.
fn as_said(target: &AskedTarget) -> Target {
    match target {
        AskedTarget::Work { claim, on } => {
            let spot = match on {
                On::Whole(spot) => spot.clone(),
                On::Named {
                    component,
                    place,
                    repository,
                } => Spot {
                    repository: repository.clone().unwrap_or_default(),
                    component: component.clone(),
                    at: At::Channel(place.clone()),
                },
            };
            runs(String::new(), claim.clone(), spot)
        }
        AskedTarget::Words { words, by } => Target::Words {
            id: String::new(),
            words: words.clone(),
            by: match by {
                By::Signer => String::new(),
                By::Member(member) => member.clone(),
            },
        },
    }
}

/// The target `id`, that the work of `claim` runs at `spot`.
fn runs(id: String, claim: String, spot: Spot) -> Target {
    let Spot {
        repository,
        component,
        at,
    } = spot;
    match at {
        At::Channel(channel) => Target::Channel {
            id,
            claim,
            repository,
            component,
            channel,
        },
        At::Installation(installation) => Target::Installation {
            id,
            claim,
            repository,
            component,
            installation,
        },
    }
}

fn none_after_itself(
    standing: &Standing,
    asked: &Asked,
    changed: &[&Milestone],
) -> Result<(), Refusal> {
    let itself = |name: &str| {
        refused(
            Rule::LineAfterItself,
            format!("{name} is put after itself"),
        )
    };
    for make in &asked.makes {
        if after(make.place.as_ref()) == Some(make.name.as_str()) {
            return Err(itself(&make.name));
        }
    }
    for (change, held) in asked.changes.iter().zip(changed) {
        let What::Set { place, .. } = &change.what else {
            continue;
        };
        let Some(after) = after(place.as_ref()) else {
            continue;
        };
        if let Anchor::Stands(stands) = anchor(standing, asked, after)? {
            if stands.milestone == held.milestone {
                return Err(itself(&held.name));
            }
        }
    }
    Ok(())
}

/// That each name which `asked` gives is no other milestone's once it is done.
fn each_name_free(
    standing: &Standing,
    asked: &Asked,
    changed: &[&Milestone],
) -> Result<(), Refusal> {
    // Each milestone as it will stand: its name, whether `asked` gives it the
    // name, and its id where it has one.
    let mut names: Vec<(&str, bool, Option<&str>)> = Vec::new();
    for make in &asked.makes {
        names.push((&make.name, true, None));
    }
    for held in held(standing) {
        let change = changed
            .iter()
            .position(|each| each.milestone == held.milestone);
        let given = match change.map(|at| &asked.changes[at].what) {
            Some(What::Drop) => continue,
            Some(What::Set { name, .. }) => name.as_deref(),
            None => None,
        };
        let name = given.unwrap_or(&held.name);
        names.push((name, name != held.name, Some(&held.milestone)));
    }
    for (at, (name, is_given, _)) in names.iter().enumerate() {
        if !is_given {
            continue;
        }
        let mut others = names.iter().enumerate();
        let other = others.find(|(other, (taken, _, _))| *other != at && taken == name);
        if let Some((_, (_, _, id))) = other {
            let who = match id {
                Some(id) => format!("milestone {id} has it"),
                None => "another one of the file gets it too".to_owned(),
            };
            return Err(refused(
                Rule::NameTaken,
                format!("the name {name} is taken: {who}"),
            ));
        }
    }
    Ok(())
}

/// The claim that `claim`, as the file has it, names at the version `accepted`,
/// whole, or why it is not accepted.
pub fn accepted(claim: &str, accepted: Option<&str>) -> Result<String, String> {
    let name = intent_name(claim);
    let Some(accepted) = accepted else {
        return Err(format!(
            "{claim} is not accepted: {name} has no accepted version"
        ));
    };
    let whole = format!("{name}@{accepted}");
    if is_start(claim, &whole) {
        Ok(whole)
    } else {
        Err(format!("{claim} is not accepted: {accepted} is"))
    }
}

/// Whether `claim`, with its version or the start of it, names `whole`.
fn is_start(claim: &str, whole: &str) -> bool {
    intent_name(claim) == intent_name(whole) && whole.starts_with(claim)
}

/// The one spot of `found` that `on` names, or why there is none.
pub fn spot(on: &On, found: &[Spot]) -> Result<Spot, NoSpot> {
    let (component, place, repository) = match on {
        On::Whole(spot) => return Ok(spot.clone()),
        On::Named {
            component,
            place,
            repository,
        } => (component, place, repository.as_ref()),
    };
    let named: BTreeSet<&Spot> = found
        .iter()
        .filter(|spot| {
            let (At::Channel(at) | At::Installation(at)) = &spot.at;
            spot.component == *component
                && at == place
                && repository.is_none_or(|repository| spot.repository == *repository)
        })
        .collect();
    let mut named: Vec<Spot> = named.into_iter().cloned().collect();
    match named.len() {
        0 => Err(NoSpot::Nowhere),
        1 => Ok(named.remove(0)),
        _ => Err(NoSpot::Several(named)),
    }
}

/// The spot of `on`, which is whole or in `spots`.
fn spot_of(on: &On, spots: &BTreeMap<On, Spot>) -> Option<Spot> {
    match on {
        On::Whole(spot) => Some(spot.clone()),
        On::Named { .. } => spots.get(on).cloned(),
    }
}

/// The target of `milestone` that stays for `claim` at `spot`: the same place
/// and the same version of the claim.
fn staying<'a>(milestone: &'a Milestone, claim: &str, spot: &Spot) -> Option<&'a Target> {
    milestone.targets.iter().find(|held| {
        let is_version = held.claim().is_some_and(|whole| is_start(claim, whole));
        is_version && held.asks_as(&runs(String::new(), claim.to_owned(), spot.clone()))
    })
}

/// Each claim of `asked`, as the file has it, that Boom is asked about, where
/// `spots` has each place by its name: all but those of a target that stays.
pub fn claims_to_ask(
    standing: &Standing,
    asked: &Asked,
    spots: &BTreeMap<On, Spot>,
) -> BTreeSet<String> {
    let mut claims = BTreeSet::new();
    let makes = asked.makes.iter().map(|make| (None, &make.targets));
    let changes = asked
        .changes
        .iter()
        .filter_map(|change| match &change.what {
            What::Set {
                targets: Some(targets),
                ..
            } => Some((named(standing, &change.milestone).ok(), targets)),
            What::Set { .. } | What::Drop => None,
        });
    for (held, targets) in makes.chain(changes) {
        for target in targets {
            let AskedTarget::Work { claim, on } = target else {
                continue;
            };
            let spot = spot_of(on, spots);
            let stays = held
                .zip(spot)
                .is_some_and(|(held, spot)| staying(held, claim, &spot).is_some());
            if !stays {
                claims.insert(claim.clone());
            }
        }
    }
    claims
}

/// `asked`, a target of `milestone` where one stands, whole and with no id yet.
fn whole(
    asked: &AskedTarget,
    milestone: Option<&Milestone>,
    facts: &Facts,
) -> Result<Target, String> {
    match asked {
        AskedTarget::Words { words, by } => Ok(Target::Words {
            id: String::new(),
            words: words.clone(),
            by: match by {
                By::Signer => facts.signer.clone(),
                By::Member(member) => member.clone(),
            },
        }),
        AskedTarget::Work { claim, on } => {
            let spot = spot_of(on, &facts.spots)
                .ok_or_else(|| format!("nothing says where the work of {claim} must run"))?;
            let stays = milestone.and_then(|held| staying(held, claim, &spot));
            let claim = stays
                .and_then(Target::claim)
                .or_else(|| facts.claims.get(claim).map(String::as_str))
                .ok_or_else(|| format!("nothing says whether {claim} is accepted"))?;
            Ok(runs(String::new(), claim.to_owned(), spot))
        }
    }
}

/// `asked`, the targets of the milestone `name`, each whole, where no two ask
/// one thing. `milestone` is the one that stands, if one does.
fn all_whole(
    name: &str,
    asked: &[AskedTarget],
    milestone: Option<&Milestone>,
    facts: &Facts,
) -> Result<Vec<Target>, String> {
    let mut targets: Vec<Target> = Vec::new();
    for each in asked {
        let target = whole(each, milestone, facts)?;
        if targets.iter().any(|other| other.asks_as(&target)) {
            return Err(twice(name, said(each)));
        }
        targets.push(target);
    }
    Ok(targets)
}

/// `target` under `id`.
fn under(target: Target, id: String) -> Target {
    match target {
        Target::Channel {
            claim,
            repository,
            component,
            channel,
            ..
        } => Target::Channel {
            id,
            claim,
            repository,
            component,
            channel,
        },
        Target::Installation {
            claim,
            repository,
            component,
            installation,
            ..
        } => Target::Installation {
            id,
            claim,
            repository,
            component,
            installation,
        },
        Target::Words { words, by, .. } => Target::Words { id, words, by },
    }
}

/// Puts `milestone` in `order` after `after`, or first.
fn put(order: &mut Vec<String>, milestone: &str, after: Option<&String>) {
    order.retain(|held| held != milestone);
    let at = after.and_then(|after| order.iter().position(|held| held == after));
    order.insert(at.map_or(0, |at| at + 1), milestone.to_owned());
}

/// The changes of the act, in its order; empty where nothing changes. `ids`
/// gives the id of each new milestone and target. [`may_ask`] took `asked` on
/// `standing` before.
pub fn changes(
    standing: &Standing,
    asked: &Asked,
    facts: &Facts,
    ids: &mut dyn FnMut() -> Result<String, String>,
) -> Result<Vec<MilestoneChange>, String> {
    let mut changes = Vec::new();
    let mut order: Vec<String> = held(standing).map(|held| held.milestone.clone()).collect();
    let mut made: Vec<String> = Vec::new();
    for make in &asked.makes {
        let id = ids()?;
        let after = match &make.place {
            Some(Place::First) => None,
            Some(Place::After(after)) => Some(id_of(standing, asked, &made, after)?),
            None => made.last().or(order.last()).cloned(),
        };
        let mut targets = Vec::new();
        for target in all_whole(&make.name, &make.targets, None, facts)? {
            targets.push(under(target, ids()?));
        }
        put(&mut order, &id, after.as_ref());
        made.push(id.clone());
        changes.push(MilestoneChange::Make {
            milestone: NewMilestone {
                milestone: id,
                name: make.name.clone(),
                says: make.says.clone(),
                targets,
            },
            after,
        });
    }
    for change in &asked.changes {
        let held = named(standing, &change.milestone).map_err(|refusal| refusal.words)?;
        let milestone = held.milestone.clone();
        let (name, says, targets, place) = match &change.what {
            What::Drop => {
                order.retain(|each| *each != milestone);
                changes.push(MilestoneChange::Drop { milestone });
                continue;
            }
            What::Set {
                name,
                says,
                targets,
                place,
            } => (name, says, targets, place),
        };
        let (name, says) = (
            name.as_ref().unwrap_or(&held.name),
            says.as_ref().unwrap_or(&held.says),
        );
        if (name, says) != (&held.name, &held.says) {
            changes.push(MilestoneChange::Describe {
                milestone: milestone.clone(),
                name: name.clone(),
                says: says.clone(),
            });
        }
        if let Some(targets) = targets {
            changes.extend(of_targets(held, targets, facts, ids)?);
        }
        let Some(place) = place else {
            continue;
        };
        let after = match place {
            Place::First => None,
            Place::After(after) => Some(id_of(standing, asked, &made, after)?),
        };
        let at = order.iter().position(|each| *each == milestone);
        let before = at.and_then(|at| at.checked_sub(1)).map(|at| &order[at]);
        if before != after.as_ref() {
            put(&mut order, &milestone, after.as_ref());
            changes.push(MilestoneChange::Move { milestone, after });
        }
    }
    Ok(changes)
}

/// The id of the milestone that `after` names, where `made` has the id of each
/// that the file made so far.
fn id_of(
    standing: &Standing,
    asked: &Asked,
    made: &[String],
    after: &str,
) -> Result<String, String> {
    match anchor(standing, asked, after).map_err(|refusal| refusal.words)? {
        Anchor::Stands(held) => Ok(held.milestone.clone()),
        Anchor::Made(number) => made
            .get(number)
            .cloned()
            .ok_or_else(|| format!("the file makes {after} later")),
    }
}

/// What makes `asked` the whole list of targets of `held`: each that it lacks
/// taken off, then each new one added.
fn of_targets(
    held: &Milestone,
    asked: &[AskedTarget],
    facts: &Facts,
    ids: &mut dyn FnMut() -> Result<String, String>,
) -> Result<Vec<MilestoneChange>, String> {
    let targets = all_whole(&held.name, asked, Some(held), facts)?;
    let stays =
        |own: &Target, target: &Target| own.asks_as(target) && own.claim() == target.claim();
    let mut changes = Vec::new();
    for own in &held.targets {
        if !targets.iter().any(|target| stays(own, target)) {
            changes.push(MilestoneChange::RemoveTarget {
                milestone: held.milestone.clone(),
                target: own.id().to_owned(),
            });
        }
    }
    for target in targets {
        if !held.targets.iter().any(|own| stays(own, &target)) {
            changes.push(MilestoneChange::AddTarget {
                milestone: held.milestone.clone(),
                target: under(target, ids()?),
            });
        }
    }
    Ok(changes)
}

/// The sentences of `targets`, each on a line of its own.
fn sentences(targets: &[&Target]) -> String {
    let words = targets.iter().filter_map(|target| match target {
        Target::Words { words, .. } => Some(format!("\n{words}")),
        Target::Channel { .. } | Target::Installation { .. } => None,
    });
    words.collect()
}

/// The target of `milestone` that the end of one in words names, by `words`,
/// its sentence or the start of it, or the one open target in words where there
/// are none; or why none or several. Words that name only a target that ended,
/// or a target's claim, give that one, which the judge refuses to end.
pub fn to_end<'a>(milestone: &'a Milestone, words: Option<&str>) -> Result<&'a Target, String> {
    let name = &milestone.name;
    let begins = |target: &Target| match (words, target) {
        (None, Target::Words { .. }) => true,
        (None, _) => false,
        (Some(said), Target::Words { words, .. }) => words.starts_with(said),
        (Some(said), _) => target.claim().is_some_and(|claim| claim.starts_with(said)),
    };
    let named: Vec<&Target> = milestone.targets.iter().filter(|each| begins(each)).collect();
    let open: Vec<&Target> = named
        .iter()
        .filter(|target| {
            matches!(target, Target::Words { .. }) && !milestone.ended.contains(target.id())
        })
        .copied()
        .collect();
    let exact = open.iter().find(|target| {
        matches!(target, Target::Words { words: whole, .. } if Some(whole.as_str()) == words)
    });
    if let Some(exact) = exact {
        return Ok(exact);
    }
    match (&open[..], &named[..], words) {
        ([one], _, _) => Ok(one),
        ([_, ..], _, _) => Err(format!(
            "{name} has {} open targets in words, so say which one, by its start:{}",
            open.len(),
            sentences(&open)
        )),
        ([], [first, ..], Some(_)) => Ok(first),
        ([], [_, ..], None) => Err(format!("each target in words of {name} has ended")),
        ([], [], Some(words)) => Err(format!("{name} has no target that begins \"{words}\"")),
        ([], [], None) => Err(format!(
            "{name} has no target in words: what runs meets each of its targets"
        )),
    }
}
