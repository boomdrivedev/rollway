//! Which amendments of one attempt of a unit go to its place, which wait and
//! which are refused, and what the attempt rests on by them
//! (a-changed-claim-reaches-work-in-flight-as-an-amendment). An amendment
//! carries no signature, and anything that writes the store can write one. So
//! nothing here rests on what an amendment says of itself: a planning run of
//! the drive made it, and a member's signed accept stands behind each of its
//! claims, by the records that the caller gives.
//!
//! It takes a whole attempt, since what an amendment follows depends on those
//! before it. It reads no time, no store and no earlier answer, so the same
//! records give the same answer to the command line and to the cloud
//! (a-rule-two-tools-apply-has-one-owner;
//! decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::counted::{Holders, Ledger};
use crate::events::v1::UnitAmendment;
use crate::json::{unread, written};
use crate::owners::{signer, BoomEntry, Signer};
use crate::plan::present;

/// What the caller read of one attempt of a unit, from the drive's own
/// records and never from an amendment.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Given {
    pub attempt: Attempt,
    /// Each amendment of the attempt, in the store's order.
    pub amendments: Vec<Written>,
    /// Each planning run that the caller's own records hold.
    pub planning_runs: Vec<PlanningRun>,
    /// The versions of the claims that the amendments name, as Boom's own
    /// judge gives them, on to each version that they replaced.
    pub versions: Vec<Version>,
    /// The entries of Boom's log that accept a claim.
    pub accepts: Vec<BoomEntry>,
}

/// An attempt of a unit.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attempt {
    pub stands: Stands,
    /// The claims of the unit in the plan, each `<name>@<version>`.
    pub claims: Vec<String>,
    /// Each amendment that the attempt's place holds, in the order kept.
    pub taken: Vec<UnitAmendment>,
}

/// Where an attempt stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stands {
    /// It has no place yet.
    NoPlace,
    /// Its place works, or waits for room or in the merge queue.
    Open,
    Landed,
    /// It ended in another way.
    Ended,
}

/// An amendment as the store holds it, with the host that wrote it: none on a
/// drive with no cloud.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Written {
    #[serde(deserialize_with = "present")]
    pub host: Option<String>,
    pub amendment: UnitAmendment,
}

/// A planning run by its place, and the host that it was given to: none on a
/// drive with no cloud.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanningRun {
    pub place: String,
    #[serde(deserialize_with = "present")]
    pub host: Option<String>,
}

/// A version of a claim in Boom. It and those that it names are each
/// `<name>@<version>`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Version {
    pub claim: String,
    /// Boom's word for it, such as `accepted`.
    pub status: String,
    /// The version of the same claim that it amends, or none.
    #[serde(deserialize_with = "present")]
    pub base: Option<String>,
    /// The version of another claim that it takes the place of, or none.
    #[serde(deserialize_with = "present")]
    pub supersedes: Option<String>,
}

/// The answer to one amendment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Answer {
    pub amendment_id: String,
    pub answer: Is,
    /// Why it is refused, or none where it is not.
    pub reason: Option<Reason>,
    /// What it waits for, or why it is refused; none where it is handed over.
    pub words: Option<String>,
}

/// What becomes of an amendment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Is {
    HandOver,
    Wait,
    Refuse,
}

/// Why an amendment is refused, by the word of the published answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Landed,
    Ended,
    Follows,
    Claims,
    MadeBy,
}

/// Why an amendment is not handed over.
enum Not {
    Waits(String),
    Refused(Reason, String),
}

/// Judges each amendment of `given` that its attempt has not taken, in the
/// store's order, where `holders` gives the member of a key by the drive's
/// ledger. One whose id was taken, or that an earlier one of the list has,
/// gets no answer.
///
/// The caller hands over in this order, and stops at the first that its host
/// does not keep, since the answers after it count on it. Where the host's
/// answer was `not_kept`, which is final for that id, the caller leaves that
/// amendment out, adds what was kept to [`Attempt::taken`], and asks again for
/// the rest.
pub fn amendments(given: &Given, holders: Holders<'_>) -> Vec<Answer> {
    let taken = &given.attempt.taken;
    let mut seen: BTreeSet<&str> = taken.iter().map(|one| one.id.as_str()).collect();
    let mut line = Line {
        given,
        holders,
        rests_on: given.attempt.claims.iter().map(String::as_str).collect(),
        last: None,
        waits: None,
    };
    for amendment in taken {
        line.take(amendment);
    }
    let mut answers = Vec::new();
    for written in &given.amendments {
        let amendment = &written.amendment;
        if !seen.insert(&amendment.id) {
            continue;
        }
        let (answer, reason, words) = match line.judge(written) {
            Ok(()) => {
                line.take(amendment);
                (Is::HandOver, None, None)
            }
            Err(Not::Waits(words)) => {
                line.waits.get_or_insert(&amendment.id);
                (Is::Wait, None, Some(words))
            }
            Err(Not::Refused(reason, words)) => (Is::Refuse, Some(reason), Some(words)),
        };
        answers.push(Answer {
            amendment_id: amendment.id.clone(),
            answer,
            reason,
            words,
        });
    }
    answers
}

