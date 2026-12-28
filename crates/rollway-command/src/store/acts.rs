//! The signed acts of a drive's store, each checked where the log holds it:
//! by the rules' one check of the form `rollway-act/1`
//! ([`rollway_rules::signed`]) and by weir-sign's of its signature. A write,
//! a proposal's sheet and `rollway run` all ask it, so an approval that one
//! refuses no other takes.
//!
//! An act of an old store's event names no hash and no head, so its
//! signature alone is checked. Its signer is the key that its signature
//! carries: a host with no copy of the account's ledger knows no member of a
//! key, so two keys of one member are two signers here.

use std::collections::BTreeMap;

use livestore_schema::Event as _;
use rollway_rules::signed::{self, Log, Maker, ReadUpTo};
use rollway_rules::{judge, Act, Standing, Unit};
use serde_json::Value;
use weir_tree::{leaf, RightEdge};

use crate::events::{v1, v2, v5};
use crate::sign::{self, PublicKey};

/// The names of a whole proposal's answer, by their generated types. A test
/// holds them to the names that the rules read as one
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub(crate) const WHOLE_ANSWERS: [&str; 2] =
    [v1::ProposalAnswered::NAME, v5::ProposalAnswered::NAME];

/// The names of a part's answer, held as [`WHOLE_ANSWERS`] is.
pub(crate) const PART_ANSWERS: [&str; 2] = [v5::PartAnswered::NAME, v5::ProposalPartAnswered::NAME];

/// A signed act that the log holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signed {
    /// The event's name, `v<N>.<Name>`.
    pub name: String,
    pub args: Value,
    /// Whether the rules took it.
    taken: bool,
    pub check: Check,
}

/// How a signed act was checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// The fingerprint of the key that its signature carries, or none.
    pub key: Option<String>,
    /// That the act verifies, or why not.
    pub verifies: Result<(), String>,
}

/// The signed acts of a store's log, with what the next one names.
#[derive(Clone, Default)]
pub struct Acts {
    drive: String,
    /// The plan and its proposals as the events so far leave them.
    standing: Standing,
    edge: RightEdge,
    /// The head of the store's tree at each event, by its number, from 0.
    heads: BTreeMap<u64, String>,
    /// The hash of each key's last act of the form, by its fingerprint.
    last: BTreeMap<String, String>,
    signed: Vec<Signed>,
    /// Why the approval that last changed each unit does not verify, or
    /// none where it does, by the unit's id.
    units: BTreeMap<String, Option<String>>,
    /// The same of each bolt whose units an approval changed.
    bolts: BTreeMap<String, Option<String>>,
}

/// Whether the event `name` brings work into the plan by a member's
/// signature: an answer, or a unit's adding.
fn brings_work(name: &str) -> bool {
    WHOLE_ANSWERS.contains(&name) || PART_ANSWERS.contains(&name) || name == v1::UnitAdded::NAME
}

impl Acts {
    /// The acts of `log`, the events of the store of `drive` in their order.
    pub fn of(drive: &str, log: impl IntoIterator<Item = weir_tree::Event>) -> Acts {
        let mut acts = Acts {
            drive: drive.to_owned(),
            ..Acts::default()
        };
        acts.heads.insert(0, acts.edge.root().to_string());
        for event in log {
            acts.take(event);
        }
        acts
    }

    fn take(&mut self, event: weir_tree::Event) {
        // An answer or an adding with no signature is one that fails.
        let is_signed = event.args["signature"].is_string() || brings_work(&event.name);
        let check = is_signed.then(|| self.check(&event.name, &event.args));
        let before = brings_work(&event.name).then(|| self.standing.plan.units.clone());
        let taken = self.judge(&event.name, &event.args);
        self.edge.push(leaf(&event));
        self.heads
            .insert(event.number, self.edge.root().to_string());
        let Some(check) = check else { return };
        self.signed.push(Signed {
            name: event.name,
            args: event.args,
            taken,
            check,
        });
        if let Some(before) = before.filter(|_| taken) {
            self.brought(&before);
        }
    }

