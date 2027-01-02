//! The judge's JSON form, one function of two texts, the standing and the
//! act, which gives the verdict as text or words that say why a text
//! cannot be read, and the JSON form of the two readings, each a function
//! of the standing's text that gives every proposal with its repositories
//! and its state as its changes leave it, or where each of its parts
//! stands, as text or the same words. Both
//! builds call them: the machine's through the tables of cases, and the
//! WebAssembly module's through its exports.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::error::Category;

use crate::act::{Act, Unreadable, Work};
use crate::again::{AmendedTry, Newest};
use crate::brief::{unit_brief_with, Serves};
use crate::changes::Replaced;
use crate::counted::{judge_event, Judged, Ledger, Place};
use crate::due::{due, BoltPlace};
use crate::elaborations::elaboration_launch_id;
use crate::judge::{verdict, verdict_at};
use crate::owners::{intent_owners, BoomEntry, ClaimIntents, ProposalOwner};
use crate::plan::Standing;
use crate::proposal::{PartStanding, Proposal, ProposalState, Proposed, ProposedUnit};
use crate::secret::{self, Found};
use crate::signed::{self, Log, Maker};
use crate::since::{since_made, SinceMade};
use crate::starts::{Accepted, Started};
use crate::tries::{closed_with, ClosedBolt};
use crate::verdict::{Refusal, Rule, Verdict};
use crate::written::Written;

/// An event as the log holds it: its name, such as `v1.UnitAdded`, and its
/// arguments.
#[derive(Deserialize)]
struct Event {
    name: String,
    args: serde_json::Value,
}

/// What people wrote on the plans of a standing, as the standing's text holds
/// it beside the standing: absent from one written before the rules kept it.
#[derive(Deserialize)]
struct Beside {
    #[serde(default)]
    written: Written,
}

/// A standing with what people wrote on its plans, which is left out of the
/// text where nobody wrote a word, so that such a standing reads as it did.
#[derive(Serialize)]
struct Kept<'a> {
    #[serde(flatten)]
    standing: &'a Standing,
    #[serde(skip_serializing_if = "Written::is_empty")]
    written: &'a Written,
}

/// A [`Verdict`] whose standing keeps what people wrote on its plans.
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
enum Ruled<'a> {
    Taken(Kept<'a>),
    Refused(&'a Refusal),
}

/// A verdict with each bolt that a taken removal closed, which is left out of
/// the text where it closed none.
#[derive(Serialize)]
struct Answered<'a> {
    #[serde(flatten)]
    ruled: Ruled<'a>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    closed_bolts: Vec<ClosedBolt>,
}

impl<'a> Answered<'a> {
    /// The answer of `verdict`, where `removal` is the standing before the act
    /// and the work that it removes, or none where the act removes nothing.
    fn of(
        verdict: &'a Verdict,
        written: &'a Written,
        removal: Option<(&Standing, &Work)>,
    ) -> Answered<'a> {
        match verdict {
            Verdict::Taken(standing) => Answered {
                ruled: Ruled::Taken(Kept { standing, written }),
                closed_bolts: removal.map_or_else(Vec::new, |(before, work)| {
                    closed_with(before, standing, work)
                }),
            },
            Verdict::Refused(refusal) => Answered {
                ruled: Ruled::Refused(refusal),
                closed_bolts: Vec::new(),
            },
        }
    }
}

/// The work that `act` removes, or none where it removes nothing.
fn removed(act: &Act) -> Option<&Work> {
    match act {
        Act::Remove(remove) => Some(&remove.work),
        _ => None,
    }
}

