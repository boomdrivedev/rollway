//! Work that came back, and the two answers that it waits for: `rollway
//! retry` tries a unit or a bolt again with what is known, and `rollway drop --unit`
//! or `--bolt` takes work out of the plan
//! (a-unit-that-came-back-is-tried-again-or-dropped).
//!
//! A retry changes nothing that a member approved, so it has no signature: a
//! member asks for it, or for a unit an agent with its place. A drop is a member's act
//! alone, signed on the host by their own key. It takes each queued
//! unit that waits for the dropped one with it, and names each before the
//! key signs. A dropped bolt whose merge is asked for has the ask taken back
//! first, and stays in the plan where the merge came before that
//! ([`super::bolts::take_ask_back`]). Where the plan changed meanwhile, the
//! refusal says what became of the ask. On a drive with no cloud each then starts the drive's run in
//! the background, as an approval does ([`super::watch`]).

use std::collections::BTreeMap;
use std::path::Path;

use livestore_schema::Event as _;
use rollway_rules::act::{Work, WorkType};
use rollway_rules::records::{base, Fact, Launched};
use rollway_rules::signed::made;
use rollway_rules::{judge, launch_id, Act, Bolt, BoltState, Refusal, Standing, Unit, UnitState};
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_terminal::{Page, Weight, Words};

use super::bolts::TakenBack;
use super::follow::{Change, What};
use super::run::{place_command, target_of, works_on, Clones};
use super::start::Session;
use super::watch::Written;
use super::{
    bolt_named, bolts, moment, next_command, signing, time_of_day, waits_for_cloud, Answer, Host,
    Refused, FOLLOW, STATUS,
};
use crate::draft::is_id;
use crate::events::{v1, Event};
use crate::flume;
use crate::ledger;
use crate::pages;
use crate::sign::{self, PublicKey};
use crate::store::drive_store::{Reached, Runs};

/// Each unit of `standing` that came back, by its id, with the record that
/// says how its launch ended and the commands that answer it.
pub(super) fn units(host: &Host, standing: &Standing) -> Vec<(String, Change)> {
    let units = standing.plan.units.iter();
    let back = units.filter_map(|unit| Some((unit, standing.came_back(&unit.id)?)));
    back.map(|(unit, last)| {
        let named = named_as(standing, unit);
        let bolt = unit.bolt.as_ref().and_then(|bolt| standing.plan.bolt(bolt));
        // A bolt that landed has no branch for another try.
        let takes_work = bolt.is_none_or(Bolt::is_open);
        let again = takes_work.then(|| format!("rollway retry {named}"));
        let change = Change {
            command: again.map(|again| next_command(host, &again)),
            drop_command: Some(next_command(host, &format!("rollway drop --unit {named}"))),
            ..Change::of(&unit.repository, &unit.name, What::CameBack).with_words(last.said())
        };
        (unit.id.clone(), change)
    })
    .collect()
}

/// The record of each bolt of `standing` that came back, as [`units`] gives a
/// unit's. The store holds the end of a bolt's launch only where the drive's
/// broker launches it; else flume says it ([`bolts::waiting`]).
pub(super) fn bolts(host: &Host, standing: &Standing) -> Vec<Change> {
    let bolts = standing.plan.bolts.iter();
    let back = bolts.filter_map(|bolt| Some((bolt, standing.bolt_came_back(&bolt.bolt)?)));
    back.map(|(bolt, last)| {
        let named = format!("--bolt {} --repository {}", bolt.name, bolt.repository);
        Change {
            command: Some(next_command(host, &format!("rollway retry {named}"))),
            drop_command: Some(next_command(host, &format!("rollway drop {named}"))),
            ..bolts::change_of(bolt, What::CameBack).with_words(last.said())
        }
    })
    .collect()
}

/// `unit` as a command names it: its name, with its repository where a unit
/// in work of another has the same.
fn named_as(standing: &Standing, unit: &Unit) -> String {
    let mut others = standing.plan.units.iter();
    let is_shared = others
        .any(|each| each.in_work() && each.name == unit.name && each.repository != unit.repository);
    if is_shared {
        format!("{} --repository {}", unit.name, unit.repository)
    } else {
        unit.name.clone()
    }
}

/// The unit of `standing` that `given` names: the one whose id it is, else
/// the one in work whose name it is, of `repository` where one is given.
fn unit_named<'a>(
    standing: &'a Standing,
    given: &str,
    repository: Option<&str>,
) -> Result<&'a Unit, Refused> {
    let units = standing.plan.units.iter();
    let named: Vec<&Unit> = units
        .filter(|unit| repository.is_none_or(|repository| unit.repository == repository))
        .filter(|unit| unit.id == given || unit.in_work() && unit.name == given)
        .collect();
    let next = vec![STATUS.to_owned()];
    match named[..] {
        [one] => Ok(one),
        [] => Err(Refused::NotFound {
            words: format!("{given:?} names no unit of the plan that is still in work"),
            next,
        }),
        _ => {
            let repositories = named.iter().map(|unit| unit.repository.as_str());
            let repositories: Vec<&str> = repositories.collect();
            Err(Refused::Ambiguous {
                words: format!(
                    "{given:?} names a unit of each of {}: give --repository",
                    repositories.join(" and ")
                ),
                next,
            })
        }
    }
}