    /// Takes the act of the event `name` with `args` into the plan, and
    /// gives whether the rules took it.
    pub fn judge(&mut self, name: &str, args: &Value) -> bool {
        Act::from_event(name, args.clone()).is_ok_and(|act| judge(&mut self.standing, &act).is_ok())
    }

    /// Holds each unit that the last act changed, and each bolt that it
    /// changed the units of, to that act's approval: `before` holds the
    /// plan's units before it.
    fn brought(&mut self, before: &[Unit]) {
        let Some(last) = self.signed.last() else {
            return;
        };
        let why = match last.args["proposal"].as_str() {
            Some(proposal) => self.unverified(proposal),
            None => {
                let why = last.check.verifies.as_ref().err();
                why.map(|why| format!("the act that added it does not verify: {why}"))
            }
        };
        let before: BTreeMap<&str, &Unit> =
            before.iter().map(|unit| (unit.id.as_str(), unit)).collect();
        for unit in &self.standing.plan.units {
            let earlier = before.get(unit.id.as_str()).copied();
            if earlier == Some(unit) {
                continue;
            }
            self.units.insert(unit.id.clone(), why.clone());
            let bolts = [Some(unit), earlier].into_iter().flatten();
            for bolt in bolts.filter_map(|unit| unit.bolt.clone()) {
                self.bolts.insert(bolt, why.clone());
            }
        }
    }

    /// Checks the signed act of the event `name` with `args` as the next of
    /// the log, and keeps it as its signer's last act where its signature
    /// verifies, whether or not the rest of it holds.
    pub fn check(&mut self, name: &str, args: &Value) -> Check {
        let signature = args["signature"].as_str().unwrap_or_default();
        let key = sign::signing_key(signature);
        let fingerprint = key.as_ref().map(sign::fingerprint);
        let signed = match &key {
            None => Err("its signature is not an SSH signature that names a key".to_owned()),
            Some(key) => sign::verify(key, &signed::signed_bytes(args), signature),
        };
        let signer = fingerprint.clone().unwrap_or_default();
        let verifies = signed.and_then(|()| self.follows(name, args, signer));
        Check {
            key: fingerprint,
            verifies,
        }
    }

    /// Checks all of the signed act of the event `name` with `args` but its
    /// signature, as the next of the log by the key of the fingerprint
    /// `signer`, and keeps it as that key's last act. An act of an old
    /// store's event has nothing else to check.
    pub fn follows(&mut self, name: &str, args: &Value, signer: String) -> Result<(), String> {
        if !signed::is_signed(args) {
            return Ok(());
        }
        let read = args["read_up_to"]["number"].as_u64();
        let head = read.and_then(|read| self.heads.get(&read));
        let log = Log {
            drive: self.drive.clone(),
            before: self.read_up_to().number,
            head: head.cloned(),
            signers_last_act: self.last.get(&signer).cloned(),
        };
        self.last.insert(signer, signed::act_hash(args));
        signed::check(&self.standing, name, args, &log)
    }

    /// How far the log goes: the number of its last event and the head of
    /// its tree there.
    pub fn read_up_to(&self) -> ReadUpTo {
        let (number, head) = self.heads.last_key_value().unzip();
        ReadUpTo {
            number: number.copied().unwrap_or_default(),
            head: head.cloned().unwrap_or_default(),
        }
    }

    /// What the next act of the form gives, signed by `key`, or unsigned
    /// where it is none.
    pub fn maker(&self, key: Option<&PublicKey>) -> Maker {
        let last = key.and_then(|key| self.last.get(&sign::fingerprint(key)));
        Maker {
            drive: self.drive.clone(),
            read_up_to: self.read_up_to(),
            signers_last_act: last.cloned(),
        }
    }

    /// The answers of the proposal `proposal` that the rules took and that
    /// say where it stands: its whole answer, or each part's newest.
    pub fn answers(&self, proposal: &str) -> Vec<&Signed> {
        let mut newest: Vec<&Signed> = Vec::new();
        for act in self.signed.iter().filter(|act| act.taken) {
            let is_answer = WHOLE_ANSWERS.contains(&&*act.name) || act.is_of_a_part();
            if is_answer && act.args["proposal"] == proposal {
                newest.retain(|each| each.args["owner"] != act.args["owner"]);
                newest.push(act);
            }
        }
        newest
    }

