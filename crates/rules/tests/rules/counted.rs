//! Whether a member's act counts: each act is signed by a security key that
//! weir-sign makes in software, and judged with the ledger that the test
//! gives.

use std::collections::BTreeMap;

use rollway_rules::counted::{
    checked, judge_event, judge_shown, Holder, Holders, Judged, Keys, Ledger, MemberKey, Place,
    StoreHead, Uncounted, NAMESPACE,
};
use rollway_rules::elaborations::first_elaboration;
use rollway_rules::signed::{act_hash, made, part_hash, signed_bytes, Maker, ReadUpTo};
use rollway_rules::{
    judge_event_json, judge_json, unit_brief_json, Act, PartState, ProposalState, Rule, Standing,
    UnitState, Written,
};
use serde_json::{json, Value};
use weir_sign::soft::{Made, SoftKey};
use weir_sign::PublicKey;

const ADA: &str = "mbr-ada";
const SAM: &str = "mbr-sam";
const DRIVE: &str = "local";

/// Ada's first key, which the ledger revoked, her second, and Sam's.
fn keys() -> [SoftKey; 3] {
    [
        SoftKey::new(Made::Ed25519Sk, 1),
        SoftKey::new(Made::EcdsaSk, 2),
        SoftKey::new(Made::Ed25519Sk, 3),
    ]
}

/// The ledger: Ada's first key stood until entry 6, by when the ledger held
/// the store's first 4 events.
fn ledger() -> Ledger {
    let [first, second, sams] = keys();
    let held = |member: &str, key: &SoftKey, registered, revoked| MemberKey {
        member: member.to_owned(),
        key: key.public_key().to_openssh().unwrap(),
        registered,
        revoked,
    };
    Ledger {
        keys: vec![
            held(ADA, &first, 1, Some(6)),
            held(ADA, &second, 2, None),
            held(SAM, &sams, 3, None),
        ],
        heads: vec![
            StoreHead { entry: 5, size: 4 },
            StoreHead { entry: 7, size: 9 },
        ],
        incomplete: None,
    }
}

/// A store as its events are judged one after the other.
struct Store {
    standing: Standing,
    number: u64,
    last_acts: BTreeMap<String, String>,
}

/// The head of a store at the number `number`: any hash that is its own.
fn head(number: u64) -> String {
    format!("{number:064x}")
}

fn id(n: u8) -> String {
    format!("{n:032x}")
}

/// The arguments of the proposal `n` of one new bolt with one unit in
/// `repository`.
fn making(n: u8, repository: &str) -> Value {
    json!({
        "proposal": id(n),
        "repositories": [repository],
        "place": null,
        "point": 0,
        "reasons": [{"why": "asked", "link": null}], "no_work": [], "milestones": {"new": [], "places": []},
        "bolts": [{
            "bolt": id(0xb0 + n), "repository": repository,
            "name": format!("bolt-{n}"), "goal": "Tidy it.", "new": true,
        }],
        "units": [{
            "does": "add", "id": id(0xc0 + n), "repository": repository,
            "bolt": id(0xb0 + n), "name": format!("tidy-{n}"), "kind": "chore",
            "words": "Tidy.", "points": 1, "claims": [], "waits": [],
        }],
        "at": "2026-12-10T09:00:00Z",
    })
}

impl Store {
    /// A store of two proposals, each of one new bolt with one unit, in a
    /// repository of its own.
    fn new() -> Store {
        let mut store = Store {
            standing: Standing::default(),
            number: 0,
            last_acts: BTreeMap::new(),
        };
        for (n, repository) in [(1, "acme/site"), (2, "acme/shop")] {
            let making = making(n, repository);
            assert_eq!(store.takes("v1.ProposalMade", &making), Ok(()));
        }
        store
    }

    fn judged(&mut self, name: &str, args: &Value) -> Judged {
        let ledger = ledger();
        self.judged_by(name, args, &|key| ledger.holder(key))
    }

    fn judged_by(&mut self, name: &str, args: &Value, holders: Holders<'_>) -> Judged {
        let before = self.number;
        self.number += 1;
        let read = args["read_up_to"]["number"].as_u64();
        let place = Place {
            drive: DRIVE.to_owned(),
            number: self.number,
            head: read.filter(|read| *read <= before).map(head),
            last_acts: self.last_acts.clone(),
        };
        let judged = judge_event(&mut self.standing, name, args, &place, holders);
        if let Some(checked) = &judged.checked {
            let last = checked.member.clone().zip(checked.last_act.clone());
            self.last_acts.extend(last);
        }
        judged
    }

    /// Judges the event, and gives the rule that passes it over with its
    /// words.
    fn takes(&mut self, name: &str, args: &Value) -> Result<(), (Rule, String)> {
        let taken = self.judged(name, args).taken;
        taken.map_err(|refusal| (refusal.rule, refusal.words))
    }

    /// Judges the change `own`, which nobody signed, of a proposal as it
    /// stands.
    fn changes(&mut self, own: &Value) -> Result<(), (Rule, String)> {
        let maker = self.maker(DRIVE, None);
        let args = made(&self.standing, "ProposalChanged", own.clone(), &maker);
        self.takes("v1.ProposalChanged", &args.unwrap())
    }

    /// That the rules pass over the event as an act that does not count,
    /// with `why`, and that the plan stays as it was.
    fn passes_over(&mut self, name: &str, args: &Value, why: &str) {
        let before = self.standing.clone();
        let (rule, words) = self.takes(name, args).unwrap_err();
        assert_eq!(rule, Rule::ActNotCounted, "{words}");
        assert!(words.contains(why), "{why}: {words}");
        assert_eq!(self.standing, before);
    }

    /// The yes to the whole proposal `n` on the drive `drive`, which names
    /// `last` as its member's last act, signed by `key`.
    fn yes(&self, n: u8, drive: &str, last: Option<String>, key: &SoftKey) -> Value {
        let own = json!({
            "proposal": id(n),
            "answer": "approved",
            "changes": 0,
            "units": self.standing.yes_units(&id(n), 0).unwrap(),
            "notes": "",
            "at": "2026-12-10T10:00:00Z",
        });
        let yes = made(
            &self.standing,
            "ProposalAnswered",
            own,
            &self.maker(drive, last),
        );
        signed(key, yes.unwrap())
    }

    /// The answer `answer` to the part of `owner` of the proposal `n`, which
    /// names `last` as its member's last act, signed by `key`.
    fn of_part<'a>(
        &self,
        n: u8,
        owner: impl Into<Option<&'a str>>,
        answer: &str,
        last: Option<String>,
        key: &SoftKey,
    ) -> Value {
        let owner = owner.into();
        let read = self.standing.proposal(&id(n)).unwrap();
        let changes = read.last_change();
        let units = self.standing.part_yes_units(&id(n), owner, changes);
        let units = units.filter(|_| answer == "approved").unwrap_or_default();
        let own = json!({
            "proposal": id(n),
            "owner": owner,
            "answer": answer,
            "changes": changes,
            "units": units,
            "notes": "",
            "at": "2026-12-10T10:00:00Z",
        });
        let maker = self.maker(DRIVE, last);
        let args = made(&self.standing, "ProposalPartAnswered", own, &maker);
        signed(key, args.unwrap())
    }

    fn maker(&self, drive: &str, last: Option<String>) -> Maker {
        Maker {
            drive: drive.to_owned(),
            read_up_to: ReadUpTo {
                number: self.number,
                head: head(self.number),
            },
            signers_last_act: last,
        }
    }
}