/// Asks for the unit or the bolt that `given` names, of `repository` where one
/// is given, to be tried again, with `words` for its next try, as the person
/// or as the place of `session`. The rules refuse a place that asks for a
/// bolt, whose question is a member's alone.
pub async fn retry(
    host: &mut Host,
    session: &Session,
    given: Named<'_>,
    repository: Option<&str>,
    words: Option<&str>,
) -> Result<Written, Refused> {
    let read = host
        .store
        .reading(|reading| reading.judged().and_then(|()| reading.standing()));
    let read = read.await;
    let standing = read.map_err(Refused::Words)?;
    let (work, name, last) = match given {
        Named::Unit(given) => {
            let unit = unit_named(&standing, given, repository)?;
            let work = Work {
                id: unit.id.clone(),
                kind: WorkType::Unit,
            };
            (work, unit.name.clone(), standing.tries(&unit.id).last())
        }
        Named::Bolt(given) => {
            let bolt = bolt_named(&standing, given, repository)?;
            let last = standing.bolt_tries(&bolt.bolt).last();
            let work = Work {
                id: bolt.bolt,
                kind: WorkType::Bolt,
            };
            (work, format!("bolt {}", bolt.name), last)
        }
    };
    let words = words.map(str::trim).filter(|words| !words.is_empty());
    let next = launch_id(host.store.drive().as_str(), work.kind, &work.id, 1);
    let mut args = json!({
        "work": work,
        "launch": last.map_or(next, |last| last.launch.clone()),
        "words": words,
        "member": null,
        "place": null,
        "request_number": null,
        "at": moment((host.clock)()),
    });
    judged(&standing, v1::WorkRetryRequested::NAME, &args)?;
    match session {
        Session::Place(Some(place)) if is_id(place) => args["place"] = json!(place),
        Session::Place(place) => {
            let place = place.as_deref().unwrap_or("none");
            return Err(Refused::InvalidInput(format!(
                "an agent asks with its place, by its id of 32 lowercase hexadecimal digits, and this gives {place}: give --place"
            )));
        }
        Session::Person => args["member"] = json!(person(host).await?),
    }
    // Who asks decides too: a place tries no bolt again.
    judged(&standing, v1::WorkRetryRequested::NAME, &args)?;
    let event = Event::write(v1::WorkRetryRequested::NAME, args.clone())
        .map_err(|refused| Refused::Words(format!("the retry is refused: {refused}")))?;
    host.store.write(&event).await?;
    let answer = Answer::new(pages::plain(&format!("{name} is tried again.")), args);
    Ok(goes_on(host, answer).await)
}

/// The work of the plan that a retry or a drop is of, as its command names it.
#[derive(Clone, Copy, Debug)]
pub enum Named<'a> {
    Unit(&'a str),
    Bolt(&'a str),
}

/// Drops the work that `given` names, of `repository` where one is given,
/// with each unit that goes with it, signed by the key `key`, else by the
/// key that timber names.
pub async fn drop(
    host: &mut Host,
    given: Named<'_>,
    repository: Option<&str>,
    key: Option<&Path>,
) -> Result<Written, Refused> {
    let read = host
        .store
        .reading_to_sign(|reading| Ok((reading.head()?, reading.entered()?, reading.runs()?)));
    let (head, entered, runs) = read.await.map_err(Refused::Words)?;
    let (standing, acts) = (&head.standing, &head.acts);
    let (work, named, launch, bolt) = match given {
        Named::Unit(given) => {
            let unit = unit_named(standing, given, repository)?;
            let last = standing.tries(&unit.id).last();
            let bolt = unit.bolt.as_ref().and_then(|bolt| standing.plan.bolt(bolt));
            (
                Work {
                    id: unit.id.clone(),
                    kind: WorkType::Unit,
                },
                format!("unit {} of {}", unit.name, unit.repository),
                last.map(|last| last.launch.clone()),
                bolt.cloned(),
            )
        }
        Named::Bolt(given) => {
            let bolt = bolt_named(standing, given, repository)?;
            let units = standing.plan.units.iter();
            let units = units.filter(|unit| unit.bolt.as_ref() == Some(&bolt.bolt));
            let since = units.filter_map(|unit| entered.get(&unit.id)).min();
            (
                Work {
                    id: bolt.bolt.clone(),
                    kind: WorkType::Bolt,
                },
                format!("bolt {} of {}", bolt.name, bolt.repository),
                launch_of(host, standing, &bolt, since.map_or("", String::as_str))?,
                Some(bolt),
            )
        }
    };
    let own = |at: &str| json!({"work": work, "launch": launch, "at": at});
    let signed_at = moment((host.clock)());
    // The rules judge it before any key is asked.
    let act = made(standing, "WorkRemoved", own(&signed_at), &acts.maker(None));
    let after = judged(
        standing,
        v1::WorkRemoved::NAME,
        &act.map_err(Refused::Words)?,
    )?;

    let signer = signing::signer(host, key, "the drop").await?;
    let maker = acts.maker(Some(signer.public_key()));
    let args = made(standing, "WorkRemoved", own(&signed_at), &maker).map_err(Refused::Words)?;
    let mut goes = standing.dependents(&work);
    let dependents = goes.iter().filter_map(|id| standing.plan.unit(id));
    let dependents: Vec<&str> = dependents.map(|unit| unit.name.as_str()).collect();
    let with = match (&dependents[..], work.kind) {
        ([], _) => "nothing else goes with it".to_owned(),
        (names, WorkType::Unit) => {
            format!("these wait for it and go with it: {}", names.join(", "))
        }
        (names, WorkType::Bolt) => format!("these units of it go with it: {}", names.join(", ")),
    };
    let ends = |bolt: &Bolt| {
        let held = after.plan.bolt(&bolt.bolt);
        work.kind == WorkType::Unit && held.is_some_and(|held| held.state == BoltState::Dropped)
    };
    let last = bolt.as_ref().filter(|bolt| ends(bolt));
    let last = last.map_or_else(String::new, |bolt| {
        format!(
            " Nothing of bolt {} is left, so it is dropped too.",
            bolt.name
        )
    });
    let words = format!("This drops {named}; {with}.{last} Your key signs it now.");
    let touch = signing::asks_touch(signer.public_key());
    let told: Vec<Page> = [pages::plain(&words)].into_iter().chain(touch).collect();
    let removal = (v1::WorkRemoved::NAME, args);
    let event = signing::signed(
        host,
        signer.as_ref(),
        &head,
        &[],
        removal,
        &told,
        "the drop",
    )?;
    let whole = bolt.as_ref().filter(|_| work.kind == WorkType::Bolt);
    let (reached, taken) = match whole {
        Some(bolt) => bolt_removed(host, bolt, &event, signer.public_key()).await?,
        None => (host.store.write(&event).await?, None),
    };

    let mut args = event.args();
    args["key"] = json!(sign::fingerprint(signer.public_key()));
    signing::put_touch(&mut args, signer.public_key());
    let time = time_of_day((host.clock)(), host.offset);
    if reached == Reached::Waits {
        let act = format!("The drop of {named}, of {time},");
        let next = next_command(host, STATUS);
        return Ok(Written::alone(waits_for_cloud(&act, next, args)));
    }
    let mut page = pages::plain(&format!(
        "Dropped, signed at {time}: {named}; {with}.{last}"
    ));
    if let Some(taken) = taken {
        let merge = format!("Of its merge: {}.", taken.words());
        page.push(Words::new(Weight::Plain, merge));
        args["merge"] = taken.json();
    }
    if work.kind == WorkType::Unit {
        goes.push(work.id.clone());
    }
    already_asked(host, standing, &runs, &goes).put(&mut page, &mut args);
    let is_over = |bolt: &&Bolt| {
        let held = after.plan.bolt(&bolt.bolt);
        held.is_some_and(|held| held.state == BoltState::Dropped)
    };
    if let Some(bolt) = bolt.as_ref().filter(is_over) {
        // Its place is flume's, and holds what no plan asks for any more.
        if let Some(command) = bolts::dropped(host, bolt) {
            page.push(pages::command(
                "Its place still stands; give it up: ",
                &command,
            ));
            args["give_up"] = json!(command);
        }
    }
    Ok(goes_on(host, Answer::new(page, args)).await)
}

/// What flume was asked for already of the units that a drop took out of the
/// plan: each launch that no run of the plan holds yet, in words and as JSON;
/// or why flume does not say.
#[derive(Default)]
struct AlreadyAsked {
    /// What it says of each, the command that gives up its place, where that
    /// stands, and its JSON.
    units: Vec<(String, Option<String>, Value)>,
    unknown: Option<String>,
}

/// [`AlreadyAsked`] of the units `goes`, which `standing` and `runs` hold as
/// they stood before the drop. A drive with the cloud has none, since its
/// broker launches the units.
fn already_asked(host: &Host, standing: &Standing, runs: &Runs, goes: &[String]) -> AlreadyAsked {
    let mut found = AlreadyAsked::default();
    let queued = |id: &String| {
        let unit = standing.plan.unit(id);
        unit.is_some_and(|unit| unit.state == UnitState::Queued)
    };
    if host.store.syncing().is_some() || !goes.iter().any(queued) {
        return found;
    }
    let (run, clones) = (&*host.run, &mut Clones::default());
    let records = match flume::launches(run, host.store.drive().as_str(), 0) {
        Ok(read) => read.records,
        Err(why) => {
            found.unknown = Some(why);
            return found;
        }
    };
    for record in &records {
        let Fact::Launch(launch) = &record.fact else {
            continue;
        };
        let unit = launched_unit(standing, &runs.entered, launch);
        let Some(unit) = unit.filter(|unit| goes.contains(&unit.id)) else {
            continue;
        };
        let ended = records.iter().find_map(|each| match &each.fact {
            Fact::End(end) if each.place == record.place => Some(end.outcome.as_str()),
            _ => None,
        });
        let (words, give_up) = match ended {
            None => {
                let words = works_on(standing, unit);
                (words, Some(place_command(run, clones, unit, "drop")))
            }
            Some("landed") => {
                let words = format!("its work has merged into {}", target_of(standing, unit));
                (words, None)
            }
            // Its place ended with nothing merged, so nothing is left of it.
            Some(_) => continue,
        };
        let words = format!("Flume was asked for {} before the drop: {words}", unit.name);
        let json = json!({
            "unit": unit.id, "repository": unit.repository, "name": unit.name,
            "words": words, "give_up": give_up,
        });
        found.units.push((words, give_up, json));
    }
    found
}

/// The queued unit whose launch `launch` is, by its repository, its name, its
/// kind at any version and its branch, where it is not from before the unit
/// entered the plan as `entered` says.
fn launched_unit<'a>(
    standing: &'a Standing,
    entered: &BTreeMap<String, String>,
    launch: &Launched,
) -> Option<&'a Unit> {
    let read = |moment: &str| OffsetDateTime::parse(moment, &Rfc3339).ok();
    let unversioned = |kind: &str| kind.split('@').next().unwrap_or_default().to_owned();
    let is_kind = |named: &str| {
        let (named, launched) = (unversioned(named), unversioned(&launch.kind));
        named == launched || launched.rsplit('/').next() == Some(&named)
    };
    let is_before = |entered: &String| {
        let moments = read(&launch.launched_at).zip(read(entered));
        moments.is_some_and(|(launched, entered)| launched < entered)
    };
    standing.plan.units.iter().find(|unit| {
        unit.state == UnitState::Queued
            && launch.repository.as_ref() == Some(&unit.repository)
            && unit.name == launch.name
            && is_kind(&unit.kind)
            && base(standing, unit).is_none_or(|base| base == launch.base)
            && !entered.get(&unit.id).is_some_and(is_before)
    })
}

