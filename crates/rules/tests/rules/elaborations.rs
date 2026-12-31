//! An elaboration's whole life: what starts it, what ends it and opens it
//! again, its name, and the intents that join and leave it
//! (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it;
//! rollway-takes-each-elaboration-of-an-intent-with-its-own-answer).

use rollway_rules::elaborations::{elaboration_launch_id, first_elaboration, Cause};
use rollway_rules::signed::{act_hash, elaboration_hash};
use rollway_rules::{judge_at, Act, Elaboration, ElaborationState, Refusal, Rule, Standing};
use serde_json::{json, Value};

use crate::acts::{act, id, AT};

const FIRST: u8 = 0xe1;
const REFUNDS: &str = "refunds-reach-the-buyer@51f7d3e8a2c6";
const CHECKOUT: &str = "checkout-in-under-a-minute@7c41d0e2a9b3";
const ADA: &str = "mbr-ada";

/// A drive's elaborations, with the number of the newest event.
struct Drive {
    standing: Standing,
    number: u64,
}

impl Drive {
    /// The elaboration `FIRST`, of both intents, which waits.
    fn new() -> Drive {
        let mut drive = Drive {
            standing: Standing::default(),
            number: 0,
        };
        drive.takes(
            "v1.ElaborationProposed",
            &proposed(&id(FIRST), "Who checks a refund", &[REFUNDS, CHECKOUT]),
        );
        drive
    }

    fn judges(&mut self, name: &str, args: &Value) -> Result<(), Refusal> {
        let act = Act::from_event(name, args.clone()).unwrap();
        judge_at(&mut self.standing, &act, self.number + 1)?;
        self.number += 1;
        Ok(())
    }

    fn takes(&mut self, name: &str, args: &Value) {
        let judged = self.judges(name, args);
        assert_eq!(judged, Ok(()), "{name} {args}");
    }

    fn refuses(&mut self, name: &str, args: &Value) -> Rule {
        let before = self.standing.clone();
        let refusal = self.judges(name, args).unwrap_err();
        assert_eq!(self.standing, before);
        refusal.rule
    }

    fn held(&self) -> &Elaboration {
        self.standing.elaboration(&id(FIRST)).unwrap()
    }

    fn answer(&self, answer: &str) -> Value {
        let starts = (answer == "approved").then(|| "5".repeat(64));
        let own = json!({
            "elaboration": id(FIRST), "answer": answer, "starts": starts,
            "host": null, "signals": [], "notes": "",
        });
        act(&self.standing, "ElaborationAnswered", own)
    }

    /// A yes, and the cause that it gives.
    fn yes(&mut self) -> Value {
        let yes = self.answer("approved");
        self.takes("v1.ElaborationAnswered", &yes);
        json!({"type": "yes", "act": act_hash(&yes)})
    }
}

fn proposed(elaboration: &str, subject: &str, intents: &[&str]) -> Value {
    json!({
        "elaboration": elaboration, "subject": subject, "intents": intents,
        "kind": "ruling", "based_on": [], "place": null, "at": AT,
    })
}

/// The start of `elaboration` by `cause`.
fn start_of(elaboration: &str, cause: &Value) -> Value {
    let read: Cause = serde_json::from_value(cause.clone()).unwrap();
    json!({
        "elaboration": elaboration, "cause": cause,
        "launch": elaboration_launch_id("local", elaboration, &read),
        "place": "0af7651916cd43dd8448eb211c80319c", "at": AT, "seq": 7,
    })
}

fn start(cause: &Value) -> Value {
    start_of(&id(FIRST), cause)
}

fn sent(entry: u64) -> Value {
    json!({"type": "send", "entry": entry})
}

fn closed(launch: Option<&str>, by: &Value, boom_entry: u64) -> Value {
    json!({"elaboration": id(FIRST), "launch": launch, "closed_by": by, "boom_entry": boom_entry, "at": AT})
}

fn by_ada(drive: &Drive, boom_entry: u64) -> Value {
    let launch = drive.held().launch.as_deref();
    closed(launch, &json!({"by": "member", "member": ADA}), boom_entry)
}

const START: &str = "v1.ElaborationStarted";
const END: &str = "v1.ElaborationEnded";
const YES: &str = "v1.ElaborationAnswered";

