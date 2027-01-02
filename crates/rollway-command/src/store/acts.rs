//! The signed acts of a drive's store that count, read from its log: each
//! event is checked with its signature by the rules' one check
//! ([`rollway_rules::counted`]), as the store's tables check it, so a write,
//! a proposal's sheet and the plan never differ on an act.

use std::collections::BTreeMap;
use std::sync::Arc;

use livestore_schema::Event as _;
use rollway_rules::counted::{judge_shown, Checked, Place};
use rollway_rules::signed::{Maker, ReadUpTo};
use rollway_rules::{Act, Proposal, Standing};
use serde_json::{json, Value};
use weir_tree::{leaf, RightEdge};

use super::tables::PartAnswerColumns;
use crate::events::{self, v1};
use crate::ledger::Ledger;
use crate::sign::PublicKey;

/// The name of a whole proposal's answer, by its generated type. A test
/// holds it to the names that the rules read as one
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub(crate) const WHOLE_ANSWER: &str = v1::ProposalAnswered::NAME;

/// The name of a part's answer, held as [`WHOLE_ANSWER`] is.
pub(crate) const PART_ANSWER: &str = v1::ProposalPartAnswered::NAME;

/// An answer that the store took.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signed {
    /// The event's name, `v<N>.<Name>`.
    pub name: String,
    pub args: Value,
    /// The fingerprint of the key that signed it.
    pub key: Option<String>,
    /// The member who holds that key.
    pub member: Option<String>,
    /// Why nothing says whether it counts, or none where it does.
    pub not_judged: Option<String>,
}

/// An event of the log that carries a signature, and how the rules took it.
#[derive(Clone)]
struct Outcome {
    number: u64,
    name: String,
    args: Value,
    taken: Result<(), String>,
}

/// The acts of a store's log, with what the next one names.
#[derive(Clone)]
pub struct Acts {
    drive: String,
    ledger: Arc<dyn Ledger>,
    /// The plan and its proposals as the events so far leave them.
    standing: Standing,
    /// The number of the log's last event.
    number: u64,
    edge: RightEdge,
    /// The head of the store's tree at each event, by its number, from 0 up
    /// to the first event whose name this build does not know: the store's
    /// tables hold no head past it, and an act says that its maker read no
    /// further.
    heads: BTreeMap<u64, String>,
    /// The hash of each member's last act of the form, by the member's id,
    /// whichever of their keys signed it.
    last: BTreeMap<String, String>,
    answers: Vec<Signed>,
    /// Each event of the log that carries a signature.
    outcomes: Vec<Outcome>,
}

impl Acts {
    /// The acts of `log`, the events of the store of `drive` in their order,
    /// by the drive's `ledger`.
    pub fn of(
        drive: &str,
        ledger: Arc<dyn Ledger>,
        log: impl IntoIterator<Item = weir_tree::Event>,
    ) -> Acts {
        let edge = RightEdge::default();
        let mut acts = Acts {
            drive: drive.to_owned(),
            ledger,
            standing: Standing::default(),
            number: 0,
            heads: BTreeMap::from([(0, edge.root().to_string())]),
            edge,
            last: BTreeMap::new(),
            answers: Vec::new(),
            outcomes: Vec::new(),
        };
        for event in log {
            acts.take(event);
        }
        acts
    }

    fn take(&mut self, event: weir_tree::Event) {
        let checked = self.check(&event.name, &event.args);
        let taken = self.judge(&event.name, &event.args, checked.as_ref());
        let answered = taken.clone().ok();
        let taken = taken.and_then(|not_judged| not_judged.map_or(Ok(()), Err));
        if event.args["signature"].is_string() {
            let (name, args) = (event.name.clone(), event.args.clone());
            self.outcomes.push(Outcome {
                number: event.number,
                name,
                args,
                taken,
            });
        }
        let holds_each_head = self.heads.contains_key(&self.number);
        self.number = event.number;
        self.edge.push(leaf(&event));
        if holds_each_head && events::NAMES.contains(&&*event.name) {
            self.heads
                .insert(event.number, self.edge.root().to_string());
        }
        let is_answer = event.name == WHOLE_ANSWER || event.name == PART_ANSWER;
        if let Some(not_judged) = answered.filter(|_| is_answer) {
            let (key, member) =
                checked.map_or((None, None), |checked| (checked.key, checked.member));
            self.answers.push(Signed {
                not_judged,
                name: event.name,
                args: event.args,
                key,
                member,
            });
        }
    }