fn signed(key: &SoftKey, mut args: Value) -> Value {
    args["signature"] = json!(key.sign(NAMESPACE, &signed_bytes(&args)));
    args
}

const YES: &str = "v1.ProposalAnswered";
const PART: &str = "v1.ProposalPartAnswered";
const SET: &str = "v1.ProposalPartsSet";

/// Ada signs with her first key and then with her second: the second act
/// counts where it names the first by its hash, and not where it names none,
/// and then it is not her last act either. Her first key counts for no act
/// that the ledger did not hold before it was revoked, though such an act that
/// names her last act is her last act still.
#[test]
fn one_member_with_two_keys() {
    let [first, second, sams] = keys();
    let mut store = Store::new();
    let yes = store.yes(1, DRIVE, None, &first);
    assert_eq!(store.takes(YES, &yes), Ok(()));

    let forgets = store.yes(2, DRIVE, None, &second);
    store.passes_over(YES, &forgets, "the act does not count");
    assert_eq!(store.last_acts[ADA], act_hash(&yes));
    let after = store.yes(2, DRIVE, Some(act_hash(&yes)), &first);
    store.passes_over(YES, &after, "revoked the key");
    assert_eq!(store.last_acts[ADA], act_hash(&after));

    // Another member's act is not Ada's last.
    let sams_yes = store.yes(2, DRIVE, Some(act_hash(&after)), &sams);
    store.passes_over(YES, &sams_yes, "the act does not count");

    let names_it = store.yes(2, DRIVE, Some(act_hash(&after)), &second);
    assert_eq!(store.takes(YES, &names_it), Ok(()));
    assert_eq!(store.standing.plan.units.len(), 2);
}

/// A yes of another drive, of other words, of a key that no member holds, of
/// a key with no touch, with no signature that reads and that names its
/// proposal by no hash each change nothing, and the member's own yes after them counts.
#[test]
fn a_yes_that_is_not_the_members_own() {
    let [_, key, _] = keys();
    let mut store = Store::new();
    // A yes of another drive is not Ada's last act on this one.
    let elsewhere = store.yes(1, "d1", None, &key);
    store.passes_over(YES, &elsewhere, "signed for the drive");
    assert_eq!(store.last_acts.get(ADA), None);

    let mut other_words = store.yes(1, DRIVE, None, &key);
    other_words["notes"] = json!("Another's.");
    store.passes_over(YES, &other_words, "signature does not verify");
    let mut other_proposal = store.yes(1, DRIVE, None, &key);
    other_proposal["proposal"] = json!(id(2));
    store.passes_over(YES, &other_proposal, "signature does not verify");

    let stranger = SoftKey::new(Made::Ed25519Sk, 9);
    let of_no_member = store.yes(1, DRIVE, None, &stranger);
    store.passes_over(YES, &of_no_member, "for no member");
    let no_touch = store.yes(1, DRIVE, None, &SoftKey::new(Made::Plain, 2));
    store.passes_over(YES, &no_touch, "its person present");
    let mut unread = store.yes(1, DRIVE, None, &key);
    unread["signature"] = json!("yes");
    store.passes_over(YES, &unread, "not an SSH signature");

    let mut of_no_hash = store.yes(1, DRIVE, None, &key);
    of_no_hash.as_object_mut().unwrap().remove("proposal_hash");
    let before = store.standing.clone();
    let (rule, words) = store.takes(YES, &signed(&key, of_no_hash)).unwrap_err();
    assert_eq!(rule, Rule::Unreadable, "{words}");
    assert!(words.contains("missing field `proposal_hash`"), "{words}");
    assert_eq!(store.standing, before);

    let yes = store.yes(1, DRIVE, None, &key);
    assert_eq!(store.takes(YES, &yes), Ok(()));
}

/// The ledger holds an entry that nobody could read after its head of the
/// store's first 3 events. Ada's key counts for the act that this head holds,
/// and nothing judges one past it: neither a yes nor none, it changes nothing
/// and says why. One that is wrong by itself counts for nothing even so.
#[test]
fn a_ledger_that_was_not_read_to_its_end() {
    let [_, key, _] = keys();
    let mut store = Store::new();
    let holders = |_: &_| {
        let heads = [StoreHead { entry: 5, size: 3 }];
        let why = Some("the read stopped before entry 6");
        Ok(Some(Holder::of(ADA.to_owned(), 2, None, &heads, why)))
    };
    let first = store.yes(1, DRIVE, None, &key);
    assert_eq!(store.judged_by(YES, &first, &holders).taken, Ok(()));
    let next = store.yes(2, DRIVE, Some(act_hash(&first)), &key);
    let refused = store.judged_by(YES, &next, &holders).taken.unwrap_err();
    assert_eq!(refused.rule, Rule::ActNotJudged);
    assert!(
        refused.words.contains("before entry 6"),
        "{}",
        refused.words
    );
    assert!(store.standing.proposals[1].waits());

    let another = store.yes(2, "another-drive", Some(act_hash(&next)), &key);
    let refused = store.judged_by(YES, &another, &holders).taken.unwrap_err();
    assert_eq!(refused.rule, Rule::ActNotCounted, "{}", refused.words);
}

/// By a ledger that does not read, nothing judges a yes whose own words hold,
/// and the refusal names its key and the ledger's reason; and one that is
/// wrong whoever signed it counts for nothing. Shown, the yes is taken as its
/// member gave it, with why nothing judges it, and the wrong one never is.
#[test]
fn a_ledger_that_does_not_read() {
    let [_, key, _] = keys();
    let mut store = Store::new();
    let holders = |_: &_| Err("its head was refused".to_owned());
    let yes = store.yes(1, DRIVE, None, &key);
    let mut altered = yes.clone();
    altered["notes"] = json!("Another's.");
    let elsewhere = store.yes(1, "another-drive", None, &key);
    let mut of_no_form = yes.clone();
    of_no_form["format"] = json!("another/1");
    let of_no_form = signed(&key, of_no_form);

    let before = store.standing.clone();
    for wrong in [&altered, &elsewhere, &of_no_form] {
        let refused = store.judged_by(YES, wrong, &holders).taken.unwrap_err();
        assert_eq!(refused.rule, Rule::ActNotCounted, "{}", refused.words);
    }
    let refused = store.judged_by(YES, &yes, &holders).taken.unwrap_err();
    assert_eq!(refused.rule, Rule::ActNotJudged);
    let by = weir_sign::fingerprint(&key.public_key()).to_string();
    for says in ["its head was refused", &*by] {
        assert!(refused.words.contains(says), "{}", refused.words);
    }
    assert_eq!(store.standing, before);

    let place = Place {
        drive: DRIVE.to_owned(),
        number: 3,
        head: Some(head(2)),
        last_acts: BTreeMap::new(),
    };
    for (args, shown) in [(&altered, None), (&yes, Some("its head was refused"))] {
        let act = Act::from_event(YES, args.clone()).unwrap();
        let checked = checked(
            &store.standing,
            YES,
            args,
            &place,
            Keys::of_account(&holders),
        );
        let taken = judge_shown(
            &mut store.standing,
            &act,
            DRIVE,
            place.number,
            checked.as_ref(),
        );
        assert_eq!(taken.ok().flatten().as_deref(), shown);
        assert_eq!(store.standing.proposals[0].waits(), shown.is_none());
    }
}

