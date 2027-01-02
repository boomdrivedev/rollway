//! The one form of a signed act in Rollway's store, `rollway-act/1`: the bytes
//! that a member signs, the hash of a proposal, of a part and of a next
//! elaboration, the making of an act and its check. The command line and the cloud call this one maker and
//! this one check, so no two tools write or read the form apart
//! (a-rule-two-tools-apply-has-one-owner).
//!
//! An act names the drive, what it is about by its hash (the proposal and
//! the part, the work, the bolt, the drive's milestones or the elaboration, and an approval its head
//! by the commit), how
//! far its maker had read the store, and the member's signed act before it,
//! and the member signs every field but `signature`. [`crate::counted`]
//! checks the signature and whose key made it. The store's hash tree is its
//! caller's: this module opens no log.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest as _, Sha256};

use crate::act::{Act, Answer, AnswerElaboration, AnswerPart, ChangeMilestones, EndTarget, Work};
use crate::milestones::Target;
use crate::parts::whole_parts;
use crate::plan::{Elaboration, Plan, Standing, Wait};
use crate::proposal::{Proposal, ProposalPart, ProposedBolt, ProposedUnit};
use crate::proposing::View;
use crate::reasons;
use crate::tries;
use crate::verdict::{Refusal, Rule};

/// The form of a signed act, with its version.
pub const FORMAT: &str = "rollway-act/1";

/// How far the maker of an act had read the store: the number of the newest
/// event, 0 for an empty log, and the root of the store's hash tree over the
/// events up to it, in 64 lowercase hexadecimal digits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadUpTo {
    pub number: u64,
    pub head: String,
}

/// What the maker of an act gives beside its own fields.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Maker {
    /// The drive whose store takes the act, or `local`.
    pub drive: String,
    pub read_up_to: ReadUpTo,
    /// The hash, by [`act_hash`], of the member's signed act before this one
    /// in the store, or none for their first and for an agent's change.
    pub signers_last_act: Option<String>,
}

/// What a store's log gives that an act is held to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Log {
    pub drive: String,
    /// The number of the last event before the act.
    pub before: u64,
    /// The head of the store's tree at the number that the act says its
    /// maker had read, or none where the log holds no such event.
    pub head: Option<String>,
    /// The hash of the signer's last signed act before the act, by any of
    /// their keys, or none.
    pub signers_last_act: Option<String>,
}

/// `value` in RFC 8785's JSON.
pub(crate) fn canonical(value: &Value) -> Vec<u8> {
    serde_json_canonicalizer::to_vec(value).expect("a JSON value has an RFC 8785 form")
}

/// The SHA-256 of `bytes`, in 64 lowercase hexadecimal digits.
pub(crate) fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The bytes that a member signs: the RFC 8785 JSON, in UTF-8, of the
/// event's arguments `args` without `signature`.
pub fn signed_bytes(args: &Value) -> Vec<u8> {
    let mut args = args.clone();
    if let Some(fields) = args.as_object_mut() {
        fields.remove("signature");
    }
    canonical(&args)
}

/// The hash of the signed act whose arguments are `args`, by which the same
/// member's next act names it: the SHA-256 of its signed bytes.
pub fn act_hash(args: &Value) -> String {
    sha256(&signed_bytes(args))
}

/// `texts` in the order of their bytes.
fn sorted(texts: &[String]) -> Vec<&String> {
    let mut texts: Vec<&String> = texts.iter().collect();
    texts.sort();
    texts
}

/// `bolts` as a hash holds them, in the order of their ids.
fn bolts_of(bolts: &[ProposedBolt]) -> Vec<&ProposedBolt> {
    let mut bolts: Vec<&ProposedBolt> = bolts.iter().collect();
    bolts.sort_by(|a, b| a.bolt.cmp(&b.bolt));
    bolts
}

/// `waits` as a hash holds them, each whole, in the order of the bytes of its
/// own RFC 8785 JSON.
pub(crate) fn waits_of(waits: &[Wait]) -> Vec<Wait> {
    let mut waits = waits.to_vec();
    waits.sort_by_cached_key(|wait| canonical(&json!(wait)));
    waits
}

/// `units` as a hash holds them, in the order of their ids, each with its
/// claims and its waits in order.
pub(crate) fn units_of<'a>(units: impl IntoIterator<Item = &'a ProposedUnit>) -> Vec<ProposedUnit> {
    let mut units: Vec<ProposedUnit> = units.into_iter().cloned().collect();
    units.sort_by(|a, b| a.id.cmp(&b.id));
    for unit in &mut units {
        unit.claims.sort();
        unit.waits = waits_of(&unit.waits);
    }
    units
}

