//! A member's answer to one part of a waiting proposal. A yes is for the bolts that
//! its units are in, each whole, and a bolt is work once each owner with a unit in it
//! said yes to it as it stands, while the rest waits. A send back takes away each yes
//! that made no work, and a drop takes its part's units out
//! (a-proposal-takes-a-yes-for-each-owners-part;
//! a-parts-answer-stands-while-its-part-is-as-the-answer-read-it;
//! a-dropped-parts-work-stays-out-of-the-plan).

use std::collections::{BTreeMap, BTreeSet};

use crate::act::{Answer, AnswerPart};
use crate::changes;
use crate::judge::waits_known;
use crate::milestones::{self, Offered};
use crate::parts::{part_words, without};
use crate::plan::{Plan, Standing};
use crate::proposal::{
    Does, How, PartAnswer, Proposal, ProposalPart, ProposalState, Settled, Share, ShareYes,
};
use crate::proposing::{check, claims_agree, named_units, not_waiting, read_change, unknown, View};
use crate::shares::{found_by, Owner, Reading};
use crate::signed::{has_read_each_no, part_as_read, proposal_as_read, unchanged};
use crate::tries::drop_empty;
use crate::verdict::{Refusal, Rule};

/// A member's answer to one part of a waiting proposal.
///
/// A yes is held to the proposal and to the part by the hashes that they had at the
/// change that it names, and each of its bolts must be as it was there. A drop is held
/// to both as the last change leaves them. A send back is held to nothing of the
/// proposal, and counts where the proposal has no such part.
pub(crate) fn answer_part(standing: &mut Standing, answer: &AnswerPart) -> Result<(), Refusal> {
    let mut proposals = standing.proposals.iter();
    let Some(index) = proposals.position(|proposal| proposal.proposal == answer.proposal) else {
        return Err(unknown(&answer.proposal));
    };
    let proposal = &standing.proposals[index];
    if !proposal.waits() {
        return Err(not_waiting(proposal));
    }
    read_change(proposal, answer.changes)?;
    match answer.answer {
        Answer::Approved => approve(standing, index, answer),
        Answer::SentBack => send_back(standing, index, answer),
        Answer::Dropped => drop_part(standing, index, answer),
    }
}

/// `answer` as its proposal keeps it, where it reads the change `changes`.
fn kept(answer: &AnswerPart, changes: u64) -> PartAnswer {
    PartAnswer {
        owner: answer.owner.clone(),
        answer: answer.answer,
        changes,
        part_hash: answer.part_hash.clone(),
    }
}

/// That a send back or a drop, as `at` names its part, names no unit.
fn names_none(answer: &AnswerPart, at: &str) -> Result<(), Refusal> {
    let Some(unit) = answer.units.first() else {
        return Ok(());
    };
    Err(Refusal::new(
        Rule::AnswerUnitsDiffer,
        format!(
            "a send back or a drop of {at} names no unit, and the answer names unit {}",
            unit.unit
        ),
    ))
}

/// The part that `answer` names among `parts`, those of the proposal at the change
/// `at`.
fn part_named<'a>(
    parts: &'a [ProposalPart],
    answer: &AnswerPart,
    at: u64,
) -> Result<&'a ProposalPart, Refusal> {
    let mut each = parts.iter();
    each.find(|part| part.owner == answer.owner).ok_or_else(|| {
        let owners: Vec<String> = parts
            .iter()
            .map(|part| part_words(part.owner.as_deref()))
            .collect();
        Refusal::new(
            Rule::PartUnknown,
            format!(
                "proposal {} at change {at} has no {}: its parts are {}",
                answer.proposal,
                part_words(answer.owner.as_deref()).trim_start_matches("the "),
                owners.join(" and ")
            ),
        )
    })
}