impl AlreadyAsked {
    /// Adds it to the answer of the drop: its `page`, and its JSON `args`.
    fn put(self, page: &mut Page, args: &mut Value) {
        if let Some(why) = self.unknown {
            let words = format!(
                "Whether flume was asked for it before the drop is not known: {}. An agent that it started works on outside the plan.",
                flume::plainly(&why)
            );
            page.push(Words::new(Weight::Plain, words));
            args["launched"] = Value::Null;
            args["launched_unread"] = json!(why);
            return;
        }
        let mut listed = Vec::new();
        for (words, give_up, json) in self.units {
            match give_up {
                Some(command) => page.push(pages::command(&format!("{words}: "), &command)),
                None => page.push(Words::new(Weight::Plain, format!("{words}."))),
            }
            listed.push(json);
        }
        args["launched"] = Value::Array(listed);
    }
}

/// Writes `event`, the drop of `bolt` that `key` signed, once the ask for the
/// bolt's merge is taken back, and gives what became of the ask.
///
/// The ask is taken back first, since a merge that comes after the drop would
/// land a bolt that the plan holds dropped. So the drop is judged at the head
/// once more before that: a plan that changed while the key waited for its
/// touch refuses the drop with the ask left as it stands. Where the plan
/// changes later than that, the refusal says what became of the ask. It asks
/// for no merge itself: the member wants the bolt gone, and a new ask could
/// land it before their next drop
/// (rollways-rules-judge-each-act-against-the-plan-as-it-stands;
/// a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended).
async fn bolt_removed(
    host: &Host,
    bolt: &Bolt,
    event: &Event,
    key: &PublicKey,
) -> Result<(Reached, Option<TakenBack>), Refused> {
    let head = host.store.reading_to_sign(|reading| reading.head()).await;
    let head = head.map_err(Refused::Words)?;
    head.takes(std::slice::from_ref(event), key)?;
    let taken = asked_back(host, bolt).await?;
    let reached = match host.store.write(event).await {
        Ok(reached) => reached,
        Err(error) => {
            let mut refused = Refused::from(error);
            if let Some(taken) = &taken {
                let merge = bolts::after_refusal(host, bolt, taken).await;
                if let Refused::Rules(Refusal { words, .. }) | Refused::Words(words) = &mut refused
                {
                    words.push_str(&format!("; nothing is dropped, and of its merge: {merge}"));
                }
            }
            return Err(refused);
        }
    };
    let taken = bolts::take_later_ask_back(host, bolt, taken).await;
    Ok((reached, taken))
}