    /// Takes the act of the event `name` with `args`, the next of the log, as
    /// it was `checked`, into the plan, or gives why the rules pass it over. One that nothing
    /// can judge is taken as its member gave it, as the store's tables take
    /// it, and the answer is then why nothing can.
    pub fn judge(
        &mut self,
        name: &str,
        args: &Value,
        checked: Option<&Checked>,
    ) -> Result<Option<String>, String> {
        let act = Act::from_event(name, args.clone()).map_err(|why| why.to_string())?;
        let number = self.number + 1;
        let taken = judge_shown(&mut self.standing, &act, &self.drive, number, checked);
        taken.map_err(|refusal| refusal.words)
    }

    /// Why the store passed over the signed event `name` with `args`; none
    /// where it took it. The log can hold copies of one act, of which one at
    /// most is taken, and then the act is.
    pub fn passed_over(&self, name: &str, args: &Value) -> Option<String> {
        let mut why = None;
        let outcomes = self.outcomes.iter();
        for outcome in outcomes.filter(|each| each.name == name && each.args == *args) {
            match &outcome.taken {
                Ok(()) => return None,
                Err(words) => why = Some(words.clone()),
            }
        }
        Some(why.unwrap_or_else(|| "the store's log does not hold it".to_owned()))
    }

    /// The arguments of each signed act past the event `number` that counts.
    pub fn signed_past(&self, number: u64) -> Vec<Value> {
        let past = self.outcomes.iter().filter(|each| each.number > number);
        let counted = past.filter(|each| each.taken.is_ok());
        counted.map(|each| each.args.clone()).collect()
    }

    /// The plan and its proposals as the log leaves them, each act counted by
    /// the one check.
    pub fn standing(&self) -> &Standing {
        &self.standing
    }

    /// Where the next event of the log stands, whose arguments are `args`.
    fn next(&self, args: &Value) -> Place {
        let read = args["read_up_to"]["number"].as_u64();
        let head = read.and_then(|read| self.heads.get(&read));
        Place {
            drive: self.drive.clone(),
            number: self.number + 1,
            head: head.cloned(),
            last_acts: self.last.clone(),
        }
    }

    /// Checks the event `name` with `args` as the next of the log, and keeps
    /// it as its member's last act where it is one; none where it needs no
    /// signature.
    pub fn check(&mut self, name: &str, args: &Value) -> Option<Checked> {
        let place = self.next(args);
        let checked = self.ledger.checked(&self.standing, name, args, &place);
        self.keep(checked.as_ref());
        checked
    }

    /// Checks all of the event `name` with `args` but its signature, as the
    /// next of the log, which `key` is yet to sign.
    pub fn follows(&mut self, name: &str, args: &Value, key: &PublicKey) -> Checked {
        let place = self.next(args);
        let ledger = self.ledger.clone();
        let checked = ledger.follows(&self.standing, name, args, &place, key);
        self.keep(Some(&checked));
        checked
    }

    fn keep(&mut self, checked: Option<&Checked>) {
        let last = checked.and_then(|checked| checked.member.clone().zip(checked.last_act.clone()));
        self.last.extend(last);
    }

    /// Whether the drive's ledger is its computer's own, which takes its
    /// owner's plain SSH key.
    pub fn is_of_own_ledger(&self) -> bool {
        self.ledger.is_own()
    }

    /// How far this build reads the log: the number of the last event before
    /// the first that it does not know, else of the last, and the head of the
    /// tree there.
    pub fn read_up_to(&self) -> ReadUpTo {
        let (number, head) = self.heads.last_key_value().unzip();
        ReadUpTo {
            number: number.copied().unwrap_or_default(),
            head: head.cloned().unwrap_or_default(),
        }
    }

    /// What the next act of the form gives, signed by `key`, or unsigned
    /// where it is none: the last act is the member's, by any of their keys.
    pub fn maker(&self, key: Option<&PublicKey>) -> Maker {
        let holder = key.and_then(|key| self.ledger.holder(key).ok().flatten());
        let last = holder.and_then(|holder| self.last.get(&holder.member));
        Maker {
            drive: self.drive.clone(),
            read_up_to: self.read_up_to(),
            signers_last_act: last.cloned(),
        }
    }

