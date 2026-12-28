//! The place of a planning run whose proposal is answered. The question to
//! the person is the proposal's, which Rollway holds, so the place asks
//! nobody once the proposal has its answer: Rollway declares it done in
//! flume. The answer does so, and each pass of `rollway run` does it for a
//! place that an answer left open.

use std::time::Duration;

use livestore_schema::Event as _;
use rollway_rules::records::Places;
use rollway_rules::{PartState, Standing};
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::Run;

use super::ask::KIND;
use super::follow::{Change, What};
use super::Host;
use crate::events::{v1, v5};
use crate::flume;
use crate::store::drive_store::Reading;

/// The events by which a planning run joins its work to a proposal.
const CHANGES: [&str; 2] = [v5::ProposalChanged::NAME, v1::ProposalChanged::NAME];

/// The proposal that the planning run in `place` made, else the one that it
/// changed, or none.
pub(super) fn proposal_of(reading: &Reading<'_>, place: &str) -> Result<Option<String>, String> {
    let mut made = reading.proposals()?.into_iter();
    if let Some(made) = made.find(|made| made.place.as_deref() == Some(place)) {
        return Ok(Some(made.proposal));
    }
    for name in CHANGES {
        if let Some(args) = reading.event(name, "place", place)? {
            return Ok(args["proposal"].as_str().map(str::to_owned));
        }
    }
    Ok(None)
}

