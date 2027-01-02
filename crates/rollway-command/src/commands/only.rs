//! The bolts that `rollway approve --only` names: each found among those that wait by
//! the rules, and put with its part's owner into the yeses that take them, one for each
//! part. A name that gives no such bolt is refused, and so is a yes that would be signed
//! as one for the whole part, before any key is asked
//! (a-proposal-takes-a-yes-for-each-owners-part;
//! a-wait-or-a-failure-shows-where-the-person-acted).

use std::collections::BTreeSet;

use rollway_rules::{Does, NotNamed, Proposal, Standing, WaitingBolt, WaitingBolts, WorkBolt};

use super::answer::{listed, part_words};
use super::{next_command, Host, Refused, PLAN};
use crate::sheet;

/// A yes of one part for the bolts that were named of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OnlyOf {
    /// The part's owner, or none for the part of no owner.
    pub owner: Option<String>,
    /// The bolts, by their ids, in the order of the proposal.
    pub bolts: Vec<String>,
    /// The units of theirs that the yes names, by their ids.
    pub units: BTreeSet<String>,
}

/// The yeses for the bolts `names` of the proposal `id` of `standing`, which waits, in
/// the order of its parts: of the part of `part` alone where it is given.
pub(super) fn yeses(
    host: &Host,
    standing: &Standing,
    id: &str,
    names: &[String],
    part: Option<&Option<String>>,
) -> Result<Vec<OnlyOf>, Refused> {
    let waiting = standing.waiting_bolts(id).unwrap_or_default();
    let last = standing.proposal(id).map(Proposal::last_change);
    let parts = standing.parts(id, last.unwrap_or_default());
    let parts = parts.unwrap_or_default();
    let whole = Whole {
        host,
        id,
        start: sheet::start_of(standing, id),
        is_one_of_several: parts.len() > 1,
    };
    let mut named: Vec<&WaitingBolt> = Vec::new();
    for name in names {
        let bolt = waiting.named(name);
        let bolt = bolt.map_err(|why| not_named(&whole, name, &waiting, &why))?;
        if !named.contains(&bolt) {
            named.push(bolt);
        }
    }
    let mut yeses = Vec::new();
    for bolt in &named {
        owner_of(&whole, bolt, part)?;
    }
    for of in &parts {
        let is_of = |bolt: &&&WaitingBolt| match part {
            Some(owner) => of.owner == *owner,
            None => bolt.owners[0].owner == of.owner,
        };
        let in_order = waiting.bolts.iter().filter(|bolt| named.contains(bolt));
        let bolts: Vec<&WaitingBolt> = in_order.filter(|bolt| is_of(&bolt)).collect();
        if bolts.is_empty() {
            continue;
        }
        let owners = bolts.iter().flat_map(|bolt| &bolt.owners);
        let own = owners.filter(|own| own.owner == of.owner);
        let units: BTreeSet<String> = own.flat_map(|own| own.units.iter().cloned()).collect();
        let is_in = |bolt: Option<&String>| {
            bolt.is_some_and(|bolt| bolts.iter().any(|named| named.bolt == *bolt))
        };
        let mut staying = of.units.iter().filter(|unit| unit.does != Does::Drop);
        if staying.all(|unit| units.contains(&unit.id)) {
            let beside = of.units.iter().filter(|unit| unit.does == Does::Drop);
            let beside = beside.filter(|unit| !is_in(unit.bolt.as_ref()));
            let mut named: Vec<String> = Vec::new();
            for unit in beside {
                let bolt = waiting.bolts.iter();
                let bolt = bolt
                    .clone()
                    .find(|bolt| Some(&bolt.bolt) == unit.bolt.as_ref());
                let words = bolt.map_or_else(
                    || format!("the unit {}", unit.name),
                    |bolt| bolt.name.clone(),
                );
                if !named.contains(&words) {
                    named.push(words);
                }
            }
            if !named.is_empty() {
                let approve = whole.approve(of.owner.as_deref());
                return Err(Refused::NotFound {
                    words: format!(
                        "a yes for {} would be signed as one for all of {}, and would take {} too, which it can't name: `{approve}` takes all of it",
                        names_of(&bolts),
                        part_words(of.owner.as_deref()),
                        listed(&named),
                    ),
                    next: vec![whole.command(of.owner.as_deref())],
                });
            }
        }
        yeses.push(OnlyOf {
            owner: of.owner.clone(),
            bolts: bolts.iter().map(|bolt| bolt.bolt.clone()).collect(),
            units,
        });
    }
    Ok(yeses)
}

/// How a member approves all of the proposal `id`, or of one part of it.
struct Whole<'a> {
    host: &'a Host,
    id: &'a str,
    /// The start of its id, where a command has to name it.
    start: Option<&'a str>,
    is_one_of_several: bool,
}