/// By a computer's own ledger its owner's plain key counts, and a machine's key
/// never does, by the machine's name. By an account's no plain key does,
/// whomever it holds the key for. Where the ledger does not read, nothing
/// judges a yes by a plain key on a computer's own, and on an account's it
/// counts for nothing.
#[test]
fn a_plain_key_by_each_kind_of_ledger() {
    let [owners, machines] = [1, 2].map(|seed| SoftKey::new(Made::Plain, seed));
    let is = |key: &PublicKey, held: &SoftKey| key.key_data() == held.public_key().key_data();
    let holders = |key: &PublicKey| {
        let member = is(key, &owners).then(|| Holder::of(ADA.to_owned(), 1, None, &[], None));
        Ok(member)
    };
    let machine = |key: &PublicKey| is(key, &machines).then(|| "deploy".to_owned());
    let unread = |_: &PublicKey| Err("timber did not answer".to_owned());
    let store = Store::new();
    let place = Place {
        drive: DRIVE.to_owned(),
        number: 3,
        head: Some(head(2)),
        last_acts: BTreeMap::new(),
    };
    let counts = |keys: Keys<'_>, key: &SoftKey| {
        let yes = store.yes(1, DRIVE, None, key);
        let checked = checked(&store.standing, YES, &yes, &place, keys).unwrap();
        checked.counts
    };
    let own = Keys::of_computer(&holders, &machine);
    assert_eq!(counts(own, &owners), Ok(()));
    let wrong = [
        (counts(own, &machines), "of the machine deploy"),
        (counts(own, &SoftKey::new(Made::Plain, 3)), "for no member"),
        (
            counts(Keys::of_account(&holders), &owners),
            "without showing its person present",
        ),
        (
            counts(Keys::of_account(&unread), &owners),
            "without showing its person present",
        ),
    ];
    for (counts, says) in wrong {
        let Err(Uncounted::Wrong(why)) = counts else {
            panic!("{says}: {counts:?}");
        };
        assert!(why.contains(says), "{says}: {why}");
    }
    let of_an_unread = counts(Keys::of_computer(&unread, &machine), &owners);
    assert!(
        matches!(&of_an_unread, Err(Uncounted::NotJudged { why, .. }) if why == "timber did not answer"),
        "{of_an_unread:?}"
    );
}

/// Ada answers one proposal, approves a part of another and sends that part
/// back. A copy of her first answer and then one of her yes, which anybody can
/// put into the log again, move nothing: the part stays sent back, and her
/// next act names her send back.
#[test]
fn a_copy_of_an_older_act() {
    let [_, key, sams] = keys();
    let mut store = Store::new();
    let parts = json!({
        "proposal": id(2), "change": 0,
        "parts": [{
            "owner": ADA, "intents": [], "bolts": [id(0xb2)], "units": [id(0xc2)],
        }],
        "at": "2026-12-10T09:10:00Z",
    });
    assert_eq!(store.takes("v1.ProposalPartsSet", &parts), Ok(()));
    let first = store.yes(1, DRIVE, None, &key);
    assert_eq!(store.takes(YES, &first), Ok(()));
    let back = store.of_part(2, ADA, "sent-back", Some(act_hash(&first)), &key);
    assert_eq!(store.takes(PART, &back), Ok(()));
    let sent_back = store.standing.clone();

    // The yes that she took back named her first answer too.
    let yes = store.of_part(2, ADA, "approved", Some(act_hash(&first)), &key);
    for (name, copy) in [(YES, &first), (PART, &yes), (YES, &first), (PART, &yes)] {
        store.passes_over(name, copy, "the act does not count");
        assert_eq!(store.last_acts[ADA], act_hash(&back));
    }
    assert_eq!(store.standing, sent_back);

    // Another member's act stands beside hers, and hers goes on from her own.
    let sams_back = store.of_part(2, ADA, "sent-back", None, &sams);
    assert_eq!(store.takes(PART, &sams_back), Ok(()));
    let again = store.of_part(2, ADA, "approved", Some(act_hash(&back)), &key);
    assert_eq!(store.takes(PART, &again), Ok(()));
}

/// A parts set of the proposal 1 at its change `change`: each part's owner
/// with its units, and the bolt of the proposal.
fn parts_set(change: u64, parts: &[(&str, &[u8])]) -> Value {
    let parts = parts.iter().map(|(owner, units)| {
        let units: Vec<String> = units.iter().map(|unit| id(*unit)).collect();
        json!({"owner": owner, "intents": [], "bolts": [id(0xb1)], "units": units})
    });
    json!({
        "proposal": id(1), "change": change, "parts": parts.collect::<Vec<_>>(),
        "at": "2026-12-10T09:10:00Z",
    })
}

/// The change numbered `number` of the proposal 1, which nobody signed.
fn change(number: u64, change: &Value) -> Value {
    json!({
        "proposal": id(1), "number": number, "change": change,
        "place": "0af7651916cd43dd8448eb211c80319c", "signature": null,
        "at": "2026-12-10T09:05:00Z",
    })
}

/// A store whose proposal 1 has the unit `0xc1` and, by its change 1, the
/// unit `0xc3`.
fn of_two_units() -> Store {
    let mut store = Store::new();
    let unit = json!({
        "id": id(0xc3), "repository": "acme/site", "bolt": id(0xb1), "name": "more",
        "kind": "chore", "words": "More.", "points": 1, "claims": [], "waits": [],
    });
    let second = change(1, &json!({"act": "add", "unit": unit}));
    assert_eq!(store.changes(&second), Ok(()));
    store
}

/// The state of each part of the proposal 1 at its change `change`.
fn states(store: &Store, change: u64) -> Vec<PartState> {
    let parts = store.standing.part_standings(&id(1), change).unwrap();
    parts.iter().map(|part| part.state).collect()
}

/// A yes that was taken back never stands again. Ada approves her part; a
/// parts set, which takes no signature, gives the part's unit to another
/// owner's name; Sam sends that part back; the first parts set is written
/// again, by which Ada's part is as her yes read it; and Sam approves his
/// own. Ada's part waits still, and nothing starts.
#[test]
fn a_yes_taken_back_under_another_owners_name() {
    let [_, key, sams] = keys();
    let mut store = of_two_units();
    let first = parts_set(1, &[(ADA, &[0xc1]), (SAM, &[0xc3])]);
    assert_eq!(store.takes(SET, &first), Ok(()));
    let yes = store.of_part(1, ADA, "approved", None, &key);
    assert_eq!(store.takes(PART, &yes), Ok(()));
    assert_eq!(states(&store, 1), [PartState::Approved, PartState::Waiting]);

    let renamed = parts_set(1, &[("mbr-eve", &[0xc1]), (SAM, &[0xc3])]);
    assert_eq!(store.takes(SET, &renamed), Ok(()));
    let back = store.of_part(1, "mbr-eve", "sent-back", None, &sams);
    assert_eq!(store.takes(PART, &back), Ok(()));
    assert_eq!(store.takes(SET, &first), Ok(()));
    let sams_yes = store.of_part(1, SAM, "approved", Some(act_hash(&back)), &sams);
    assert_eq!(store.takes(PART, &sams_yes), Ok(()));

    assert_eq!(states(&store, 1), [PartState::Waiting, PartState::Approved]);
    assert!(store.standing.proposals[0].waits());
    assert_eq!(store.standing.plan.units, []);
}

