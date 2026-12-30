//! The acts of a store that nothing can judge, since the drive's ledger does
//! not read or is not known up to them: each is neither a yes nor none. A
//! read shows the plan with each as its member gave it, and says so in one
//! line; and no command writes while the store holds one, for these words
//! (a-gate-check-fails-what-it-cannot-read).

use rollway_rules::Plan;
use serde_json::{json, Value};
use weir_resident::store::DriveId;

use crate::commands::{command_on, PLAN};
use crate::passed;
use crate::store::tables::PassedOver;

/// What a person does about a ledger that does not let an act be judged.
const TO_DO: &str = "To have it read: attach this computer to the drive's account where none names the drive, take the newest Rollway where an entry of the ledger does not read, and try again once the cloud answers where it gave none. Then run the command again";

/// The acts `acts` in words: the first by what it is, what it is on and its
/// key, and how many more there are.
fn named(acts: &[PassedOver]) -> String {
    let Some(first) = acts.first() else {
        return String::new();
    };
    let what = match first.event.split_once('.').map_or("", |(_, name)| name) {
        "ProposalAnswered" | "ProposalPartAnswered" => "the answer to",
        "BoltApproved" => "the approval of",
        "WorkRemoved" => "the drop of",
        "BoltMoved" => "the move of",
        "UnitAdded" => "the adding of",
        _ => "the signed change of",
    };
    let on = passed::on(first, None::<&Plan>);
    let by = passed::key(first).map_or_else(String::new, |key| format!(" by the key {key}"));
    let more = match acts.len() - 1 {
        0 => String::new(),
        1 => ", and 1 act more,".to_owned(),
        more => format!(", and {more} acts more,"),
    };
    format!("{what} {on}{by}{more}")
}

/// Why nothing can judge the acts `acts`: the ledger's own reason, which is
/// one for them all.
fn why(acts: &[PassedOver]) -> &str {
    let first = acts.first().map_or("", |act| act.words.as_str());
    first.trim_end_matches('.')
}

/// Why no command writes while the store holds `acts`, with what to do, and
/// the command that shows the plan of `drive`, where the command named it;
/// none where the store holds none.
pub fn refusal(acts: &[PassedOver], drive: Option<&DriveId>) -> Option<String> {
    let (named, why) = (!acts.is_empty()).then(|| (named(acts), why(acts)))?;
    let plan = command_on(drive, PLAN);
    Some(format!(
        "{named} cannot be judged, so it neither counts nor is passed over, and nothing is written and nothing starts: {why}. {TO_DO}; `{plan}` shows the plan meanwhile"
    ))
}

/// The line that a read says of `acts`; none where the store holds none.
pub fn line(acts: &[PassedOver]) -> Option<String> {
    let (named, why) = (!acts.is_empty()).then(|| (named(acts), why(acts)))?;
    Some(format!(
        "Not judged: {named} cannot be judged, as {why}. The plan is shown as its member gave it, and nothing is written until it can be."
    ))
}

/// `acts` as JSON, with why nothing can judge them.
pub fn json(acts: &[PassedOver]) -> Value {
    let listed = acts.iter().map(|act| {
        json!({
            "number": act.number,
            "event": act.event,
            "proposal": act.proposal,
            "bolt": act.bolt,
            "unit": act.unit,
            "key": passed::key(act),
        })
    });
    json!({"why": why(acts), "acts": listed.collect::<Vec<_>>()})
}

#[cfg(test)]
mod tests {
    use rollway_rules::UnitState;
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::start::Session;
    use crate::commands::support;
    use crate::commands::{as_read, back, plan, propose, Refused};
    use crate::drive::local;
    use crate::events::Event;
    use crate::store::drive_store::WriteError;
    use crate::store::tables::tests::id;

    /// No act gives no words; one is named by what it is on; more are counted;
    /// and each says the ledger's own reason once. The refusal's command names
    /// a named drive.
    #[test]
    fn the_words_of_the_acts() {
        assert_eq!((refusal(&[], None), line(&[])), (None, None));
        let act = |n: u8| PassedOver {
            number: i64::from(n),
            event: "v1.ProposalPartAnswered".to_owned(),
            words: "its head was refused.".to_owned(),
            proposal: Some(id(n)),
            ..PassedOver::default()
        };
        let one = refusal(&[act(1)], None).unwrap();
        let named = format!("the answer to proposal {} cannot be judged", id(1));
        assert!(one.starts_with(&named), "{one}");
        assert!(
            one.contains(": its head was refused. To have it read"),
            "{one}"
        );
        assert!(one.contains("; `rollway plan` shows"), "{one}");
        let d1 = DriveId::new("d1").unwrap();
        let on_d1 = refusal(&[act(1)], Some(&d1)).unwrap();
        assert!(
            on_d1.contains("; `rollway plan --drive d1` shows"),
            "{on_d1}"
        );
        let three = line(&[act(1), act(2), act(3)]).unwrap();
        assert!(three.contains(", and 2 acts more, cannot"), "{three}");
        assert_eq!(three.matches("its head was refused").count(), 1);
        assert_eq!(three.lines().count(), 1);
        assert_eq!(json(&[act(1), act(2)])["acts"][1]["proposal"], json!(id(2)));
    }

