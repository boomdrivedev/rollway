//! An act that the store passed over, drawn in one form for each read: the
//! event's number and name, what it is on, who took it, on which host, and
//! the rule that refused it with its words, as text and as JSON
//! (each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
//!
//! A host is named by the client id of the copy that took the act, and the
//! reading host's own copy as this host. A signed act names the SHA-256
//! fingerprint of the key that its signature carries, as a proposal's
//! sheet names an answer's signer
//! (a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom).

use livestore_schema::Event as _;
use rollway_rules::Plan;
use serde_json::{json, Value};
use weir_terminal::{Heading, Page, Weight, Words};

use crate::events::v1;
use crate::sign;
use crate::store::tables::PassedOver;

/// The events that are acts on a proposal or its parts, each by its
/// generated name; the plan gives every other event. A test holds them to
/// the names that the rules read as those acts
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub const ON_PROPOSALS: [&str; 5] = [
    v1::ProposalMade::NAME,
    v1::ProposalChanged::NAME,
    v1::ProposalAnswered::NAME,
    v1::ProposalPartsSet::NAME,
    v1::ProposalPartAnswered::NAME,
];

/// The events that are acts on the drive's milestones, each by its generated
/// name. A test holds them to the names that the rules read as those acts
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub const ON_MILESTONES: [&str; 3] = [
    v1::MilestonesChanged::NAME,
    v1::MilestoneTargetEnded::NAME,
    v1::MilestoneReached::NAME,
];

/// Whether `act` is an act on a proposal.
pub fn on_a_proposal(act: &PassedOver) -> bool {
    ON_PROPOSALS.contains(&act.event.as_str())
}

/// Whether `act` is an act on the drive's milestones.
pub fn on_milestones(act: &PassedOver) -> bool {
    ON_MILESTONES.contains(&act.event.as_str())
}

/// A section of the acts passed over that a read gives: its page, which is
/// empty where it holds no act, and its JSON's list, always given.
#[derive(Clone, Debug)]
pub struct Section {
    pub page: Page,
    pub json: Value,
}

/// The section of `acts`, in their order, as read by the copy whose client
/// id is `client`, each bolt and unit named by `plan` where it is given and
/// holds it: after a blank line, `passed over` and each act, only where it
/// holds one.
pub fn section<'a>(
    acts: impl IntoIterator<Item = &'a PassedOver>,
    plan: Option<&Plan>,
    client: &str,
) -> Section {
    drawn(acts, plan, client, true)
}

/// [`section`] with no number of the log in its page.
pub fn unnumbered<'a>(
    acts: impl IntoIterator<Item = &'a PassedOver>,
    plan: Option<&Plan>,
    client: &str,
) -> Section {
    drawn(acts, plan, client, false)
}

fn drawn<'a>(
    acts: impl IntoIterator<Item = &'a PassedOver>,
    plan: Option<&Plan>,
    client: &str,
    is_numbered: bool,
) -> Section {
    let mut page = Page::new();
    let mut listed = Vec::new();
    for act in acts {
        if listed.is_empty() {
            page.blank();
            page.push(Heading::new("passed over"));
        }
        let number = if is_numbered {
            format!("{}   ", act.number)
        } else {
            String::new()
        };
        let [what, why] = lines(act, plan, client);
        page.push(Words::new(Weight::Plain, format!("{number}{what}")).inset(2));
        page.push(Words::new(Weight::Plain, why).inset(6));
        listed.push(act_json(act, client));
    }
    Section {
        page,
        json: Value::Array(listed),
    }
}

/// The two lines of `act`, read by the copy whose client id is `client`:
/// its event, what it is on, who took it and its host, then its rule and its
/// words.
pub fn lines(act: &PassedOver, plan: Option<&Plan>, client: &str) -> [String; 2] {
    [
        format!(
            "{}   {}   {}   {}",
            act.event,
            on(act, plan),
            by(act),
            host(act, client)
        ),
        format!("{}: {}", act.rule, act.words),
    ]
}

