//! Whom a proposal counts for: the owner of an intent is the member whose
//! key signed the yes that put it in progress, and a proposal and each of
//! its parts take that owner
//! (work-takes-the-owner-of-the-intent-it-comes-from;
//! who-signed-is-read-from-the-key). It is read from Boom's log and the
//! drive's ledger each time. An intent that a member handed on
//! (`v1.IntentOwnerSet`) has the owner whom they named, or nobody. The rules
//! know no Account's members, so whoever shows an owner who left it shows
//! nobody.
//!
//! An owner filters what a member sees first, and never says who can answer
//! (an-item-has-one-owner-or-none). So where the member of a key is not
//! known, or work serves the intents of several, there is no owner and the
//! work counts for each member
//! (no-rule-gives-one-owners-work-to-another-by-the-order-of-its-intents).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use weir_sign::signing_key;

use crate::act::OwnIntent;
use crate::counted::Holders;
use crate::plan::{HandedOn, Standing};
use crate::proposal::ProposalPart;

/// The namespace that a person's signature in Boom is made in.
const BOOMS: &str = "boom";

/// An entry of Boom's log, as `boom log` gives it, of which this reads
/// whether it counts, the text that was signed and its signature.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct BoomEntry {
    pub counted: bool,
    pub signed: String,
    #[serde(default)]
    pub signature: Option<String>,
}

/// The intents that a claim names in Boom, each by its version: what says
/// whose a part is that names no intent itself.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ClaimIntents {
    pub claim: String,
    pub intents: Vec<String>,
}

/// An intent that a part serves, by its version, and its owner, or none
/// where that is not known.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct IntentOwner {
    pub intent: String,
    pub owner: Option<String>,
}

/// Whom a part counts for: `part` names it, as an answer does, by the member
/// that its parts set gives or none, and `owner` is the member who wanted its
/// work, or none where it counts for each member.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PartOwner {
    pub part: Option<String>,
    pub owner: Option<String>,
    pub intents: Vec<IntentOwner>,
}

/// Whom a proposal counts for: the one owner of all its parts, or none, and
/// the owner of each part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProposalOwner {
    pub owner: Option<String>,
    pub parts: Vec<PartOwner>,
}

/// The name of the intent `cited`, `<name>@<version>`: each version of an
/// intent has the intent's one owner.
fn name_of(cited: &str) -> &str {
    cited.split_once('@').map_or(cited, |(name, _)| name)
}

/// The intent that the signed text `signed` puts in progress, where it is a
/// person's own version of one or their accept of a version.
fn put_in_progress(signed: &str) -> Option<String> {
    let act: Value = serde_json::from_str(signed).ok()?;
    act["actor"]["person"].as_str()?;
    let name = match act["act"].as_str()? {
        "intent_proposed" => &act["intent"]["name"],
        "intent_answered" if act["answer"] == "accept" => &act["name"],
        _ => return None,
    };
    name.as_str().map(str::to_owned)
}

/// Who signed an entry of Boom's log, by the keys that a ledger holds.
pub(crate) enum Signer {
    /// The member whose key it is. A key that was revoked since still names
    /// who signed, as Boom counted the entry at its place.
    Member(String),
    /// It carries no signature that verifies over its signed text.
    NotVerified,
    /// It verifies, by a key that the ledger holds for no member.
    NoMember,
    /// It verifies, and the ledger does not say whose key it is, with why.
    NotKnown(String),
}

/// Who signed `entry`, by the members that `holders` gives of its key.
pub(crate) fn signer(entry: &BoomEntry, holders: Holders<'_>) -> Signer {
    let verified = entry.signature.as_deref().and_then(|signature| {
        let key = signing_key(signature)?;
        weir_sign::verify(BOOMS, &key, entry.signed.as_bytes(), signature).ok()?;
        Some(key)
    });
    let Some(key) = verified else {
        return Signer::NotVerified;
    };
    match holders(&key) {
        Ok(Some(holder)) => Signer::Member(holder.member),
        Ok(None) => Signer::NoMember,
        Err(why) => Signer::NotKnown(why),
    }
}