    /// A plan approved, built and closed, by each ledger of
    /// [`support::of_built`]. Where the ledger does not read, the tables hold
    /// the plan as they do where it holds the yes's key, with the yes as the
    /// one act that nothing judges; where it holds another key, the yes counts
    /// for nothing and the proposal waits.
    #[test]
    fn the_tables_by_each_ledger() {
        for (n, ledger) in support::of_built().into_iter().enumerate() {
            kit::run(Setup::default(), move |kit| async move {
                let host = support::host(&kit, "");
                support::built(&host).await;
                let store = host.store.clone().by_ledger(ledger);
                let read = store.reading(|reading| {
                    let (acts, over) = (reading.not_judged()?, reading.passed_over()?);
                    Ok((reading.standing()?, acts, over))
                });
                let (standing, acts, over) = read.await.unwrap();
                assert_eq!(standing.proposals[0].waits(), n == 2);
                assert_eq!(acts.len(), usize::from(n == 1), "{acts:?}");
                assert_eq!(store.not_judged(), acts);
                if n == 2 {
                    assert_eq!(over[0].event, "v1.ProposalPartAnswered");
                    assert_eq!(over[0].rule, "act-not-counted");
                    assert!(standing.plan.units.is_empty());
                    return;
                }
                assert_eq!(over, []);
                assert_eq!(standing.plan.units[0].state, UnitState::Merged);
                for act in acts {
                    assert_eq!(act.rule, "act-not-judged");
                    assert_eq!(act.words, support::NOT_READ);
                    assert_eq!(act.proposal, Some(id(0xa1)));
                }
            });
        }
    }

    /// While nothing judges the yes, a read says so in its first line and in
    /// its JSON; no command writes, no key would sign and no pass has a plan
    /// to run, each with the ledger's reason, and a refusal's command names the
    /// store's named drive; and once the ledger reads, the
    /// same store takes the write and the read says nothing of it.
    #[test]
    fn a_store_with_a_yes_that_nothing_judges() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "{}");
            support::built(&host).await;
            let before = support::logged(&kit).await;
            let readable = host.store.clone();
            let [_, unread, _] = support::of_built();
            let drive = local();
            let shows = format!("`{PLAN} --drive {}`", drive.as_str());
            host.store = readable.clone().by_ledger(unread).naming(Some(drive));

            let outcome = plan::plan(&mut host, false).await;
            let shown = as_read(&host.store, outcome).unwrap();
            let first = shown.text();
            assert!(first.starts_with("Not judged: the answer to"), "{first}");
            assert!(first.contains(support::NOT_READ), "{first}");
            assert_eq!(shown.json["not_judged"]["why"], support::NOT_READ);
            assert_eq!(shown.json["not_judged"]["acts"][0]["proposal"], id(0xa1));

            let units = [support::no_bolt(&id(0xc9), "tidy")];
            let made = support::proposal_made(&id(0xa9), &[], &units);
            let made = Event::read("v1.ProposalMade", made).unwrap();
            let refused = host.store.write(&made).await.unwrap_err();
            assert!(
                matches!(&refused, WriteError::Failed(words)
                    if words.contains(support::NOT_READ) && words.contains(&shows)),
                "{refused:?}"
            );
            let heads = host
                .store
                .reading(|reading| reading.head().map(|_| ()))
                .await;
            let plans = host
                .store
                .reading(|reading| reading.plan().map(|_| ()))
                .await;
            for refused in [heads, plans] {
                assert!(refused.unwrap_err().contains(support::NOT_READ));
            }
            let proposed = propose::propose(&mut host, None, None).await;
            let Err(Refused::Words(words)) = &proposed else {
                panic!("{proposed:?}");
            };
            assert!(words.contains(support::NOT_READ), "{words}");
            assert!(words.contains(&shows), "{words}");
            let again = back::retry(
                &mut host,
                &Session::Place(None),
                back::Named::Unit("first"),
                None,
                None,
            )
            .await;
            assert!(
                format!("{again:?}").contains(support::NOT_READ),
                "{again:?}"
            );
            assert_eq!(support::logged(&kit).await, before);

            host.store = readable;
            host.store.write(&made).await.unwrap();
            let outcome = plan::plan(&mut host, false).await;
            let shown = as_read(&host.store, outcome).unwrap();
            assert_eq!(shown.json["not_judged"], Value::Null);
            assert!(!shown.text().contains("Not judged"), "{}", shown.text());
        });
    }
}
