//! Whether a member's act counts: its signature verifies, by weir's check,
//! with a key that the drive's ledger holds for a member, over the very
//! proposal and the drive that the store holds. The command line's tables
//! and its writes, and the cloud, ask this one check of each event, so no
//! two of them count an act apart
//! (a-carried-act-counts-only-by-its-makers-own-signature;
//! every-approval-is-signed-with-its-approvers-passkey;
//! a-rule-two-tools-apply-has-one-owner).
//!
//! An act that does not count is refused under
//! [`Rule::ActNotCounted`](crate::Rule::ActNotCounted), with why, and
//! changes nothing, so the store goes on and a later act of the member
//! still counts. An act that the ledger does not let anybody judge, as it
//! does not read or is not known up to the act, is neither a yes nor none
//! ([`Uncounted::NotJudged`]): it is refused under
//! [`Rule::ActNotJudged`](crate::Rule::ActNotJudged), and a caller that
//! meets one writes nothing and acts on nothing of the store
//! (a-gate-check-fails-what-it-cannot-read).
//!
//! The signer is the member for whom the ledger holds the key that
//! verified, and never a name that the act gives
//! (who-signed-is-read-from-the-key). This module opens no ledger and no
//! store: its caller gives what they hold.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use weir_sign::{fingerprint, signing_key, PublicKey, Touch};

use crate::act::Act;
use crate::elaborations::is_the_intents_first;
use crate::judge::judge_at;
use crate::milestones::Target;
use crate::plan::Standing;
use crate::signed::{self, Log};
use crate::verdict::{Refusal, Rule};

/// The namespace that every member's signature in Rollway is made in.
pub const NAMESPACE: &str = "rollway";

/// Takes `key` only where a touch signs with it: a key of a security key's
/// type, a passkey's among them
/// (a-members-answer-in-rollway-is-signed-on-the-host-with-their-own-key;
/// every-tool-takes-a-passkey-and-both-security-key-types). It refuses every
/// other key, naming its type and the two types that an account's drive takes.
pub fn check_key_type(key: &PublicKey) -> Result<(), String> {
    match weir_sign::check_key_type(key) {
        Ok(Touch::Yes) => Ok(()),
        Ok(Touch::No) | Err(_) => Err(no_touch(key)),
    }
}

/// Verifies `signature`, an armored SSH signature, over `bytes` by
/// `public_key`: the key's type first, by [`check_key_type`], then
/// weir-sign's check in the namespace `rollway`, and a touch that signed
/// it; and says why where it does not
/// (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
pub fn verify(public_key: &PublicKey, bytes: &[u8], signature: &str) -> Result<(), String> {
    check_key_type(public_key)?;
    match weir_sign::verify(NAMESPACE, public_key, bytes, signature) {
        Ok(Touch::Yes) => Ok(()),
        Ok(Touch::No) => Err(no_touch(public_key)),
        Err(refusal) => Err(refusal.to_string()),
    }
}

/// Verifies `signature` as [`verify`] does, for a computer's own ledger, which
/// takes its owner's plain SSH key too: the answer is whether a touch signed
/// it. A security key's signature with no touch is refused all the same
/// (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
pub fn verify_any(public_key: &PublicKey, bytes: &[u8], signature: &str) -> Result<Touch, String> {
    weir_sign::verify(NAMESPACE, public_key, bytes, signature)
        .map_err(|refusal| refusal.to_string())
}

/// Why `key` signs no person's act on an account's drive: its type signs with
/// no touch, so no signature of it shows its person present.
fn no_touch(key: &PublicKey) -> String {
    format!(
        "a key of type {} signs without showing its person present; a person's act takes sk-ssh-ed25519@openssh.com or sk-ecdsa-sha2-nistp256@openssh.com",
        key.algorithm().as_str()
    )
}

/// Why an act does not count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Uncounted {
    /// The act is wrong, by itself or by a ledger that was read, for these
    /// words: it counts for nothing.
    Wrong(String),
    /// Nothing says whether the act counts, though all of it that needs no
    /// ledger holds: it is neither a yes nor none.
    NotJudged {
        /// The fingerprint of the key that signed it.
        key: String,
        /// Why the ledger does not say, in the ledger's own words.
        why: String,
    },
}