/// Judges the act whose text is `act`, an event as the log holds it,
/// against the standing whose text is `standing`. It reads no signature, so
/// it says whether the plan takes an act and never that the act counts, and it
/// knows no drive, so it takes the start of an elaboration by the accept of an
/// intent as that of the intent's first:
/// [`judge_event_json`] judges an event that a store holds. It gives the verdict's
/// text, `{ "taken": <standing> }` or `{ "refused": { "rule", "words",
/// "offer" } }`, or the words that say why a text cannot be read. Beside
/// `taken`, a removal that left nothing of other bolts has `closed_bolts`, a
/// list of `{ "bolt", "repository", "name" }`, each bolt that closed with it.
/// The standing
/// that it leaves keeps the words of people that `standing` holds, and takes
/// none of the act's, which nothing says a person wrote. It keeps no event's
/// number, so whoever folds a store's events calls [`judge_at_json`].
pub fn judge_json(standing: &str, act: &str) -> Result<String, String> {
    judged_json(standing, act, None)
}

/// Judges the act whose text is `act`, the event numbered `number` in the
/// store's order, against the standing whose text is `standing`, and gives the
/// verdict's text as [`judge_json`] does. The standing that it leaves keeps the
/// number where a later act is held to it, as [`crate::judge_at`] says.
/// `number` is a JavaScript host's, so one that is no whole number from 1 to
/// [`LAST_NUMBER`] is refused with words that say so.
pub fn judge_at_json(standing: &str, act: &str, number: f64) -> Result<String, String> {
    judged_json(standing, act, Some(event_number(number)?))
}

/// The largest whole number that a JavaScript host holds with each before it.
const LAST_NUMBER: u64 = 9_007_199_254_740_991;

/// The number of an event that a JavaScript host gives. A whole number is
/// written with its digits alone, so any other does not read as one.
fn event_number(number: f64) -> Result<u64, String> {
    let written = number.to_string();
    match written.parse() {
        Ok(whole @ 1..=LAST_NUMBER) => Ok(whole),
        _ => Err(format!(
            "the event's number is a whole number from 1 to {LAST_NUMBER}, and {written} is none"
        )),
    }
}

/// The verdict's text on `act`, at `number` where its caller gives one.
fn judged_json(standing: &str, act: &str, number: Option<u64>) -> Result<String, String> {
    let (standing, written) = read_kept(standing)?;
    let event: Event = serde_json::from_str(act).map_err(|error| unread("the act", &error))?;
    let act =
        Act::from_event(&event.name, event.args).map_err(|unreadable| unreadable.to_string())?;
    // The verdict holds only strings, numbers, lists and maps keyed by
    // strings, which serde_json always writes.
    let verdict = match number {
        Some(number) => verdict_at(&standing, &act, number),
        None => verdict(&standing, &act),
    };
    let removal = removed(&act).map(|work| (&standing, work));
    Ok(
        serde_json::to_string_pretty(&Answered::of(&verdict, &written, removal))
            .expect("a verdict is always written as JSON"),
    )
}