/// The hash of the proposal `proposal` of `standing` as its last change
/// leaves it, whole, without its answers and its parts, so that two owners' answers
/// side by side refuse neither. It holds what its answers settled, so no answer
/// changes it. None where no proposal `proposal` is made.
pub fn proposal_hash(standing: &Standing, proposal: &str) -> Option<String> {
    let held = standing.proposal(proposal)?;
    Some(proposal_hash_at(&standing.plan, held, held.last_change()))
}

/// The hash of `proposal` over `plan` as its change `at` left it.
pub(crate) fn proposal_hash_at(plan: &Plan, proposal: &Proposal, at: u64) -> String {
    hash_of_whole(proposal, &View::whole(proposal, plan, at), at)
}

/// The hash of `proposal`, whose whole as its change `at` left it is `whole`.
fn hash_of_whole(proposal: &Proposal, whole: &View, at: u64) -> String {
    sha256(&canonical(&json!({
        "format": "rollway-proposal/1",
        "proposal": proposal.proposal,
        "repositories": sorted(&proposal.repositories),
        "changes": at,
        "bolts": bolts_of(&whole.bolts),
        "units": units_of(whole.units.values()),
        "no_work": reasons::in_order(&whole.no_work),
        "milestones": whole.milestones.in_order(),
    })))
}

/// The hash of the part of `owner` of the proposal `proposal` of `standing`
/// as the proposal's last change leaves it, whole, as [`proposal_hash`] holds the
/// proposal. None where the proposal is not made or has no such part.
pub fn part_hash(standing: &Standing, proposal: &str, owner: Option<&str>) -> Option<String> {
    let held = standing.proposal(proposal)?;
    let parts = whole_parts(held, &standing.plan, held.last_change());
    let part = parts.iter().find(|part| part.owner.as_deref() == owner)?;
    Some(hash_of(proposal, part))
}

/// The hash of `part` of the proposal `proposal`: its owner, its intents, its
/// bolts, its units, the proposal's reasons that a claim needs no work, and the
/// places in milestones that its claims are offered.
pub(crate) fn hash_of(proposal: &str, part: &ProposalPart) -> String {
    sha256(&canonical(&json!({
        "format": "rollway-part/1",
        "proposal": proposal,
        "owner": part.owner,
        "intents": sorted(&part.intents),
        "bolts": bolts_of(&part.bolts),
        "units": units_of(&part.units),
        "no_work": reasons::in_order(&part.no_work),
        "milestones": part.milestones.in_order(),
    })))
}

/// The hash of the drive's milestones as `standing` holds them, in the form
/// `rollway-milestones/1`: each that is not dropped, in the drive's order, with
/// its targets in the order of their ids, each as the event that set it has it,
/// and whether it was reached. A target in words that its member ended changes
/// no hash.
pub fn milestones_hash(standing: &Standing) -> String {
    let held = standing.milestones.iter().filter(|held| !held.is_dropped());
    let held: Vec<Value> = held
        .map(|held| {
            let mut targets: Vec<&Target> = held.targets.iter().collect();
            targets.sort_by(|a, b| a.id().cmp(b.id()));
            json!({
                "milestone": held.milestone,
                "name": held.name,
                "says": held.says,
                "targets": targets,
                "reached": !held.is_open(),
            })
        })
        .collect();
    sha256(&canonical(&json!({
        "format": "rollway-milestones/1",
        "milestones": held,
    })))
}

/// That an act on the drive's milestones, which names them by the hash
/// `named`, read them as they stand.
pub(crate) fn milestones_unchanged(standing: &Standing, named: &str) -> Result<(), Refusal> {
    let held = milestones_hash(standing);
    if held == named {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::MilestonesChangedSince,
        format!(
            "the drive's milestones are not as the maker of this act read them: the act names them by the hash {named}, and their hash is {held}; read them again"
        ),
    ))
}

/// The hash of the elaboration `elaboration` of `standing`, in the form
/// `rollway-elaboration/1`, as it stands: its newest name, its intents in its
/// event's order, those that joined last, its kind as its event names it, with
/// no version, those that it is based on, and the number of the newest event
/// about it, so that a yes signed before a close opens nothing after it. It says what a member
/// read, and [`crate::starts`] what their yes starts. None where no
/// elaboration `elaboration` is proposed.
pub fn elaboration_hash(standing: &Standing, elaboration: &str) -> Option<String> {
    standing.elaboration(elaboration).map(hash_of_elaboration)
}