impl From<String> for Uncounted {
    fn from(why: String) -> Uncounted {
        Uncounted::Wrong(why)
    }
}

impl fmt::Display for Uncounted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Uncounted::Wrong(why) => f.write_str(why),
            Uncounted::NotJudged { key, why } => {
                write!(f, "nothing says whether the key {key} counts for it: {why}")
            }
        }
    }
}

/// Whose a key is, and which acts of one store it counts for: those
/// numbered past `after`, up to `until`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder {
    /// The member's id.
    pub member: String,
    /// The last act that the ledger held before it registered the key.
    pub after: u64,
    /// The last act that the ledger held before it revoked the key, or none
    /// where the key stands.
    pub until: Option<u64>,
    /// Where the ledger is not known to its end, or none where it is.
    pub unsure: Option<Unsure>,
}

/// Where a ledger is not known to its end: a later entry can revoke a key,
/// so nothing says whether the key stood for an act past `past`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsure {
    /// The last act that a head which was read holds.
    pub past: u64,
    /// Why the rest is not known.
    pub why: String,
}

/// A head of the drive's store, as an entry of the ledger holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreHead {
    pub entry: u64,
    /// The number of the store's events that the head holds.
    pub size: u64,
}

impl Holder {
    /// The holder of the key that the ledger registered for `member` at the
    /// entry `registered`, and revoked at `revoked` where it did, for the
    /// acts of the store whose heads the ledger holds as `heads`. An act
    /// counts for good where its key stood when the first head that holds
    /// it entered the ledger, and one that no head holds counts while its
    /// key stands. `incomplete` says why the ledger's entries are not all
    /// known, or is none where they are: the key then counts only for the
    /// acts that the largest of `heads` holds
    /// (a-gate-check-fails-what-it-cannot-read).
    pub fn of(
        member: String,
        registered: u64,
        revoked: Option<u64>,
        heads: &[StoreHead],
        incomplete: Option<&str>,
    ) -> Holder {
        let held_before = |entry: u64| {
            let before = heads.iter().filter(|head| head.entry < entry);
            before.map(|head| head.size).max().unwrap_or_default()
        };
        Holder {
            member,
            after: held_before(registered),
            until: revoked.map(held_before),
            unsure: incomplete.map(|why| Unsure {
                past: held_before(u64::MAX),
                why: why.to_owned(),
            }),
        }
    }

    /// That the key does not count for the act numbered `number`, with why;
    /// else why nothing says whether it does, or none where it does.
    fn counts(&self, number: u64) -> Result<Option<String>, String> {
        if number <= self.after {
            return Err("the drive's ledger held the act before it held the key".to_owned());
        }
        if self.until.is_some_and(|until| number > until) {
            return Err("the drive's ledger revoked the key before it held the act".to_owned());
        }
        let unsure = self.unsure.as_ref();
        let unsure = unsure.filter(|unsure| number > unsure.past);
        Ok(unsure.map(|unsure| unsure.why.clone()))
    }
}

/// Reads the drive's ledger for a key: who holds it, none where the ledger
/// never held it for a member, or why the ledger cannot be read.
pub type Holders<'a> = &'a dyn Fn(&PublicKey) -> Result<Option<Holder>, String>;

/// Names the machine whose key a ledger holds or held, or none.
pub type Machines<'a> = &'a dyn Fn(&PublicKey) -> Option<String>;

/// The keys of a drive's ledger, as the check of an act reads them.
#[derive(Clone, Copy)]
pub struct Keys<'a> {
    holders: Holders<'a>,
    /// The machines of a computer's own ledger, or none for an account's.
    own: Option<Machines<'a>>,
}

impl<'a> Keys<'a> {
    /// The keys of an account's ledger, of which only one that a touch signs
    /// with counts.
    pub fn of_account(holders: Holders<'a>) -> Keys<'a> {
        Keys { holders, own: None }
    }

    /// The keys of a computer's own ledger, where its owner's plain SSH key
    /// counts too, and a key of one of `machines` never does
    /// (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
    pub fn of_computer(holders: Holders<'a>, machines: Machines<'a>) -> Keys<'a> {
        Keys {
            holders,
            own: Some(machines),
        }
    }