    /// `rows`, the store's rows of the parts' answers, each with the member
    /// who signed it, where the drive's ledger says who.
    pub fn signed(&self, mut rows: Vec<PartAnswerColumns>) -> Vec<PartAnswerColumns> {
        for row in &mut rows {
            let mut answers = self.answers.iter();
            let signed = answers.find(|act| {
                let signature = act.args["signature"].as_str();
                act.is_of_a_part() && signature.is_some() && signature == row.signature.as_deref()
            });
            row.by = signed.and_then(|act| act.member.clone());
        }
        rows
    }

    /// The answers of the proposal `proposal` that the store took and that
    /// say where it stands: its whole answer, or each part's newest of each kind
    /// that no later answer took away. A send back and a later yes of one part
    /// can both stand.
    pub fn answers(&self, proposal: &str) -> Vec<&Signed> {
        let mut newest: Vec<&Signed> = Vec::new();
        for act in &self.answers {
            if act.args["proposal"] == proposal {
                let same = |name: &str, each: &&Signed| each.args[name] == act.args[name];
                newest.retain(|each| !same("owner", each) || !same("answer", each));
                newest.push(act);
            }
        }
        let held = self.standing.proposal(proposal);
        newest.retain(|act| {
            let owner = act.args["owner"].as_str();
            let is_kept = |held: &Proposal| {
                let mut kept = held.answers.iter();
                kept.any(|kept| {
                    kept.owner.as_deref() == owner && act.args["answer"] == json!(kept.answer)
                })
            };
            !act.is_of_a_part() || held.is_some_and(is_kept)
        });
        newest
    }
}

impl Signed {
    pub fn is_of_a_part(&self) -> bool {
        self.name == PART_ANSWER
    }
}

#[cfg(test)]
mod tests {
    use rollway_rules::counted::Uncounted;
    use rollway_rules::signed::{act_hash, made};
    use serde_json::json;

    use super::*;
    use crate::commands::support::{id, no_bolt, proposal_made, signed_by, AT};
    use crate::ledger::given::Given;
    use crate::sign::soft::{Made, SoftKey};

    fn acts(log: &[weir_tree::Event]) -> Acts {
        Acts::of("local", Arc::new(Given::members()), log.to_vec())
    }

    /// A log of one proposal of a unit with no bolt, with its acts.
    fn proposed() -> (Vec<weir_tree::Event>, Acts) {
        let args = proposal_made(&id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]);
        let log = vec![event(1, "v1.ProposalMade", args)];
        let acts = acts(&log);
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

    /// The yes to the whole proposal `proposal`, signed by `key`.
    fn approved(acts: &Acts, key: &SoftKey, proposal: &str) -> Value {
        let own = json!({
            "proposal": proposal,
            "answer": "approved",
            "changes": 0,
            "units": acts.standing.yes_units(proposal, 0).unwrap(),
            "notes": "",
            "at": AT,
        });
        let maker = acts.maker(Some(&key.public_key()));
        signed_by(
            key,
            made(&acts.standing, "ProposalAnswered", own, &maker).unwrap(),
        )
    }

    fn counts(acts: &mut Acts, yes: &Value) -> Result<(), Uncounted> {
        acts.check("v1.ProposalAnswered", yes).unwrap().counts
    }

    /// An event that is no act and one of a later version stand between a
    /// proposal and the yes to it. The yes counts: past the later one it says
    /// that its member read up to the event before it.
    #[test]
    fn a_yes_after_an_event_that_rollway_does_not_read() {
        let key = SoftKey::new(Made::Ed25519Sk, 1);
        for (name, read) in [("v1.BoltBranchCreated", 3), ("v1.Unknown", 1)] {
            let (mut log, _) = proposed();
            log.push(event(2, name, json!({"any": "thing"})));
            log.push(event(3, "v1.BoltMergeRequested", json!({"bolt": id(1)})));
            let mut acts = acts(&log);
            assert_eq!(acts.read_up_to().number, read, "{name}");
            let yes = approved(&acts, &key, &id(0xa1));
            assert_eq!(acts.next(&yes).number, 4, "{name}");
            assert_eq!(counts(&mut acts, &yes), Ok(()), "{name}");
        }
    }