/// Judges the event of a store whose text is `event`, with its signature,
/// against the standing that the events before it leave, whose text is
/// `standing`. `place` is the text of `{ "drive", "number", "head",
/// "last_acts" }`, where the event stands in its store, and `ledger` that of
/// `{ "keys": [{ "member", "key", "registered", "revoked" }], "heads":
/// [{ "entry", "size" }], "incomplete" }`, what the drive's ledger holds.
///
/// The answer is as good as what the caller proves of the last two. `head`
/// is of the caller's own tree over the store's log, at the number that the
/// event says it read, and never a copy of what the event says. `heads` are
/// only those that the store's own object wrote, each a head of the store's
/// own tree. `keys` are each key up to a head of the ledger that the caller
/// checked, and `incomplete` is null; or it says why there can be more, and
/// `heads` are those before the first entry that did not read.
///
/// It gives the text
/// of `{ "verdict", "key", "member", "last_act" }`: the verdict as
/// [`judge_json`] gives it, the fingerprint of the key that the event's
/// signature names, the member who signed it, and the hash to keep as that
/// member's last act, each null where there is none. The standing of a taken
/// answer keeps its notes, by which [`unit_brief_json`] gives them. An event that does not
/// read is refused under `unreadable`, and the caller goes on to the next.
/// The words that say why a text cannot be read are of the caller's own three:
/// the standing, the place and the ledger.
pub fn judge_event_json(
    standing: &str,
    event: &str,
    place: &str,
    ledger: &str,
) -> Result<String, String> {
    let (mut standing, mut written) = read_kept(standing)?;
    let place: Place =
        serde_json::from_str(place).map_err(|error| unread("the event's place", &error))?;
    let ledger: Ledger =
        serde_json::from_str(ledger).map_err(|error| unread("the ledger", &error))?;
    ledger.reads()?;
    let mut removal = None;
    let judged = match serde_json::from_str::<Event>(event) {
        Ok(event) => {
            let act = Act::from_event(&event.name, event.args.clone()).ok();
            removal = act
                .as_ref()
                .and_then(removed)
                .map(|work| (standing.clone(), work.clone()));
            let holders = |key: &_| ledger.holder(key);
            let judged = judge_event(&mut standing, &event.name, &event.args, &place, &holders);
            if judged.taken.is_ok() {
                written.keep(&standing, &event.name, &event.args);
            }
            judged
        }
        Err(error) => Judged {
            checked: None,
            taken: Err(Refusal::new(Rule::Unreadable, unread("the event", &error))),
        },
    };
    let verdict = match judged.taken {
        Ok(()) => Verdict::Taken(Box::new(standing)),
        Err(refusal) => Verdict::Refused(refusal),
    };
    let checked = judged.checked.as_ref();
    let removal = removal.as_ref().map(|(before, work)| (before, work));
    let answer = serde_json::json!({
        "verdict": Answered::of(&verdict, &written, removal),
        "key": checked.and_then(|checked| checked.key.as_ref()),
        "member": checked.and_then(|checked| checked.member.as_ref()),
        "last_act": checked.and_then(|checked| checked.last_act.as_ref()),
    });
    Ok(answer.to_string())
}

/// A proposal as its changes leave the plan, an entry of `proposed_json`:
/// the proposal's id, the repositories that it covers and where it
/// stands, each as the standing holds it, its last change, its bolts
/// and units at that change, and what it changes of each. The rules alone set its repositories, when it
/// is made, and its state, at each answer to it or to one of its parts
/// (a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one;
/// a-proposal-takes-a-yes-for-each-owners-part), so a reader takes both
/// from this entry and never from the standing's fields.
#[derive(Serialize)]
struct ProposedEntry<'a> {
    proposal: &'a str,
    repositories: &'a [String],
    state: ProposalState,
    changes: u64,
    #[serde(flatten)]
    proposed: Proposed,
}

/// Where each part of a proposal stands, an entry of
/// `part_standings_json`: the proposal's id, its last change, and each
/// part at that change.
#[derive(Serialize)]
struct PartStandingsEntry<'a> {
    proposal: &'a str,
    changes: u64,
    parts: Vec<PartStanding>,
}

/// Reads each proposal of the standing whose text is `standing` at its
/// last change, 0 where it holds none, as its changes leave the plan. It
/// gives the text of a list of one entry for each proposal, in the
/// standing's order, `{ "proposal", "repositories", "state", "changes",
/// "bolts", "units", "bolt_changes", "unit_changes", "no_work", "milestones",
/// "left_out" }`, or the words that say why a text cannot be read. `replaced` is the text of what the caller knows
/// from Boom of the rules that were replaced, a list of `{ "claim", "by" }`,
/// each `<name>@<version>`, or none where nobody asked Boom.
pub fn proposed_json(standing: &str, replaced: Option<&str>) -> Result<String, String> {
    let standing = read_standing(standing)?;
    let replaced: Vec<Replaced> = replaced
        .map(|text| {
            serde_json::from_str(text).map_err(|error| unread("the replaced rules", &error))
        })
        .transpose()?
        .unwrap_or_default();
    let entries: Vec<ProposedEntry> = standing
        .proposals
        .iter()
        .map(|proposal| ProposedEntry {
            proposal: &proposal.proposal,
            repositories: &proposal.repositories,
            state: proposal.state,
            changes: proposal.last_change(),
            proposed: standing
                .proposed_with(&proposal.proposal, proposal.last_change(), &replaced)
                .expect("each proposal of a standing is read from it"),
        })
        .collect();
    Ok(written(&entries))
}