/// The part that `answer` names, in words, at the change `at`.
fn at_change(answer: &AnswerPart, at: u64) -> String {
    format!(
        "{} of proposal {} at change {at}",
        part_words(answer.owner.as_deref()),
        answer.proposal
    )
}

/// A yes: the shares that it is for are approved by its part's owner, and each share
/// that is then ready is work.
fn approve(standing: &mut Standing, index: usize, answer: &AnswerPart) -> Result<(), Refusal> {
    let plan = &standing.plan;
    let proposal = &standing.proposals[index];
    let last = proposal.last_change();
    let then = Reading::of(proposal, plan, answer.changes);
    let later = (answer.changes != last).then(|| Reading::of(proposal, plan, last));
    let now = later.as_ref().unwrap_or(&then);

    proposal_as_read(proposal, &then.whole, answer.changes, &answer.proposal_hash)?;
    has_read_each_no(proposal, answer)?;
    let part = part_named(&then.whole_parts, answer, answer.changes)?;
    part_as_read(&answer.proposal, part, &answer.part_hash)?;

    let mut yeses = now.yeses(proposal);
    let shares = shares_of_yes(proposal, plan, (&then, now), part, answer)?;
    let has_yes = |share: &Share| {
        let standing = now.standing(&yeses);
        standing.contains(&(share, &answer.owner))
    };
    leaves_out_none(plan, now, &shares, &answer.owner, has_yes)?;

    yeses.retain(|yes| yes.owner != answer.owner || !shares.contains(&yes.share));
    yeses.extend(shares.iter().filter_map(|share| {
        Some(ShareYes {
            owner: answer.owner.clone(),
            share: share.clone(),
            hash: now.hash(share)?,
        })
    }));
    let mut next = proposal.clone();
    next.member_signed = true;
    // A send back waits for the planner until each share of the part has a yes.
    let has_all = {
        let standing = now.standing(&yeses);
        let mut own = now.shares_of(&answer.owner);
        own.all(|share| standing.contains(&(share, &answer.owner)))
    };
    next.answers
        .retain(|held| held.owner != answer.owner || (held.answer == Answer::SentBack && !has_all));
    next.answers.push(kept(answer, answer.changes));
    next.yeses = yeses;
    settle(standing, index, next, now, Some(answer.changes))
}