    /// Each field that the signature covers, changed after it: the act does
    /// not count.
    #[test]
    fn a_field_changed_after_its_signature() {
        let (_, mut acts) = proposed();
        let yes = approved(&acts, &SoftKey::new(Made::Ed25519Sk, 1), &id(0xa1));
        for field in yes.as_object().unwrap().keys() {
            if field == "signature" {
                continue;
            }
            let mut other = yes.clone();
            other[field] = json!("another");
            // A field that no longer reads leaves no act to count.
            let checked = acts.check("v1.ProposalAnswered", &other);
            assert!(
                checked.is_none_or(|checked| checked.counts.is_err()),
                "{field}"
            );
        }
        assert_eq!(counts(&mut acts, &yes), Ok(()));
    }

    /// A yes that does not count leaves its proposal waiting, and the
    /// member's own yes after it counts.
    #[test]
    fn a_yes_after_one_that_does_not_count() {
        let (mut log, before) = proposed();
        let key = SoftKey::new(Made::Ed25519Sk, 1);
        let mut other = approved(&before, &key, &id(0xa1));
        other["notes"] = json!("Another's.");
        log.push(event(2, "v1.ProposalAnswered", other));
        let passed = acts(&log);
        assert!(passed.standing.proposals[0].waits());
        assert_eq!(passed.standing.plan.units, []);
        assert_eq!(passed.answers(&id(0xa1)), Vec::<&Signed>::new());

        let yes = approved(&passed, &key, &id(0xa1));
        log.push(event(3, "v1.ProposalAnswered", yes));
        let taken = acts(&log);
        assert_eq!(taken.standing.plan.units.len(), 1);
        assert_eq!(taken.answers(&id(0xa1)).len(), 1);
    }

    /// A send back of a part and its later yes for one of its two units both stand as
    /// the proposal's answers, until a yes for the other takes the send back away.
    #[test]
    fn a_send_back_and_a_later_yes_both_stand() {
        let units = [no_bolt(&id(0xc1), "tidy"), no_bolt(&id(0xc2), "mend")];
        let args = proposal_made(&id(0xa1), &[], &units);
        let mut log = vec![event(1, "v1.ProposalMade", args)];
        let key = SoftKey::new(Made::Ed25519Sk, 1);
        for (answer, unit) in [
            ("sent-back", None),
            ("approved", Some(0)),
            ("approved", Some(1)),
        ] {
            let before = acts(&log);
            let named = unit
                .map(|unit| json!([{"unit": units[unit]["id"], "claims": units[unit]["claims"]}]));
            let own = json!({
                "proposal": id(0xa1), "owner": null, "answer": answer, "changes": 0,
                "units": named.unwrap_or(json!([])), "notes": "", "at": AT,
            });
            let maker = before.maker(Some(&key.public_key()));
            let args = made(&before.standing, "ProposalPartAnswered", own, &maker).unwrap();
            log.push(event(
                log.len() as u64 + 1,
                PART_ANSWER,
                signed_by(&key, args),
            ));
            let after = acts(&log);
            let stand: Vec<&Value> = after
                .answers(&id(0xa1))
                .iter()
                .map(|act| &act.args["answer"])
                .collect();
            match unit {
                None => assert_eq!(stand, ["sent-back"]),
                Some(0) => assert_eq!(stand, ["sent-back", "approved"]),
                _ => assert_eq!(stand, ["approved"]),
            }
        }
    }

    /// An act that names another head than the log's, or not its member's
    /// last act, does not count, though its signature verifies.
    #[test]
    fn an_act_of_another_log() {
        let (mut log, before) = proposed();
        let key = SoftKey::new(Made::Ed25519Sk, 1);
        let yes = approved(&before, &key, &id(0xa1));
        log[0].session = "another".to_owned();
        assert!(counts(&mut acts(&log), &yes).is_err());

        // The store holds the yes twice, and the second is the member's last
        // act.
        log.push(event(2, "v1.ProposalAnswered", yes.clone()));
        let mut after = acts(&log);
        assert!(counts(&mut after, &yes).is_err());
        assert_eq!(
            after.maker(Some(&key.public_key())).signers_last_act,
            Some(act_hash(&yes))
        );
    }
}