/// A unit in the parts of two owners: the yes to each stands beside the other,
/// and approves the proposal. A send back and a drop of the one take the yes
/// to the other away.
#[test]
fn a_unit_in_two_parts() {
    let [_, key, sams] = keys();
    for (answer, is_approved) in [("approved", true), ("sent-back", false), ("dropped", false)] {
        let mut store = of_two_units();
        let set = parts_set(1, &[(ADA, &[0xc1, 0xc3]), (SAM, &[0xc3])]);
        assert_eq!(store.takes(SET, &set), Ok(()));
        let yes = store.of_part(1, ADA, "approved", None, &key);
        assert_eq!(store.takes(PART, &yes), Ok(()));
        let second = store.of_part(1, SAM, answer, None, &sams);
        assert_eq!(store.takes(PART, &second), Ok(()));
        assert_eq!(!store.standing.proposals[0].waits(), is_approved);
        if !is_approved {
            assert_eq!(states(&store, 1)[0], PartState::Waiting);
        }
    }
}

/// A send back counts whatever part changed after its member read the
/// proposal. A drop does not, and neither does a yes whose bolt changed.
#[test]
fn a_part_answered_after_a_change() {
    let [_, key, _] = keys();
    for (answer, changed, state) in [
        ("sent-back", 0xc3, Some(PartState::SentBack)),
        // The part is not the one that was sent back, so it waits on a member.
        ("sent-back", 0xc1, Some(PartState::Waiting)),
        ("dropped", 0xc3, None),
        ("dropped", 0xc1, None),
        ("approved", 0xc3, None),
        ("approved", 0xc1, None),
    ] {
        let mut store = of_two_units();
        let set = parts_set(1, &[(ADA, &[0xc1]), (SAM, &[0xc3])]);
        assert_eq!(store.takes(SET, &set), Ok(()));
        let act = store.of_part(1, ADA, answer, None, &key);
        let points = json!({"act": "points", "unit": id(changed), "points": 5});
        let points = change(2, &points);
        assert_eq!(store.changes(&points), Ok(()));
        if let Some(state) = state {
            assert_eq!(store.takes(PART, &act), Ok(()), "{answer}");
            assert_eq!(states(&store, 2), [state, PartState::Waiting]);
        } else if answer == "dropped" {
            store.passes_over(PART, &act, "is not as the maker");
        } else {
            let before = store.standing.clone();
            let (rule, words) = store.takes(PART, &act).unwrap_err();
            assert_eq!(rule, Rule::ProposalChangedSince, "{words}");
            assert!(words.contains(&id(0xb1)), "{words}");
            assert_eq!(store.standing, before);
        }
    }
}

/// A yes that was taken back never stands again under another unit's id. Ada
/// approves her part. Changes that nobody signed take its unit out and put the
/// same work in under another id, in the part of no owner, which she sends
/// back, or drops, and the drop takes that unit out. Her unit is then put back as it
/// was, by which her part is as her yes read it, and Sam approves his own. Nothing
/// starts.
#[test]
fn a_yes_taken_back_under_another_units_id() {
    let [_, key, sams] = keys();
    for no in ["sent-back", "dropped"] {
        let mut store = of_two_units();
        let set = parts_set(1, &[(ADA, &[0xc1]), (SAM, &[0xc3])]);
        assert_eq!(store.takes(SET, &set), Ok(()));
        let yes = store.of_part(1, ADA, "approved", None, &key);
        assert_eq!(store.takes(PART, &yes), Ok(()));
        let read = part_hash(&store.standing, &id(1), Some(ADA)).unwrap();

        let swap = |store: &mut Store, out: Option<u8>, put: u8| {
            let unit = json!({
                "id": id(put), "repository": "acme/site", "bolt": id(0xb1), "name": "tidy-1",
                "kind": "chore", "words": "Tidy.", "points": 1, "claims": [], "waits": [],
            });
            let out = out.map(|out| json!({"act": "drop", "unit": id(out)}));
            let add = json!({"act": "add", "unit": unit});
            for act in out.into_iter().chain([add]) {
                let number = store.standing.proposals[0].last_change() + 1;
                let args = change(number, &act);
                assert_eq!(store.changes(&args), Ok(()));
            }
        };
        swap(&mut store, Some(0xc1), 0xc9);
        let back = store.of_part(1, None, no, Some(act_hash(&yes)), &key);
        assert_eq!(store.takes(PART, &back), Ok(()), "{no}");
        swap(&mut store, (no == "sent-back").then_some(0xc9), 0xc1);
        let again = part_hash(&store.standing, &id(1), Some(ADA)).unwrap();
        assert_eq!(again, read);

        let sams_yes = store.of_part(1, SAM, "approved", None, &sams);
        assert_eq!(store.takes(PART, &sams_yes), Ok(()));
        let last = store.standing.proposals[0].last_change();
        assert_eq!(
            states(&store, last),
            [PartState::Waiting, PartState::Approved]
        );
        assert!(store.standing.proposals[0].waits());
        assert_eq!(store.standing.plan.units, []);
    }
}

/// A drop that would end the proposal applies nothing that its member did not
/// read. While Sam reads the last part that waits, a change that nobody signed
/// renames an open bolt that no part holds: his drop is passed over, and the
/// bolt keeps its name. Where he drops his part and Ada hers, the bolt keeps
/// its name too.
#[test]
fn a_drop_that_a_change_to_no_part_overtook() {
    let [_, key, sams] = keys();
    let mut store = Store::new();
    let opened = store.yes(1, DRIVE, None, &key);
    assert_eq!(store.takes(YES, &opened), Ok(()));
    let of_third = |mut args: Value| {
        args["proposal"] = json!(id(3));
        args
    };
    let made = making(3, "acme/site");
    assert_eq!(store.takes("v1.ProposalMade", &made), Ok(()));
    let unit = json!({
        "id": id(0xc4), "repository": "acme/site", "bolt": id(0xb3), "name": "more",
        "kind": "chore", "words": "More.", "points": 1, "claims": [], "waits": [],
    });
    let second = of_third(change(1, &json!({"act": "add", "unit": unit})));
    assert_eq!(store.changes(&second), Ok(()));
    let mut set = of_third(parts_set(1, &[(ADA, &[0xc3]), (SAM, &[0xc4])]));
    for part in set["parts"].as_array_mut().unwrap() {
        part["bolts"] = json!([id(0xb3)]);
    }
    assert_eq!(store.takes(SET, &set), Ok(()));

    for (adas, ends) in [
        ("approved", ProposalState::Approved),
        ("dropped", ProposalState::Dropped),
    ] {
        let mut store = Store {
            standing: store.standing.clone(),
            number: store.number,
            last_acts: store.last_acts.clone(),
        };
        let first = store.of_part(3, ADA, adas, Some(act_hash(&opened)), &key);
        assert_eq!(store.takes(PART, &first), Ok(()));
        let drop = store.of_part(3, SAM, "dropped", None, &sams);
        let rename = json!({"act": "rename-bolt", "bolt": id(0xb1), "name": "another"});
        let rename = of_third(change(2, &rename));
        assert_eq!(store.changes(&rename), Ok(()));
        store.passes_over(PART, &drop, "is not as the maker");
        assert!(store.standing.proposals[2].waits());

        let read = store.of_part(3, SAM, "dropped", Some(act_hash(&drop)), &sams);
        assert_eq!(store.takes(PART, &read), Ok(()));
        assert_eq!(store.standing.proposals[2].state, ends);
        // Only the drop that read the new name, beside a yes, gives it.
        let is_applied = ends == ProposalState::Approved;
        let bolt = store.standing.plan.bolt(&id(0xb1)).unwrap();
        assert_eq!(bolt.name == "another", is_applied, "{}", bolt.name);
        assert_eq!(store.standing.plan.unit(&id(0xc3)).is_some(), is_applied);
        assert!(store.standing.plan.unit(&id(0xc4)).is_none());
    }
}