/// The shares that the yes `answer` is for, by what it names of `part`, the part at
/// the change that it read: `then` is the proposal there, and `now` at its last
/// change.
fn shares_of_yes(
    proposal: &Proposal,
    plan: &Plan,
    (then, now): (&Reading, &Reading),
    part: &ProposalPart,
    answer: &AnswerPart,
) -> Result<BTreeSet<Share>, Refusal> {
    let at = at_change(answer, answer.changes);
    let named = named_units(&answer.units)?;
    let staying: BTreeMap<&str, _> = part
        .units
        .iter()
        .filter(|unit| unit.does != Does::Drop)
        .map(|unit| (unit.id.as_str(), unit))
        .collect();
    for (unit, claims) in &named {
        let Some(unit) = staying.get(unit) else {
            return Err(Refusal::new(
                Rule::AnswerUnitsDiffer,
                format!("the approval names unit {unit}, which {at} does not add, change or move"),
            ));
        };
        claims_agree(unit, claims, &at)?;
    }

    // One that is work already is passed over, as where two members approve one bolt.
    let is_work = |unit: &str| !now.view.units.contains_key(unit) && proposal.settled_as_work(unit);
    let mut shares: BTreeSet<Share> = named
        .keys()
        .filter(|unit| !is_work(unit))
        .filter_map(|unit| then.share(plan, unit))
        .collect();
    let is_named = |unit: &str| named.contains_key(unit);
    for share in &shares {
        let mut own = then.own(share, &answer.owner);
        let left = own.find(|unit| unit.does != Does::Drop && !is_named(&unit.id));
        if let Some(left) = left {
            return Err(Refusal::new(
                Rule::AnswerUnitsDiffer,
                format!(
                    "the approval names {} and does not name unit {} ({}), which {at} adds, changes or moves in it: a yes takes a bolt whole",
                    then.words(share), left.id, left.name
                ),
            ));
        }
    }
    let mut waited = then.parts.iter().filter(|part| part.owner == answer.owner);
    let left = waited.find_map(|part| {
        let mut units = part.units.iter();
        units.find(|unit| unit.does != Does::Drop && !is_named(&unit.id))
    });
    if let Some(left) = left.filter(|_| named.is_empty()) {
        return Err(Refusal::new(
            Rule::AnswerUnitsDiffer,
            format!(
                "the approval does not name unit {} ({}), which {at} adds, changes or moves",
                left.id, left.name
            ),
        ));
    }
    if left.is_none() {
        let own = then.shares_of(&answer.owner);
        let only_drops = own.filter(|share| {
            let mut units = then.own(share, &answer.owner);
            units.all(|unit| unit.does == Does::Drop)
        });
        let waits = only_drops.filter(|share| {
            let mut units = then.own(share, &answer.owner);
            units.any(|unit| !is_work(&unit.id))
        });
        shares.extend(waits.cloned());
    }
    if shares.is_empty() {
        return Err(Refusal::new(
            Rule::BoltAlreadyWork,
            format!(
                "{}: each unit that the approval names is in the plan, and nothing else of {at} waits for this yes",
                work_words(proposal, plan, named.keys().copied())
            ),
        ));
    }
    if let Some(changed) = shares
        .iter()
        .find(|share| then.hash(share) != now.hash(share))
    {
        return Err(Refusal::new(
            Rule::ProposalChangedSince,
            format!(
                "{} of proposal {} is not as the maker of this answer read it: they read it at change {}, and the last change is {}; read it again",
                then.words(changed),
                proposal.proposal,
                answer.changes,
                proposal.last_change()
            ),
        ));
    }
    Ok(shares)
}

/// The bolts of `units` that are work already, in words.
fn work_words<'a>(
    proposal: &Proposal,
    plan: &Plan,
    units: impl Iterator<Item = &'a str>,
) -> String {
    let held = units.filter_map(|unit| plan.unit(unit));
    let bolts: BTreeSet<&str> = held.filter_map(|unit| unit.bolt.as_deref()).collect();
    let words: Vec<String> = bolts
        .iter()
        .map(|id| {
            let name = plan.bolt(id).map_or("", |bolt| &bolt.name);
            format!("bolt {id} ({name})")
        })
        .collect();
    match words.len() {
        0 => format!(
            "what this names of proposal {} is work already",
            proposal.proposal
        ),
        1 => format!("{} is work already", words[0]),
        _ => format!("{} are work already", words.join(" and ")),
    }
}

/// That no unit of `shares`, those of a yes of the part of `owner`, waits for a share
/// of that part that the yes leaves out and that `has_yes` says has none. Each that it
/// leaves out is named at once.
fn leaves_out_none(
    plan: &Plan,
    now: &Reading,
    shares: &BTreeSet<Share>,
    owner: &Owner,
    has_yes: impl Fn(&Share) -> bool,
) -> Result<(), Refusal> {
    let own: BTreeSet<&Share> = now.shares_of(owner).collect();
    let mut left_out: BTreeMap<Share, &Share> = BTreeMap::new();
    for share in shares {
        for on in now.waits_for(plan, share) {
            if own.contains(&on) && !shares.contains(&on) && !has_yes(&on) {
                left_out.entry(on).or_insert(share);
            }
        }
    }
    if left_out.is_empty() {
        return Ok(());
    }
    let each: Vec<String> = left_out
        .iter()
        .map(|(on, share)| format!("{}, which {} waits for", now.words(on), now.words(share)))
        .collect();
    let too = if each.len() == 1 { "it" } else { "each" };
    Err(Refusal::new(
        Rule::BoltLeftOut,
        format!(
            "the approval leaves out {}: approve {too} too, or leave out what waits for it",
            each.join(", and ")
        ),
    ))
}