fn hash_of_elaboration(elaboration: &Elaboration) -> String {
    sha256(&canonical(&json!({
        "format": "rollway-elaboration/1",
        "elaboration": elaboration.elaboration,
        "subject": elaboration.subject,
        "intents": elaboration.intents,
        "kind": elaboration.kind,
        "based_on": elaboration.based_on,
        "last_event": elaboration.last_event,
    })))
}

/// That an answer to `elaboration`, which names it by the hash `named`, read
/// it as it stands.
pub(crate) fn elaboration_unchanged(elaboration: &Elaboration, named: &str) -> Result<(), Refusal> {
    let held = hash_of_elaboration(elaboration);
    if held == named {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::ElaborationChangedSince,
        format!(
            "{} is not as the maker of this answer read it: the answer names it by the hash {named}, and its hash is {held}; read it again",
            elaboration.words()
        ),
    ))
}

/// That `answer` names what it starts where it is a yes, and no start and no
/// signal where it starts nothing.
fn names_its_start(answer: &AnswerElaboration) -> Result<(), String> {
    if answer.answer != Answer::Approved && !answer.signals.is_empty() {
        return Err("it starts nothing, and it takes signals along".to_owned());
    }
    match (answer.answer, &answer.starts) {
        (Answer::Approved, None) => Err("it is a yes that does not name what it starts".to_owned()),
        (Answer::SentBack | Answer::Dropped, Some(_)) => {
            Err("it starts nothing, and it names a start".to_owned())
        }
        _ => Ok(()),
    }
}

/// That an act on `proposal`, a waiting proposal of `standing`, which names
/// it by the hash `named`, read it as its last change leaves it: `read` is the
/// last change that the act says its maker read, where it says one.
pub(crate) fn unchanged(
    standing: &Standing,
    proposal: &Proposal,
    named: &str,
    read: Option<u64>,
) -> Result<(), Refusal> {
    let last = proposal.last_change();
    let held = proposal_hash_at(&standing.plan, proposal, last);
    if held == named && read.is_none_or(|read| read == last) {
        return Ok(());
    }
    Err(read_as_another(proposal, named, last, &held))
}

/// That an act which names `proposal` by the hash `named` read it as its change `at`
/// left it, where its whole is `whole`.
pub(crate) fn proposal_as_read(
    proposal: &Proposal,
    whole: &View,
    at: u64,
    named: &str,
) -> Result<(), Refusal> {
    let held = hash_of_whole(proposal, whole, at);
    if held == named {
        return Ok(());
    }
    Err(read_as_another(proposal, named, at, &held))
}

/// The refusal of an act that names `proposal` by the hash `named`, where it has the
/// hash `held` at its change `at`.
fn read_as_another(proposal: &Proposal, named: &str, at: u64, held: &str) -> Refusal {
    let change = if at == proposal.last_change() {
        format!("its last change, {at}, leaves")
    } else {
        format!("its change {at} left")
    };
    Refusal::new(
        Rule::ProposalChangedSince,
        format!(
            "proposal {} is not as the maker of this act read it: the act names it by the hash {named}, and as {change} it its hash is {held}; read it again",
            proposal.proposal
        ),
    )
}

/// That the maker of `answer` had read what it must of `proposal`: a yes its newest
/// send back and drop, and a drop its newest parts set too.
pub(crate) fn has_read_each_no(proposal: &Proposal, answer: &AnswerPart) -> Result<(), Refusal> {
    let read = answer.read_up_to.number;
    let (must, did) = match answer.answer {
        Answer::SentBack => return Ok(()),
        Answer::Approved => (proposal.last_no, "sent a part back or dropped one"),
        Answer::Dropped => (
            proposal.must_read,
            "set its parts, sent a part back or dropped one",
        ),
    };
    if read >= must {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::ProposalChangedSince,
        format!(
            "proposal {} is not as the maker of this answer read it: they had read the store up to event {read}, and event {must} then {did}; read it again",
            proposal.proposal
        ),
    ))
}

/// That an answer to `part` of `proposal`, which names it by the hash `named`, read the
/// part as it is.
pub(crate) fn part_as_read(
    proposal: &str,
    part: &ProposalPart,
    named: &str,
) -> Result<(), Refusal> {
    let held = hash_of(proposal, part);
    if held == named {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::ProposalChangedSince,
        format!(
            "the part of {} of proposal {proposal} is not as the maker of this answer read it: the answer names it by the hash {named}, and its hash is {held}; read it again",
            part.owner.as_deref().unwrap_or("no owner")
        ),
    ))
}