/// The owner of each of `intents`, by the intent's name, where it is known:
/// the member who signed the first entry of `log`, which is in the order of
/// Boom's log, that put the intent in progress. A later version, or a reopen
/// of a done intent, gives it no other owner, whether or not the first one's
/// member is known.
pub fn intent_owners<'a>(
    log: &[BoomEntry],
    intents: impl IntoIterator<Item = &'a str>,
    holders: Holders<'_>,
) -> BTreeMap<String, String> {
    let mut sought: BTreeSet<&str> = intents.into_iter().map(name_of).collect();
    let mut owners = BTreeMap::new();
    for entry in log.iter().filter(|entry| entry.counted) {
        if sought.is_empty() {
            break;
        }
        let Some(name) = put_in_progress(&entry.signed) else {
            continue;
        };
        if sought.remove(name.as_str()) {
            if let Signer::Member(member) = signer(entry, holders) {
                owners.insert(name, member);
            }
        }
    }
    owners
}

/// The intents of `part`: those that it names, else those that `claims`
/// gives for the claims of its units, each once.
fn intents_of(part: &ProposalPart, claims: &[ClaimIntents]) -> Vec<String> {
    if !part.intents.is_empty() {
        return part.intents.clone();
    }
    let mut intents: Vec<String> = Vec::new();
    for named in part.units.iter().flat_map(|unit| &unit.claims) {
        let given = claims.iter().filter(|given| given.claim == *named);
        for intent in given.flat_map(|given| &given.intents) {
            if !intents.contains(intent) {
                intents.push(intent.clone());
            }
        }
    }
    intents
}

/// The one member that each of `owners` names, or none where one names no
/// member, two differ or there is none.
fn one_of<'a>(mut owners: impl Iterator<Item = Option<&'a str>>) -> Option<&'a str> {
    let first = owners.next()??;
    owners.all(|owner| owner == Some(first)).then_some(first)
}

fn part_owner(
    part: &ProposalPart,
    claims: &[ClaimIntents],
    owners: &BTreeMap<String, String>,
) -> PartOwner {
    let intents: Vec<IntentOwner> = intents_of(part, claims)
        .into_iter()
        .map(|intent| IntentOwner {
            owner: owners.get(name_of(&intent)).cloned(),
            intent,
        })
        .collect();
    let named = || intents.iter().map(|intent| intent.owner.as_deref());
    // A member's part can hold intents of no owner beside the member's own.
    let whose = part.owner.as_deref();
    let owner = if whose.is_some() && named().any(|owner| owner == whose) {
        whose
    } else {
        one_of(named())
    };
    PartOwner {
        part: part.owner.clone(),
        owner: owner.map(str::to_owned),
        intents,
    }
}

/// An intent handed on: the newest one says whose it is.
pub(crate) fn hand_on(standing: &mut Standing, own: &OwnIntent) {
    let owners = &mut standing.intent_owners;
    owners.retain(|held| held.intent != own.intent);
    owners.push(HandedOn {
        intent: own.intent.clone(),
        owner: own.owner.clone(),
    });
}

impl Standing {
    /// `owners`, the owner of each intent by its name as [`intent_owners`]
    /// reads it, with the owner of each intent that a member handed on.
    fn as_handed_on(&self, owners: &BTreeMap<String, String>) -> BTreeMap<String, String> {
        let mut now = owners.clone();
        for held in &self.intent_owners {
            match &held.owner {
                Some(owner) => now.insert(held.intent.clone(), owner.clone()),
                None => now.remove(&held.intent),
            };
        }
        now
    }

    /// Each intent that the proposal `proposal` serves at its last change, by
    /// its version and once: those of its parts, by `claims` where a part
    /// names none.
    pub fn intents_served(&self, proposal: &str, claims: &[ClaimIntents]) -> BTreeSet<String> {
        let last = self.proposal(proposal).map(|given| given.last_change());
        let parts = last.and_then(|last| self.parts(proposal, last));
        let parts = parts.unwrap_or_default();
        let served = parts.iter().flat_map(|part| intents_of(part, claims));
        served.collect()
    }

    /// Whom the proposal `proposal` counts for at its last change, where
    /// `owners` gives the owner of each intent by its name, as
    /// [`intent_owners`] does, for each that no member handed on. None where no proposal `proposal` is made.
    pub fn owners_of(
        &self,
        proposal: &str,
        claims: &[ClaimIntents],
        owners: &BTreeMap<String, String>,
    ) -> Option<ProposalOwner> {
        let last = self.proposal(proposal)?.last_change();
        let owners = &self.as_handed_on(owners);
        let parts: Vec<PartOwner> = self
            .parts(proposal, last)?
            .iter()
            .map(|part| part_owner(part, claims, owners))
            .collect();
        let owner = one_of(parts.iter().map(|part| part.owner.as_deref()));
        Some(ProposalOwner {
            owner: owner.map(str::to_owned),
            parts,
        })
    }
}
