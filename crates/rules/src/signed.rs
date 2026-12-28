//! The form of a signed act on a proposal or on the plan's work,
//! `rollway-act/1`: the bytes that
//! a member signs, the hash of a proposal and of a part, the making of an
//! act and its check. The command line and the cloud call this one maker and
//! this one check, so no two tools write or read the form apart
//! (a-rule-two-tools-apply-has-one-owner).
//!
//! An act names the drive, the proposal and the part, or the work that it
//! removes, by their hashes, how
//! far its maker had read the store, and the member's signed act before it,
//! and the member signs every field but `signature`. [`crate::counted`]
//! checks the signature and whose key made it. The store's hash tree is its
//! caller's: this module opens no log.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest as _, Sha256};

use crate::act::{Act, Answer, AnswerPart, Work};
use crate::plan::Standing;
use crate::proposal::{Proposal, ProposalPart, ProposedBolt, ProposedUnit};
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

/// `units` as a hash holds them, in the order of their ids, each with its
/// claims and its waits in order.
fn units_of(units: &[ProposedUnit]) -> Vec<ProposedUnit> {
    let mut units = units.to_vec();
    units.sort_by(|a, b| a.id.cmp(&b.id));
    for unit in &mut units {
        unit.claims.sort();
        unit.waits.sort();
    }
    units
}

/// The hash of the proposal `proposal` of `standing` as its last change
/// leaves it, without its answers and its parts, so that two owners' answers
/// side by side refuse neither. None where no proposal `proposal` is made.
pub fn proposal_hash(standing: &Standing, proposal: &str) -> Option<String> {
    let held = standing.proposal(proposal)?;
    let proposed = standing.proposed(proposal, held.last_change())?;
    Some(sha256(&canonical(&json!({
        "format": "rollway-proposal/1",
        "proposal": held.proposal,
        "repositories": sorted(&held.repositories),
        "changes": held.last_change(),
        "bolts": bolts_of(&proposed.bolts),
        "units": units_of(&proposed.units),
    }))))
}

/// The hash of the part of `owner` of the proposal `proposal` of `standing`
/// as the proposal's last change leaves it. None where the proposal is not
/// made or has no such part.
pub fn part_hash(standing: &Standing, proposal: &str, owner: Option<&str>) -> Option<String> {
    let last = standing.proposal(proposal)?.last_change();
    let parts = standing.parts(proposal, last)?;
    let part = parts.iter().find(|part| part.owner.as_deref() == owner)?;
    Some(hash_of(proposal, part))
}

/// The hash of `part` of the proposal `proposal`: its owner, its intents, its
/// bolts and its units.
pub(crate) fn hash_of(proposal: &str, part: &ProposalPart) -> String {
    sha256(&canonical(&json!({
        "format": "rollway-part/1",
        "proposal": proposal,
        "owner": part.owner,
        "intents": sorted(&part.intents),
        "bolts": bolts_of(&part.bolts),
        "units": units_of(&part.units),
    })))
}

/// That an act on `proposal`, a waiting proposal of `standing`, which names
/// it by `named`, read it as its last change leaves it: `read` is the last
/// change that the act says its maker read, where it says one. An act of an
/// old store names no hash, and is held to none.
pub(crate) fn unchanged(
    standing: &Standing,
    proposal: &Proposal,
    named: Option<&str>,
    read: Option<u64>,
) -> Result<(), Refusal> {
    let Some(named) = named else {
        return Ok(());
    };
    let last = proposal.last_change();
    let held = proposal_hash(standing, &proposal.proposal).unwrap_or_default();
    if held == named && read.is_none_or(|read| read == last) {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::ProposalChangedSince,
        format!(
            "proposal {} is not as the maker of this act read it: the act names it by the hash {named}, and as its last change, {last}, leaves it its hash is {held}; read it again",
            proposal.proposal
        ),
    ))
}