/// The ids that the published forms give: of an intent's first elaboration, at
/// any version, and of the launch of each cause.
#[test]
fn the_published_ids() {
    let drive = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
    let first = "9c978ff430463f2084c97610d0463ce5";
    assert_eq!(first_elaboration(drive, REFUNDS), first);
    assert_eq!(first_elaboration(drive, "refunds-reach-the-buyer"), first);
    let intent = REFUNDS.to_owned();
    for (elaboration, cause, launch) in [
        (
            "4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b",
            Cause::Yes {
                act: "fe0633bc9c9564fe5f526a9dc2ae1845c218366c76f0f831871b31fa2691ea38".into(),
            },
            "lch-d042409958877c573c55b4790a7bee29",
        ),
        (
            first,
            Cause::Intent { intent },
            "lch-e6ba5e5a62452ca753d075e043efb54d",
        ),
        (
            first,
            Cause::Send { entry: 10555 },
            "lch-cf7779aa1b6e28f0a6ef0367ef0c7fdf",
        ),
    ] {
        assert_eq!(elaboration_launch_id(drive, elaboration, &cause), launch);
    }
}

/// The published examples of one elaboration's life, each under its number in
/// the store: the rules take each, and make the hash that each yes names.
#[test]
fn the_published_life() {
    let published = include_str!("../signed/elaborations.json");
    let published: Value = serde_json::from_str(published).unwrap();
    let mut standing = Standing::default();
    for event in published["events"].as_array().unwrap() {
        let (name, args) = (event["name"].as_str().unwrap(), &event["args"]);
        if let Some(named) = args.get("elaboration_hash") {
            let elaboration = args["elaboration"].as_str().unwrap();
            assert_eq!(json!(elaboration_hash(&standing, elaboration)), *named);
        }
        let act = Act::from_event(name, args.clone()).unwrap();
        let number = event["number"].as_u64().unwrap();
        assert_eq!(judge_at(&mut standing, &act, number), Ok(()), "{name}");
    }
    let held = &standing.elaborations[0];
    assert_eq!(held.state, ElaborationState::Approved);
    assert_eq!(held.intents.len(), 2);
    assert!(held.yes.is_some());
    assert!(held.host.is_some());
    assert_eq!(held.signals.len(), 3);
}

/// A yes starts it once. An older yes, and one that an end came after, starts
/// nothing.
#[test]
fn a_start_by_a_yes() {
    let mut drive = Drive::new();
    let none = json!({"type": "yes", "act": "0".repeat(64)});
    assert_eq!(
        drive.refuses(START, &start(&none)),
        Rule::ElaborationNotOpened
    );
    let older = drive.yes();
    let newer = drive.yes();
    assert_eq!(
        drive.refuses(START, &start(&older)),
        Rule::ElaborationNotOpened
    );
    drive.takes(START, &start(&newer));
    assert_eq!(
        drive.refuses(START, &start(&newer)),
        Rule::ElaborationNotOpened
    );

    let closed_before_its_start = drive.yes();
    let end = by_ada(&drive, 9);
    drive.takes(END, &end);
    let late = start(&closed_before_its_start);
    assert_eq!(drive.refuses(START, &late), Rule::ElaborationNotOpened);
    assert_eq!(drive.held().state, ElaborationState::Closed);
}

/// The accept of an intent starts its first elaboration once, and never one
/// that a yes, a start or an end came to.
#[test]
fn a_start_by_an_intent() {
    let first = first_elaboration("local", REFUNDS);
    let by_intent = start_of(&first, &json!({"type": "intent", "intent": REFUNDS}));
    let mut drive = Drive::new();
    let proposed = proposed(&first, "Refunds reach the buyer", &[REFUNDS]);
    drive.takes("v1.ElaborationProposed", &proposed);
    drive.takes(START, &by_intent);
    let held = drive.standing.elaboration(&first).unwrap();
    assert_eq!(held.state, ElaborationState::Approved);
    assert_eq!(held.launch.as_deref(), by_intent["launch"].as_str());
    assert_eq!(drive.refuses(START, &by_intent), Rule::ElaborationNotOpened);
}