/// The arguments of the act `act`, its event's name without the version,
/// with its own fields `own` and every field of the form, as `maker` read
/// the store whose standing is `standing`: `signature` is null, for the
/// member's key to sign over the others, or to stay for an agent's change.
/// It is refused where `own` names no proposal of `standing`, no part of
/// it, no elaboration, or no work or bolt of its plan. Of `WorkRemoved`
/// it gives `dependents` too. The caller gives `starts` of an answer to an
/// elaboration, and nothing here holds a bolt's approval to its head.
pub fn made(standing: &Standing, act: &str, own: Value, maker: &Maker) -> Result<Value, String> {
    let mut args = own;
    if act == "WorkRemoved" {
        let work: Work = serde_json::from_value(args["work"].clone())
            .map_err(|error| format!("the work does not read: {error}"))?;
        let hash = standing.work_hash(&work);
        let hash = hash.ok_or_else(|| format!("the plan holds no work {:?}", work.id))?;
        args["dependents"] = json!(standing.dependents(&work));
        args["work_hash"] = json!(hash);
        return Ok(formed(args, act, maker));
    }
    if act == "UnitWaitsSet" {
        let unit = args["unit"].as_str().unwrap_or_default();
        let hash = standing.unit_hash(unit);
        args["work_hash"] = json!(hash.ok_or_else(|| format!("the plan holds no unit {unit:?}"))?);
        return Ok(formed(args, act, maker));
    }
    let bolt = match act {
        "BoltMoved" => Some(&args["bolt"]),
        "UnitAdded" => Some(&args["unit"]["bolt"]),
        _ => None,
    };
    if let Some(bolt) = bolt {
        let hash = bolt.as_str().and_then(|bolt| standing.bolt_hash(bolt));
        args["bolt_hash"] =
            json!(hash.ok_or_else(|| format!("the plan holds no bolt {}", bolt.clone()))?);
        return Ok(formed(args, act, maker));
    }
    if act == "ElaborationAnswered" {
        let elaboration = args["elaboration"].as_str().unwrap_or_default();
        let hash = elaboration_hash(standing, elaboration);
        args["elaboration_hash"] =
            json!(hash.ok_or_else(|| format!("no elaboration {elaboration:?} is proposed"))?);
        return Ok(formed(args, act, maker));
    }
    if matches!(act, "MilestonesChanged" | "MilestoneTargetEnded") {
        args["milestones_hash"] = json!(milestones_hash(standing));
        return Ok(formed(args, act, maker));
    }
    if act == "BoltApproved" {
        return Ok(formed(args, act, maker));
    }
    let proposal = args["proposal"].as_str().unwrap_or_default().to_owned();
    let hash = proposal_hash(standing, &proposal)
        .ok_or_else(|| format!("no proposal {proposal:?} is made"))?;
    if act == "ProposalPartAnswered" {
        let owner = args["owner"].as_str().map(str::to_owned);
        let part = part_hash(standing, &proposal, owner.as_deref()).ok_or_else(|| {
            let owner = owner.as_deref().unwrap_or("no owner");
            format!("proposal {proposal} has no part of {owner}")
        })?;
        args["part_hash"] = json!(part);
    }
    args["proposal_hash"] = json!(hash);
    Ok(formed(args, act, maker))
}

/// `args` of the act `act` with the fields that each act of the form has.
fn formed(mut args: Value, act: &str, maker: &Maker) -> Value {
    args["format"] = json!(FORMAT);
    args["act"] = json!(act);
    args["drive"] = json!(maker.drive);
    args["read_up_to"] = json!(maker.read_up_to);
    args["signers_last_act"] = json!(maker.signers_last_act);
    args["signature"] = Value::Null;
    args
}

