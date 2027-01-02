//! Why a claim needs no work, as a proposal gives it: which reasons the rules
//! take, the hashes that hold them, and when they stand
//! (a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none).

use rollway_rules::{NoWork, PartState, Rule, Standing};
use serde_json::{json, Value};

use crate::acts::{
    adds, answered, changed, hashes, id, part_answered, parts_set, proposed, reason, refuses,
    takes, HERE, LOADS, SAYS,
};

const PLAN: u8 = 0xa1;
const ADA: &str = "mbr-ada";
const SAM: &str = "mbr-sam";

/// The standing in which the proposal of one unit waits with `reasons`.
fn waiting(reasons: &[Value]) -> Standing {
    let mut standing = Standing::default();
    let made = proposed(PLAN, &[adds(1, SAYS)], reasons);
    takes(&mut standing, "v1.ProposalMade", made);
    standing
}

fn stand(standing: &Standing) -> Vec<String> {
    standing
        .reasons_that_stand()
        .map(|reason: &NoWork| reason.why.clone())
        .collect()
}

/// A reason of a repository that the proposal does not cover, and two of one
/// claim in one repository, are refused of a proposal made and of a change.
#[test]
fn the_reasons_that_a_proposal_cannot_give() {
    for (reasons, rule) in [
        (
            vec![reason("acme/globe", LOADS, "It has no page.")],
            Rule::RepositoryNotCovered,
        ),
        (
            vec![
                reason(HERE, LOADS, "It has no page."),
                reason(HERE, LOADS, "Each page is fast."),
            ],
            Rule::NamedTwice,
        ),
    ] {
        let made = proposed(PLAN, &[], &reasons);
        let refusal = refuses(&Standing::default(), "v1.ProposalMade", made);
        assert_eq!(refusal.rule, rule, "{}", refusal.words);
        let standing = waiting(&[]);
        let change = json!({"act": "no-work", "no_work": reasons});
        let change = changed(&standing, PLAN, change);
        let refusal = refuses(&standing, "v1.ProposalChanged", change);
        assert_eq!(refusal.rule, rule, "{}", refusal.words);
    }
}

/// The hash of a proposal holds each reason whole, in one order whatever the
/// order in which the proposal gives them.
#[test]
fn the_reasons_in_the_hash_of_a_proposal() {
    let (says, loads) = (
        reason(HERE, SAYS, "Each page has a title."),
        reason(HERE, LOADS, "Each page is fast."),
    );
    let hash = |reasons: &[Value]| hashes(&waiting(reasons), PLAN, &[]);
    let both = hash(&[says.clone(), loads.clone()]);
    assert_eq!(hash(&[loads.clone(), says]), both);
    assert_ne!(hash(std::slice::from_ref(&loads)), both);
    let mut other = loads.clone();
    other["looked_at"]["paths"] = json!([]);
    assert_ne!(hash(&[loads]), hash(&[other]));
}

/// A changed reason is in the hash of each part, and takes no yes away, since it is
/// in no bolt. The reasons stand as the change left them once the proposal has its
/// last yes.
#[test]
fn a_changed_reason_stands_by_the_last_yes() {
    let mut standing = Standing::default();
    let units = [adds(1, SAYS), adds(2, SAYS)];
    let old = [reason(HERE, LOADS, "It has no page.")];
    takes(
        &mut standing,
        "v1.ProposalMade",
        proposed(PLAN, &units, &old),
    );
    let parts = parts_set(&standing, PLAN, &[(ADA, &[1]), (SAM, &[2])]);
    takes(&mut standing, "v1.ProposalPartsSet", parts);
    let yes = part_answered(&standing, PLAN, Some(ADA), "approved");
    takes(&mut standing, "v1.ProposalPartAnswered", yes);

    let before = hashes(&standing, PLAN, &[ADA, SAM]);
    let new = json!({
        "act": "no-work", "no_work": [reason(HERE, LOADS, "Each page is fast.")],
    });
    let new = changed(&standing, PLAN, new);
    takes(&mut standing, "v1.ProposalChanged", new);
    let after = hashes(&standing, PLAN, &[ADA, SAM]);
    assert!(before.iter().zip(&after).all(|(was, is)| was != is));
    let states = standing.part_standings(&id(PLAN), 1).unwrap();
    let [sams] = &states[..] else {
        panic!("one part waits: {states:?}");
    };
    assert_eq!(sams.state, PartState::Waiting);

    assert!(stand(&standing).is_empty());
    let yes = part_answered(&standing, PLAN, Some(SAM), "approved");
    takes(&mut standing, "v1.ProposalPartAnswered", yes);
    assert_eq!(stand(&standing), ["Each page is fast."]);
}

/// The reasons stand once the proposal has its yes, and not while it waits,
/// nor after a send back or a drop.
#[test]
fn a_reason_stands_by_the_yes_alone() {
    for (answer, stands) in [("approved", 1), ("sent-back", 0), ("dropped", 0)] {
        let mut standing = waiting(&[reason(HERE, LOADS, "It has no page.")]);
        assert!(stand(&standing).is_empty());
        let answer = answered(&standing, PLAN, answer);
        takes(&mut standing, "v1.ProposalAnswered", answer);
        assert_eq!(stand(&standing).len(), stands);
    }
}