/// No parts set stops a send back. While Ada reads her part to send it back, a
/// set that nobody signed names another owner of it, or another intent. Her
/// send back counts, and the first set, written again, brings no yes back.
#[test]
fn a_send_back_of_a_part_that_changed() {
    let [_, key, sams] = keys();
    let first = parts_set(1, &[(ADA, &[0xc1]), (SAM, &[0xc3])]);
    let renamed = parts_set(1, &[("mbr-eve", &[0xc1]), (SAM, &[0xc3])]);
    let mut of_another_intent = first.clone();
    of_another_intent["parts"][0]["intents"] = json!(["a-shop-is-tidy@5e6f7a8b9c0d"]);
    for changed in [renamed, of_another_intent] {
        let mut store = of_two_units();
        assert_eq!(store.takes(SET, &first), Ok(()));
        let yes = store.of_part(1, ADA, "approved", None, &key);
        assert_eq!(store.takes(PART, &yes), Ok(()));
        let back = store.of_part(1, ADA, "sent-back", Some(act_hash(&yes)), &key);

        assert_eq!(store.takes(SET, &changed), Ok(()));
        assert_eq!(store.takes(PART, &back), Ok(()));
        assert_eq!(states(&store, 1), [PartState::Waiting, PartState::Waiting]);

        assert_eq!(store.takes(SET, &first), Ok(()));
        let sams_yes = store.of_part(1, SAM, "approved", None, &sams);
        assert_eq!(store.takes(PART, &sams_yes), Ok(()));
        assert_eq!(
            states(&store, 1),
            [PartState::SentBack, PartState::Approved]
        );
        assert_eq!(store.standing.plan.units, []);

        let again = store.of_part(1, ADA, "approved", Some(act_hash(&back)), &key);
        assert_eq!(store.takes(PART, &again), Ok(()));
        assert_eq!(store.standing.plan.units.len(), 2);
    }
}

/// A yes and a drop that a no overtook are passed over: while Ada reads, Sam
/// sends his part back or drops it. So is a drop where the very same parts are set
/// again, and not a yes, which is held to its bolts. Sam's yes refuses neither. Once she has read what came, her answer counts.
#[test]
fn an_answer_that_a_no_overtook() {
    let [_, key, sams] = keys();
    for late in ["approved", "dropped"] {
        for (came, counts) in [
            ("sent-back", false),
            ("dropped", false),
            ("set", late == "approved"),
            ("approved", true),
        ] {
            let mut store = of_two_units();
            let set = parts_set(1, &[(ADA, &[0xc1]), (SAM, &[0xc3])]);
            assert_eq!(store.takes(SET, &set), Ok(()));
            let answer = store.of_part(1, ADA, late, None, &key);
            let taken = if came == "set" {
                store.takes(SET, &set)
            } else {
                let sams = store.of_part(1, SAM, came, None, &sams);
                store.takes(PART, &sams)
            };
            assert_eq!(taken, Ok(()));
            if counts {
                assert_eq!(store.takes(PART, &answer), Ok(()), "{late} {came}");
                continue;
            }
            store.passes_over(PART, &answer, "had read the store up to event 4");
            let last = Some(act_hash(&answer));
            assert_eq!(states(&store, 1)[0], PartState::Waiting);
            let again = store.of_part(1, ADA, late, last, &key);
            assert_eq!(store.takes(PART, &again), Ok(()), "{late} {came}");
        }
    }
}

/// A send back takes away the yes to every part, and a drop none of another
/// part's work. Sam approves his part, and Ada hers. Where she then sends the
/// third part back, both wait again, and take a new yes at once. Where she
/// drops it, the plan takes the work of both and not the third's.
#[test]
fn one_member_approves_and_drops_the_rest() {
    let [_, key, sams] = keys();
    for (answer, units) in [("sent-back", 0), ("dropped", 2)] {
        let mut store = of_two_units();
        let unit = json!({
            "id": id(0xc4), "repository": "acme/site", "bolt": id(0xb1), "name": "rest",
            "kind": "chore", "words": "Rest.", "points": 1, "claims": [], "waits": [],
        });
        let third = change(2, &json!({"act": "add", "unit": unit}));
        assert_eq!(store.changes(&third), Ok(()));
        let set = parts_set(2, &[(ADA, &[0xc1]), (SAM, &[0xc3]), ("mbr-eve", &[0xc4])]);
        assert_eq!(store.takes(SET, &set), Ok(()));
        let sams_yes = store.of_part(1, SAM, "approved", None, &sams);
        assert_eq!(store.takes(PART, &sams_yes), Ok(()));
        let yes = store.of_part(1, ADA, "approved", None, &key);
        assert_eq!(store.takes(PART, &yes), Ok(()));
        let rest = store.of_part(1, "mbr-eve", answer, Some(act_hash(&yes)), &key);
        assert_eq!(store.takes(PART, &rest), Ok(()));

        let plan = &store.standing.plan;
        assert_eq!(plan.units.len(), units, "{answer}");
        assert!(plan.unit(&id(0xc4)).is_none());
        assert_eq!(store.standing.proposals[0].waits(), units == 0);
        if units == 0 {
            use PartState::{Approved, SentBack, Waiting};
            assert_eq!(states(&store, 2), [Waiting, Waiting, SentBack]);
            let again = store.of_part(1, SAM, "approved", Some(act_hash(&sams_yes)), &sams);
            assert_eq!(store.takes(PART, &again), Ok(()));
            assert_eq!(states(&store, 2), [Waiting, Approved, SentBack]);
        }
    }
}

/// Ada approves her part of a proposal of two units. Another parts set at the
/// same change, which takes no signature, then moves Sam's unit into Ada's
/// part. Her part waits again, so Sam's yes to the rest starts nothing, and
/// her own yes to what the part now holds does.
#[test]
fn a_part_that_another_set_fills() {
    let [_, key, sams] = keys();
    let mut store = Store::new();
    let unit = json!({
        "id": id(0xc3), "repository": "acme/site", "bolt": id(0xb1), "name": "more",
        "kind": "chore", "words": "More.", "points": 1, "claims": [], "waits": [],
    });
    let mut third = unit.clone();
    third["id"] = json!(id(0xc4));
    third["name"] = json!("yet-more");
    for (number, unit) in [(1, unit), (2, third)] {
        let change = json!({
            "proposal": id(1), "number": number, "change": {"act": "add", "unit": unit},
            "place": null, "signature": null, "at": "2026-12-10T09:05:00Z",
        });
        assert_eq!(store.changes(&change), Ok(()));
    }
    let set = |adas: &[u8], sams: &[u8]| {
        let part = |owner: &str, units: &[u8]| {
            let units: Vec<String> = units.iter().map(|unit| id(*unit)).collect();
            json!({"owner": owner, "intents": [], "bolts": [id(0xb1)], "units": units})
        };
        json!({
            "proposal": id(1), "change": 2, "parts": [part(ADA, adas), part(SAM, sams)],
            "at": "2026-12-10T09:10:00Z",
        })
    };
    let first = set(&[0xc1], &[0xc3, 0xc4]);
    assert_eq!(store.takes("v1.ProposalPartsSet", &first), Ok(()));
    let yes = store.of_part(1, ADA, "approved", None, &key);
    assert_eq!(store.takes(PART, &yes), Ok(()));
    let states = |store: &Store| -> Vec<PartState> {
        let parts = store.standing.part_standings(&id(1), 2).unwrap();
        parts.iter().map(|part| part.state).collect()
    };
    assert_eq!(states(&store), [PartState::Approved, PartState::Waiting]);

    let filled = set(&[0xc1, 0xc3], &[0xc4]);
    assert_eq!(store.takes("v1.ProposalPartsSet", &filled), Ok(()));
    assert_eq!(states(&store), [PartState::Waiting, PartState::Waiting]);
    let sams_yes = store.of_part(1, SAM, "approved", None, &sams);
    assert_eq!(store.takes(PART, &sams_yes), Ok(()));
    assert!(store.standing.proposals[0].waits());
    assert_eq!(store.standing.plan.units, []);

    let again = store.of_part(1, ADA, "approved", Some(act_hash(&yes)), &key);
    assert_eq!(store.takes(PART, &again), Ok(()));
    assert_eq!(store.standing.plan.units.len(), 3);
}

