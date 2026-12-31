//! An agent takes back a plan that waits: no claim gets lost by it, it ends
//! nothing that a member signed, and of a yes and a withdrawal the first
//! counts.

use rollway_rules::signed::proposal_hash;
use rollway_rules::{ProposalState, Rule, Standing};
use serde_json::{json, Value};

use crate::acts::{
    adds, answered, changed, id, part_answered, parts_set, proposed, reason, refuses, takes, AT,
    HERE, LOADS, SAYS,
};

const PLAN: u8 = 0xa1;
const SIGNS: &str = "each-act-is-signed@2c4e6a8b0d1f";
const ADA: &str = "mbr-ada";
const SAM: &str = "mbr-sam";
const WITHDRAWN: &str = "v1.ProposalWithdrawn";

/// A drive on which the plan `PLAN` waits, of a unit for each of two claims.
fn waiting() -> Standing {
    let mut standing = Standing::default();
    let made = proposed(PLAN, &[adds(1, SAYS), adds(2, LOADS)], &[]);
    takes(&mut standing, "v1.ProposalMade", made);
    standing
}

/// The withdrawal of `PLAN` as `standing` holds it, with a reason for each of
/// `claims`.
fn withdrawn(standing: &Standing, claims: &[&str]) -> Value {
    let no_work: Vec<Value> = claims
        .iter()
        .map(|claim| reason(HERE, claim, "It holds since yesterday's merge."))
        .collect();
    json!({
        "proposal": id(PLAN), "proposal_hash": proposal_hash(standing, &id(PLAN)), "place": null,
        "words": "Each claim holds on main.", "no_work": no_work, "at": AT,
    })
}

fn change(standing: &mut Standing, change: Value) {
    let change = changed(standing, PLAN, change);
    takes(standing, "v1.ProposalChanged", change);
}

/// The rule and the words that refuse the withdrawal with reasons for `claims`.
fn refused(standing: &Standing, claims: &[&str]) -> (Rule, String) {
    let refusal = refuses(standing, WITHDRAWN, withdrawn(standing, claims));
    (refusal.rule, refusal.words)
}

/// Each claim that a unit of the plan ever named has a reason: one that it was
/// made with, one of a unit dropped from it since, and one of a unit that a
/// change added and another dropped.
#[test]
fn no_claim_is_lost() {
    let mut standing = waiting();
    change(&mut standing, json!({"act": "drop", "unit": id(1)}));
    let mut added = adds(3, SIGNS);
    added.as_object_mut().unwrap().remove("does");
    change(&mut standing, json!({"act": "add", "unit": added}));
    change(&mut standing, json!({"act": "drop", "unit": id(3)}));
    let all = [SAYS, LOADS, SIGNS];
    for without in all {
        let given: Vec<&str> = all.into_iter().filter(|claim| *claim != without).collect();
        let (rule, words) = refused(&standing, &given);
        assert_eq!(rule, Rule::ClaimWithNoReason);
        assert!(words.contains(without), "{words}");
    }
    let taken = withdrawn(&standing, &all);
    takes(&mut standing, WITHDRAWN, taken);
    let held = standing.proposal(&id(PLAN)).unwrap();
    assert_eq!(held.state, ProposalState::Withdrawn);
    let words = held.withdrawn.as_ref().map(|said| said.words.as_str());
    assert_eq!(words, Some("Each claim holds on main."));
    let stand: Vec<&str> = standing
        .reasons_that_stand()
        .map(|reason| reason.claim.as_str())
        .collect();
    assert_eq!(stand, all);

    let again = proposed(PLAN + 1, &[adds(4, SAYS)], &[]);
    takes(&mut standing, "v1.ProposalMade", again);
}