/// Checks the act of the event `name` with the arguments `args` against
/// `standing`, which the events before it leave, and `log`: its form and its
/// name, its drive, the proposal and the part by their hashes, but for a
/// part's send back, which is held to neither, or the work, the bolt or the
/// elaboration by its hash, what a yes to an elaboration starts, how
/// far its maker had read, and the member's act before it. It says the first that
/// does not hold. The signature over [`signed_bytes`] is checked by
/// [`crate::counted`].
pub fn check(standing: &Standing, name: &str, args: &Value, log: &Log) -> Result<(), String> {
    let held = |holds: bool, why: String| if holds { Ok(()) } else { Err(why) };
    let act = name.split_once('.').map_or(name, |(_, act)| act);
    held(
        args["format"] == FORMAT && args["act"] == act,
        format!("it is no {act} of the form {FORMAT}"),
    )?;
    held(
        args["drive"] == log.drive.as_str(),
        format!(
            "it was signed for the drive {}, and this is {}",
            args["drive"], log.drive
        ),
    )?;
    let read = match Act::from_event(name, args.clone()) {
        Ok(Act::Change(change)) => made_before(standing, &change.proposal).and_then(|on| {
            unchanged(standing, on, &change.proposal_hash, None).map_err(|refusal| refusal.words)
        }),
        Ok(Act::Answer(answer)) => made_before(standing, &answer.proposal).and_then(|on| {
            unchanged(standing, on, &answer.proposal_hash, Some(answer.changes))
                .map_err(|refusal| refusal.words)
        }),
        Ok(Act::AnswerPart(answer)) => made_before(standing, &answer.proposal)
            .and_then(|on| answer_as_read(standing, on, &answer).map_err(|refusal| refusal.words)),
        Ok(Act::Remove(remove)) => {
            tries::unchanged(standing, &remove).map_err(|refusal| refusal.words)
        }
        Ok(Act::SetWaits(set)) => tries::unit_unchanged(standing, &set.unit, &set.work_hash)
            .map_err(|refusal| refusal.words),
        Ok(Act::MoveBolt(moved)) => bolt_as_read(standing, Some(&moved.bolt), &moved.bolt_hash),
        Ok(Act::AddUnit(add)) => bolt_as_read(standing, add.unit.bolt.as_deref(), &add.bolt_hash),
        Ok(Act::AnswerElaboration(answer)) => match standing.elaboration(&answer.elaboration) {
            None => Err(format!(
                "no elaboration {} is proposed before it",
                answer.elaboration
            )),
            Some(on) => elaboration_unchanged(on, &answer.elaboration_hash)
                .map_err(|refusal| refusal.words)
                .and_then(|()| names_its_start(&answer)),
        },
        Ok(
            Act::ChangeMilestones(ChangeMilestones {
                milestones_hash, ..
            })
            | Act::EndTarget(EndTarget {
                milestones_hash, ..
            }),
        ) => milestones_unchanged(standing, &milestones_hash).map_err(|refusal| refusal.words),
        // Its head is a commit's id, which is its hash.
        Ok(Act::Approve(_)) => Ok(()),
        Ok(_) => Err(format!("{name} is no act that a member signs in this form")),
        Err(unreadable) => Err(unreadable.to_string()),
    };
    read?;
    let read = &args["read_up_to"];
    held(
        read["number"]
            .as_u64()
            .is_some_and(|number| number <= log.before)
            && log.head.as_deref().is_some_and(|head| read["head"] == head),
        format!(
            "it names the head {} at event {}, which is not this store's",
            read["head"], read["number"]
        ),
    )?;
    let last = &args["signers_last_act"];
    held(
        *last == json!(log.signers_last_act),
        format!(
            "it names {last} as its signer's act before it, and that act is {}",
            json!(log.signers_last_act)
        ),
    )
}

/// That an act on the bolt `bolt`, which it names by the hash `named`, read it
/// as it stands.
fn bolt_as_read(standing: &Standing, bolt: Option<&str>, named: &str) -> Result<(), String> {
    let Some(bolt) = bolt else {
        return Err("it names no bolt".to_owned());
    };
    let Some(held) = standing.plan.bolt(bolt) else {
        return Err(format!("the plan holds no bolt {bolt} before it"));
    };
    tries::bolt_unchanged(held, named).map_err(|refusal| refusal.words)
}

/// The proposal `proposal` of `standing`, on which an act is.
fn made_before<'a>(standing: &'a Standing, proposal: &str) -> Result<&'a Proposal, String> {
    let on = standing.proposal(proposal);
    on.ok_or_else(|| format!("no proposal {proposal} is made before it"))
}

/// That `answer`, to a part of `proposal`, read the proposal and the part as they must
/// be: a yes as the change that it names left them, a drop as the last change leaves
/// them, and a send back, which is held to neither, as they ever were.
fn answer_as_read(
    standing: &Standing,
    proposal: &Proposal,
    answer: &AnswerPart,
) -> Result<(), Refusal> {
    if answer.answer == Answer::SentBack {
        return Ok(());
    }
    let at = answer.changes;
    let whole = View::whole(proposal, &standing.plan, at);
    proposal_as_read(proposal, &whole, at, &answer.proposal_hash)?;
    if answer.answer == Answer::Dropped {
        unchanged(standing, proposal, &answer.proposal_hash, Some(at))?;
    }
    let parts = whole_parts(proposal, &standing.plan, at);
    if let Some(part) = parts.iter().find(|part| part.owner == answer.owner) {
        part_as_read(&answer.proposal, part, &answer.part_hash)?;
    }
    has_read_each_no(proposal, answer)
}