/// An attempt as the amendments judged so far leave it.
struct Line<'a> {
    given: &'a Given,
    holders: Holders<'a>,
    /// The versions that the unit rests on.
    rests_on: BTreeSet<&'a str>,
    /// The id of the last amendment taken.
    last: Option<&'a str>,
    /// The id of the first amendment that waits.
    waits: Option<&'a str>,
}

impl<'a> Line<'a> {
    fn take(&mut self, amendment: &'a UnitAmendment) {
        for pair in &amendment.claims {
            self.rests_on.remove(pair.replaces.as_str());
        }
        let newer = amendment.claims.iter().map(|pair| pair.claim.as_str());
        self.rests_on.extend(newer);
        self.last = Some(&amendment.id);
    }

    /// That `written` is handed over, or why not. The checks that need no
    /// record from outside come first, so that nothing forged holds back a
    /// good amendment.
    fn judge(&self, written: &Written) -> Result<(), Not> {
        let refused = |reason, words: &str| Err(Not::Refused(reason, words.to_owned()));
        let stands = self.given.attempt.stands;
        match stands {
            Stands::Landed => return refused(Reason::Landed, "the unit's work landed"),
            Stands::Ended => return refused(Reason::Ended, "the unit's work ended"),
            Stands::NoPlace | Stands::Open => {}
        }
        self.made_by(written)?;
        if let Some(before) = self.waits {
            let words = format!("it waits for the amendment {before} before it");
            return Err(Not::Waits(words));
        }
        self.follows(&written.amendment)?;
        self.claims(&written.amendment)?;
        if stands == Stands::NoPlace {
            return Err(Not::Waits("it waits for the unit's place".to_owned()));
        }
        Ok(())
    }

    fn made_by(&self, written: &Written) -> Result<(), Not> {
        let refused = |words| Err(Not::Refused(Reason::MadeBy, words));
        let Some(made_by) = &written.amendment.made_by else {
            return refused("it names no planning run".to_owned());
        };
        let mut runs = self.given.planning_runs.iter();
        if runs.any(|run| run.place == *made_by && run.host == written.host) {
            return Ok(());
        }
        refused(match &written.host {
            Some(host) => format!("the host {host}, which wrote it, has no planning run {made_by}"),
            None => format!("the drive has no planning run {made_by}"),
        })
    }

    fn follows(&self, amendment: &UnitAmendment) -> Result<(), Not> {
        let follows = amendment.follows.as_deref();
        if follows == self.last {
            return Ok(());
        }
        let follows = follows.map_or("no amendment".to_owned(), |id| {
            format!("the amendment {id}")
        });
        let last = self.last.map_or("none was taken".to_owned(), |id| {
            format!("the last one taken is {id}")
        });
        let words = format!("it follows {follows}, and {last}");
        Err(Not::Refused(Reason::Follows, words))
    }

    /// That each claim of `amendment` passes. A refusal for one stands before
    /// a wait for another.
    fn claims(&self, amendment: &UnitAmendment) -> Result<(), Not> {
        let mut replaced = BTreeSet::new();
        let mut waits = Ok(());
        for pair in &amendment.claims {
            let is_first = replaced.insert(pair.replaces.as_str());
            let judged = if is_first && self.rests_on.contains(pair.replaces.as_str()) {
                self.replaces(&pair.claim, &pair.replaces)
            } else {
                let words = format!("the unit does not rest on {}", pair.replaces);
                Err(refused_claim(words))
            };
            match judged {
                Err(refused @ Not::Refused(..)) => return Err(refused),
                Err(wait) if waits.is_ok() => waits = Err(wait),
                _ => {}
            }
        }
        waits
    }

