//! The composition's property: whatever is due in the brief's forms, with
//! one repository, reason or claim given several times among it, `read`
//! takes the text that `compose` gives, and gives each repository, each of
//! its reasons and claims, and each due intent once, in the order in which
//! what is due first gives it, a claim `held` where any entry of its
//! repository says so (a-rule-over-every-input-is-one-property-test).

use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use serde_json::{json, Value};

/// How many repositories, claims and intents the entries choose from, few,
/// so that an entry often repeats another's.
const REPOSITORIES: usize = 3;
const CLAIMS: usize = 4;
const INTENTS: usize = 3;

/// One entry of the due repositories: which repository, its reasons, and
/// which claims, each with its `held`.
type Entry = (usize, Vec<Value>, Vec<(usize, bool)>);

/// What is due: what each repository's owner is and what each claim says,
/// the same at each of its places, the entries that choose among them, the
/// due intents, the kinds and the amendments that were refused.
#[derive(Clone, Debug)]
struct Due {
    owners: Vec<Option<String>>,
    claims: Vec<Value>,
    entries: Vec<Entry>,
    intents: Vec<Value>,
    kinds: Vec<String>,
    refused: Vec<String>,
}

fn state() -> impl Strategy<Value = &'static str> {
    select(vec!["proposed", "in-progress", "done", "canceled"])
}

fn member() -> impl Strategy<Value = Option<String>> {
    option::of(".{1,10}")
}

fn reason() -> impl Strategy<Value = Value> {
    let why = select(vec![
        "not-holding",
        "asked",
        "signal",
        "proposal-back",
        "unit-back",
    ]);
    (why, option::of("[ab]{1,2}|.{1,10}")).prop_map(|(why, link)| json!({"why": why, "link": link}))
}

/// Each claim's version, statement and intents, with its name from its
/// place in the list.
fn claims() -> impl Strategy<Value = Vec<Value>> {
    let intents = vec((0..INTENTS, "[0-9a-f]{12}", state(), member()), 0..3);
    vec(("[0-9a-f]{12}", ".{0,20}", intents), CLAIMS).prop_map(|claims| {
        claims
            .into_iter()
            .enumerate()
            .map(|(at, (version, statement, intents))| {
                let intents: Vec<Value> = intents
                    .into_iter()
                    .map(|(intent, version, state, owner)| {
                        json!({
                            "intent": format!("intent-{intent}@{version}"),
                            "state": state,
                            "owner": owner,
                        })
                    })
                    .collect();
                json!({
                    "claim": format!("claim-{at}@{version}"),
                    "statement": statement,
                    "intents": intents,
                })
            })
            .collect()
    })
}

fn due() -> impl Strategy<Value = Due> {
    let entry = (
        0..REPOSITORIES,
        vec(reason(), 0..3),
        vec((0..CLAIMS, any::<bool>()), 0..4),
    );
    let due_intent = ("[0-9a-f]{12}", state(), "[^@]{1,10}", "[^\r\n]{1,80}");
    let intents = vec(due_intent, 0..=INTENTS);
    (
        vec(member(), REPOSITORIES),
        claims(),
        vec(entry, 0..6),
        intents,
        vec("[^@]{1,10}", 1..3),
        vec("[0-9a-f]{32}", 0..3),
    )
        .prop_filter("something is due", |(_, _, entries, intents, _, _)| {
            !entries.is_empty() || !intents.is_empty()
        })
        .prop_map(|(owners, claims, entries, intents, kinds, refused)| Due {
            owners,
            claims,
            entries,
            intents: intents
                .into_iter()
                .enumerate()
                .map(|(at, (version, state, kind, subject))| {
                    json!({
                        "intent": format!("intent-{at}@{version}"),
                        "state": state,
                        "kind": kind,
                        "subject": subject,
                    })
                })
                .collect(),
            kinds,
            refused,
        })
}

/// Each of `given` once, in the order in which it first comes.
fn once<T: PartialEq>(given: impl IntoIterator<Item = T>) -> Vec<T> {
    let mut once = Vec::new();
    for one in given {
        if !once.contains(&one) {
            once.push(one);
        }
    }
    once
}

impl Due {
    /// The claim numbered `claim`, `held` as given.
    fn claim(&self, claim: usize, held: bool) -> Value {
        let mut value = self.claims[claim].clone();
        value["held"] = json!(held);
        value
    }

    /// The due repository numbered `repository`.
    fn repository(&self, repository: usize, reasons: &[Value], claims: &[Value]) -> Value {
        json!({
            "repository": format!("owner/repository-{repository}"),
            "owner": self.owners[repository],
            "reasons": reasons,
            "claims": claims,
        })
    }

    /// The text that `compose` takes.
    fn text(&self) -> String {
        let repositories: Vec<Value> = self
            .entries
            .iter()
            .map(|(repository, reasons, claims)| {
                let claims: Vec<Value> = claims
                    .iter()
                    .map(|&(claim, held)| self.claim(claim, held))
                    .collect();
                self.repository(*repository, reasons, &claims)
            })
            .collect();
        json!({
            "drive": "local",
            "kinds": self.kinds,
            "repositories": repositories,
            "intents": self.intents,
            "refused_amendments": self.refused,
        })
        .to_string()
    }

    /// The brief that it is due to give.
    fn brief(&self) -> Value {
        let repositories: Vec<Value> = once(self.entries.iter().map(|(named, _, _)| *named))
            .into_iter()
            .map(|repository| {
                let entries = || self.entries.iter().filter(|(of, _, _)| *of == repository);
                let reasons = once(entries().flat_map(|(_, reasons, _)| reasons.clone()));
                let given: Vec<(usize, bool)> = entries()
                    .flat_map(|(_, _, claims)| claims.clone())
                    .collect();
                let claims: Vec<Value> = once(given.iter().map(|(claim, _)| *claim))
                    .into_iter()
                    .map(|claim| self.claim(claim, given.contains(&(claim, true))))
                    .collect();
                self.repository(repository, &reasons, &claims)
            })
            .collect();
        let mut brief = json!({
            "drive": "local",
            "place": null,
            "kinds": self.kinds,
            "repositories": repositories,
            "intents": self.intents,
        });
        // A brief with no refused amendment does not name the field.
        if !self.refused.is_empty() {
            brief["refused_amendments"] = json!(self.refused);
        }
        brief
    }
}

proptest! {
    #[test]
    fn what_composes_reads_with_each_thing_due_once(due in due()) {
        let text = rollway_brief::compose(&due.text()).map_err(TestCaseError::fail)?;
        let brief = rollway_brief::read(&text).map_err(TestCaseError::fail)?;
        prop_assert_eq!(serde_json::to_value(&brief).unwrap(), due.brief());
    }
}