/// Whether `answer` counts whatever changed since its maker read the
/// proposal: a send back that names its part by its hash, which is held to
/// neither of its hashes. A change to a proposal and a parts set can need no
/// signature, so neither must stop the member who takes a yes back.
pub(crate) fn counts_always(answer: &AnswerPart) -> bool {
    answer.answer == Answer::SentBack && answer.part_hash.is_some()
}

/// That the maker of `answer`, a yes or a drop of a part of `proposal`, had
/// read its newest parts set, send back and drop. An act of an old store does
/// not say how far its maker had read, and is held to none.
pub(crate) fn has_read_each_no(proposal: &Proposal, answer: &AnswerPart) -> Result<(), Refusal> {
    let must = proposal.must_read;
    match answer.read_up_to {
        Some(read) if read.number < must && !counts_always(answer) => Err(Refusal::new(
            Rule::ProposalChangedSince,
            format!(
                "proposal {} is not as the maker of this answer read it: they had read the store up to event {}, and event {must} then set its parts, sent a part back or dropped one; read it again",
                proposal.proposal, read.number
            ),
        )),
        _ => Ok(()),
    }
}

/// That an answer to the part of `owner` of `proposal`, which names the part
/// by `named`, read the part as it stands.
pub(crate) fn part_unchanged(
    standing: &Standing,
    proposal: &str,
    owner: Option<&str>,
    named: Option<&str>,
) -> Result<(), Refusal> {
    let held = part_hash(standing, proposal, owner);
    match (named, held) {
        (Some(named), Some(held)) if named != held => Err(Refusal::new(
            Rule::ProposalChangedSince,
            format!(
                "the part of {} of proposal {proposal} is not as the maker of this answer read it: the answer names it by the hash {named}, and its hash is {held}; read it again",
                owner.unwrap_or("no owner")
            ),
        )),
        _ => Ok(()),
    }
}

/// The arguments of the act `act`, its event's name without the version,
/// with its own fields `own` and every field of the form, as `maker` read
/// the store whose standing is `standing`: `signature` is null, for the
/// member's key to sign over the others, or to stay for an agent's change.
/// It is refused where `own` names no proposal of `standing`, no part of
/// it, or no work of its plan. Of `WorkRemoved` it gives `dependents` too.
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
/// part's send back, which is held to neither, or the work by its hash, how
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
        Ok(Act::Change(change)) => {
            let whole = Some((change.proposal_hash, None));
            as_read(standing, &change.proposal, whole, None)
        }
        Ok(Act::Answer(answer)) => {
            let whole = Some((answer.proposal_hash, Some(answer.changes)));
            as_read(standing, &answer.proposal, whole, None)
        }
        Ok(Act::AnswerPart(answer)) => {
            let since = standing
                .proposal(&answer.proposal)
                .map_or(Ok(()), |on| has_read_each_no(on, &answer));
            let is_held = !counts_always(&answer);
            let whole = is_held.then_some((answer.proposal_hash, Some(answer.changes)));
            let part = is_held.then_some((answer.owner, answer.part_hash));
            as_read(standing, &answer.proposal, whole, part)
                .and_then(|()| since.map_err(|refusal| refusal.words))
        }
        Ok(Act::Remove(remove)) => {
            tries::unchanged(standing, &remove).map_err(|refusal| refusal.words)
        }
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

/// That an act on `proposal` read it as it stands: the whole of it where
/// `whole` gives the hash that the act names it by, with the changes that its
/// maker had read, and its part `part`, an owner and the part's hash.
fn as_read(
    standing: &Standing,
    proposal: &str,
    whole: Option<(Option<String>, Option<u64>)>,
    part: Option<(Option<String>, Option<String>)>,
) -> Result<(), String> {
    let Some(on) = standing.proposal(proposal) else {
        return Err(format!("no proposal {proposal} is made before it"));
    };
    if let Some((named, read)) = whole {
        unchanged(standing, on, named.as_deref(), read).map_err(|refusal| refusal.words)?;
    }
    if let Some((owner, named)) = part {
        part_unchanged(standing, proposal, owner.as_deref(), named.as_deref())
            .map_err(|refusal| refusal.words)?;
    }
    Ok(())
}