/// Takes back the ask for the merge of `bolt` before its drop is written, and
/// gives what became of it, or none where none stood. The drop is refused
/// where the bolt landed first, and where it is not known whether it did,
/// with the command that drops it then and the one that keeps it.
async fn asked_back(host: &Host, bolt: &Bolt) -> Result<Option<TakenBack>, Refused> {
    let follow = next_command(host, FOLLOW);
    let words = match bolts::take_ask_back(host, bolt).await {
        Ok(Some(taken @ TakenBack::TooLate)) => {
            format!("{}; go on with: {follow}", taken.words())
        }
        Ok(Some(taken @ TakenBack::Unsure)) => unsure(host, bolt, &taken.words()),
        Ok(taken) => return Ok(taken),
        Err(why) => {
            let words = format!("it is not known whether the ask for its merge stands: {why}");
            unsure(host, bolt, &words)
        }
    };
    Err(Refused::Words(format!(
        "nothing is dropped, for bolt {}: {words}",
        bolt.name
    )))
}

/// `words`, by which it is not known what became of the ask for the merge of
/// `bolt`, with the command that drops the bolt and the one that keeps it.
fn unsure(host: &Host, bolt: &Bolt, words: &str) -> String {
    let again = bolts::drops(bolt, host.store.drive().as_str());
    let follow = next_command(host, FOLLOW);
    format!(
        "{words}; go on with: {again}; or keep the bolt, and have its merge asked for again where the ask was taken back: {follow}"
    )
}

/// The launch whose end a drop of `bolt`, in the plan since `since`, answers:
/// the one that brought it back, else its last by flume's records, or none
/// where it had none.
fn launch_of(
    host: &Host,
    standing: &Standing,
    bolt: &Bolt,
    since: &str,
) -> Result<Option<String>, Refused> {
    if let Some(last) = standing.bolt_came_back(&bolt.bolt) {
        return Ok(Some(last.launch.clone()));
    }
    if host.store.syncing().is_some() {
        return Err(Refused::Words(
            "the drive's broker launches its bolts, so a bolt that did not come back is dropped where the broker runs"
                .to_owned(),
        ));
    }
    let drive = host.store.drive().as_str();
    let attempts = bolts::attempts(host, bolt, since).map_err(Refused::Words)?;
    Ok((attempts > 0).then(|| launch_id(drive, WorkType::Bolt, &bolt.bolt, attempts)))
}

/// What the act of the event `name` with `args` leaves of `standing`, or the
/// rules' refusal.
fn judged(standing: &Standing, name: &str, args: &Value) -> Result<Standing, Refused> {
    let act = Act::from_event(name, args.clone());
    let act = act.map_err(|why| Refused::Words(format!("{name} does not read: {why:?}")))?;
    let mut after = standing.clone();
    judge(&mut after, &act)?;
    Ok(after)
}

/// The written answer `answer`, whose work goes on in the drive's run where
/// the drive has no cloud.
async fn goes_on(host: &Host, answer: Answer) -> Written {
    if host.store.syncing().is_some() {
        return Written::alone(answer);
    }
    Written::begun(host, answer).await
}

/// The person who asks for a retry: the member whom the drive's ledger holds
/// the key for that timber names, which signs nothing
/// (who-signed-is-read-from-the-key).
async fn person(host: &Host) -> Result<String, Refused> {
    let signer = signing::named(host, "no one asks for the retry", "give --place <place id>")?;
    let key = signer.public_key();
    let ledger = host.store.ledger().await;
    ledger::member(&*ledger, key, "give --place to ask as a place").map_err(Refused::Words)
}

#[cfg(test)]
mod tests {
    use std::future::pending;
    use std::io;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    use weir_bounded::Halt;
    use weir_resident::children::{Call, Ended, Run};
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::follow::follow;
    use crate::commands::follow::world::{
        queued, screen, under_test, withdrawn, works, Step, World,
    };
    use crate::commands::run;
    use crate::commands::status::status;
    use crate::commands::support::{self, approved, flat, id, logged, made_bolt, unit, PLACE};
    use crate::commands::Outcome;
    use crate::drive::local;
    use crate::ledger::given::{member_of, Given};
    use crate::sign::soft::{Made, SoftKeys};
    use crate::sign::PublicKey;
    use crate::store::open::tests::{build, folders};
    use crate::store::open::Folders;
    use crate::store::DriveStore;
    use crate::timber::script::Script;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    /// The host of a test over a flume that goes on, with a member's key, and
    /// the approved bolt `the-bolt` of `first`, `second`, which waits for it,
    /// and `third`, which waits for `second`.
    async fn three_units(kit: &Kit) -> (Host, World, PathBuf) {
        let mut host = support::host(kit, "");
        let world = World::default();
        host.run = Box::new(world.clone());
        let keys = SoftKeys::default();
        let path = kit.state().join("id_ed25519_sk");
        keys.make(&path, Made::Ed25519Sk);
        host.keys = Box::new(keys);
        let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
        let units = [
            unit(&first, Some(&bolt), "first", &[]),
            unit(&second, Some(&bolt), "second", &[&first]),
            unit(&id(0xc3), Some(&bolt), "third", &[&second]),
        ];
        approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
        world.goes("change--first", &[Step::Lands(A)]);
        world.goes("change--second", &[works(1), Step::Drops]);
        (host, world, path)
    }

    /// What a follow says, as text, and its last words.
    async fn followed(host: &mut Host) -> (String, Result<String, String>) {
        let (mut screen, told) = screen(pending());
        let outcome: Outcome = follow(host, None, &mut screen).await;
        let told = told.lock().unwrap();
        let said = support::records(&told);
        let outcome = match outcome {
            Ok(answer) => Ok(answer.text()),
            Err(Refused::Words(words)) => Err(words),
            Err(refused) => panic!("{refused:?}"),
        };
        (said, outcome)
    }

    const BACK: &str = "second  its place was dropped; try it again: rollway retry second, or drop it: rollway drop --unit second";