/// What a member sent opens a closed one, where it came after the close. Once
/// a yes opened it again, a send starts nothing, also before that yes starts.
#[test]
fn a_start_by_what_a_member_sent() {
    let mut drive = Drive::new();
    let not_closed = drive.refuses(START, &start(&sent(10_555)));
    assert_eq!(not_closed, Rule::ElaborationNotOpened);
    let yes = drive.yes();
    drive.takes(START, &start(&yes));
    let end = by_ada(&drive, 10_554);
    drive.takes(END, &end);
    let before_the_close = drive.refuses(START, &start(&sent(10_554)));
    assert_eq!(before_the_close, Rule::ElaborationNotOpened);
    drive.takes(START, &start(&sent(10_555)));
    assert_eq!(drive.held().ended, None);

    let end = by_ada(&drive, 10_600);
    drive.takes(END, &end);
    drive.yes();
    let after_a_yes = drive.refuses(START, &start(&sent(10_700)));
    assert_eq!(after_a_yes, Rule::ElaborationNotOpened);
}

/// Of two members who press at once the first counts, and a yes made before a
/// close opens nothing after it.
#[test]
fn a_yes_that_another_event_overtook() {
    let mut drive = Drive::new();
    let (one, other) = (drive.answer("approved"), drive.answer("approved"));
    drive.takes(YES, &one);
    assert_eq!(drive.refuses(YES, &other), Rule::ElaborationChangedSince);

    let made_before = drive.answer("approved");
    let end = by_ada(&drive, 0);
    drive.takes(END, &end);
    assert_eq!(
        drive.refuses(YES, &made_before),
        Rule::ElaborationChangedSince
    );
    drive.yes();
    assert_eq!(drive.held().state, ElaborationState::Approved);
}

/// A send back and a drop answer a proposed one alone, and nothing but a new
/// elaboration follows either.
#[test]
fn a_no_answers_a_proposed_one_alone() {
    let mut drive = Drive::new();
    drive.yes();
    for no in ["sent-back", "dropped"] {
        let no = drive.answer(no);
        assert_eq!(drive.refuses(YES, &no), Rule::ElaborationNotWaiting);
    }
    let mut drive = Drive::new();
    let no = drive.answer("dropped");
    drive.takes(YES, &no);
    let yes = drive.answer("approved");
    assert_eq!(drive.refuses(YES, &yes), Rule::ElaborationNotWaiting);
    let end = by_ada(&drive, 0);
    assert_eq!(drive.refuses(END, &end), Rule::ElaborationNotWaiting);
}

/// A kind closes the launch that ran last. A member closes whatever ran, and
/// a closed one does not close again.
#[test]
fn an_end() {
    let mut drive = Drive::new();
    let yes = drive.yes();
    drive.takes(START, &start(&yes));
    let kind = json!({"by": "kind", "kind": "ruling"});
    let older = closed(Some("lch-00000000000000000000000000000000"), &kind, 3);
    assert_eq!(drive.refuses(END, &older), Rule::LaunchNotLast);
    let launch = drive.held().launch.clone();
    drive.takes(END, &closed(launch.as_deref(), &kind, 3));
    let again = by_ada(&drive, 4);
    assert_eq!(drive.refuses(END, &again), Rule::ElaborationClosed);
}

/// Any number of an intent's elaborations wait at once. One name is taken once
/// under an intent while its elaboration waits or is open, by a new one, a new
/// name, an intent that joins and one that opens again.
#[test]
fn a_name_under_an_intent() {
    const PROPOSED: &str = "v1.ElaborationProposed";
    const NAME: &str = "Who checks a refund";
    let mut drive = Drive::new();
    let other_version = "refunds-reach-the-buyer@0a1b2c3d4e5f";
    let taken = proposed(&id(0xe2), NAME, &[other_version]);
    assert_eq!(drive.refuses(PROPOSED, &taken), Rule::ElaborationNameTaken);
    drive.takes(PROPOSED, &proposed(&id(0xe2), "When", &[other_version]));
    let elsewhere = "a-page-says-who-signed@2c4e6a8b0d1f";
    drive.takes(PROPOSED, &proposed(&id(0xe3), NAME, &[elsewhere]));

    let renamed =
        |subject: &str| json!({"elaboration": id(0xe2), "subject": subject, "by": ADA, "at": AT});
    let rename = "v1.ElaborationRenamed";
    assert_eq!(
        drive.refuses(rename, &renamed(NAME)),
        Rule::ElaborationNameTaken
    );
    drive.takes(rename, &renamed("When a refund is checked"));
    let joined = json!({"elaboration": id(0xe3), "intent": other_version, "by": ADA, "at": AT});
    assert_eq!(
        drive.refuses("v1.IntentJoined", &joined),
        Rule::ElaborationNameTaken
    );

    let end = by_ada(&drive, 3);
    drive.takes(END, &end);
    drive.takes(rename, &renamed(NAME));
    let yes = drive.answer("approved");
    assert_eq!(drive.refuses(YES, &yes), Rule::ElaborationNameTaken);
    assert_eq!(
        drive.refuses(START, &start(&sent(4))),
        Rule::ElaborationNameTaken
    );
}