    /// Why the approval of the proposal `proposal` does not verify, by the
    /// first of its answers that does not, or none where each does.
    fn unverified(&self, proposal: &str) -> Option<String> {
        self.answers(proposal).into_iter().find_map(|answer| {
            let why = answer.check.verifies.as_ref().err()?;
            let part = match answer.args["owner"].as_str() {
                Some(owner) => format!("the part of {owner} of "),
                None if answer.is_of_a_part() => "the part of no owner of ".to_owned(),
                None => String::new(),
            };
            Some(format!(
                "the answer to {part}proposal {proposal} does not verify: {why}"
            ))
        })
    }

    /// Why nothing starts the unit `unit`: the approval of the last act that
    /// made or changed it does not verify, or none did.
    pub fn unverified_unit(&self, unit: &str) -> Option<String> {
        let none = || Some("no signed act brought it into the plan".to_owned());
        self.units.get(unit).cloned().unwrap_or_else(none)
    }

    /// Why no merge of the bolt `bolt` is asked for: the approval of the
    /// last act that changed which units it holds does not verify.
    pub fn unverified_bolt(&self, bolt: &str) -> Option<String> {
        self.bolts.get(bolt).cloned().flatten()
    }

    /// Whether a bolt's approval of `artifact` by `approver` verifies.
    pub fn is_approved(&self, bolt: &str, artifact: &str, approver: &str) -> bool {
        self.signed.iter().any(|act| {
            act.name == v2::BoltApproved::NAME
                && act.args["bolt"] == bolt
                && act.args["artifact"] == artifact
                && act.args["approver"] == approver
                && act.check.verifies.is_ok()
        })
    }
}

impl Signed {
    pub fn is_of_a_part(&self) -> bool {
        PART_ANSWERS.contains(&&*self.name)
    }
}

#[cfg(test)]
impl Acts {
    /// Acts of which the approval of each of `units` verifies.
    pub(crate) fn verified<'a>(units: impl IntoIterator<Item = &'a str>) -> Acts {
        let units = units.into_iter().map(|unit| (unit.to_owned(), None));
        Acts {
            units: units.collect(),
            ..Acts::default()
        }
    }

    /// These, where no approval that changed the units of `bolt` verifies.
    pub(crate) fn with_forged_bolt(mut self, bolt: &str) -> Acts {
        self.bolts.insert(bolt.to_owned(), Some("no key".into()));
        self
    }

    /// These, with an approval of `bolt` at `artifact` by `approver` that
    /// verifies.
    pub(crate) fn with_yes(mut self, bolt: &str, artifact: &str, approver: &str) -> Acts {
        self.signed.push(Signed {
            name: v2::BoltApproved::NAME.to_owned(),
            args: serde_json::json!({"bolt": bolt, "artifact": artifact, "approver": approver}),
            taken: true,
            check: Check {
                key: None,
                verifies: Ok(()),
            },
        });
        self
    }
}

#[cfg(test)]
mod tests {
    use rollway_rules::signed::made;
    use serde_json::json;

    use super::*;
    use crate::commands::support::{id, no_bolt, proposal_made, signed_by, AT};
    use crate::sign::soft::{Made, SoftKey};