    /// That `signature` over `bytes` is by `key`, of a kind that this ledger
    /// takes, or why not.
    fn verify(&self, key: &PublicKey, bytes: &[u8], signature: &str) -> Result<(), String> {
        match self.own {
            Some(_) => verify_any(key, bytes, signature).map(|_| ()),
            None => verify(key, bytes, signature),
        }
    }

    /// Why no person's act counts by `key`, which the ledger holds for no
    /// member.
    fn no_member(&self, key: &PublicKey) -> String {
        let by = fingerprint(key);
        match self.own.and_then(|machines| machines(key)) {
            Some(machine) => a_machines(&by, &machine),
            None => format!("the drive's ledger holds the key {by} for no member"),
        }
    }
}

/// Why the key `key`, by its fingerprint, signs no person's act: it is of
/// `machine`.
pub fn a_machines(key: &str, machine: &str) -> String {
    format!(
        "the key {key} is of the machine {machine}, whose key signs the heads of stores and never a person's act"
    )
}

/// A member's key, as the drive's ledger holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberKey {
    /// The member's id.
    pub member: String,
    /// The key's OpenSSH line.
    pub key: String,
    /// The entry that registered it.
    pub registered: u64,
    /// The entry that revoked it, or none while it stands.
    pub revoked: Option<u64>,
}

impl MemberKey {
    fn read(&self) -> Result<PublicKey, String> {
        PublicKey::from_openssh(&self.key)
            .map_err(|error| format!("the ledger's key of {} does not read: {error}", self.member))
    }
}

/// What a drive's ledger gives, in the JSON form that the cloud speaks:
/// each key that it ever held for a member, a revoked one too, and the heads
/// of this store that prove how far its log had come at an entry. Its caller
/// proves both: `heads` are only those that the store's own object wrote, or
/// its own host where it has no object, each checked against the store's own
/// tree, and `keys` are complete up to a head of the ledger that the caller
/// checked.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    pub keys: Vec<MemberKey>,
    pub heads: Vec<StoreHead>,
    /// Why `keys` are not complete, such as an entry that the caller cannot
    /// read, with `heads` those before it; or none where they are. The caller
    /// says one of the two, so it is never left out.
    #[serde(deserialize_with = "crate::plan::present")]
    pub incomplete: Option<String>,
}

impl Ledger {
    /// That each key of the ledger reads, or why one does not.
    pub fn reads(&self) -> Result<(), String> {
        self.keys
            .iter()
            .try_for_each(|held| held.read().map(|_| ()))
    }

    /// Who holds `key`, by its key data and never by its comment.
    pub fn holder(&self, key: &PublicKey) -> Result<Option<Holder>, String> {
        for held in &self.keys {
            if held.read()?.key_data() == key.key_data() {
                let member = held.member.clone();
                return Ok(Some(Holder::of(
                    member,
                    held.registered,
                    held.revoked,
                    &self.heads,
                    self.incomplete.as_deref(),
                )));
            }
        }
        self.incomplete.clone().map_or(Ok(None), Err)
    }
}

/// Where an event stands in its store.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// The drive whose store holds the event, or `local`.
    pub drive: String,
    /// The event's number in the store's order, from 1.
    pub number: u64,
    /// The head of the store's tree at the number that the act says its
    /// maker had read, or none where the store holds no such event before it.
    /// It comes from the caller's own tree over its log, and never from the
    /// event: the check compares the two.
    pub head: Option<String>,
    /// The hash of each member's last signed act before the event, by the
    /// member's id.
    pub last_acts: BTreeMap<String, String>,
}

/// A signed act, as it was checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    /// The fingerprint of the key that the signature names, or none.
    pub key: Option<String>,
    /// The member whose key signed it, or none where the signature does not
    /// verify or the ledger never held the key.
    pub member: Option<String>,
    /// The act's hash where it is its member's last act from here on, by any
    /// key that the ledger ever held for them: only where it names this drive
    /// and names the member's last act before it. So a copy of an older act,
    /// or of an act on another drive, moves nothing. One that follows is the
    /// last whether or not it counts, since the ledger can revoke the key of
    /// an act that later ones already name.
    pub last_act: Option<String>,
    /// That it counts, or why not.
    pub counts: Result<(), Uncounted>,
}