/// `act` as JSON, read by the copy whose client id is `client`: each bolt
/// and unit by its id, and the key by its fingerprint.
pub fn act_json(act: &PassedOver, client: &str) -> Value {
    json!({
        "number": act.number,
        "event": act.event,
        "proposal": act.proposal,
        "bolt": act.bolt,
        "unit": act.unit,
        "place": act.place,
        "member": act.member,
        "key": key(act),
        "client": act.client,
        "this_host": act.client == client,
        "rule": act.rule,
        "words": act.words,
    })
}

/// What `act` is on: each of its proposal, its bolt and its unit, joined
/// by `, `, each bolt and unit by its name in `plan` where it holds it,
/// else by its id; where it names none, `the milestones` of an act on them,
/// and `nothing named` of any other.
pub(crate) fn on(act: &PassedOver, plan: Option<&Plan>) -> String {
    let bolt_name = |id: &str| {
        plan.and_then(|plan| plan.bolt(id))
            .map_or_else(|| id.to_owned(), |bolt| bolt.name.clone())
    };
    let unit_name = |id: &str| {
        plan.and_then(|plan| plan.unit(id))
            .map_or_else(|| id.to_owned(), |unit| unit.name.clone())
    };
    let named: Vec<String> = [
        act.proposal.as_ref().map(|id| format!("proposal {id}")),
        act.bolt
            .as_deref()
            .map(|id| format!("bolt {}", bolt_name(id))),
        act.unit
            .as_deref()
            .map(|id| format!("unit {}", unit_name(id))),
    ]
    .into_iter()
    .flatten()
    .collect();
    if named.is_empty() && on_milestones(act) {
        "the milestones".to_owned()
    } else if named.is_empty() {
        "nothing named".to_owned()
    } else {
        named.join(", ")
    }
}

/// The fingerprint of the key that `act`'s signature carries, or none
/// where it carries no signature or its signature names no key.
pub(crate) fn key(act: &PassedOver) -> Option<String> {
    act.signature
        .as_deref()
        .and_then(sign::signing_key)
        .map(|key| sign::fingerprint(&key))
}

/// Who took `act`: each of its place, its member and its key, joined by
/// `, `; `by no one named` where it gives none.
fn by(act: &PassedOver) -> String {
    let signed = act.signature.as_ref().map(|_| match key(act) {
        Some(fingerprint) => format!("by key {fingerprint}"),
        None => "by a signature that names no key".to_owned(),
    });
    let named: Vec<String> = [
        act.place.as_ref().map(|place| format!("by place {place}")),
        act.member
            .as_ref()
            .map(|member| format!("by member {member}")),
        signed,
    ]
    .into_iter()
    .flatten()
    .collect();
    if named.is_empty() {
        "by no one named".to_owned()
    } else {
        named.join(", ")
    }
}

/// The host of `act`: this host where the copy whose client id is
/// `client` took it, else the client id of the copy that did.
fn host(act: &PassedOver, client: &str) -> String {
    if act.client == client {
        "on this host".to_owned()
    } else {
        format!("on host {}", act.client)
    }
}

#[cfg(test)]
mod tests {
    use rollway_rules::{Bolt, BoltState, Policy};

    use super::*;
    use crate::commands::support::{flat, plain};
    use crate::sign::soft::{Made, SoftKey};
    use crate::store::tables::tests::{id, OTHER, PLACE, SIGNATURE};

    /// The client id of the reading copy.
    const THIS: &str = "0123456789abcdef0123456789abcdef";

    /// A plan that holds the open bolt `0b…b1`, named
    /// `a-drive-plans-in-rollway`.
    fn plan() -> Plan {
        Plan {
            bolts: vec![Bolt {
                bolt: id(0xb1),
                repository: "boomdrivedev/rollway".into(),
                name: "a-drive-plans-in-rollway".into(),
                goal: "The drive plans in Rollway.".into(),
                state: BoltState::Open,
                policy: Some(Policy::Manual),
                approvals: Vec::new(),
                came_back: false,
                placed_by_member: false,
                started: false,
                entered_event: 0,
            }],
            ..Plan::default()
        }
    }