/// Reads where each part of each proposal of the standing whose text is
/// `standing` stands at the proposal's last change, 0 where it holds none.
/// It gives the text of a list of one entry for each proposal, in the
/// standing's order, `{ "proposal", "changes", "parts" }`, each part with
/// its state, its newest answer and whether that answer stands, or the
/// words that say why the text cannot be read.
pub fn part_standings_json(standing: &str) -> Result<String, String> {
    let standing = read_standing(standing)?;
    let entries: Vec<PartStandingsEntry> = standing
        .proposals
        .iter()
        .map(|proposal| PartStandingsEntry {
            proposal: &proposal.proposal,
            changes: proposal.last_change(),
            parts: standing
                .part_standings(&proposal.proposal, proposal.last_change())
                .expect("each proposal of a standing is read from it"),
        })
        .collect();
    Ok(written(&entries))
}

/// Reads each milestone of the standing whose text is `standing` that is not
/// dropped, in the drive's order, where `met` is the text of a list of the ids
/// of the targets whose claim's work runs where they ask, as the caller found.
/// It gives the text of a list, each `{ "milestone", "name", "says", "state",
/// "left", "targets" }`, `state` one of `open` and `reached`, and each target
/// `{ "target", "met" }`, or the words that say why a text cannot be read.
pub fn milestones_json(standing: &str, met: &str) -> Result<String, String> {
    let standing = read_standing(standing)?;
    let met = serde_json::from_str(met).map_err(|error| unread("the targets met", &error))?;
    Ok(written(&standing.milestone_standings(&met)))
}

/// The changes of a proposal that carry a member's signature, which the
/// standing does not hold.
#[derive(Deserialize)]
struct SignedChanges {
    proposal: String,
    signed: Vec<u64>,
}

/// What came into a proposal since it was made, an entry of
/// `since_made_json`.
#[derive(Serialize)]
struct SinceEntry<'a> {
    proposal: &'a str,
    changes: u64,
    marks: BTreeMap<String, SinceMade>,
    taken_out: Vec<ProposedUnit>,
    emptied_bolts: Vec<String>,
}

/// Reads what agents' changes brought into each proposal of the standing
/// whose text is `standing` since it was made. `signed` is the text of a list
/// of `{ "proposal", "signed" }`, the numbers of the proposal's changes that
/// carry a member's signature. It gives the text of a list of one entry for
/// each proposal, in the standing's order, `{ "proposal", "changes", "marks",
/// "taken_out", "emptied_bolts" }`: `added` or `changed` by the unit's id,
/// each unit taken out as it was before it went, and the id of each new bolt
/// that they left empty, all three empty for a proposal that has its answer.
/// Or it gives the words that say why a text cannot be read, or which
/// waiting proposal has changes that `signed` does not name: read as if
/// nobody had signed, a member's change would get a mark.
pub fn since_made_json(standing: &str, signed: &str) -> Result<String, String> {
    let standing = read_standing(standing)?;
    let signed: Vec<SignedChanges> = serde_json::from_str(signed)
        .map_err(|error| unread("the list of signed changes", &error))?;
    let entry = |proposal| since_entry(&standing, proposal, &signed);
    let entries: Result<Vec<SinceEntry>, String> = standing.proposals.iter().map(entry).collect();
    Ok(written(&entries?))
}