/// A proposal that changed after its member read it takes no yes to what it
/// was.
#[test]
fn a_yes_to_an_older_reading() {
    let [_, key, _] = keys();
    let mut store = Store::new();
    let yes = store.yes(1, DRIVE, None, &key);
    let change = json!({
        "proposal": id(1), "number": 1,
        "change": {"act": "points", "unit": id(0xc1), "points": 5},
        "place": "0af7651916cd43dd8448eb211c80319c", "signature": null,
        "at": "2026-12-10T09:30:00Z",
    });
    assert_eq!(store.changes(&change), Ok(()));
    store.passes_over(YES, &yes, "is not as the maker");
    assert!(store.standing.proposals[0].waits());
}

/// The first bolt in the plan by `key`'s yes, the unit `0xd1` to add to it,
/// and the elaboration `0xe1` that waits.
fn with_a_bolt_and_an_elaboration(key: &SoftKey) -> (Store, Value) {
    let mut store = Store::new();
    let yes = store.yes(1, DRIVE, None, key);
    assert_eq!(store.takes(YES, &yes), Ok(()));
    let proposed = json!({
        "elaboration": id(0xe1), "subject": "How a reader is greeted",
        "intents": ["readers-feel-greeted@5e6f7a8b9c0d"],
        "kind": "elaboration", "based_on": [], "place": null, "at": "2026-12-10T10:05:00Z",
    });
    assert_eq!(store.takes("v1.ElaborationProposed", &proposed), Ok(()));
    let added = json!({
        "unit": {
            "id": id(0xd1), "repository": "acme/site", "bolt": id(0xb1),
            "name": "added", "kind": "chore", "words": "Add.", "points": 1,
            "claims": [], "waits": [],
        },
        "at": "2026-12-10T10:00:00Z",
    });
    (store, added)
}

/// The arguments of the member's act `act` with its own fields `own`, made
/// where the store stands and signed by `key`.
fn made_by(store: &Store, key: &SoftKey, act: &str, own: &Value) -> Value {
    let maker = store.maker(DRIVE, store.last_acts.get(ADA).cloned());
    let args = made(&store.standing, act, own.clone(), &maker).unwrap();
    signed(key, args)
}

/// A member's unit added, bolt moved, answer to an elaboration and approval
/// each count in the form `rollway-act/1`, each naming the one before it. A
/// copy of each is passed over, as its member has acted since, or as the
/// elaboration changed by the first, and so is one with no signature, one
/// whose words changed and one of no form.
#[test]
fn each_act_of_the_one_form() {
    let [_, key, _] = keys();
    let (mut store, added) = with_a_bolt_and_an_elaboration(&key);
    let moved = json!({
        "bolt": id(0xb1), "to": {"at": "first"}, "place": null, "at": "2026-12-10T10:01:00Z",
    });
    let answered = json!({
        "elaboration": id(0xe1), "answer": "approved", "starts": "5".repeat(64),
        "host": null, "signals": [], "notes": "", "at": "2026-12-10T10:10:00Z",
    });
    let approved = json!({
        "bolt": id(0xb1), "artifact": "a".repeat(40), "approver": ADA,
        "at": "2026-12-10T10:11:00Z",
    });
    for (act, own) in [
        ("UnitAdded", added),
        ("BoltMoved", moved),
        ("ElaborationAnswered", answered),
        ("BoltApproved", approved),
    ] {
        let name = format!("v1.{act}");
        let of_member = made_by(&store, &key, act, &own);
        let mut other = of_member.clone();
        other["at"] = json!("2026-12-10T11:00:00Z");
        store.passes_over(&name, &other, "signature does not verify");
        let mut of_no_form = made_by(&store, &key, act, &own);
        of_no_form.as_object_mut().unwrap().remove("format");
        let of_no_form = signed(&key, of_no_form);
        store.passes_over(&name, &of_no_form, "of the form rollway-act/1");
        if act != "BoltMoved" {
            let mut unsigned = of_member.clone();
            unsigned["signature"] = Value::Null;
            store.passes_over(&name, &unsigned, "carries no signature");
        }

        let of_member = made_by(&store, &key, act, &own);
        assert_eq!(store.takes(&name, &of_member), Ok(()), "{act}");
        assert_eq!(store.last_acts[ADA], act_hash(&of_member), "{act}");
        let why = match act {
            "ElaborationAnswered" => "is not as the maker of this answer read it",
            _ => "its signer's act before it",
        };
        store.passes_over(&name, &of_member, why);
    }
    assert!(store.standing.plan.unit(&id(0xd1)).is_some());
    assert!(!store.standing.elaborations[0].waits());
    assert_eq!(store.standing.plan.bolts[0].approvals.len(), 1);

    let last = store.last_acts.get(ADA).cloned();
    let next = store.yes(2, DRIVE, last, &key);
    assert_eq!(store.takes(YES, &next), Ok(()));
}

/// A member's changes of the drive's milestones count by their signature, and a
/// target in words ends only by the word of the member that it names.
#[test]
fn the_acts_on_the_milestones() {
    let [_, key, _] = keys();
    let (mut store, _) = with_a_bolt_and_an_elaboration(&key);
    let words =
        |n: u8, by: &str| json!({"type": "words", "id": id(n), "words": "It is.", "by": by});
    let made = json!({
        "at": "2026-12-10T10:01:00Z",
        "changes": [{"act": "make", "after": null, "milestone": {
            "milestone": id(0xd1), "name": "it-is", "says": "It is.",
            "targets": [words(0xd2, ADA), words(0xd3, SAM)],
        }}],
    });
    let args = made_by(&store, &key, "MilestonesChanged", &made);
    let mut unsigned = args.clone();
    unsigned["signature"] = Value::Null;
    store.passes_over("v1.MilestonesChanged", &unsigned, "carries no signature");
    assert_eq!(store.takes("v1.MilestonesChanged", &args), Ok(()));

    let ended = |target: u8| {
        json!({
            "milestone": id(0xd1), "target": id(target), "words": "",
            "at": "2026-12-10T10:02:00Z",
        })
    };
    let of_another = made_by(&store, &key, "MilestoneTargetEnded", &ended(0xd3));
    store.passes_over(
        "v1.MilestoneTargetEnded",
        &of_another,
        "ends by the word of mbr-sam alone",
    );
    let own = made_by(&store, &key, "MilestoneTargetEnded", &ended(0xd2));
    assert_eq!(store.takes("v1.MilestoneTargetEnded", &own), Ok(()));
}