impl Whole<'_> {
    /// The command that approves the part of `owner`, with no drive.
    fn command(&self, owner: Option<&str>) -> String {
        let start = self.start.map(|start| format!(" {start}"));
        let part = self
            .is_one_of_several
            .then(|| format!(" --part {}", owner.unwrap_or("none")));
        format!(
            "rollway approve{}{}",
            start.unwrap_or_default(),
            part.unwrap_or_default()
        )
    }

    /// The same, as a person runs it.
    fn approve(&self, owner: Option<&str>) -> String {
        next_command(self.host, &self.command(owner))
    }

    fn show(&self) -> Vec<String> {
        vec![format!("rollway show {}", self.id)]
    }
}

/// The names of `bolts`, in words.
fn names_of(bolts: &[&WaitingBolt]) -> String {
    let names: Vec<String> = bolts.iter().map(|bolt| bolt.name.clone()).collect();
    listed(&names)
}

/// That the yes for `bolt` has one part: the part of `part` where it is given, in which
/// the bolt has a unit to name, and else the one that the bolt is in.
fn owner_of(
    whole: &Whole<'_>,
    bolt: &WaitingBolt,
    part: Option<&Option<String>>,
) -> Result<(), Refused> {
    let name = &bolt.name;
    let owners: Vec<String> = bolt
        .owners
        .iter()
        .map(|own| own.owner.as_deref().unwrap_or("none").to_owned())
        .collect();
    let next = whole.show();
    let Some(part) = part else {
        if owners.len() == 1 {
            return Ok(());
        }
        return Err(Refused::Ambiguous {
            words: format!(
                "the bolt {name} is in {} parts, of {}: name the part that this approves with --part <member>, or --part none for the part of no owner",
                owners.len(),
                listed(&owners)
            ),
            next,
        });
    };
    let whose = part_words(part.as_deref());
    match bolt.owners.iter().find(|own| own.owner == *part) {
        Some(own) if !own.units.is_empty() => Ok(()),
        Some(_) => Err(only_whole(
            whole,
            bolt,
            part.as_deref(),
            &format!(" in {whose}"),
        )),
        None => Err(Refused::NotFound {
            words: format!(
                "the bolt {name} is not in {whose}: it is in the part of {}",
                listed(&owners)
            ),
            next,
        }),
    }
}

/// The refusal of `bolt`, which only loses units `of_it` the proposal, and which a yes to
/// the whole part of `owner` takes.
fn only_whole(whole: &Whole<'_>, bolt: &WaitingBolt, owner: Option<&str>, of_it: &str) -> Refused {
    Refused::NotFound {
        words: format!(
            "the bolt {} only loses units{of_it}, so no yes can name it alone: `{}` takes it with all the rest",
            bolt.name,
            whole.approve(owner)
        ),
        next: vec![whole.command(owner)],
    }
}

/// The refusal of `name`, which `--only` gives for a bolt of the proposal, with what it
/// can give.
fn not_named(whole: &Whole<'_>, name: &str, waiting: &WaitingBolts, why: &NotNamed<'_>) -> Refused {
    // The name came from a command line, and a title can hold anything.
    let given = sheet::shown(name);
    let waits: Vec<String> = waiting
        .bolts
        .iter()
        .map(|bolt| {
            let same = waiting.bolts.iter().filter(|other| other.name == bolt.name);
            if same.count() > 1 {
                qualified(bolt)
            } else {
                bolt.name.clone()
            }
        })
        .collect();
    let waits = match &waits[..] {
        [] => "no bolt of it waits".to_owned(),
        [one] => format!("one bolt waits, {one}"),
        several => format!("the bolts that wait are {}", listed(several)),
    };
    match why {
        NotNamed::Unknown => Refused::NotFound {
            words: format!(
                "no bolt of this proposal has the name {given:?}, which --only takes as the sheet gives it: {waits}"
            ),
            next: whole.show(),
        },
        NotNamed::IsWork(WorkBolt { name, .. }) => Refused::NotFound {
            words: format!("the bolt {name} is work already: {waits}"),
            next: vec![PLAN.to_owned()],
        },
        NotNamed::Several(several) => {
            let each: Vec<String> = several.iter().map(|bolt| qualified(bolt)).collect();
            Refused::Ambiguous {
                words: format!(
                    "{} bolts have the name {given}: name one as {}",
                    several.len(),
                    each.join(" or ")
                ),
                next: whole.show(),
            }
        }
        NotNamed::OnlyWhole(bolt) => only_whole(whole, bolt, bolt.owners[0].owner.as_deref(), ""),
    }
}

/// The name of `bolt` after its repository, which `--only` takes too.
fn qualified(bolt: &WaitingBolt) -> String {
    format!("{}:{}", bolt.repository, bolt.name)
}