/// A send back: it takes away each yes that made no work, whoever gave it and
/// whichever part it is for, and leaves what is work.
fn send_back(standing: &mut Standing, index: usize, answer: &AnswerPart) -> Result<(), Refusal> {
    let proposal = &mut standing.proposals[index];
    let last = proposal.last_change();
    names_none(answer, &at_change(answer, last))?;
    proposal.member_signed = true;
    proposal.yeses = Vec::new();
    take_no(proposal, kept(answer, last));
    Ok(())
}

/// Keeps `no`, a send back or a drop, in place of its owner's answers before it. A yes
/// of another part goes where nothing of it is left: no share has it, and it made no
/// work.
fn take_no(proposal: &mut Proposal, no: PartAnswer) {
    let (yeses, settled) = (&proposal.yeses, &proposal.settled);
    let made_work = |owner: &Owner| {
        let mut work = settled.iter().filter(|settled| settled.how == How::Work);
        work.any(|work| work.owners.contains(owner))
    };
    proposal.answers.retain(|held| {
        let is_left = held.answer != Answer::Approved
            || yeses.iter().any(|yes| yes.owner == held.owner)
            || made_work(&held.owner);
        held.owner != no.owner && is_left
    });
    proposal.answers.push(no);
}

/// A drop: each unit of its part that waits leaves the proposal, and so does each bolt
/// that has nothing left to do. A yes stays where it stood and its part had none of
/// those units in that bolt.
fn drop_part(standing: &mut Standing, index: usize, answer: &AnswerPart) -> Result<(), Refusal> {
    let proposal = &standing.proposals[index];
    unchanged(
        standing,
        proposal,
        &answer.proposal_hash,
        Some(answer.changes),
    )?;
    has_read_each_no(proposal, answer)?;
    let plan = &standing.plan;
    let last = proposal.last_change();
    let now = Reading::of(proposal, plan, last);
    let part = part_named(&now.parts, answer, last)?;
    let mut whole = now.whole_parts.iter();
    if let Some(whole) = whole.find(|whole| whole.owner == answer.owner) {
        part_as_read(&answer.proposal, whole, &answer.part_hash)?;
    }
    names_none(answer, &at_change(answer, last))?;

    let dropped: BTreeSet<&str> = part.units.iter().map(|unit| unit.id.as_str()).collect();
    let left = without(&now.view, &dropped);
    let after = left.leaves(plan);
    for unit in left.staying().filter_map(|unit| after.unit(&unit.id)) {
        waits_known(&after, unit)?;
    }

    let stood = now.yeses(proposal);
    let standing_yeses = now.standing(&stood);
    let stays = |yes: &&ShareYes| {
        let mut own = now.own(&yes.share, &yes.owner);
        standing_yeses.contains(&(&yes.share, &yes.owner))
            && !own.any(|unit| dropped.contains(unit.id.as_str()))
    };
    let stay: Vec<ShareYes> = stood.iter().filter(stays).cloned().collect();

    let of_part = View {
        bolts: Vec::new(),
        units: part
            .units
            .iter()
            .map(|unit| (unit.id.clone(), unit.clone()))
            .collect(),
        no_work: Vec::new(),
        milestones: Offered::default(),
    };
    let mut next = proposal.clone();
    next.member_signed = true;
    next.settled.push(Settled {
        changes: last,
        how: How::Dropped,
        owners: vec![answer.owner.clone()],
        bolts: now
            .view
            .bolts
            .iter()
            .filter(|bolt| !left.bolts.contains(bolt))
            .map(|bolt| bolt.bolt.clone())
            .collect(),
        units: dropped.iter().map(|unit| (*unit).to_owned()).collect(),
        found: changes::found(&of_part, plan),
    });
    let rest = Reading::of(&next, plan, last);
    next.yeses = stay
        .into_iter()
        .filter_map(|yes| {
            let hash = rest.hash(&yes.share)?;
            Some(ShareYes { hash, ..yes })
        })
        .collect();
    take_no(&mut next, kept(answer, last));
    settle(standing, index, next, &rest, None)
}