    /// A bolt of which one unit merged and another came back does not go
    /// to main: the follow ends and says what a person does, and the status
    /// has it first. Once the member drops the unit, what waits for it goes
    /// with it, and the bolt lands with what merged.
    #[test]
    fn a_bolt_with_a_unit_that_came_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, key) = three_units(&kit).await;
            let (said, outcome) = followed(&mut host).await;
            let said = flat(&said);
            assert!(
                said.ends_with(&flat(&format!("came back {BACK}"))),
                "{said}"
            );
            let words = outcome.unwrap_err();
            let left = BACK.replacen("  ", ": ", 1);
            let left = format!("only a person can take the plan further, and this is left:\n  {left}\n  third: it waits for second\n");
            assert!(words.starts_with(&left), "{words}");
            assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());

            let shown = status(&mut host).await.unwrap();
            let expected = format!("came back {BACK} queued third waits for second");
            assert_eq!(shown.text(), flat(&expected));
            assert_eq!(shown.json["waiting"][0]["change"], "came_back");

            let dropped = drop(&mut host, Named::Unit("second"), None, Some(&key)).await;
            let answer = dropped.unwrap().returned();
            assert!(
                answer
                    .text()
                    .contains("these wait for it and go with it: third"),
                "{}",
                answer.text()
            );
            let steps = [queued("3", json!("under_test")), Step::Lands(B)];
            world.goes("bolt--the-bolt", &steps);
            let (said, outcome) = followed(&mut host).await;
            assert!(said.contains("landed    The goal of the-bolt"), "{said}");
            assert!(outcome.unwrap().starts_with("done: "));
            assert_eq!(world.calls("retry").len(), 1);
            let (standing, passed) = host.store.read().await.unwrap();
            assert_eq!(standing.plan.bolts[0].state, BoltState::Closed);
            assert_eq!(passed, []);
        });
    }

    /// A unit tried again starts anew on the branch that flume kept, with
    /// what is known of its last try and the words of the retry; and its
    /// bolt lands once it has merged. Nothing tries it again by itself.
    #[test]
    fn a_unit_tried_again() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = three_units(&kit).await;
            for _ in 0..2 {
                assert!(followed(&mut host).await.1.is_err());
            }
            assert_eq!(world.calls("launch").len(), 3);
            let agent = Session::Place(Some(PLACE.to_owned()));
            let words = Some("Read the log.");
            let asked = retry(&mut host, &agent, Named::Unit("second"), None, words).await;
            let answer = asked.unwrap().returned();
            assert_eq!(answer.json["place"], PLACE);
            assert_eq!(answer.json["member"], Value::Null);

            world.goes("change--second", &[works(1), Step::Lands(A)]);
            world.goes("change--third", &[Step::Lands(A)]);
            world.goes("bolt--the-bolt", &[Step::Lands(B)]);
            let (said, outcome) = followed(&mut host).await;
            assert!(outcome.is_ok(), "{outcome:?} {said}");
            let launch = &world.calls("launch")[3];
            let at = launch.iter().position(|each| each == "--take-up").unwrap();
            assert_eq!(launch[at + 1], "base");
            let brief = launch.iter().find(|each| each.starts_with("--brief="));
            let brief = brief.unwrap();
            for part in ["its place was dropped", "Read the log."] {
                assert!(brief.contains(part), "{brief}");
            }
            let again = retry(&mut host, &agent, Named::Unit("second"), None, None).await;
            assert!(matches!(again, Err(Refused::NotFound { .. })), "{again:?}");
        });
    }

    /// The retry of a person names the member of the key that timber names,
    /// which signs nothing, and is refused where the ledger holds
    /// the key for no member. An agent with no place's id is refused.
    #[test]
    fn who_asks_for_a_retry() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, key) = three_units(&kit).await;
            let _ = followed(&mut host).await;
            let nobody = Session::Place(None);
            let refused = retry(&mut host, &nobody, Named::Unit("second"), None, None).await;
            assert!(matches!(refused, Err(Refused::InvalidInput(_))));
            let timber = Script::default();
            host.timber = Box::new(timber.clone());
            // The ledger holds the first four keys that a test makes.
            let keys = SoftKeys::default();
            let paths = (1..=5).map(|seed| kit.state().join(format!("key-{seed}")));
            let paths: Vec<PathBuf> = paths.collect();
            let made = paths.iter().map(|path| keys.make(path, Made::Ed25519Sk));
            let made: Vec<PublicKey> = made.collect();
            let of_a_member = std::mem::replace(&mut host.keys, Box::new(keys));
            timber.names(&paths[4], &made[4]);
            let refused = retry(
                &mut host,
                &Session::Person,
                Named::Unit("second"),
                None,
                None,
            )
            .await;
            let Err(Refused::Words(why)) = refused else {
                panic!("a key of no member asked for the retry");
            };
            assert!(why.contains("for no member"), "{why}");

            host.keys = of_a_member;
            timber.names(&key, &made[0]);
            let asked = retry(
                &mut host,
                &Session::Person,
                Named::Unit("second"),
                None,
                None,
            )
            .await;
            let answer = asked.unwrap().returned();
            assert_eq!(answer.json["member"], member_of(1));
            assert_eq!(logged(&kit).await.pop().unwrap(), "v1.WorkRetryRequested");
        });
    }

    /// The arguments of the event of the first launch of `the-bolt`, with the
    /// fields `more`.
    fn of_first_launch(more: Value) -> Value {
        let bolt = id(0xb1);
        let mut args = json!({
            "work": {"type": "bolt", "id": bolt},
            "launch": launch_id("local", WorkType::Bolt, &bolt, 1),
            "at": support::NOW,
        });
        let more = more.as_object().unwrap().clone();
        args.as_object_mut().unwrap().extend(more);
        args
    }

    /// The refused end of the first launch of `the-bolt`, as a broker writes
    /// it.
    fn refused_bolt() -> Value {
        of_first_launch(json!({
            "outcome": "refused", "words": "The policy names no checks.",
            "branch": null, "revision": null, "head": null, "seq": 7,
        }))
    }

    /// The retry of `the-bolt` that answers its first launch, by a member.
    fn retried_bolt() -> Value {
        of_first_launch(json!({
            "words": null, "member": member_of(1), "place": null, "request_number": null,
        }))
    }

    /// A bolt whose launch was refused stands first in the status, with the
    /// words of its end and both commands, and its units wait for it. An
    /// agent's place cannot try it again. A member drops it, and the drop
    /// answers the launch that the store holds.
    #[test]
    fn a_bolt_that_came_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, key) = three_units(&kit).await;
            support::write(&host, "v1.WorkAttemptFinished", refused_bolt()).await;
            let shown = status(&mut host).await.unwrap();
            for part in [
                "came back bolt/the-bolt its launch was refused: The policy names no checks.; try it again: rollway retry --bolt the-bolt --repository ",
                "or drop it: rollway drop --bolt the-bolt --repository ",
                "queued first waits for bolt/the-bolt queued",
                "queued second waits for bolt/the-bolt, first",
            ] {
                assert!(shown.text().contains(part), "{part}: {}", shown.text());
            }
            assert_eq!(shown.json["waiting"][0]["change"], "came_back");

            let agent = Session::Place(Some(PLACE.to_owned()));
            let asked = retry(&mut host, &agent, Named::Bolt("the-bolt"), None, None).await;
            let Err(Refused::Rules(refusal)) = asked else {
                panic!("a place tried a bolt again");
            };
            assert_eq!(refusal.rule, rollway_rules::Rule::BoltRetryNotAMembers);

            let dropped = drop(&mut host, Named::Bolt("the-bolt"), None, Some(&key)).await;
            let answer = dropped.unwrap().returned();
            let launch = launch_id("local", WorkType::Bolt, &id(0xb1), 1);
            assert_eq!(answer.json["launch"], launch);
            assert_eq!(state(&host).await, BoltState::Dropped);
        });
    }

    /// A store that holds retries of a bolt from before the rules kept its
    /// tries reads to its end: one that answers no launch that came back is
    /// passed over and named, and each event after it counts.
    #[test]
    fn a_store_with_a_bolts_retries_from_any_time() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _, _) = three_units(&kit).await;
            let retried = "v1.WorkRetryRequested";
            support::commit(&kit, retried, retried_bolt()).await;
            support::commit(&kit, "v1.WorkAttemptFinished", refused_bolt()).await;
            let (standing, _) = host.store.read().await.unwrap();
            assert!(standing.bolt_came_back(&id(0xb1)).is_some());
            for _ in 0..2 {
                support::commit(&kit, retried, retried_bolt()).await;
            }
            let of_merge = {
                let mut args = retried_bolt();
                args["request_number"] = json!(1);
                args
            };
            support::commit(&kit, retried, of_merge).await;
            let (standing, passed) = host.store.read().await.unwrap();
            assert_eq!(standing.bolt_came_back(&id(0xb1)), None);
            assert_eq!(standing.bolt_tries(&id(0xb1)).len(), 1);
            let rules: Vec<&str> = passed.iter().map(|each| each.rule.as_str()).collect();
            assert_eq!(rules, ["bolt-not-came-back"; 2]);
        });
    }

    /// A member drops `the-bolt`, whose merge is under test, with a key made
    /// in software.
    async fn dropped(kit: &Kit, host: &mut Host) -> Result<Answer, Refused> {
        let keys = SoftKeys::default();
        let key = kit.state().join("id_ed25519_sk");
        keys.make(&key, Made::Ed25519Sk);
        host.keys = Box::new(keys);
        let dropped = drop(host, Named::Bolt("the-bolt"), None, Some(&key)).await;
        dropped.map(Written::returned)
    }

    /// The state of the plan's one bolt.
    async fn state(host: &Host) -> BoltState {
        host.store.read().await.unwrap().0.plan.bolts[0].state
    }

    /// A drop of a bolt whose merge is asked for takes the ask back by its
    /// number, also where flume says only later that it is out, and nothing
    /// asks for the merge again.
    #[test]
    fn a_bolt_dropped_while_its_merge_is_asked_for() {
        for pending in [0, 2] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = under_test(&kit, true).await;
                {
                    let mut state = world.0.lock().unwrap();
                    state.withdrawn = vec![withdrawn()];
                    state.pending = pending;
                }
                let answer = dropped(&kit, &mut host).await.unwrap();
                assert!(
                    answer.text().contains("taken back in time"),
                    "{}",
                    answer.text()
                );
                assert_eq!(answer.json["merge"]["taken_back"], true);
                assert_eq!(state(&host).await, BoltState::Dropped);
                let logged = logged(&kit).await;
                assert!(logged.contains(&"v1.BoltMergeCancelRequested".to_owned()));
                run::run(&mut host, None).await.unwrap();
                assert_eq!(world.calls("merge").len(), 2 + pending);
            });
        }
    }

    /// Where the merge came first, or flume does not say whether it did, the
    /// drop is refused with that and the bolt stays in the plan.
    #[test]
    fn a_bolt_that_lands_before_its_drop() {
        for (landed, words) in [(Some(B), "it has landed"), (None, "does not say yet")] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = under_test(&kit, true).await;
                {
                    let mut state = world.0.lock().unwrap();
                    state.landed = landed;
                    state.pending = if landed.is_some() { 0 } else { usize::MAX };
                }
                let refused = dropped(&kit, &mut host).await;
                let Err(Refused::Words(why)) = refused else {
                    panic!("{refused:?}");
                };
                assert!(
                    why.contains("nothing is dropped") && why.contains(words),
                    "{why}"
                );
                assert_eq!(state(&host).await, BoltState::Open);
                if landed.is_some() {
                    run::run(&mut host, None).await.unwrap();
                    assert_eq!(state(&host).await, BoltState::Closed);
                }
            });
        }
    }

    /// A yes that adds the queued unit `second` to `the-bolt`.
    async fn joined(host: &Host) {
        let second = unit(&id(0xc2), Some(&id(0xb1)), "second", &[]);
        approved(host, id(0xa2), &[], &[second]).await;
    }

    /// What comes between the cancel of a bolt's ask and its drop.
    #[derive(Clone, Copy, PartialEq)]
    enum Meanwhile {
        /// A unit joins the bolt.
        Joins,
        /// The same, and a run asks for the merge again.
        IsAskedAgain,
        /// The bolt lands by another ask, and closes.
        Closes,
        /// A unit joins the bolt, and the merge comes before the cancel.
        Merges,
    }

    /// The refusal of a drop of `the-bolt` whose ask flume cancels only once
    /// `meanwhile` came.
    async fn overtaken(kit: &Kit, host: &mut Host, world: &World, meanwhile: Meanwhile) -> Refused {
        {
            let mut state = world.0.lock().unwrap();
            state.withdrawn = vec![withdrawn()];
            state.again = vec![queued("2", json!("under_test"))];
            state.pending = usize::MAX;
        }
        let other = support::host(kit, "");
        let comes = async {
            // The first call asked for the merge, and the second cancels it.
            while world.calls("merge").len() < 2 {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
            let bolt = id(0xb1);
            if meanwhile == Meanwhile::Closes {
                let closed =
                    json!({"bolt": bolt, "branch": "main", "revision": B, "at": support::NOW});
                support::write(&other, "v1.BoltClosed", closed).await;
            } else {
                joined(&other).await;
            }
            if meanwhile == Meanwhile::IsAskedAgain {
                let ask = json!({
                    "bolt": bolt,
                    "launch": launch_id("local", WorkType::Bolt, &bolt, 1),
                    "request_number": 2,
                    "head": A,
                    "at": support::NOW,
                });
                support::write(&other, "v1.BoltMergeRequested", ask).await;
            }
            let mut state = world.0.lock().unwrap();
            state.landed = (meanwhile == Meanwhile::Merges).then_some(B);
            state.pending = 0;
        };
        let (refused, ()) = tokio::join!(dropped(kit, host), comes);
        refused.unwrap_err()
    }

    /// Where the plan changes while the ask is taken back, the refused drop
    /// says that the ask is gone and what asks for it again, and that
    /// command does. It says no such thing where the merge was asked for
    /// again or the bolt landed.
    #[test]
    fn a_plan_that_changes_while_the_ask_is_taken_back() {
        for (meanwhile, says) in [
            (
                Meanwhile::Joins,
                "and where none is at work: rollway run --follow",
            ),
            (Meanwhile::IsAskedAgain, "it was asked for again since"),
            (Meanwhile::Closes, "has landed all the same"),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = under_test(&kit, true).await;
                let refused = overtaken(&kit, &mut host, &world, meanwhile).await;
                let Refused::Rules(refusal) = refused else {
                    panic!("{refused:?}");
                };
                assert!(refusal.words.contains("nothing is dropped"));
                assert!(refusal.words.contains(says), "{}", refusal.words);
                let is_gone = refusal.words.contains("rollway run --follow");
                assert_eq!(is_gone, meanwhile == Meanwhile::Joins);
                let left = match meanwhile {
                    Meanwhile::Closes => BoltState::Closed,
                    _ => BoltState::Open,
                };
                assert_eq!(state(&host).await, left);
                if meanwhile != Meanwhile::Joins {
                    return;
                }

                world.goes("change--second", &[Step::Lands(B)]);
                run::run(&mut host, None).await.unwrap();
                let clone = "/clones/rollway".as_ref();
                let _ = crate::flume::status(&world, clone, "change--second");
                run::run(&mut host, None).await.unwrap();
                let merges = world.calls("merge");
                let last = &merges.last().unwrap()[2..];
                assert_eq!(last[..4], ["--number", "2", "--head", B]);
            });
        }
    }

    /// Where the merge comes in the moment in which the plan changes too, the
    /// refusal says that the bolt has landed, and the next pass closes it.
    #[test]
    fn a_merge_that_lands_as_the_plan_changes() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = under_test(&kit, true).await;
            let refused = overtaken(&kit, &mut host, &world, Meanwhile::Merges).await;
            let Refused::Words(why) = refused else {
                panic!("{refused:?}");
            };
            assert!(why.contains("nothing is dropped"), "{why}");
            assert!(why.contains("so it has landed"), "{why}");
            assert!(!why.contains("asked for again"), "{why}");
            assert_eq!(state(&host).await, BoltState::Open);
            run::run(&mut host, None).await.unwrap();
            assert_eq!(state(&host).await, BoltState::Closed);
        });
    }

    /// A plan that changes while the key waits for its touch refuses the drop
    /// before the ask is taken back, so the ask stands.
    #[test]
    fn a_plan_that_changes_while_the_key_signs() {
        kit::run(Setup::default(), |kit| async move {
            let (host, world) = under_test(&kit, true).await;
            let keys = SoftKeys::default();
            let key = keys.make(&kit.state().join("id_ed25519_sk"), Made::Ed25519Sk);
            let head = host.store.reading_to_sign(|reading| reading.head());
            let head = head.await.unwrap();
            let bolt = head.standing.plan.bolts[0].clone();
            let own = json!({
                "work": {"id": bolt.bolt, "type": "bolt"},
                "launch": launch_id("local", WorkType::Bolt, &bolt.bolt, 1),
                "at": support::NOW,
            });
            let maker = head.acts.maker(Some(&key));
            let args = made(&head.standing, "WorkRemoved", own, &maker).unwrap();
            let settings = crate::sign::Key {
                path: kit.state().join("id_ed25519_sk"),
                askpass: None,
            };
            let signer = crate::sign::Keys::signer(&keys, &settings).unwrap();
            let removal = (v1::WorkRemoved::NAME, args);
            let event =
                signing::signed(&host, signer.as_ref(), &head, &[], removal, &[], "the drop");
            let event = event.unwrap();

            joined(&host).await;
            let refused = bolt_removed(&host, &bolt, &event, &key).await;
            let Err(Refused::Rules(refusal)) = refused else {
                panic!("the drop is not refused by the rules");
            };
            assert!(!refusal.words.contains("merge"), "{}", refusal.words);
            assert_eq!(world.calls("merge").len(), 1, "the ask alone");
            let logged = logged(&kit).await;
            assert!(!logged.contains(&"v1.BoltMergeCancelRequested".to_owned()));
        });
    }

    /// Where flume does not answer the cancel, the refusal says that it is
    /// not known whether the ask stands, and names the command that drops the
    /// bolt and the one that keeps it.
    #[test]
    fn a_cancel_that_flume_does_not_answer() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = under_test(&kit, true).await;
            world.0.lock().unwrap().stops = vec![("merge", 2..3)];
            let refused = dropped(&kit, &mut host).await;
            let Err(Refused::Words(why)) = refused else {
                panic!("{refused:?}");
            };
            for part in [
                "nothing is dropped",
                "not known whether the ask for its merge stands",
                "rollway drop --bolt the-bolt",
                "rollway run --follow",
            ] {
                assert!(why.contains(part), "{part}: {why}");
            }
            assert_eq!(state(&host).await, BoltState::Open);
        });
    }

    /// With a flume that knows no `flume merge`, the drop says that the ask
    /// stands.
    #[test]
    fn a_bolt_dropped_whose_ask_has_no_number() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = under_test(&kit, false).await;
            assert_eq!(world.calls("retry").len(), 1);
            let answer = dropped(&kit, &mut host).await.unwrap();
            assert!(
                answer.text().contains("it can still land"),
                "{}",
                answer.text()
            );
            assert_eq!(answer.json["merge"]["taken_back"], false);
            assert_eq!(world.calls("merge").len(), 0);
            assert_eq!(state(&host).await, BoltState::Dropped);
        });
    }

    /// flume, which writes `event`, another command's, into the store while it
    /// takes the launch named `at`.
    struct Meantime {
        world: World,
        folders: Folders,
        at: &'static str,
        event: Mutex<Option<Event>>,
    }

    impl Run for Meantime {
        fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
            let arguments: Vec<_> = call.command().get_args().collect();
            let is_it = arguments[0] == "launch" && arguments.iter().any(|each| *each == self.at);
            let event = self.event.lock().unwrap().take_if(|_| is_it);
            if let Some(event) = event {
                let store = DriveStore::new(
                    Some(self.folders.data.clone()),
                    Some(self.folders.state.clone()),
                    local(),
                    None,
                    build(),
                )
                .by_ledger(Arc::new(Given::members()));
                let write = std::thread::spawn(move || {
                    let runtime = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build();
                    runtime.unwrap().block_on(store.write(&event)).unwrap();
                });
                write.join().unwrap();
            }
            self.world.output(call, halt)
        }
    }

    /// The removal of `work`, which had no launch, signed by a member's key.
    async fn removal(kit: &Kit, host: &Host, work: Value) -> Event {
        let keys = SoftKeys::default();
        let path = kit.state().join("another_sk");
        let key = keys.make(&path, Made::Ed25519Sk);
        let head = host.store.reading_to_sign(|reading| reading.head());
        let head = head.await.unwrap();
        let own = json!({"work": work, "launch": null, "at": support::NOW});
        let maker = head.acts.maker(Some(&key));
        let args = made(&head.standing, "WorkRemoved", own, &maker).unwrap();
        let settings = crate::sign::Key {
            path,
            askpass: None,
        };
        let signer = crate::sign::Keys::signer(&keys, &settings).unwrap();
        let removal = (v1::WorkRemoved::NAME, args);
        signing::signed(host, signer.as_ref(), &head, &[], removal, &[], "the drop").unwrap()
    }

    /// A member drops work while a pass launches: what flume was not asked
    /// for yet is passed over, a unit or a whole bolt, and the pass says so.
    /// What flume was just asked for runs on, and the pass says that too,
    /// with the command that ends it; its other launch is recorded.
    #[test]
    fn work_dropped_while_a_pass_launches() {
        let second = || json!({"type": "unit", "id": id(0xc2)});
        let first = || json!({"type": "unit", "id": id(0xc1)});
        let other = || json!({"type": "bolt", "id": id(0xb2)});
        for (at, work, starts, says) in [
            ("first", second(), vec!["first", "third"], "not_started"),
            ("first", first(), vec!["second", "third"], "unrecorded"),
            ("the-bolt", other(), vec!["first", "second"], "bolts"),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                let (bolt, another) = (id(0xb1), id(0xb2));
                let bolts = [
                    made_bolt(&bolt, "the-bolt"),
                    made_bolt(&another, "other-bolt"),
                ];
                let units = [
                    unit(&id(0xc1), Some(&bolt), "first", &[]),
                    unit(&id(0xc2), Some(&bolt), "second", &[]),
                    unit(&id(0xc3), Some(&another), "third", &[]),
                ];
                approved(&host, id(0xa1), &bolts, &units).await;
                let event = removal(&kit, &host, work).await;
                let world = World::default();
                host.run = Box::new(Meantime {
                    world: world.clone(),
                    folders: folders(&kit),
                    at,
                    event: Mutex::new(Some(event)),
                });
                let answer = run::run(&mut host, None).await.unwrap();
                let started = answer.json["started"].as_array().unwrap().iter();
                let started: Vec<&str> =
                    started.map(|each| each["name"].as_str().unwrap()).collect();
                assert_eq!(started, starts, "{}", answer.text());
                let launched = world.launched();
                let said = answer.json[says].to_string();
                let part = if says == "unrecorded" {
                    assert!(launched.contains(&"change--first".to_owned()));
                    "still merges into bolt/the-bolt; stop it: flume drop change--first --repository /clones/rollway"
                } else {
                    assert_eq!(launched.len(), if says == "bolts" { 3 } else { 4 });
                    "it was dropped from the plan before flume was asked for it"
                };
                assert!(said.contains(part), "{said}");
                // A later pass finds nothing more of it.
                run::run(&mut host, None).await.unwrap();
                assert_eq!(world.launched(), launched);
            });
        }
    }

    /// A drop of a unit whose launch flume took and no run has recorded says
    /// so, with what becomes of its work: it runs on until its place is given
    /// up, or it has merged. Where flume does not say, the drop says that.
    #[test]
    fn a_unit_dropped_that_flume_was_asked_for() {
        for (lands, reads) in [(false, true), (true, true), (false, false)] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world, key) = three_units(&kit).await;
                // The pass does not read what its launches made.
                world.0.lock().unwrap().slow = Some(2);
                run::run(&mut host, None).await.unwrap();
                assert!(world.launched().contains(&"change--first".to_owned()));
                if lands {
                    let clone = "/clones/rollway".as_ref();
                    let _ = crate::flume::status(&world, clone, "change--first");
                }
                world.0.lock().unwrap().slow = (!reads).then_some(3);
                let dropped = drop(&mut host, Named::Unit("first"), None, Some(&key)).await;
                let answer = dropped.unwrap().returned();
                let says = match (lands, reads) {
                    (_, false) => "Whether flume was asked for it before the drop is not known",
                    (true, _) => "Flume was asked for first before the drop: its work has merged into bolt/the-bolt.",
                    (false, _) => "still merges into bolt/the-bolt; stop it: flume drop change--first --repository /clones/rollway",
                };
                assert!(answer.text().contains(says), "{}", answer.text());
                let launched = &answer.json["launched"];
                if !reads {
                    assert_eq!(*launched, Value::Null);
                    assert_eq!(answer.json["launched_unread"], "the store is held");
                    return;
                }
                assert_eq!(launched.as_array().unwrap().len(), 1);
                assert_eq!(launched[0]["name"], "first");
                assert_eq!(launched[0]["give_up"].is_null(), lands);
            });
        }
    }

    /// A bolt dropped goes with each unit of it that is queued or came
    /// back, and the answer names the command that gives up its place.
    #[test]
    fn a_bolt_dropped() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, key) = three_units(&kit).await;
            let _ = followed(&mut host).await;
            let dropped = drop(&mut host, Named::Bolt("the-bolt"), None, Some(&key)).await;
            let answer = dropped.unwrap().returned();
            for part in ["second, third", "flume drop bolt--the-bolt"] {
                assert!(answer.text().contains(part), "{part}: {}", answer.text());
            }
            let launch = launch_id("local", WorkType::Bolt, &id(0xb1), 1);
            assert_eq!(answer.json["launch"], launch);
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(said, "");
            assert!(outcome.unwrap().starts_with("done: "));
        });
    }
}