/// Whether `act` counts only by a member's signature: an answer, a unit
/// added to an open bolt, a unit's waits set, a removal of work, an approval of a bolt, a
/// change of the drive's milestones and a target in words ended. A
/// change of a proposal and a move of a bolt can be an agent's, which carries
/// no signature.
pub fn takes_a_member(act: &Act) -> bool {
    matches!(
        act,
        Act::Answer(_)
            | Act::AnswerPart(_)
            | Act::AnswerElaboration(_)
            | Act::AddUnit(_)
            | Act::SetWaits(_)
            | Act::Remove(_)
            | Act::Approve(_)
            | Act::ChangeMilestones(_)
            | Act::EndTarget(_)
    )
}

/// Checks the event `name` with `args` at `place` of its store, whose
/// earlier events leave `standing`, by the `keys` of the drive's ledger. None
/// where the event needs no signature and carries none, as an agent's change
/// does, and where it reads as no act, which the judge refuses.
pub fn checked(
    standing: &Standing,
    name: &str,
    args: &Value,
    place: &Place,
    keys: Keys<'_>,
) -> Option<Checked> {
    let act = Act::from_event(name, args.clone()).ok()?;
    let signature = args["signature"].as_str();
    if signature.is_none() && !takes_a_member(&act) {
        return None;
    }
    let mut checked = Checked {
        key: None,
        member: None,
        last_act: None,
        counts: Ok(()),
    };
    checked.counts = match signature {
        None => Err("it carries no signature".to_owned().into()),
        Some(signature) => match signing_key(signature) {
            None => Err("its signature is not an SSH signature that names a key"
                .to_owned()
                .into()),
            Some(key) => {
                checked.key = Some(fingerprint(&key));
                let verified = keys.verify(&key, &signed::signed_bytes(args), signature);
                verified.map_err(Uncounted::Wrong).and_then(|()| {
                    signed_by(
                        &mut checked,
                        standing,
                        (name, args),
                        &act,
                        place,
                        &key,
                        keys,
                    )
                })
            }
        },
    };
    Some(checked)
}

/// Checks, as [`checked`] does, all of an act but its signature, which `key`
/// is yet to make: what a command asks before it asks the person for a
/// touch.
pub fn follows(
    standing: &Standing,
    name: &str,
    args: &Value,
    place: &Place,
    key: &PublicKey,
    keys: Keys<'_>,
) -> Checked {
    let mut checked = Checked {
        key: Some(fingerprint(key)),
        member: None,
        last_act: None,
        counts: Ok(()),
    };
    checked.counts = match Act::from_event(name, args.clone()) {
        Ok(act) => signed_by(&mut checked, standing, (name, args), &act, place, key, keys),
        Err(unreadable) => Err(unreadable.to_string().into()),
    };
    checked
}

/// That the act `act`, the event `name` with `args`, counts at `place` where
/// `key` signed it, and keeps in `checked` whose act it is.
fn signed_by(
    checked: &mut Checked,
    standing: &Standing,
    (name, args): (&str, &Value),
    act: &Act,
    place: &Place,
    key: &PublicKey,
    keys: Keys<'_>,
) -> Result<(), Uncounted> {
    let by = fingerprint(key);
    let holder = match (keys.holders)(key) {
        Ok(Some(holder)) => holder,
        Ok(None) => return Err(keys.no_member(key).into()),
        Err(why) => {
            // Nobody knows whose act it is, so it is held to all but its
            // member's act before it.
            let last = args["signers_last_act"].as_str();
            formed(standing, (name, args), place, last)?;
            return Err(Uncounted::NotJudged { key: by, why });
        }
    };
    checked.member = Some(holder.member.clone());
    let last = place.last_acts.get(&holder.member).map(String::as_str);
    let follows =
        args["drive"] == place.drive.as_str() && args["signers_last_act"].as_str() == last;
    if args["format"] == signed::FORMAT && follows {
        checked.last_act = Some(signed::act_hash(args));
    }
    let unsure = holder
        .counts(place.number)
        .map_err(|why| format!("{why}: {by}, a key of {}", holder.member))?;
    formed(standing, (name, args), place, last)?;
    if let Act::Approve(approve) = act {
        if approve.approver != holder.member {
            return Err(format!(
                "it names {} as its approver, and {} signed it",
                approve.approver, holder.member
            )
            .into());
        }
    }
    if let Act::EndTarget(end) = act {
        let held = standing.milestone(&end.milestone);
        let mut targets = held.iter().flat_map(|held| &held.targets);
        let named = targets.find_map(|target| match target {
            Target::Words { id, by, .. } if *id == end.target => Some(by),
            _ => None,
        });
        if let Some(named) = named.filter(|named| **named != holder.member) {
            return Err(format!(
                "the target {} ends by the word of {named} alone, and {} signed it",
                end.target, holder.member
            )
            .into());
        }
    }
    match unsure {
        Some(why) => Err(Uncounted::NotJudged { key: by, why }),
        None => Ok(()),
    }
}