/// Keeps `next`, the proposal at `index` of `standing` with an answer taken, where
/// `now` reads what waits of it. Each share that is ready becomes work, in one check
/// and one step, and the proposal ends once nothing of it waits. `read` is the change
/// that a yes read: one that ends the proposal must have read the last. Nothing
/// changes where this is refused.
fn settle(
    standing: &mut Standing,
    index: usize,
    mut next: Proposal,
    now: &Reading,
    read: Option<u64>,
) -> Result<(), Refusal> {
    let plan = &standing.plan;
    let last = next.last_change();
    let ready = now.ready(plan, &next.yeses);
    let ends = now.shares().all(|share| ready.contains(share));
    let is_approved = !ready.is_empty() || next.has_work();
    if ends && read.is_some_and(|read| read != last) {
        return Err(Refusal::new(
            Rule::ProposalChangedSince,
            format!(
                "proposal {} ends with this answer, and its maker read it at change {}, not at its last, {last}; read it again",
                next.proposal,
                read.unwrap_or_default()
            ),
        ));
    }
    let view = now.of_shares(&ready, ends && is_approved);
    check(plan, &view, &next.repositories)?;
    if ends {
        let rest = changes::found(&now.view, plan);
        next.found = Some(rest);
    }
    if !ready.is_empty() {
        let mut owners: Vec<Owner> = Vec::new();
        for owner in ready.iter().flat_map(|share| now.owners(share)) {
            if !owners.contains(&owner) {
                owners.push(owner);
            }
        }
        owners.sort_by_key(|owner| (owner.is_none(), owner.clone()));
        let of_shares = ready.iter().filter_map(|share| match share {
            Share::Bolt(bolt) => Some(bolt.clone()),
            Share::Unit(_) => None,
        });
        let named = view.bolts.iter().map(|bolt| bolt.bolt.clone());
        let bolts: BTreeSet<String> = named.chain(of_shares).collect();
        next.settled.push(Settled {
            changes: last,
            how: How::Work,
            owners,
            bolts: bolts.into_iter().collect(),
            units: view.units.keys().cloned().collect(),
            found: changes::found(&view, plan),
        });
    }
    next.yeses.retain(|yes| !ready.contains(&yes.share));
    if ends {
        let rest = next.found.take().unwrap_or_default();
        next.found = Some(found_by(&next.settled, rest));
        next.yeses = Vec::new();
        next.state = if is_approved {
            ProposalState::Approved
        } else {
            ProposalState::Dropped
        };
    }

    standing.plan = view.leaves(&standing.plan);
    for place in milestones::take_offer(standing, &view.milestones) {
        if !next.left_out.contains(&place) {
            next.left_out.push(place);
        }
    }
    let emptied = emptied(&next, &standing.plan);
    standing.proposals[index] = next;
    drop_empty(standing, &emptied);
    Ok(())
}

/// The bolts that the answers of `proposal` took a unit out of, where `plan` holds
/// that unit in them no more. One that was spared, since work was still to come into
/// it, is among them again at the next answer.
pub(crate) fn emptied(proposal: &Proposal, plan: &Plan) -> BTreeSet<String> {
    let work = proposal.settled.iter().filter(|each| each.how == How::Work);
    let units = work.flat_map(|each| each.units.iter().filter_map(|id| each.found.unit(id)));
    let left = units.filter_map(|was| {
        let held = plan.unit(&was.id)?;
        let is_out = !held.in_work() || held.bolt != was.bolt;
        was.bolt.clone().filter(|_| is_out)
    });
    left.collect()
}