/// A claim that an open unit of the plan names there without the proposal needs
/// no reason, as of a queued unit that the proposal only wanted to drop. Once
/// that unit is no longer open, it needs one.
#[test]
fn a_claim_that_an_open_unit_holds() {
    let mut standing = waiting();
    let yes = answered(&standing, PLAN, "approved");
    takes(&mut standing, "v1.ProposalAnswered", yes);
    let mut dropping = adds(1, SAYS);
    dropping["does"] = json!("drop");
    let mut made = proposed(PLAN + 1, &[dropping, adds(3, SIGNS)], &[]);
    made["proposal"] = json!(id(PLAN + 1));
    takes(&mut standing, "v1.ProposalMade", made);
    let of_second = |standing: &Standing, claims: &[&str]| {
        let mut args = withdrawn(standing, claims);
        args["proposal"] = json!(id(PLAN + 1));
        args["proposal_hash"] = json!(proposal_hash(standing, &id(PLAN + 1)));
        args
    };
    let mut open = standing.clone();
    let taken = of_second(&open, &[SIGNS]);
    takes(&mut open, WITHDRAWN, taken);

    for (event, more) in [
        ("v1.UnitStarted", json!({"unit": id(1), "seq": 1})),
        ("v1.UnitMerged", json!({"unit": id(1), "seq": 2})),
    ] {
        takes(&mut standing, event, more);
    }
    let lost = refuses(&standing, WITHDRAWN, of_second(&standing, &[SIGNS]));
    assert_eq!(lost.rule, Rule::ClaimWithNoReason);
    assert!(lost.words.contains(SAYS), "{}", lost.words);
}

/// Once a part has any member's answer, a yes, a send back or a drop, no agent
/// takes the plan back, also where that answer stands no more.
#[test]
fn a_part_that_a_member_answered() {
    let mut parted = waiting();
    let parts = parts_set(&parted, PLAN, &[(ADA, &[1]), (SAM, &[2])]);
    takes(&mut parted, "v1.ProposalPartsSet", parts);
    let given = [SAYS, LOADS];
    let mut free = parted.clone();
    let taken = withdrawn(&free, &given);
    takes(&mut free, WITHDRAWN, taken);

    for answer in ["approved", "sent-back", "dropped"] {
        let mut standing = parted.clone();
        let one = part_answered(&standing, PLAN, Some(ADA), answer);
        takes(&mut standing, "v1.ProposalPartAnswered", one);
        assert_eq!(refused(&standing, &given).0, Rule::ProposalSignedByMember);
        change(
            &mut standing,
            json!({"act": "points", "unit": id(1), "points": 5}),
        );
        assert_eq!(refused(&standing, &given).0, Rule::ProposalSignedByMember);
    }
}

/// An agent takes back a plan that agents alone changed, and none that a
/// member changed.
#[test]
fn a_change_that_a_member_made() {
    let points = json!({"act": "points", "unit": id(1), "points": 5});
    let given = [SAYS, LOADS];
    let mut standing = waiting();
    let mut by_member = changed(&standing, PLAN, points.clone());
    by_member["signature"] = json!("a signature");
    let mut members = standing.clone();
    takes(&mut members, "v1.ProposalChanged", by_member);
    assert_eq!(refused(&members, &given).0, Rule::ProposalSignedByMember);

    let read_before = withdrawn(&standing, &given);
    change(&mut standing, points);
    let stale = refuses(&standing, WITHDRAWN, read_before);
    assert_eq!(stale.rule, Rule::ProposalChangedSince);
    let taken = withdrawn(&standing, &given);
    takes(&mut standing, WITHDRAWN, taken);
}

/// Of a yes and a withdrawal that were made at the same moment, the first in
/// the store's order counts and the other is refused.
#[test]
fn the_first_of_a_yes_and_a_withdrawal_counts() {
    const YES: &str = "v1.ProposalAnswered";
    let standing = waiting();
    let yes = answered(&standing, PLAN, "approved");
    let taken_back = withdrawn(&standing, &[SAYS, LOADS]);

    let mut yes_first = standing.clone();
    takes(&mut yes_first, YES, yes.clone());
    let late = refuses(&yes_first, WITHDRAWN, taken_back.clone());
    assert_eq!(late.rule, Rule::ProposalNotWaiting);
    assert_eq!(yes_first.plan.units.len(), 2);

    let mut withdrawn_first = standing;
    takes(&mut withdrawn_first, WITHDRAWN, taken_back);
    let late = refuses(&withdrawn_first, YES, yes);
    assert_eq!(late.rule, Rule::ProposalNotWaiting);
    assert!(late.words.contains("withdrawn"), "{}", late.words);
    assert!(withdrawn_first.plan.units.is_empty());
}