    /// A log of one proposal of a unit with no bolt, with its acts.
    fn proposed() -> (Vec<weir_tree::Event>, Acts) {
        let args = proposal_made(&id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]);
        let log = vec![event(1, "v1.ProposalMade", args)];
        let acts = Acts::of("local", log.clone());
        (log, acts)
    }

    fn event(number: u64, name: &str, args: Value) -> weir_tree::Event {
        weir_tree::Event {
            number,
            parent: number - 1,
            name: name.to_owned(),
            args,
            client: "host".to_owned(),
            session: "session".to_owned(),
        }
    }

    /// The answer `answer` to the log's proposal, signed by `key`.
    fn answered(acts: &Acts, key: &SoftKey, answer: &str) -> Value {
        let units = acts.standing.yes_units(&id(0xa1), 0).unwrap();
        let own = json!({
            "proposal": id(0xa1),
            "answer": answer,
            "changes": 0,
            "units": if answer == "approved" { json!(units) } else { json!([]) },
            "notes": "",
            "at": AT,
        });
        let maker = acts.maker(Some(&key.public_key()));
        signed_by(
            key,
            made(&acts.standing, "ProposalAnswered", own, &maker).unwrap(),
        )
    }

    /// Each field that the signature covers, changed after it: the act does
    /// not verify.
    #[test]
    fn a_field_changed_after_its_signature() {
        let (_, mut acts) = proposed();
        let yes = answered(&acts, &SoftKey::new(Made::Ed25519Sk, 1), "approved");
        for field in yes
            .as_object()
            .unwrap()
            .keys()
            .filter(|key| *key != "signature")
        {
            let mut other = yes.clone();
            other[field] = json!("another");
            let checked = acts.check("v5.ProposalAnswered", &other);
            assert!(checked.verifies.is_err(), "{field}");
        }
        assert_eq!(acts.check("v5.ProposalAnswered", &yes).verifies, Ok(()));
    }

    /// A unit that a yes made is held to the last yes that changed it: one
    /// that does not verify stops it, and a later one that does frees it.
    #[test]
    fn a_unit_changed_by_a_later_yes() {
        let (mut log, acts) = proposed();
        let key = SoftKey::new(Made::Ed25519Sk, 1);
        log.push(event(
            2,
            "v5.ProposalAnswered",
            answered(&acts, &key, "approved"),
        ));
        assert_eq!(
            Acts::of("local", log.clone()).unverified_unit(&id(0xc1)),
            None
        );
        for (n, verifies) in [(0xa2, false), (0xa3, true)] {
            let mut unit = no_bolt(&id(0xc1), "tidy");
            unit["does"] = json!("change");
            unit["words"] = json!(format!("The words of {n}."));
            let number = log.len() as u64 + 1;
            log.push(event(
                number,
                "v1.ProposalMade",
                proposal_made(&id(n), &[], &[unit]),
            ));
            let acts = Acts::of("local", log.clone());
            let units = acts.standing.yes_units(&id(n), 0).unwrap();
            let own = json!({
                "proposal": id(n), "answer": "approved", "changes": 0, "units": units,
                "notes": "", "at": AT,
            });
            let maker = acts.maker(Some(&key.public_key()));
            let mut yes = signed_by(
                &key,
                made(&acts.standing, "ProposalAnswered", own, &maker).unwrap(),
            );
            if !verifies {
                yes["notes"] = json!("Another's.");
            }
            log.push(event(number + 1, "v5.ProposalAnswered", yes));
            let acts = Acts::of("local", log.clone());
            assert_eq!(
                acts.standing.plan.units[0].words,
                format!("The words of {n}.")
            );
            assert_eq!(acts.unverified_unit(&id(0xc1)).is_none(), verifies, "{n}");
        }
    }

    /// An act that names another head than the log's, or not its signer's
    /// last act, does not verify, though its signature does.
    #[test]
    fn an_act_of_another_log() {
        let (mut log, acts) = proposed();
        let key = SoftKey::new(Made::Ed25519Sk, 1);
        let yes = answered(&acts, &key, "approved");
        log[0].session = "another".to_owned();
        let checked = Acts::of("local", log.clone()).check("v5.ProposalAnswered", &yes);
        assert!(checked.verifies.is_err());

        // The rules refuse the second yes, and it is its signer's last act.
        log.push(event(2, "v5.ProposalAnswered", yes.clone()));
        let mut acts = Acts::of("local", log);
        assert!(acts.check("v5.ProposalAnswered", &yes).verifies.is_err());
        assert_eq!(
            acts.maker(Some(&key.public_key())).signers_last_act,
            Some(signed::act_hash(&yes))
        );
    }
}