/// An agent moves a bolt by its place, with no signature and no act before
/// it, and names the bolt by its hash too.
#[test]
fn a_bolt_moved_by_an_agent() {
    let [_, key, _] = keys();
    let (mut store, _) = with_a_bolt_and_an_elaboration(&key);
    let own = json!({
        "bolt": id(0xb1), "to": {"at": "first"}, "place": "0af7651916cd43dd8448eb211c80319c",
        "at": "2026-12-10T10:01:00Z",
    });
    let args = made(&store.standing, "BoltMoved", own, &store.maker(DRIVE, None)).unwrap();
    assert_eq!(args["signature"], Value::Null);
    assert_eq!(args["signers_last_act"], Value::Null);
    assert_eq!(
        args["bolt_hash"],
        json!(store.standing.bolt_hash(&id(0xb1)))
    );
    let mut another = args.clone();
    another["bolt_hash"] = json!("0".repeat(64));
    let refused = store.takes("v1.BoltMoved", &another).unwrap_err();
    assert_eq!(refused.0, Rule::WorkChangedSince, "{}", refused.1);
    assert_eq!(store.takes("v1.BoltMoved", &args), Ok(()));
}

/// A yes to an elaboration counts only where it says what it starts, a send
/// back and a drop only where they say nothing and take no signal along, and each only over the
/// elaboration as it stands.
#[test]
fn what_an_answer_to_an_elaboration_starts() {
    const ANSWERED: &str = "v1.ElaborationAnswered";
    let [_, key, _] = keys();
    let (mut store, _) = with_a_bolt_and_an_elaboration(&key);
    let own = |answer: &str, starts: Value| {
        json!({
            "elaboration": id(0xe1), "answer": answer, "starts": starts,
            "host": null, "signals": [], "notes": "",
            "at": "2026-12-10T10:10:00Z",
        })
    };
    let digest = json!("5".repeat(64));
    for (answer, starts, why) in [
        ("approved", Value::Null, "does not name what it starts"),
        ("sent-back", digest.clone(), "it starts nothing"),
        ("dropped", digest.clone(), "it starts nothing"),
    ] {
        let args = made_by(&store, &key, "ElaborationAnswered", &own(answer, starts));
        store.passes_over(ANSWERED, &args, why);
    }
    for (answer, starts) in [
        ("approved", digest),
        ("sent-back", Value::Null),
        ("dropped", Value::Null),
    ] {
        let mut args = made_by(&store, &key, "ElaborationAnswered", &own(answer, starts));
        args["elaboration_hash"] = json!("0".repeat(64));
        store.passes_over(ANSWERED, &signed(&key, args), "is not as the maker");
    }
    for answer in ["sent-back", "dropped"] {
        let mut takes_words = own(answer, Value::Null);
        takes_words["signals"] = json!(["a-note#1"]);
        let args = made_by(&store, &key, "ElaborationAnswered", &takes_words);
        store.passes_over(ANSWERED, &args, "it takes signals along");
    }
    let sent_back = own("sent-back", Value::Null);
    let sent_back = made_by(&store, &key, "ElaborationAnswered", &sent_back);
    assert_eq!(store.takes(ANSWERED, &sent_back), Ok(()));
}

/// The accept of an intent starts that intent's first elaboration on the
/// store's drive, and never one that was proposed under another id.
#[test]
fn an_intent_starts_its_first_elaboration_alone() {
    const STARTED: &str = "v1.ElaborationStarted";
    let intent = "readers-feel-greeted@5e6f7a8b9c0d";
    let [_, key, _] = keys();
    let (mut store, _) = with_a_bolt_and_an_elaboration(&key);
    let first = first_elaboration(DRIVE, intent);
    let proposed = json!({
        "elaboration": first, "subject": "Readers feel greeted", "intents": [intent],
        "kind": "research", "based_on": [], "place": null, "at": "2026-12-10T10:06:00Z",
    });
    assert_eq!(store.takes("v1.ElaborationProposed", &proposed), Ok(()));
    let started = |elaboration: &str| {
        json!({
            "elaboration": elaboration, "cause": {"type": "intent", "intent": intent},
            "launch": "lch-e6ba5e5a62452ca753d075e043efb54d",
            "place": id(0xf1), "at": "2026-12-10T10:07:00Z", "seq": 3,
        })
    };
    let refused = store.takes(STARTED, &started(&id(0xe1))).unwrap_err();
    assert_eq!(refused.0, Rule::ElaborationNotOpened);
    assert_eq!(store.takes(STARTED, &started(&first)), Ok(()));
}

/// A removal drops a unit only by the signature of a member over that act in
/// the form `rollway-act/1`.
#[test]
fn a_unit_removed() {
    const REMOVED: &str = "v1.WorkRemoved";
    let [_, key, _] = keys();
    let mut store = Store::new();
    let yes = store.yes(1, DRIVE, None, &key);
    assert_eq!(store.takes(YES, &yes), Ok(()));
    let own = json!({
        "work": {"type": "unit", "id": id(0xc1)}, "launch": null,
        "at": "2026-12-10T10:00:00Z",
    });
    let removal = |store: &Store| {
        let maker = store.maker(DRIVE, store.last_acts.get(ADA).cloned());
        made(&store.standing, "WorkRemoved", own.clone(), &maker).unwrap()
    };

    let unsigned = removal(&store);
    store.passes_over(REMOVED, &unsigned, "carries no signature");
    let mut other = signed(&key, removal(&store));
    other["at"] = json!("2026-12-10T11:00:00Z");
    store.passes_over(REMOVED, &other, "signature does not verify");
    let no_members = signed(&SoftKey::new(Made::Ed25519Sk, 9), removal(&store));
    store.passes_over(REMOVED, &no_members, "for no member");
    let mut of_no_form = removal(&store);
    of_no_form["format"] = json!("another/1");
    let of_no_form = signed(&key, of_no_form);
    let why = "no WorkRemoved of the form rollway-act/1";
    store.passes_over(REMOVED, &of_no_form, why);

    let by_member = signed(&key, removal(&store));
    assert_eq!(store.takes(REMOVED, &by_member), Ok(()));
    assert_eq!(store.standing.plan.units[0].state, UnitState::Dropped);
}

/// A bolt's approval that names another member than the one who signed it
/// does not count.
#[test]
fn an_approval_in_anothers_name() {
    let [_, key, _] = keys();
    let mut store = Store::new();
    let approval = json!({
        "bolt": id(0xb1), "artifact": "a".repeat(40), "approver": SAM,
        "at": "2026-12-10T10:00:00Z",
    });
    let args = made_by(&store, &key, "BoltApproved", &approval);
    store.passes_over("v1.BoltApproved", &args, "names mbr-sam as its approver");
}

/// The cloud's form of the check, in JSON: the verdict, the key, the member
/// and the act to keep as their last.
#[test]
fn the_json_of_an_event_judged() {
    let [_, key, _] = keys();
    let store = Store::new();
    let yes = store.yes(1, DRIVE, None, &key);
    let standing = serde_json::to_string(&store.standing).unwrap();
    let place = json!({
        "drive": DRIVE, "number": 3, "head": head(2), "last_acts": {},
    });
    let judged = |args: &Value| -> Value {
        let event = json!({"name": YES, "args": args}).to_string();
        let ledger = serde_json::to_string(&ledger()).unwrap();
        let text = judge_event_json(&standing, &event, &place.to_string(), &ledger).unwrap();
        serde_json::from_str(&text).unwrap()
    };
    let taken = judged(&yes);
    assert_eq!(taken["member"], ADA);
    assert_eq!(taken["last_act"], act_hash(&yes));
    assert_eq!(
        taken["key"],
        weir_sign::fingerprint(&key.public_key()).to_string()
    );
    assert!(!taken["verdict"].to_string().contains("act-not-counted"));

    let mut other = yes;
    other["notes"] = json!("Another's.");
    let passed = judged(&other);
    assert!(passed["verdict"].to_string().contains("act-not-counted"));
    assert_eq!(passed["member"], Value::Null);
    assert_eq!(passed["last_act"], Value::Null);
}