/// That the event `name` with `args` holds at `place` in all
/// that needs no ledger, where `last` is its member's act before it: the form
/// `rollway-act/1` and what it names.
fn formed(
    standing: &Standing,
    (name, args): (&str, &Value),
    place: &Place,
    last: Option<&str>,
) -> Result<(), String> {
    let log = Log {
        drive: place.drive.clone(),
        before: place.number.saturating_sub(1),
        head: place.head.clone(),
        signers_last_act: last.map(str::to_owned),
    };
    signed::check(standing, name, args, &log)
}

/// An event judged with its signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged {
    /// How its signature was checked, or none where it needs none.
    pub checked: Option<Checked>,
    /// That the act was taken, or why it was passed over.
    pub taken: Result<(), Refusal>,
}

/// Judges the act `act`, the event numbered `number` in the store's order,
/// of `drive`, that was `checked` against `standing`: one that
/// does not count, or that nothing can judge, is refused before any other
/// rule, and leaves `standing` as it was.
pub fn judge_checked(
    standing: &mut Standing,
    act: &Act,
    drive: &str,
    number: u64,
    checked: Option<&Checked>,
) -> Result<(), Refusal> {
    match checked.map(|checked| &checked.counts) {
        Some(Err(why @ Uncounted::Wrong(_))) => Err(Refusal::new(
            Rule::ActNotCounted,
            format!("the act does not count: {why}"),
        )),
        Some(Err(why @ Uncounted::NotJudged { .. })) => Err(Refusal::new(
            Rule::ActNotJudged,
            format!("the act cannot be judged, so it neither counts nor is passed over: {why}"),
        )),
        Some(Ok(())) | None => {
            is_the_intents_first(act, drive)?;
            judge_at(standing, act, number)
        }
    }
}

/// Judges as [`judge_checked`] does, for a caller that shows the plan: an act
/// that nothing can judge is taken as its maker gave it, so that nothing that
/// a member approved vanishes or opens again, and the answer is why nothing
/// can judge it. Such a standing is shown and never acted on: its caller
/// writes nothing, and starts nothing, while the store holds such an act. One
/// that the rules refuse either way changes nothing, so it is refused.
pub fn judge_shown(
    standing: &mut Standing,
    act: &Act,
    drive: &str,
    number: u64,
    checked: Option<&Checked>,
) -> Result<Option<String>, Refusal> {
    match checked.map(|checked| &checked.counts) {
        Some(Err(Uncounted::NotJudged { why, .. })) => {
            judge_at(standing, act, number).map(|()| Some(why.clone()))
        }
        _ => judge_checked(standing, act, drive, number, checked).map(|()| None),
    }
}

/// Judges the event `name` with `args` at `place` of its store against
/// `standing`, by the ledger of the drive's account, `holders`. A taken act leaves
/// `standing` as it leaves it, and a refused one as it was. An event that
/// does not read, or that is no act, is refused as [`Rule::Unreadable`], so
/// that no event of a store stops its caller.
pub fn judge_event(
    standing: &mut Standing,
    name: &str,
    args: &Value,
    place: &Place,
    holders: Holders<'_>,
) -> Judged {
    let act = match Act::from_event(name, args.clone()) {
        Ok(act) => act,
        Err(unreadable) => {
            return Judged {
                checked: None,
                taken: Err(Refusal::new(Rule::Unreadable, unreadable.to_string())),
            }
        }
    };
    let checked = checked(standing, name, args, place, Keys::of_account(holders));
    let taken = judge_checked(standing, &act, &place.drive, place.number, checked.as_ref());
    Judged { checked, taken }
}