/// The entry of `since_made_json` for `proposal` of `standing`.
fn since_entry<'a>(
    standing: &Standing,
    proposal: &'a Proposal,
    signed: &[SignedChanges],
) -> Result<SinceEntry<'a>, String> {
    let id = &proposal.proposal;
    let changes = proposal.last_change();
    let named = signed.iter().find(|named| named.proposal == *id);
    if named.is_none() && proposal.waits() && changes > 0 {
        return Err(format!(
            "the signed changes do not name the proposal {id}, which waits and has changes"
        ));
    }
    let numbers = named.map_or(&[][..], |named| &named.signed);
    let since = since_made(standing, id, numbers);
    let proposed = standing
        .proposed_with(id, changes, &[])
        .expect("each proposal of a standing is read from it");
    let emptied_bolts = since.emptied_bolts(&proposed.bolts, &proposed.units);
    Ok(SinceEntry {
        proposal: id,
        changes,
        marks: since.marks,
        taken_out: since.taken_out,
        emptied_bolts,
    })
}

/// Whom a proposal counts for, an entry of `owners_json`.
#[derive(Serialize)]
struct OwnersEntry<'a> {
    proposal: &'a str,
    changes: u64,
    #[serde(flatten)]
    owner: ProposalOwner,
}

/// Reads whom each proposal of the standing whose text is `standing` counts
/// for at its last change. `log` is the text of a list of the entries of
/// Boom's log, in its order, each `{ "counted", "signed", "signature" }`;
/// `claims` that of the intents that claims name in Boom, a list of
/// `{ "claim", "intents" }`; and `ledger` that of the drive's ledger, as
/// [`judge_event_json`] takes it. It gives the text of a list of one entry
/// for each proposal, in the standing's order, `{ "proposal", "changes",
/// "owner", "parts" }`, each part `{ "part", "owner", "intents" }`, or the
/// words that say why a text cannot be read.
pub fn owners_json(
    standing: &str,
    log: &str,
    claims: &str,
    ledger: &str,
) -> Result<String, String> {
    let standing = read_standing(standing)?;
    let log: Vec<BoomEntry> =
        serde_json::from_str(log).map_err(|error| unread("Boom's log", &error))?;
    let claims: Vec<ClaimIntents> =
        serde_json::from_str(claims).map_err(|error| unread("the claims' intents", &error))?;
    let ledger: Ledger =
        serde_json::from_str(ledger).map_err(|error| unread("the ledger", &error))?;
    ledger.reads()?;
    let served: Vec<String> = standing
        .proposals
        .iter()
        .flat_map(|proposal| standing.intents_served(&proposal.proposal, &claims))
        .collect();
    let served = served.iter().map(String::as_str);
    let owners = intent_owners(&log, served, &|key| ledger.holder(key));
    let entries: Vec<OwnersEntry> = standing
        .proposals
        .iter()
        .map(|proposal| OwnersEntry {
            proposal: &proposal.proposal,
            changes: proposal.last_change(),
            owner: standing
                .owners_of(&proposal.proposal, &claims, &owners)
                .expect("each proposal of a standing is read from it"),
        })
        .collect();
    Ok(written(&entries))
}

/// Gives what is due of the plan of the standing whose text is `standing`,
/// where the text `places` is a list of what is known of its bolts, each
/// `{ "bolt", "stage", "head_commit" }`. It gives the text of a list, each
/// `{ "start_bolt": <id> }`, `{ "start_unit": <id> }`, `{ "request_merge":
/// <id> }` or `{ "cancel_merge": <id> }`, or the words that say why a text cannot be read.
/// The text `amended` is a list of the amendments of ended tries, each
/// `{ "launch", "amendment" }`, which takes the place of the standing's own; with
/// none given, the standing's own `amended` stands. So it does with `newest`, the
/// text of a list of which version is in force in the place of each that a queued
/// unit names, each `{ "claim", "in_force" }`, with `"deprecated": true` where a
/// person took the rule out of force with nothing in its place.
pub fn due_json(
    standing: &str,
    places: &str,
    amended: Option<&str>,
    newest: Option<&str>,
) -> Result<String, String> {
    let mut standing = read_standing(standing)?;
    let places: Vec<BoltPlace> =
        serde_json::from_str(places).map_err(|error| unread("the bolts' places", &error))?;
    if let Some(amended) = amended {
        let amended: Vec<AmendedTry> = serde_json::from_str(amended)
            .map_err(|error| unread("the amendments of ended tries", &error))?;
        standing.amended = amended;
    }
    if let Some(newest) = newest {
        let newest: Vec<Newest> = serde_json::from_str(newest)
            .map_err(|error| unread("the versions in force", &error))?;
        standing.newest = Some(newest);
    }
    Ok(written(&due(&standing, &places)))
}