    /// The two lines of `act`, read by [`THIS`], with a bar between them.
    fn both(act: &PassedOver, plan: Option<&Plan>) -> String {
        lines(act, plan, THIS).join("|")
    }

    /// The second policy of the bolt `0b…b1`, by the member `m2`, taken on
    /// another host.
    fn a_policy() -> PassedOver {
        PassedOver {
            number: 4,
            event: "v1.BoltPolicySet".into(),
            rule: "bolt-manual".into(),
            words: format!(
                "bolt {} (a-drive-plans-in-rollway) is manual, and a manual bolt keeps its policy",
                id(0xb1)
            ),
            client: OTHER.into(),
            bolt: Some(id(0xb1)),
            member: Some("m2".into()),
            ..PassedOver::default()
        }
    }

    /// An act by a member on another host: its bolt by the plan's name, the
    /// member, the other copy's client id, and the rule and its words; and
    /// its JSON with the bolt's id, marked as no act of this host.
    #[test]
    fn an_act_by_a_member_on_another_host() {
        let act = a_policy();
        assert_eq!(
            both(&act, Some(&plan())),
            format!(
                "v1.BoltPolicySet   bolt a-drive-plans-in-rollway   by member m2   on host {OTHER}|bolt-manual: bolt {} (a-drive-plans-in-rollway) is manual, and a manual bolt keeps its policy",
                id(0xb1)
            )
        );
        assert_eq!(
            act_json(&act, THIS),
            json!({
                "number": 4,
                "event": "v1.BoltPolicySet",
                "proposal": null,
                "bolt": id(0xb1),
                "unit": null,
                "place": null,
                "member": "m2",
                "key": null,
                "client": OTHER,
                "this_host": false,
                "rule": "bolt-manual",
                "words": act.words,
            })
        );
    }

    /// An act by a place, taken on this host: the proposal, the place, and
    /// `on this host`.
    #[test]
    fn an_act_by_a_place() {
        let act = PassedOver {
            number: 2,
            event: "v1.ProposalMade".into(),
            rule: "repository-waits".into(),
            words: "it waits".into(),
            client: THIS.into(),
            proposal: Some(id(0xa2)),
            place: Some(PLACE.into()),
            ..PassedOver::default()
        };
        assert_eq!(
            both(&act, None),
            format!(
                "v1.ProposalMade   proposal {}   by place {PLACE}   on this host|repository-waits: it waits",
                id(0xa2)
            )
        );
        let value = act_json(&act, THIS);
        assert_eq!(value["place"], PLACE);
        assert_eq!(value["this_host"], true);
        assert_eq!(value["key"], Value::Null);
    }

    /// An act signed by a key of the signer in software: `by key` and the
    /// SHA-256 fingerprint of that key, in its text and its JSON.
    #[test]
    fn an_act_signed_by_a_key() {
        let member = SoftKey::new(Made::Ed25519Sk, 1);
        let signature = member.sign(sign::NAMESPACE, b"a change");
        let fingerprint = sign::fingerprint(&member.public_key());
        assert!(fingerprint.starts_with("SHA256:"), "{fingerprint}");
        let act = PassedOver {
            number: 6,
            event: "v1.ProposalChanged".into(),
            rule: "change-out-of-order".into(),
            words: "change 1 is not one past its last change, 1".into(),
            client: THIS.into(),
            proposal: Some(id(0xa1)),
            signature: Some(signature),
            ..PassedOver::default()
        };
        assert_eq!(
            both(&act, None),
            format!(
                "v1.ProposalChanged   proposal {}   by key {fingerprint}   on this host|change-out-of-order: change 1 is not one past its last change, 1",
                id(0xa1)
            )
        );
        let value = act_json(&act, THIS);
        assert_eq!(value["key"], json!(fingerprint));
        assert_eq!(value["member"], Value::Null);
        assert_eq!(value["place"], Value::Null);
    }