    /// That the version `claim` is in force by a member's accept, and
    /// replaced the version `replaces`.
    fn replaces(&self, claim: &str, replaces: &str) -> Result<(), Not> {
        if claim == replaces {
            return Err(refused_claim(format!("{claim} replaces itself")));
        }
        let Some(version) = self.version(claim) else {
            let words = format!("it waits for {claim}, which Boom does not give yet");
            return Err(Not::Waits(words));
        };
        match version.status.as_str() {
            "accepted" => {}
            "proposed" => {
                let words = format!("it waits for the accept of {claim}, which is proposed");
                return Err(Not::Waits(words));
            }
            status @ ("rejected" | "withdrawn" | "superseded") => {
                return Err(refused_claim(format!("{claim} is {status} in Boom")));
            }
            status => {
                let words = format!("it waits for {claim}, which is `{status}` in Boom");
                return Err(Not::Waits(words));
            }
        }
        self.reaches(version, replaces)?;
        self.accepted(claim)
    }

    /// The version `claim` as Boom gives it. Of two that the caller gives, the
    /// lesser by its text, so that no answer turns on their order.
    fn version(&self, claim: &str) -> Option<&'a Version> {
        let versions = self.given.versions.iter();
        versions.filter(|version| version.claim == claim).min()
    }

    /// That `newer` replaced the version `older`, directly or through the
    /// versions between.
    fn reaches(&self, newer: &'a Version, older: &str) -> Result<(), Not> {
        let mut met = BTreeSet::from([newer.claim.as_str()]);
        let mut next = vec![newer];
        let mut lacks = BTreeSet::new();
        while let Some(version) = next.pop() {
            for before in [&version.base, &version.supersedes].into_iter().flatten() {
                if before == older {
                    return Ok(());
                }
                if met.insert(before) {
                    match self.version(before) {
                        Some(version) => next.push(version),
                        None => drop(lacks.insert(before)),
                    }
                }
            }
        }
        let claim = &newer.claim;
        Err(match lacks.first() {
            Some(lacks) => Not::Waits(format!(
                "it waits for {lacks}, which Boom does not give yet, between {claim} and {older}"
            )),
            None => refused_claim(format!("{claim} did not replace {older}")),
        })
    }

    /// That a member's signed accept of the version `claim` is read.
    fn accepted(&self, claim: &str) -> Result<(), Not> {
        let mut is_read = false;
        let mut is_verified = false;
        let mut not_known = BTreeSet::new();
        let accepts = self.given.accepts.iter();
        for entry in accepts.filter(|entry| entry.counted && accepts_version(&entry.signed, claim))
        {
            is_read = true;
            match signer(entry, self.holders) {
                Signer::Member(_) => return Ok(()),
                Signer::NotVerified => {}
                Signer::NoMember => is_verified = true,
                Signer::NotKnown(why) => drop(not_known.insert(why)),
            }
        }
        if let Some(why) = not_known.first() {
            let words = format!("nothing says yet whose key accepted {claim}: {why}");
            return Err(Not::Waits(words));
        }
        Err(if !is_read {
            Not::Waits(format!(
                "it waits for the signed accept of {claim}, which was not read yet"
            ))
        } else if is_verified {
            refused_claim(format!(
                "no member accepted {claim}: the drive's ledger holds the key of its accept for none"
            ))
        } else {
            refused_claim(format!(
                "no member accepted {claim}: its accept carries no signature that verifies"
            ))
        })
    }
}

fn refused_claim(words: String) -> Not {
    Not::Refused(Reason::Claims, words)
}

/// Whether the signed text `signed` is a person's accept of the version
/// `claim`, alone or in a list of versions.
fn accepts_version(signed: &str, claim: &str) -> bool {
    let Ok(act) = serde_json::from_str::<Value>(signed) else {
        return false;
    };
    let is_it = |of: &Value| {
        let named = of["name"].as_str().zip(of["version"].as_str());
        named.is_some_and(|named| claim.split_once('@') == Some(named))
    };
    let in_list = || {
        act["versions"]
            .as_array()
            .is_some_and(|all| all.iter().any(is_it))
    };
    act["act"] == "accepted" && act["actor"]["person"].is_string() && (is_it(&act) || in_list())
}