/// Gives the brief of the launch on `drive` of the unit whose id is `unit`,
/// of the plan of the standing whose text is `standing`: Markdown, not JSON,
/// or the words that say why there is none. `serves` is the text of the
/// intents of the unit's claims as Boom holds them, a list of
/// `{ "intent", "words" }`, or none where nobody asked Boom. The brief holds
/// what people wrote on the unit's plan where [`judge_event_json`] left the
/// standing's text.
pub fn unit_brief_json(
    standing: &str,
    unit: &str,
    drive: &str,
    serves: Option<&str>,
) -> Result<String, String> {
    let (standing, written) = read_kept(standing)?;
    let held = standing.plan.unit(unit);
    let held = held.ok_or_else(|| format!("the plan holds no unit {unit}"))?;
    let serves: Option<Vec<Serves>> = serves
        .map(|text| {
            serde_json::from_str(text).map_err(|error| unread("the unit's intents", &error))
        })
        .transpose()?;
    let serves = serves.as_deref();
    Ok(unit_brief_with(&standing, &written, held, drive, serves))
}

/// Why [`made_act_json`] makes no act.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unmade {
    /// The act's own fields hold a secret, so no key signs them: where.
    Secret(Found),
    /// Any other reason, in words.
    Words(String),
}

impl From<String> for Unmade {
    fn from(words: String) -> Unmade {
        Unmade::Words(words)
    }
}

/// Makes the signed act whose name is `act`, such as `ProposalPartAnswered`
/// or `ElaborationAnswered`, over the standing whose text is `standing`: `own`
/// is the text of the act's own fields, and `maker` that of `{ "drive",
/// "read_up_to": { "number", "head" }, "signers_last_act" }`. It gives the
/// text of `{ "args", "signed" }`: the event's arguments with a null
/// `signature`, and the text whose UTF-8 bytes the member signs; or why there
/// is none. The look for a secret in `own` comes first, since a later refusal
/// can repeat a value.
pub fn made_act_json(standing: &str, act: &str, own: &str, maker: &str) -> Result<String, Unmade> {
    let own = serde_json::from_str(own).map_err(|error| unread("the act's fields", &error))?;
    if let Some(found) = secret::first_in(&own) {
        return Err(Unmade::Secret(found));
    }
    let standing = read_standing(standing)?;
    let maker: Maker =
        serde_json::from_str(maker).map_err(|error| unread("what its maker read", &error))?;
    let args = signed::made(&standing, act, own, &maker)?;
    let bytes = signed::signed_bytes(&args);
    let made = serde_json::json!({"args": args, "signed": String::from_utf8_lossy(&bytes)});
    Ok(made.to_string())
}

/// Checks the signed act whose text is `act`, an event as the log holds it,
/// against the standing that the events before it leave, whose text is
/// `standing`, and what the store's log gives, the text `log` of `{ "drive",
/// "before", "head", "signers_last_act" }`. It gives the text of `{ "signed",
/// "hash" }`: the text whose UTF-8 bytes its signature is over, which its
/// caller checks where it does not ask [`judge_event_json`], and the hash by which the member's next act names it; or
/// the words that say what does not hold.
pub fn check_act_json(standing: &str, act: &str, log: &str) -> Result<String, String> {
    let standing = read_standing(standing)?;
    let event: Event = serde_json::from_str(act).map_err(|error| unread("the act", &error))?;
    let log: Log =
        serde_json::from_str(log).map_err(|error| unread("what the log gives", &error))?;
    signed::check(&standing, &event.name, &event.args, &log)?;
    let checked = serde_json::json!({
        "signed": String::from_utf8_lossy(&signed::signed_bytes(&event.args)),
        "hash": signed::act_hash(&event.args),
    });
    Ok(checked.to_string())
}