/// An intent joins at the end and leaves, a member takes off no last one, and
/// a rejected last one leaves for the end of the intents to follow.
#[test]
fn an_intent_joins_and_leaves() {
    let of = |intent: &str, by: Option<&str>| json!({"elaboration": id(FIRST), "intent": intent, "by": by, "at": AT});
    let (joins, leaves) = ("v1.IntentJoined", "v1.IntentLeft");
    let page = "a-page-says-who-signed@2c4e6a8b0d1f";
    let mut drive = Drive::new();
    let before = elaboration_hash(&drive.standing, &id(FIRST));
    drive.takes(joins, &of(page, Some(ADA)));
    assert_eq!(drive.held().intents, [REFUNDS, CHECKOUT, page]);
    assert_ne!(elaboration_hash(&drive.standing, &id(FIRST)), before);
    assert_eq!(
        drive.refuses(joins, &of(page, Some(ADA))),
        Rule::IntentCovered
    );
    drive.takes(leaves, &of(REFUNDS, Some(ADA)));
    assert_eq!(
        drive.refuses(leaves, &of(REFUNDS, Some(ADA))),
        Rule::IntentNotCovered
    );
    drive.takes(leaves, &of(CHECKOUT, None));
    assert_eq!(
        drive.refuses(leaves, &of(page, Some(ADA))),
        Rule::IntentLast
    );
    drive.takes(leaves, &of(page, None));
    let by_intents = json!({"by": "intents", "outcome": "rejected"});
    drive.takes(END, &closed(None, &by_intents, 0));
    assert_eq!(drive.held().state, ElaborationState::Closed);
}

/// The newest yes says where the next launch runs, and a start leaves it. The
/// signals that a yes took along and those that a member left alone are kept
/// once each, and a yes signed before some were left is refused.
#[test]
fn the_computer_and_the_signals_of_an_elaboration() {
    const HOST: &str = "hst-0123456789abcdef0123456789abcdef";
    const LEFT: &str = "v1.ElaborationSignalsRead";
    let left = |signals: &[&str]| json!({"elaboration": id(FIRST), "signals": signals, "by": ADA, "at": AT});
    let yes = |drive: &Drive, host: Option<&str>, signals: &[&str]| {
        let own = json!({
            "elaboration": id(FIRST), "answer": "approved", "starts": "5".repeat(64),
            "host": host, "signals": signals, "notes": "",
        });
        act(&drive.standing, "ElaborationAnswered", own)
    };
    let mut drive = Drive::new();
    let before = yes(&drive, Some(HOST), &["a-note#1"]);
    drive.takes(LEFT, &left(&["a-note#2"]));
    assert_eq!(drive.refuses(YES, &before), Rule::ElaborationChangedSince);

    let named = yes(&drive, Some(HOST), &["a-note#1", "a-note#2"]);
    drive.takes(YES, &named);
    drive.takes(
        START,
        &start(&json!({"type": "yes", "act": act_hash(&named)})),
    );
    assert_eq!(drive.held().host.as_deref(), Some(HOST));
    assert_eq!(drive.held().signals, ["a-note#2", "a-note#1"]);
    drive.takes(LEFT, &left(&["a-note#1", "a-note#3"]));
    assert_eq!(drive.held().signals, ["a-note#2", "a-note#1", "a-note#3"]);
    assert_eq!(
        drive.refuses(LEFT, &left(&["a-note#4", "a-note#4"])),
        Rule::NamedTwice
    );

    let elsewhere = yes(&drive, None, &[]);
    drive.takes(YES, &elsewhere);
    assert_eq!(drive.held().host, None);
}