/// Whether a place made or changed the proposal `proposal`: one made by hand
/// has none.
pub(super) fn has_place(reading: &Reading<'_>, proposal: &str) -> Result<bool, String> {
    let made = reading.proposals()?;
    let mut made = made.iter().filter(|made| made.proposal == proposal);
    if made.any(|made| made.place.is_some()) {
        return Ok(true);
    }
    for name in CHANGES {
        let changes = reading.events(name, "proposal", proposal)?;
        if changes.iter().any(|args| args["place"].is_string()) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the proposal `proposal` is answered whole: it is approved, sent
/// back or dropped, or each of its parts is.
pub(super) fn is_answered(standing: &Standing, proposal: &str) -> bool {
    standing.proposal(proposal).is_some_and(|proposal| {
        let parts = standing.part_standings(&proposal.proposal, proposal.last_change());
        !proposal.waits()
            || parts.is_some_and(|parts| parts.iter().all(|part| part.state != PartState::Waiting))
    })
}

/// Ends each live place of `places` whose planning run's proposal is
/// answered whole, and gives each that it did not end, by its id, with why.
pub(super) async fn end(host: &Host, places: &Places) -> Result<Vec<(String, Change)>, String> {
    let mut left = Vec::new();
    for ends in answered(host, places).await? {
        if let Err(why) = ends.end(&*host.run, &Halt::default(), TRY_FOR) {
            left.push(ends.left(&why));
        }
    }
    Ok(left)
}

/// A live place whose planning run's proposal is answered whole.
#[derive(Clone, Debug)]
pub(super) struct Answered {
    /// Its id in flume's store.
    pub(super) id: String,
    /// Its name, `<kind>--<name>`.
    name: String,
    repository: String,
}

/// Each live place of `places` whose planning run's proposal is answered
/// whole.
pub(super) async fn answered(host: &Host, places: &Places) -> Result<Vec<Answered>, String> {
    let live: Vec<_> = places.live_of(KIND).collect();
    if live.is_empty() {
        return Ok(Vec::new());
    }
    host.store
        .reading(|reading| {
            let standing = reading.standing()?;
            let mut answered = Vec::new();
            for (place, launch) in live {
                let proposal = proposal_of(reading, place)?;
                if proposal.is_some_and(|proposal| is_answered(&standing, &proposal)) {
                    answered.push(Answered {
                        id: place.to_owned(),
                        name: flume::place_name(&launch.kind, &launch.name),
                        repository: launch.repository.clone().unwrap_or_default(),
                    });
                }
            }
            Ok(answered)
        })
        .await
}

impl Answered {
    /// Ends the place, where flume says within `limit` which it is and until
    /// the caller's `halt`. One that is not on the host has nothing left to
    /// end here.
    pub(super) fn end(&self, run: &dyn Run, halt: &Halt, limit: Duration) -> Result<(), String> {
        let listed = flume::list(run)?;
        for listed in listed.iter().filter(|listed| listed.name == self.name) {
            let (folder, place) = (&listed.repository, &listed.place);
            let status = flume::status_within(run, halt, limit, folder, place)?;
            if status.is_some_and(|status| status.store_id.as_ref() == Some(&self.id)) {
                return flume::done(run, folder, place);
            }
        }
        Ok(())
    }

    /// The place, by its id, as one that did not end because of `why`.
    pub(super) fn left(&self, why: &str) -> (String, Change) {
        let words = format!("its proposal is answered, and flume did not end its place: {why}");
        let change = Change::of(&self.repository, &self.name, What::NotEnded).with_words(words);
        (self.id.clone(), change)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use weir_resident::kit::{self, Answer as Said, Kit, Scripted, Setup};

    use crate::commands::answer::{answer, Answering};
    use crate::commands::run::run;
    use crate::commands::support::{self, id, made_bolt, unit, PLACE, ROLLWAY};
    use crate::commands::Host;
    use crate::sign::soft::{Made, SoftKeys};

    const FOLDER: &str = "/clones/rollway";
    const AT: &str = "/places/1/plan--ask-1";
    const DONE: [&str; 5] = ["done", AT, "--json", "--repository", FOLDER];

    /// A flume that holds the planning run's place `PLACE`, live, beside a
    /// live place of the same name whose id is another.
    fn flume() -> Scripted {
        let flume = Scripted::default();
        let says = |arguments: &[&str], answer: serde_json::Value| {
            flume.script("flume", arguments, Said::code(0).stdout(answer.to_string()));
        };
        says(
            &["launches", "--json", "--drive", "local", "--after", "0"],
            json!({"launches": {"last": 1, "launches": [{"number": 1, "place": PLACE, "launch": {
                "name": "ask-1", "kind": "rollway/plan@3", "repository": ROLLWAY,
                "base": "main", "launched_at": support::AT,
            }}]}}),
        );
        let other = "/places/2/plan--ask-1";
        let listed =
            |place: &str| json!({"place": place, "repository": FOLDER, "name": "plan--ask-1"});
        says(
            &["list", "--json"],
            json!({"list": {"places": [listed(other), listed(AT)]}}),
        );
        for (place, id) in [(other, id(0xf9)), (AT, PLACE.to_owned())] {
            says(
                &["status", place, "--json", "--repository", FOLDER],
                json!({"status": {"places": [{"store_id": id}]}}),
            );
        }
        says(&DONE, json!({"acted": {"act": "done"}}));
        flume
    }

    /// The places that `flume` was asked to end.
    fn ended(flume: &Scripted) -> Vec<Vec<String>> {
        let calls = flume.calls().into_iter().map(|call| call.arguments);
        calls.filter(|call| call[0] == "done").collect()
    }

    /// A host with the waiting proposal `0xa1`, which `PLACE` made, and the
    /// answer to it.
    async fn answered(kit: &Kit, flume: &Scripted, answering: Answering) -> (Host, String) {
        let mut host = support::host(kit, "");
        let keys = SoftKeys::default();
        let path = kit.state().join("id_ed25519_sk");
        keys.make(&path, Made::Ed25519Sk);
        host.keys = Box::new(keys);
        host.run = Box::new(flume.clone());
        let bolt = id(0xb1);
        let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
        support::made(&host, &id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
        let said = answer(&mut host, answering, None, None, None, Some(&path), false).await;
        (host, said.unwrap().returned().text())
    }

    /// Each answer to the whole proposal ends its run's place, and no other.
    #[test]
    fn an_answer_ends_the_runs_place() {
        for answering in [Answering::Approve, Answering::SendBack, Answering::Drop] {
            kit::run(Setup::default(), move |kit| async move {
                let flume = flume();
                let (_, text) = answered(&kit, &flume, answering).await;
                assert_eq!(ended(&flume), [DONE], "{answering:?}");
                assert!(!text.contains("flume"), "{text}");
            });
        }
    }

    /// With flume away the answer is taken all the same and says so, and the
    /// next pass ends the place.
    #[test]
    fn the_next_pass_ends_what_the_answer_did_not() {
        kit::run(Setup::default(), |kit| async move {
            let away = Scripted::default();
            let (mut host, text) = answered(&kit, &away, Answering::Drop).await;
            assert!(text.contains("the next `rollway run` asks again"), "{text}");
            let flume = flume();
            host.run = Box::new(flume.clone());
            run(&mut host, None).await.unwrap();
            assert_eq!(ended(&flume), [DONE]);
        });
    }
}