/// What the yes to the elaboration whose text is `started` starts, `{
/// "subject", "intents", "kind", "repository" }` with `questions` and
/// `answers` where its card had questions and `note` where the member wrote
/// one, and what it still waits for.
/// `accepts` is the text of a list of the accepts of intents that count, each
/// `{ "intent", "starts" }`. It gives the text of `{ "text", "digest",
/// "waits_for" }`: the text that is hashed, its digest, and each intent of the
/// elaboration with no accept that carries this digest; or the words that say
/// why a text cannot be read.
pub fn starts_json(started: &str, accepts: &str) -> Result<String, String> {
    let read = |error: serde_json::Error| unread("what the yes starts", &error);
    let started: serde_json::Value = serde_json::from_str(started).map_err(read)?;
    if started.get("questions").is_some() != started.get("answers").is_some() {
        return Err(
            "what the yes starts cannot be read: `questions` and `answers` go together".into(),
        );
    }
    let started: Started = serde_json::from_value(started).map_err(read)?;
    if started.intents.is_empty() {
        return Err("what the yes starts cannot be read: `intents` names no intent".into());
    }
    let accepts: Vec<Accepted> =
        serde_json::from_str(accepts).map_err(|error| unread("the accepts", &error))?;
    let starts = serde_json::json!({
        "text": started.text(),
        "digest": started.digest(),
        "waits_for": started.waits_for(&accepts),
    });
    Ok(starts.to_string())
}

/// The standing whose text is `standing`, or the words that say why it
/// cannot be read, which the judge and the two readings give alike.
fn read_standing(standing: &str) -> Result<Standing, String> {
    serde_json::from_str(standing).map_err(|error| unread("the standing", &error))
}

/// The standing whose text is `standing`, with what people wrote on its plans,
/// or the words that say why it cannot be read.
fn read_kept(standing: &str) -> Result<(Standing, Written), String> {
    let held = read_standing(standing)?;
    let beside = serde_json::from_str::<Beside>(standing);
    let beside = beside.map_err(|error| unread("the standing", &error))?;
    Ok((held, beside.written))
}

/// The pretty text of a reading's entries. They hold only strings,
/// numbers, booleans, nulls, lists and maps keyed by strings, which
/// serde_json always writes.
pub(crate) fn written<T: Serialize>(entries: &[T]) -> String {
    serde_json::to_string_pretty(entries).expect("a reading is always written as JSON")
}

/// Why the text of `what` cannot be read.
pub(crate) fn unread(what: &str, error: &serde_json::Error) -> String {
    match error.classify() {
        Category::Data => format!("{what} cannot be read: {error}"),
        Category::Io | Category::Syntax | Category::Eof => format!("{what} is not JSON: {error}"),
    }
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unreadable::NoAct(name) => {
                write!(f, "the event {name} is no act on the plan or a proposal")
            }
            Unreadable::Args(name, error) => write!(f, "the event {name} cannot be read: {error}"),
        }
    }
}

/// Gives the id of the launch of the elaboration `elaboration` of `drive` that
/// rests on the act that the text `cause` names, as `cause` of
/// `v1.ElaborationStarted` does, or the words that say why it cannot be read.
pub fn elaboration_launch_json(
    drive: &str,
    elaboration: &str,
    cause: &str,
) -> Result<String, String> {
    let cause = serde_json::from_str(cause).map_err(|error| unread("the cause", &error))?;
    Ok(elaboration_launch_id(drive, elaboration, &cause))
}
