//! Each command's answer with a resident that holds the drive's store and without one.

use std::time::Duration;

use serde_json::{json, Value};
use weir_resident::kit::{self, Kit, Setup};

use super::answer::{answer, Answering};
use super::back::{drop as drops, retry, Named};
use super::follow::world::World;
use super::plan::plan;
use super::proposals::proposals;
use super::run::run;
use super::show::show;
use super::start::Session;
use super::status::status;
use super::support::{self, approved, events, id, made, made_bolt, no_bolt, unit};
use super::watch::Written;
use super::{Answer, Refused};
use crate::drive::local;
use crate::resident::asks::tests::{stores, Served};
use crate::sign::soft::{Made, SoftKeys};

/// What a command answered: its name, its text and its JSON, or its refusal.
type Said = (&'static str, String, Value);

fn said(command: &'static str, answered: Result<Answer, Refused>) -> Said {
    match answered {
        Ok(answer) => (command, answer.text(), answer.json),
        Err(refused) => (command, format!("{refused:?}"), Value::Null),
    }
}

/// The answers of the commands to one plan, each to what those before it left, and
/// then the store's log. `is_served` has a resident hold the store meanwhile.
async fn answers(kit: Kit, is_served: bool) -> Vec<Said> {
    // The hash of the log's head, which an act names, holds the client's id.
    support::client_is(kit.data(), "a-client");
    let mut host = support::host(&kit, "");
    let world = World::default();
    host.run = Box::new(world.clone());
    let keys = SoftKeys::default();
    let key = kit.state().join("id_ed25519_sk");
    keys.make(&key, Made::Ed25519Sk);
    host.keys = Box::new(keys);
    let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
    let units = [
        unit(&first, Some(&bolt), "first", &[]),
        unit(&second, Some(&bolt), "second", &[&first]),
        no_bolt(&id(0xc3), "third"),
    ];
    approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
    made(&host, &id(0xa2), &[], &[no_bolt(&id(0xc4), "fourth")]).await;

    let served = Served::of(&kit).await;
    let lead = served.leads(&kit, &local(), stores(&kit)).await;
    if !is_served {
        lead.ends().await;
    }
    assert_eq!(lead.store().await.is_some(), is_served);
    // A command that opens the store by itself is refused at once where the resident
    // holds it.
    let store = host.store.clone().through(&served.socket);
    host.store = store.waiting(Duration::ZERO, Duration::from_secs(5));

    let host = &mut host;
    let (key, member) = (Some(key.as_path()), Session::Person);
    let mut all = vec![
        said("plan", plan(host, false).await),
        said("show", show(host, None, true).await),
        said("status", status(host).await),
        said("proposals", proposals(host, true).await),
        said("run", run(host, None).await),
    ];
    let of = |written: Result<Written, Refused>, host: &_| written.map(|each| each.returned(host));
    let refused = retry(host, &member, Named::Unit("second"), None, None).await;
    assert!(
        matches!(refused, Err(Refused::Rules(_))),
        "{:?}",
        refused.err()
    );
    all.push(said("a refused retry", of(refused, host)));
    let dropped = drops(host, Named::Unit("second"), None, key).await;
    all.push(said("drop", of(dropped, host)));
    let yes = answer(host, Answering::Approve, None, None, None, key, false).await;
    all.push(said("approve", of(yes, host)));
    all.push(said("run again", run(host, None).await));
    // The computer's clock gives the moment of a run.
    support::last_ran(host, support::NOW);
    all.push(said("plan of all", plan(host, true).await));
    assert_eq!(lead.store().await.is_some(), is_served);
    lead.ends().await;
    all.push(("the log", String::new(), json!(events(&kit).await)));
    all
}

/// Each place below `at` where the two values differ, with both.
fn differ(alone: &Value, through: &Value, at: String) -> Vec<String> {
    match (alone, through) {
        (Value::Object(one), Value::Object(two)) if one.keys().eq(two.keys()) => {
            let each = one.iter().zip(two.values());
            each.flat_map(|((key, one), two)| differ(one, two, format!("{at}.{key}")))
                .collect()
        }
        (Value::Array(one), Value::Array(two)) if one.len() == two.len() => {
            let each = one.iter().zip(two).enumerate();
            each.flat_map(|(n, (one, two))| differ(one, two, format!("{at}[{n}]")))
                .collect()
        }
        (one, two) if one == two => Vec::new(),
        (one, two) => vec![format!("{at}: {one} and {two}")],
    }
}

/// Each command gives the same text and the same JSON with a resident that holds the
/// store from the first to the last of them, beside which none opens it, and without
/// one.
#[test]
fn each_command_says_same_both_ways() {
    let [alone, through] = [false, true]
        .map(|is_served| kit::run(Setup::default(), move |kit| answers(kit, is_served)));
    for (alone, through) in alone.iter().zip(&through) {
        assert_eq!(alone.1, through.1, "{}", alone.0);
        let differ = differ(&alone.2, &through.2, alone.0.to_owned());
        assert!(differ.is_empty(), "{differ:#?}");
    }
    assert_eq!(alone.len(), through.len());
    // The refused retry alone is refused.
    let refused = alone.iter().filter(|(.., json)| json.is_null());
    let refused: Vec<_> = refused.map(|(command, ..)| *command).collect();
    assert_eq!(refused, ["a refused retry"], "{alone:#?}");
}