/// What [`rests_on`] reads, in the form of its text.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OfAttempt {
    claims: Vec<String>,
    amendments: Vec<UnitAmendment>,
    refused: BTreeSet<String>,
}

/// What an attempt of a unit rests on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RestsOn {
    /// The versions, each `<name>@<version>`, in the order of the plan's.
    pub claims: Vec<String>,
    /// The id of the last amendment that counts, or none.
    pub last: Option<String>,
}

/// What an attempt rests on whose unit names `claims` in the plan, and whose
/// `amendments`, in the store's order, are all that were written of it. Each
/// one that counts puts its newer versions in the place of those that it
/// replaces.
///
/// One does not count whose id is in `refused`, that follows another than the
/// last one that counts, or that replaces a version on which the attempt does
/// not rest: [`amendments`] refuses the same. One that waits counts, since
/// planning has given its answer. So `refused` holds each that the judge
/// refused for `follows`, `claims` or `made_by`.
pub fn rests_on(
    claims: &[String],
    amendments: &[UnitAmendment],
    refused: &BTreeSet<String>,
) -> RestsOn {
    let mut rests_on = RestsOn {
        claims: claims.to_vec(),
        last: None,
    };
    let mut seen = BTreeSet::new();
    for amendment in amendments {
        let is_first = seen.insert(&amendment.id);
        if !is_first || refused.contains(&amendment.id) || amendment.follows != rests_on.last {
            continue;
        }
        if let Some(claims) = replaced(&rests_on.claims, amendment) {
            rests_on = RestsOn {
                claims,
                last: Some(amendment.id.clone()),
            };
        }
    }
    rests_on
}

/// Each version that `amendments` put on an attempt whose unit names `claims`,
/// also one that a later amendment replaced, without those of `claims`. What
/// counts is what [`rests_on`] says of each beginning of the list.
pub fn put_on(
    claims: &[String],
    amendments: &[UnitAmendment],
    refused: &BTreeSet<String>,
) -> BTreeSet<String> {
    let ends = 1..=amendments.len();
    let versions = ends.flat_map(|end| rests_on(claims, &amendments[..end], refused).claims);
    versions.filter(|claim| !claims.contains(claim)).collect()
}

/// `claims` with the newer versions of `amendment` in the place of those that
/// it replaces, or none where it replaces one that is not there, or one twice.
fn replaced(claims: &[String], amendment: &UnitAmendment) -> Option<Vec<String>> {
    let mut newer = BTreeMap::new();
    for pair in &amendment.claims {
        let is_there = claims.contains(&pair.replaces);
        if !is_there || newer.insert(&pair.replaces, &pair.claim).is_some() {
            return None;
        }
    }
    let mut replaced: Vec<String> = Vec::new();
    for claim in claims {
        let claim = newer.get(claim).copied().unwrap_or(claim);
        if !replaced.contains(claim) {
            replaced.push(claim.clone());
        }
    }
    Some(replaced)
}

/// [`rests_on`] in JSON text: takes the text of `{ "claims", "amendments",
/// "refused" }` and gives that of a [`RestsOn`], or the words that say why
/// the text cannot be read.
pub fn rests_on_json(given: &str) -> Result<String, String> {
    let given: OfAttempt = serde_json::from_str(given)
        .map_err(|error| unread("what is given of the attempt", &error))?;
    let rests_on = rests_on(&given.claims, &given.amendments, &given.refused);
    Ok(serde_json::to_string_pretty(&rests_on).expect("strings are always written as JSON"))
}

/// Judges the amendments of the attempt whose records are the text `given`,
/// the JSON form of [`Given`], by the drive's ledger, whose text is `ledger`,
/// as [`judge_event_json`](crate::judge_event_json) takes it. It gives the
/// text of a list of one [`Answer`] for each that is judged, or the words that
/// say why a text cannot be read.
pub fn amendments_json(given: &str, ledger: &str) -> Result<String, String> {
    let given: Given =
        serde_json::from_str(given).map_err(|error| unread("the attempt's records", &error))?;
    let ledger: Ledger =
        serde_json::from_str(ledger).map_err(|error| unread("the ledger", &error))?;
    ledger.reads()?;
    Ok(written(&amendments(&given, &|key| ledger.holder(key))))
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Reason::Landed => "landed",
            Reason::Ended => "ended",
            Reason::Follows => "follows",
            Reason::Claims => "claims",
            Reason::MadeBy => "made_by",
        })
    }
}