/// An event that does not read is refused, and never stops the caller, which
/// is stopped by a text of its own alone.
#[test]
fn an_event_that_does_not_read() {
    let standing = serde_json::to_string(&Store::new().standing).unwrap();
    let place = json!({"drive": DRIVE, "number": 3, "head": null, "last_acts": {}}).to_string();
    let held = serde_json::to_string(&ledger()).unwrap();
    for event in [
        "{",
        "[]",
        r#"{"name": "v1.ProposalAnswered"}"#,
        r#"{"name": "v1.ProposalAnswered", "args": {"proposal": 7}}"#,
        r#"{"name": "v9.Unknown", "args": {}}"#,
    ] {
        let judged = judge_event_json(&standing, event, &place, &held).unwrap();
        let judged: Value = serde_json::from_str(&judged).unwrap();
        let refused = &judged["verdict"]["refused"];
        assert_eq!(refused["rule"], "unreadable", "{event}");
        assert_eq!(judged["last_act"], Value::Null, "{event}");
    }

    let mut unsaid: Value = serde_json::from_str(&held).unwrap();
    unsaid.as_object_mut().unwrap().remove("incomplete");
    let mut no_key = ledger();
    no_key.keys[0].key = "no key".to_owned();
    let no_key = serde_json::to_string(&no_key).unwrap();
    let event = r#"{"name": "v9.Unknown", "args": {}}"#;
    for (standing, place, ledger) in [
        ("{", &*place, &*held),
        (&*standing, "{}", &*held),
        (&*standing, &*place, &*unsaid.to_string()),
        (&*standing, &*place, &*no_key),
    ] {
        assert!(judge_event_json(standing, event, place, ledger).is_err());
    }
}

/// A caller whose list of keys is not complete says so: a key that it does
/// not hold is an error, and one that it holds counts for the acts that the
/// largest head holds.
#[test]
fn a_ledger_whose_keys_are_not_complete() {
    let [_, second, sams] = keys();
    let mut ledger = ledger();
    ledger.keys.pop();
    ledger.incomplete = Some("entry 8 does not read".to_owned());
    let unknown = ledger.holder(&sams.public_key());
    assert_eq!(unknown, Err("entry 8 does not read".to_owned()));
    let held = ledger.holder(&second.public_key()).unwrap().unwrap();
    assert_eq!(held.unsure.map(|unsure| unsure.past), Some(9));

    let store = Store::new();
    let yes = store.yes(1, DRIVE, None, &sams);
    let judged = judge_event_json(
        &serde_json::to_string(&store.standing).unwrap(),
        &json!({"name": YES, "args": yes}).to_string(),
        &json!({"drive": DRIVE, "number": 3, "head": head(2), "last_acts": {}}).to_string(),
        &serde_json::to_string(&ledger).unwrap(),
    );
    let judged: Value = serde_json::from_str(&judged.unwrap()).unwrap();
    assert_eq!(judged["verdict"]["refused"]["rule"], "act-not-judged");
    assert_eq!(judged["member"], Value::Null);
}

/// Ada sends a plan back with words, a computer writes others in her name, and
/// she says yes with words: the brief of the plan's unit holds both of hers,
/// the older first, and nothing of the others, nor of the plan beside it. An
/// act judged with no signature keeps what the standing holds, and adds none.
#[test]
fn what_a_member_wrote_reaches_the_brief() {
    let [_, key, _] = keys();
    let mut store = Store::new();
    let mut text = serde_json::to_string(&store.standing).unwrap();
    let mut last = None;
    let ledger_text = serde_json::to_string(&ledger()).unwrap();
    for (n, answer, words, counts) in [
        (1, "sent-back", "Tidy the shelf too.", true),
        (1, "sent-back", "A computer's words.", false),
        (2, "sent-back", "Words on another plan.", true),
        (1, "approved", "Yes, the shelf first.", true),
    ] {
        let mut args = store.of_part(n, None, answer, last.clone(), &key);
        args["notes"] = json!(words);
        if counts {
            args = signed(&key, args);
        }
        let event = json!({"name": PART, "args": args}).to_string();
        let place = json!({
            "drive": DRIVE, "number": store.number + 1,
            "head": head(store.number), "last_acts": store.last_acts,
        });
        let judged = judge_event_json(&text, &event, &place.to_string(), &ledger_text).unwrap();
        let judged: Value = serde_json::from_str(&judged).unwrap();
        assert_eq!(store.takes(PART, &args).is_ok(), counts, "{judged}");
        let taken = &judged["verdict"]["taken"];
        assert_eq!(taken.is_object(), counts, "{judged}");
        if counts {
            last = Some(act_hash(&args));
            text = taken.to_string();
        }
    }
    let brief = unit_brief_json(&text, &id(0xc1), DRIVE, None).unwrap();
    let older = brief.find("> Tidy the shelf too.").unwrap();
    assert!(older < brief.find("> Yes, the shelf first.").unwrap());
    assert!(!brief.contains("A computer's words."), "{brief}");
    assert!(!brief.contains("Words on another plan."), "{brief}");

    let mut unsigned = store.of_part(2, None, "sent-back", last, &key);
    unsigned["notes"] = json!("Nobody signed these words.");
    let event = json!({"name": PART, "args": unsigned}).to_string();
    let judged: Value = serde_json::from_str(&judge_json(&text, &event).unwrap()).unwrap();
    let before: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(judged["taken"]["written"], before["written"]);
}

/// A plan sent back whole, and the one made for it by its reason: the unit of
/// the second has the words on the first. A reason that names a plan nobody
/// sent back gives none.
#[test]
fn a_plan_made_for_one_that_was_sent_back() {
    let mut store = Store::new();
    let mut written = Written::default();
    let [_, key, _] = keys();
    let whole = |store: &Store, n: u8, answer: &str, words: &str, last| {
        let units = store.standing.yes_units(&id(n), 0).unwrap();
        let units = (answer == "approved").then_some(units);
        let own = json!({
            "proposal": id(n), "answer": answer, "changes": 0,
            "units": units.unwrap_or_default(), "notes": words, "at": "2026-12-10T10:00:00Z",
        });
        let maker = store.maker(DRIVE, last);
        signed(
            &key,
            made(&store.standing, "ProposalAnswered", own, &maker).unwrap(),
        )
    };
    let back = whole(&store, 1, "sent-back", "Tidy the shelf too.", None);
    assert_eq!(store.takes(YES, &back), Ok(()));
    written.keep(&store.standing, YES, &back);
    let mut again = making(3, "acme/site");
    again["reasons"] = json!([
        {"why": "proposal-back", "link": id(1)},
        {"why": "proposal-back", "link": id(2)},
        {"why": "proposal-back", "link": null},
    ]);
    assert_eq!(store.takes("v1.ProposalMade", &again), Ok(()));
    written.keep(&store.standing, "v1.ProposalMade", &again);
    assert_eq!(written.follows, BTreeMap::from([(id(3), vec![id(1)])]));

    let yes = whole(&store, 3, "approved", "", Some(act_hash(&back)));
    assert_eq!(store.takes(YES, &yes), Ok(()));
    written.keep(&store.standing, YES, &yes);
    let unit = store.standing.plan.unit(&id(0xc3)).unwrap();
    let notes = written.on_unit(&store.standing, unit);
    let words: Vec<&str> = notes.iter().map(|note| note.words.as_str()).collect();
    assert_eq!(words, ["Tidy the shelf too."]);
}