    /// An act whose signature names no key: `by a signature that names no
    /// key`, and no key in its JSON.
    #[test]
    fn an_act_whose_signature_names_no_key() {
        let act = PassedOver {
            number: 3,
            event: "v1.ProposalAnswered".into(),
            rule: "proposal-not-waiting".into(),
            words: "it is approved".into(),
            client: THIS.into(),
            proposal: Some(id(0xa1)),
            signature: Some(SIGNATURE.into()),
            ..PassedOver::default()
        };
        assert!(
            both(&act, None).contains(&format!(
                "proposal {}   by a signature that names no key   on this host|",
                id(0xa1)
            )),
            "{}",
            both(&act, None)
        );
        assert_eq!(act_json(&act, THIS)["key"], Value::Null);
    }

    /// An act that names no maker, a merge: `by no one named`.
    #[test]
    fn an_act_that_names_no_maker() {
        let act = PassedOver {
            number: 9,
            event: "v1.UnitMerged".into(),
            rule: "unit-not-started".into(),
            words: "it is queued".into(),
            client: OTHER.into(),
            unit: Some(id(0xc1)),
            ..PassedOver::default()
        };
        assert_eq!(
            both(&act, Some(&plan())),
            format!(
                "v1.UnitMerged   unit {}   by no one named   on host {OTHER}|unit-not-started: it is queued",
                id(0xc1)
            )
        );
        let nothing = PassedOver { unit: None, ..act };
        assert!(
            both(&nothing, None).contains("v1.UnitMerged   nothing named   by no one named"),
            "{}",
            both(&nothing, None)
        );
    }

    /// Each act on the milestones, which names no work of the plan: `the
    /// milestones`.
    #[test]
    fn an_act_on_the_milestones() {
        for event in ON_MILESTONES {
            let act = PassedOver {
                event: event.into(),
                ..PassedOver::default()
            };
            assert!(on_milestones(&act), "{event}");
            assert_eq!(on(&act, Some(&plan())), "the milestones", "{event}");
        }
        assert!(!on_milestones(&a_policy()));
    }

    /// An act on a bolt that the plan does not hold: the bolt by its id.
    #[test]
    fn an_act_on_a_bolt_the_plan_does_not_hold() {
        let act = PassedOver {
            bolt: Some(id(0xb9)),
            ..a_policy()
        };
        assert!(
            both(&act, Some(&plan()))
                .contains(&format!("v1.BoltPolicySet   bolt {}   by", id(0xb9))),
            "{}",
            both(&act, Some(&plan()))
        );
    }

    /// A section of two acts gives, after a blank line, `passed over` and
    /// each act in order, and its JSON's list; a section of none gives an
    /// empty page and an empty list.
    #[test]
    fn a_section() {
        let first = a_policy();
        let second = PassedOver {
            number: 7,
            client: THIS.into(),
            ..a_policy()
        };
        let drawn = section([&first, &second], Some(&plan()), THIS);
        let words = |act: &PassedOver| both(act, Some(&plan())).replace('|', " ");
        assert_eq!(
            flat(&plain(&[drawn.page])),
            flat(&format!(
                "passed over 4 {} 7 {}",
                words(&first),
                words(&second)
            ))
        );
        assert_eq!(
            drawn.json,
            json!([act_json(&first, THIS), act_json(&second, THIS)])
        );
        let none = section([], None, THIS);
        assert_eq!((plain(&[none.page]), none.json), (String::new(), json!([])));
        assert!(on_a_proposal(&PassedOver {
            event: "v1.ProposalAnswered".into(),
            ..PassedOver::default()
        }));
        assert!(!on_a_proposal(&first));
    }
}
