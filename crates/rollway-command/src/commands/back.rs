//! Work that came back, and the two answers that it waits for: `rollway
//! retry` tries a unit or a bolt again with what is known, and `rollway drop --unit`
//! or `--bolt` takes work out of the plan
//! (a-unit-that-came-back-is-tried-again-or-dropped).
//!
//! A unit or a bolt came back where the launch that its start names ended with
//! nothing merged, by the end that a pass wrote into the plan
//! ([`super::run`]). So the plan alone says what came back and by which launch,
//! and a place of a bolt's name that another launch made says nothing of it
//! (a-launch-belongs-to-the-unit-whose-start-names-its-id). A bolt tried again
//! gets a start and a launch of its own, the start first
//! (a-unit-starts-in-the-plan-before-its-launch-is-asked-for).
//!
//! A retry changes nothing that a member approved, so it has no signature: a
//! member asks for it, or for a unit an agent with its place. A drop is a member's act
//! alone, signed on the host by their own key. It takes each queued
//! unit that waits for the dropped one with it, and names each before the
//! key signs. A dropped bolt whose merge is asked for has the ask taken back
//! first, and stays in the plan where the merge came before that
//! ([`super::bolts::take_ask_back`]). Where the plan changed meanwhile, the
//! refusal says what became of the ask. On a drive with no cloud the resident hears of either
//! and starts the drive's run, as after an approval ([`super::watch`]).
//!
//! On a drive with no cloud a member also drops a started unit whose launch
//! flume never confirmed. The drop reads flume's launches once, by the id that
//! the unit's start names, and never asks for the launch. Where flume holds
//! it, the drop is refused with the command that comes first. Else one write
//! ends the launch as `canceled`, which brings the unit back, and then holds
//! the signed drop
//! (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged). The rules
//! still refuse the drop of a started unit that comes alone
//! (a-unit-starts-in-the-plan-before-its-launch-is-asked-for).

use std::path::Path;

use livestore_schema::Event as _;
use rollway_rules::act::{Work, WorkType};
use rollway_rules::records::{End, OfLaunch, Places, Started};
use rollway_rules::signed::made;
use rollway_rules::{
    closed_with, judge, launch_id, Act, Bolt, BoltState, ClosedBolt, Refusal, Standing, Try,
    TryEnd, Unit, UnitState,
};
use serde_json::{json, Value};
use weir_terminal::{Page, Weight, Words};

use super::amendments;
use super::bolts::TakenBack;
use super::follow::{Change, What};
use super::run::{finished, Clones};
use super::start::Session;
use super::watch::Written;
use super::{
    bolt_named, bolts, goes_on, is_kept, moment, next_command, no_secret, signing, time_of_day,
    waits_for_cloud, Answer, Host, Refused, RUN, STATUS,
};
use crate::draft::is_id;
use crate::events::{v1, Event};
use crate::flume;
use crate::ledger;
use crate::pages;
use crate::sheet::says_closed;
use crate::sign::{self, PublicKey};
use crate::store::drive_store::{Reached, Runs};

/// Each unit of `standing` that came back, by its id, with the record that
/// says how its launch ended and the commands that answer it. Where flume
/// refused the launch since no lock records the unit's kind, the words give the
/// command that locks it too, which comes before a retry. Where an ended try of the
/// unit had an amendment that planning has not answered for, they name it, since the
/// unit then waits for planning before a new try starts.
pub(super) fn units(host: &Host, standing: &Standing) -> Vec<(String, Change)> {
    let units = standing.plan.units.iter();
    let back = units.filter_map(|unit| Some((unit, standing.came_back(&unit.id)?)));
    back.map(|(unit, last)| {
        let named = standing.named_as(unit);
        let bolt = unit.bolt.as_ref().and_then(|bolt| standing.plan.bolt(bolt));
        // A bolt that landed has no branch for another try.
        let takes_work = bolt.is_none_or(Bolt::is_open);
        let again = takes_work.then(|| format!("rollway retry {named}"));
        let change = Change {
            command: again.map(|again| next_command(host, &again)),
            drop_command: Some(next_command(host, &format!("rollway drop --unit {named}"))),
            ..Change::of(&unit.repository, &unit.name, What::CameBack).with_words(format!(
                "{}{}",
                said(last),
                amended(standing, unit, takes_work)
            ))
        };
        (unit.id.clone(), change)
    })
    .collect()
}

/// The words that name each amendment which an ended try of `unit` had and for which
/// planning has not answered, with what it put the work on, and what that means for a
/// new try where the unit `takes_work`; empty where there is none.
fn amended(standing: &Standing, unit: &Unit, takes_work: bool) -> String {
    let each = standing.unanswered(unit).into_iter().map(|one| {
        let pairs = one.amendment.claims.iter();
        let pairs = pairs.map(|pair| format!("{} in the place of {}", pair.claim, pair.replaces));
        let pairs: Vec<String> = pairs.collect();
        format!(
            "the amendment {}, {}",
            one.amendment.id,
            pairs.join(" and ")
        )
    });
    let each: Vec<String> = each.collect();
    if each.is_empty() {
        return String::new();
    }
    let waits = if takes_work {
        ", so a new try waits for planning first"
    } else {
        ""
    };
    format!("; its ended try had {}{waits}", each.join(", and "))
}

/// How the launch `last` ended, with the command that locks the kind first where
/// flume refused it since no lock records that.
fn said(last: &Try) -> String {
    let mut words = last.said();
    if let Some(command) = last.words.as_deref().and_then(flume::unlocked) {
        words.push_str(&format!("; lock its kind first: {command}"));
    }
    words
}

/// Each bolt of `standing` that came back, by its id, with its record, as
/// [`units`] gives a unit's.
pub(super) fn bolts(host: &Host, standing: &Standing) -> Vec<(String, Change)> {
    let bolts = standing.plan.bolts.iter();
    let back = bolts.filter_map(|bolt| Some((bolt, standing.bolt_came_back(&bolt.bolt)?)));
    back.map(|(bolt, last)| {
        let named = format!("--bolt {} --repository {}", bolt.name, bolt.repository);
        let change = Change {
            command: Some(next_command(host, &format!("rollway retry {named}"))),
            drop_command: Some(next_command(host, &format!("rollway drop {named}"))),
            ..bolts::change_of(bolt, What::CameBack).with_words(said(last))
        };
        (bolt.bolt.clone(), change)
    })
    .collect()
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
    no_secret("/words", words.unwrap_or_default())?;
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
    let (work_of, work_id) = (work.kind, work.id.clone());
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
    let waits = match work_of {
        WorkType::Unit => awaited(host, &work_id).await?,
        WorkType::Bolt => None,
    };
    let why = waits.map_or_else(String::new, |why| format!(" Now it {why}"));
    let answer = Answer::new(pages::plain(&format!("{name} is tried again.{why}")), args);
    Ok(Written::begun(host, answer).await)
}

/// Why the unit `id`, which is now tried again, waits for planning, for Boom or for the
/// drive's join to a cloud before it starts, or none where it does not.
async fn awaited(host: &Host, id: &str) -> Result<Option<String>, Refused> {
    let read = host.store.reading(|reading| reading.standing());
    let standing = read.await.map_err(Refused::Words)?;
    let known = amendments::known(host, &standing).await?;
    let unit = known.standing.plan.unit(id);
    Ok(unit.and_then(|unit| known.why_waits(host, unit)))
}

/// The work of the plan that a retry or a drop is of, as its command names it.
#[derive(Clone, Copy, Debug)]
pub enum Named<'a> {
    Unit(&'a str),
    Bolt(&'a str),
}

/// The end of a launch that a member takes back, since flume never confirmed
/// it.
struct Canceled {
    /// The end, which the store takes right before the drop.
    event: Event,
    launch: String,
    /// Why, as the store takes it.
    words: String,
    /// The plan as the end leaves it.
    standing: Standing,
}

/// Takes back the launch of the started `unit` of `standing`, which `started`
/// names, at the moment `at`, where flume gives no answer or holds no such
/// launch. Where flume holds it, and where the start names a place in the
/// launch's stead, it is `refusal`, the rules' own of the drop, with the
/// command that comes first. It reads flume's launches once, and never asks
/// for the launch, since that could start the work
/// (a-launch-belongs-to-the-unit-whose-start-names-its-id).
fn canceled(
    host: &Host,
    standing: &Standing,
    unit: &Unit,
    started: &Started,
    at: &str,
    refusal: Refusal,
) -> Result<Canceled, Refused> {
    let again = next_command(
        host,
        &format!("rollway drop --unit {}", standing.named_as(unit)),
    );
    let first = |why: &str, command: String| {
        let words = format!(
            "{}: {why}: {command}; once a run has recorded the end, the drop can be asked again: {again}",
            refusal.words
        );
        Refused::Rules(Refusal {
            words,
            next: Some(command),
            ..refusal.clone()
        })
    };
    let is_held = || {
        let place = flume::place_name(&unit.kind, &unit.name);
        let mut clones = Clones::default();
        let command = bolts::drops_place(&*host.run, &mut clones, &unit.repository, &place);
        first("it runs in a place of flume's, so end that first", command)
    };
    let Some(launch) = &started.launch else {
        return Err(is_held());
    };
    let why = match flume::launches(&*host.run, host.store.drive().as_str(), 0) {
        Err(why) => why,
        Ok(read) => {
            let mut places = Places::default();
            places.take(&read.records);
            match places.of_launch(launch) {
                OfLaunch::NotHeld => "its store holds no such launch".to_owned(),
                OfLaunch::Live(_) => return Err(is_held()),
                _ => {
                    let run = next_command(host, RUN);
                    let why = "its place has ended, and no run has recorded that yet";
                    return Err(first(why, run));
                }
            }
        }
    };
    let end = End {
        outcome: "canceled".to_owned(),
        commit: None,
        ended_at: at.to_owned(),
        reason: Some(format!("Flume never confirmed the launch: {why}")),
        head: None,
    };
    let work = (WorkType::Unit, unit.id.as_str());
    let run = finished(work, launch, json!(TryEnd::Canceled), None, &end);
    let words = run.args["words"].as_str().unwrap_or_default().to_owned();
    let after = judged(standing, run.name, &run.args)?;
    let event = Event::write(run.name, run.args)
        .map_err(|refused| Refused::Words(format!("the drop is refused: {refused}")))?;
    Ok(Canceled {
        event,
        launch: launch.clone(),
        words,
        standing: after,
    })
}

/// Drops the work that `given` names, of `repository` where one is given,
/// with each unit that goes with it, signed by the key `key`, else by the
/// key that timber names. On a drive with no cloud a launch that flume never
/// confirmed is taken back in the same write ([`canceled`]).
pub async fn drop(
    host: &mut Host,
    given: Named<'_>,
    repository: Option<&str>,
    key: Option<&Path>,
) -> Result<Written, Refused> {
    let read = host
        .store
        .reading_to_sign(|reading| Ok((reading.head()?, reading.runs()?)));
    let (head, runs) = read.await.map_err(Refused::Words)?;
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
            (
                Work {
                    id: bolt.bolt.clone(),
                    kind: WorkType::Bolt,
                },
                format!("bolt {} of {}", bolt.name, bolt.repository),
                launch_of(host, standing, &runs, &bolt)?,
                Some(bolt),
            )
        }
    };
    let own = |launch: Option<&String>, at: &str| json!({"work": work, "launch": launch, "at": at});
    let signed_at = moment((host.clock)());
    // The rules judge it before any key is asked.
    let removed = |standing: &Standing, launch: Option<&String>| {
        let act = made(
            standing,
            "WorkRemoved",
            own(launch, &signed_at),
            &acts.maker(None),
        );
        judged(
            standing,
            v1::WorkRemoved::NAME,
            &act.map_err(Refused::Words)?,
        )
    };
    let hangs = standing
        .plan
        .unit(&work.id)
        .filter(|unit| unit.state == UnitState::Started && host.store.syncing().is_none())
        .and_then(|unit| Some((unit, runs.started.get(&unit.id)?)));
    let (after, back) = match (removed(standing, launch.as_ref()), hangs) {
        (Err(Refused::Rules(refusal)), Some((unit, started))) => {
            let back = canceled(host, standing, unit, started, &signed_at, refusal)?;
            let after = removed(&back.standing, Some(&back.launch))?;
            (after, Some(back))
        }
        (after, _) => (after?, None),
    };
    let standing = back.as_ref().map_or(standing, |back| &back.standing);
    let launch = back.as_ref().map(|back| back.launch.clone()).or(launch);

    let signer = signing::signer(host, key, "the drop").await?;
    let maker = acts.maker(Some(signer.public_key()));
    let args = own(launch.as_ref(), &signed_at);
    let args = made(standing, "WorkRemoved", args, &maker).map_err(Refused::Words)?;
    let goes = standing.dependents(&work);
    let dependents = goes.iter().filter_map(|id| standing.plan.unit(id));
    let dependents: Vec<&str> = dependents.map(|unit| unit.name.as_str()).collect();
    let with = match (&dependents[..], work.kind) {
        ([], _) => "nothing else goes with it".to_owned(),
        (names, WorkType::Unit) => {
            format!("these wait for it and go with it: {}", names.join(", "))
        }
        (names, WorkType::Bolt) => format!("these units go with it: {}", names.join(", ")),
    };
    let closed = closed_with(standing, &after, &work);
    let last = |bolt: &ClosedBolt| {
        let named = format!("bolt {} of {}", bolt.name, bolt.repository);
        format!(" {}", says_closed("drop", &named))
    };
    let last: String = closed.iter().map(last).collect();
    let unconfirmed = back.as_ref().map_or("", |_| {
        " Flume never confirmed its launch, so the launch is taken back."
    });
    let words = format!("This drops {named}; {with}.{last}{unconfirmed} Your key signs it now.");
    let touch = signing::asks_touch(signer.public_key());
    let told: Vec<Page> = [pages::plain(&words)].into_iter().chain(touch).collect();
    let removal = (v1::WorkRemoved::NAME, args);
    let before: Vec<Event> = back.iter().map(|back| back.event.clone()).collect();
    let event = signing::signed(
        host,
        signer.as_ref(),
        &head,
        &before,
        removal,
        &told,
        "the drop",
    )?;
    let whole = bolt.as_ref().filter(|_| work.kind == WorkType::Bolt);
    let (reached, taken) = match whole {
        Some(bolt) => bolt_removed(host, bolt, &event, signer.public_key()).await?,
        None => {
            let events = [&before[..], std::slice::from_ref(&event)].concat();
            (host.store.write_all(&events).await?, None)
        }
    };

    let mut args = event.args();
    args["key"] = json!(sign::fingerprint(signer.public_key()));
    signing::put_touch(&mut args, signer.public_key());
    if let Some(back) = &back {
        args["canceled"] = json!({"launch": back.launch, "words": back.words});
    }
    let time = time_of_day((host.clock)(), host.offset);
    if reached == Reached::Waits {
        let act = format!("The drop of {named}, of {time},");
        let next = next_command(host, STATUS);
        return Ok(Written::alone(waits_for_cloud(&act, next, args)));
    }
    let mut page = pages::plain(&format!(
        "Dropped, signed at {time}: {named}; {with}.{last}{unconfirmed}"
    ));
    if let Some(taken) = taken {
        let merge = format!("Of its merge: {}.", taken.words());
        page.push(Words::new(Weight::Plain, merge));
        args["merge"] = taken.json();
    }
    args["closed_bolts"] = json!(closed);
    let is_over = |bolt: &&Bolt| {
        let held = after.plan.bolt(&bolt.bolt);
        held.is_some_and(|held| held.state == BoltState::Dropped)
    };
    // The place of each is flume's, and holds what no plan asks for any more.
    if let Some(bolt) = bolt.as_ref().filter(is_over) {
        if let Some((words, command)) = bolts::gives_up(host, bolt, &runs) {
            page.push(pages::command(&words, &command));
            args["give_up"] = json!(command);
        }
    }
    for (index, other) in closed.iter().enumerate() {
        let is_named = bolt.as_ref().is_some_and(|bolt| bolt.bolt == other.bolt);
        let held = after.plan.bolt(&other.bolt).filter(|_| !is_named);
        if let Some((words, command)) = held.and_then(|held| bolts::gives_up(host, held, &runs)) {
            page.push(pages::command(&words, &command));
            args["closed_bolts"][index]["give_up"] = json!(command);
        }
    }
    Ok(Written::begun(host, Answer::new(page, args)).await)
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
    let words = match bolts::take_ask_back(host, bolt).await {
        Ok(Some(taken @ TakenBack::TooLate)) => {
            format!("{}; {}", taken.words(), goes_on(host, "go on with: "))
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
    let again = bolts::drops(bolt, host.store.named());
    let otherwise =
        "or keep the bolt, and have its merge asked for again where the ask was taken back: ";
    let keeps = if is_kept(host) {
        format!("or keep the bolt: {}", goes_on(host, otherwise))
    } else {
        goes_on(host, otherwise)
    };
    format!("{words}; go on with: {again}; {keeps}")
}

/// The launch whose end a drop of `bolt` answers: the one that brought it back,
/// else that of its start in `runs`, or none where it has not started.
fn launch_of(
    host: &Host,
    standing: &Standing,
    runs: &Runs,
    bolt: &Bolt,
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
    let started = runs.bolts.get(&bolt.bolt);
    Ok(started.and_then(|started| started.launch.clone()))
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

    use rollway_rules::{Rule, UnitState};
    use weir_bounded::Halt;
    use weir_resident::children::{Call, Ended, Run};
    use weir_resident::kit::{self, Kit, Scripted, Setup};

    use super::*;
    use crate::commands::follow::world::{
        follows, queued, screen, under_test, withdrawn, works, Step, World,
    };
    use crate::commands::run;
    use crate::commands::run::scripts::{launch_of_bolt, starts, starts_bolt};
    use crate::commands::status::status;
    use crate::commands::support::{self, approved, flat, id, logged, made_bolt, unit, PLACE};
    use crate::commands::Outcome;
    use crate::drive::local;
    use crate::ledger::given::{member_of, Given};
    use crate::sign::soft::{Made, SoftKeys};
    use crate::sign::{Key, Keys, PublicKey, SignError, Signer};
    use crate::store::drive_store::WriteError;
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
        let outcome: Outcome = follows(host, None, &mut screen).await;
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
            let waited = "waited third since 9:00 AM UTC on 10 December, for second";
            let expected = format!("came back {BACK} {waited} queued third waits for second");
            assert_eq!(shown.text(), flat(&expected));
            assert_eq!(shown.json["waiting"][0]["change"], "came_back");

            let dropped = drop(&mut host, Named::Unit("second"), None, Some(&key)).await;
            let answer = dropped.unwrap().returned(&host);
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
            let answer = asked.unwrap().returned(&host);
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

    /// A retry is written during a join, and its answer says what its unit waits for. No
    /// pass starts the unit before the join is given up.
    #[test]
    fn a_unit_tried_again_waits_for_a_join() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = three_units(&kit).await;
            assert!(followed(&mut host).await.1.is_err());
            support::new_work(&mut host, support::joining());
            let agent = Session::Place(Some(PLACE.to_owned()));
            let asked = retry(&mut host, &agent, Named::Unit("second"), None, None).await;
            let answer = asked.unwrap().returned(&host);
            let says = "second is tried again. Now it waits for this drive to join a cloud";
            assert!(answer.text().starts_with(says), "{}", answer.text());
            let retried = "v1.WorkRetryRequested";
            assert!(logged(&kit).await.iter().any(|event| event == retried));

            let launches = world.calls("launch");
            assert!(followed(&mut host).await.1.is_err());
            assert_eq!(world.calls("launch"), launches);
            let shown = status(&mut host).await.unwrap().text();
            let line = "queued second waits for this drive to join a cloud";
            assert!(shown.contains(line), "{shown}");
        });
    }

    /// Words for the next try that hold a secret are refused by their place, and
    /// nothing is written.
    #[test]
    fn words_that_hold_a_secret() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, _) = three_units(&kit).await;
            let _ = followed(&mut host).await;
            let before = logged(&kit).await;
            let agent = Session::Place(Some(support::PLACE.to_owned()));
            let words = support::with_a_secret();
            let given = Named::Unit("second");
            let asked = retry(&mut host, &agent, given, None, Some(&words)).await;
            let Err(Refused::Secret(found)) = asked else {
                panic!("the words are taken");
            };
            assert_eq!((found.field.as_str(), found.line), ("/words", 1));
            assert_eq!(logged(&kit).await, before);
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
            let answer = asked.unwrap().returned(&host);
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
            let answer = dropped.unwrap().returned(&host);
            let launch = launch_id("local", WorkType::Bolt, &id(0xb1), 1);
            assert_eq!(answer.json["launch"], launch);
            assert_eq!(state(&host).await, BoltState::Dropped);
        });
    }

    /// On a drive with no cloud, whose flume does not run, a bolt whose place was
    /// dropped stands in the status by what the plan holds, in one line with both
    /// commands.
    #[test]
    fn a_bolt_whose_place_was_dropped_with_no_cloud() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, ..) = three_units(&kit).await;
            host.run = Box::new(Scripted::default());
            starts_bolt(&host, 1, 1).await;
            let dropped = of_first_launch(json!({
                "outcome": "dropped", "words": null,
                "branch": null, "revision": null, "head": null, "seq": 7,
            }));
            support::write(&host, "v1.WorkAttemptFinished", dropped).await;
            let shown = status(&mut host).await.unwrap();
            let named = format!("--bolt the-bolt --repository {}", support::ROLLWAY);
            let line = format!(
                "came back bolt/the-bolt its place was dropped; try it again: \
                 rollway retry {named}, or drop it: rollway drop {named}"
            );
            assert!(shown.text().contains(&line), "{}", shown.text());
            let waiting = shown.json["waiting"].as_array().unwrap();
            let waits = waiting.iter().map(|each| each["change"].as_str().unwrap());
            assert_eq!(waits.collect::<Vec<_>>(), ["came_back"]);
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
        dropped.map(|written| written.returned(host))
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
            (Meanwhile::Joins, "and where none is at work: rollway host"),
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
                let is_gone = refusal.words.contains("rollway host");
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
                "rollway host",
            ] {
                assert!(why.contains(part), "{part}: {why}");
            }
            assert_eq!(state(&host).await, BoltState::Open);
        });
    }

    /// The drop of a bolt names the launch of its start, or the one that brought
    /// it back, and none for a bolt that never started, whatever place a person
    /// launched under its name. flume's records are not read for it.
    #[test]
    fn the_launch_of_a_bolts_drop() {
        #[derive(Clone, Copy, PartialEq)]
        enum Has {
            Started,
            NeverStarted,
            ComeBack,
        }
        for has in [Has::Started, Has::NeverStarted, Has::ComeBack] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world, key) = three_units(&kit).await;
                match has {
                    Has::Started => starts_bolt(&host, 1, 1).await,
                    Has::NeverStarted => {
                        launched(&world, None);
                    }
                    Has::ComeBack => {
                        starts_bolt(&host, 1, 1).await;
                        support::write(&host, "v1.WorkAttemptFinished", refused_bolt()).await;
                    }
                }
                let dropped = drop(&mut host, Named::Bolt("the-bolt"), None, Some(&key)).await;
                let answer = dropped.unwrap().returned(&host);
                let launch = (has != Has::NeverStarted).then(|| launch_of_bolt(1, 1));
                assert_eq!(answer.json["launch"], json!(launch));
                assert_eq!(state(&host).await, BoltState::Dropped);
                assert_eq!(world.calls("launches"), Vec::<Vec<String>>::new());
            });
        }
    }

    /// flume launches the place of `the-bolt` by the id `launch`, or with none,
    /// as a person or an older Rollway asks for it.
    fn launched(world: &World, launch: Option<String>) {
        let launch = flume::Launch {
            kind: "rollway/bolt".into(),
            name: "the-bolt".into(),
            id: launch,
            ..flume::Launch::default()
        };
        flume::launch(world, &launch).unwrap();
    }

    /// A bolt that an older Rollway launched, whose merge is asked for and whose
    /// start is not in the plan yet: the drop is refused with the command that
    /// writes the start, and after that pass it takes the ask back.
    #[test]
    fn a_drop_of_a_bolt_with_an_ask_and_no_start() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            {
                let mut state = world.0.lock().unwrap();
                state.merges = true;
                // Where the merge of `first` left the bolt's branch.
                state.head = Some(A);
            }
            host.run = Box::new(world.clone());
            let first = unit(&id(0xc1), Some(&id(0xb1)), "first", &[]);
            approved(
                &host,
                id(0xa1),
                &[made_bolt(&id(0xb1), "the-bolt")],
                &[first],
            )
            .await;
            let launch = launch_of_bolt(1, 1);
            launched(&world, Some(launch.clone()));
            run::scripts::starts(&host, 1, "bolt/the-bolt").await;
            let merged = json!({
                "unit": id(0xc1), "revision": A, "branch": "bolt/the-bolt",
                "at": support::NOW, "seq": 2,
            });
            support::write(&host, "v1.UnitMerged", merged).await;
            let ask = json!({
                "bolt": id(0xb1), "launch": launch, "request_number": 1,
                "head": A, "at": support::NOW,
            });
            support::write(&host, "v1.BoltMergeRequested", ask).await;
            flume::merge(&world, "local", &launch, 1, Some(A)).unwrap();
            world.goes("bolt--the-bolt", &[queued("1", json!("under_test"))]);
            world.0.lock().unwrap().withdrawn = vec![withdrawn()];

            let refused = dropped(&kit, &mut host).await;
            let Err(Refused::Words(why)) = refused else {
                panic!("{refused:?}");
            };
            for part in ["nothing is dropped", "a run writes it: rollway run"] {
                assert!(why.contains(part), "{part}: {why}");
            }
            assert_eq!(state(&host).await, BoltState::Open);
            assert_eq!(world.calls("merge").len(), 1);

            run::run(&mut host, None).await.unwrap();
            let answer = dropped(&kit, &mut host).await.unwrap();
            assert_eq!(answer.json["merge"]["taken_back"], true);
            assert_eq!(answer.json["launch"], launch);
            assert_eq!(state(&host).await, BoltState::Dropped);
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
        /// What the store made of the write.
        written: Arc<Mutex<Option<Result<Reached, WriteError>>>>,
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
                    runtime.unwrap().block_on(store.write(&event))
                });
                *self.written.lock().unwrap() = Some(write.join().unwrap());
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
    /// The unit that flume is asked for then has started, so the rules refuse a
    /// removal of it that comes alone, with no end of its launch before it, and it
    /// goes on.
    #[test]
    fn work_dropped_while_a_pass_launches() {
        let second = || json!({"type": "unit", "id": id(0xc2)});
        let first = || json!({"type": "unit", "id": id(0xc1)});
        let other = || json!({"type": "bolt", "id": id(0xb2)});
        for (at, work, starts, says) in [
            (
                "first",
                second(),
                vec!["first", "third"],
                Some("not_started"),
            ),
            ("first", first(), vec!["first", "second", "third"], None),
            ("the-bolt", other(), vec!["first", "second"], Some("bolts")),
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
                let written = Arc::default();
                host.run = Box::new(Meantime {
                    world: world.clone(),
                    folders: folders(&kit),
                    at,
                    event: Mutex::new(Some(event)),
                    written: Arc::clone(&written),
                });
                let answer = run::run(&mut host, None).await.unwrap();
                let started = answer.json["started"].as_array().unwrap().iter();
                let started: Vec<&str> =
                    started.map(|each| each["name"].as_str().unwrap()).collect();
                assert_eq!(started, starts, "{}", answer.text());
                let launched = world.launched();
                let count = match says {
                    Some("bolts") => 3,
                    Some(_) => 4,
                    None => 5,
                };
                assert_eq!(launched.len(), count, "{launched:?}");
                let written = written.lock().unwrap().take().unwrap();
                match says {
                    Some(says) => {
                        written.unwrap();
                        let said = answer.json[says].to_string();
                        let part = "it was dropped from the plan before flume was asked for it";
                        assert!(said.contains(part), "{said}");
                    }
                    None => {
                        let Err(WriteError::Refused { refusal, .. }) = written else {
                            panic!("{written:?}")
                        };
                        assert_eq!(refusal.rule, Rule::UnitNotQueued);
                        let (standing, _) = host.store.read().await.unwrap();
                        let first = standing.plan.unit(&id(0xc1)).unwrap();
                        assert_eq!(first.state, UnitState::Started);
                    }
                }
                // A later pass finds nothing more of it.
                run::run(&mut host, None).await.unwrap();
                assert_eq!(world.launched(), launched);
            });
        }
    }

    /// flume refuses the launches of two units in one pass, and another command
    /// ends the first one's try meanwhile, so the rules refuse its end: the
    /// second unit's end is written all the same, and the first alone is named
    /// as not recorded.
    #[test]
    fn two_refusals_one_that_the_store_does_not_take() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
            let units = [
                unit(&first, Some(&bolt), "first", &[]),
                unit(&second, Some(&bolt), "second", &[]),
            ];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let end = json!({
                "work": {"type": "unit", "id": first},
                "launch": launch_id("local", WorkType::Unit, &first, 1),
                "outcome": "refused", "words": "Another command's words.",
                "branch": null, "revision": null, "head": null, "seq": null,
                "at": support::NOW,
            });
            let end = Event::write(v1::WorkAttemptFinished::NAME, end).unwrap();
            let world = World::default();
            world.0.lock().unwrap().unknown = Some("change");
            let written = Arc::default();
            host.run = Box::new(Meantime {
                world,
                folders: folders(&kit),
                at: "second",
                event: Mutex::new(Some(end)),
                written: Arc::clone(&written),
            });
            let answer = run::run(&mut host, None).await.unwrap();
            written.lock().unwrap().take().unwrap().unwrap();

            let unrecorded = answer.json["unrecorded"].as_array().unwrap();
            let [named] = &unrecorded[..] else {
                panic!("{unrecorded:?}")
            };
            assert_eq!(named["name"], "first");
            let (standing, _) = host.store.read().await.unwrap();
            let words = |id: &str| standing.came_back(id).unwrap().words.clone().unwrap();
            assert_eq!(words(&first), "Another command's words.");
            assert_eq!(words(&second), "flume knows no kind change");
            let back = answer.json["came_back"].as_array().unwrap().iter();
            let back: Vec<_> = back.map(|each| each["unit"].clone()).collect();
            assert_eq!(back, ["second"]);
        });
    }

    /// A member drops a unit whose launch flume never confirmed, and two queued
    /// units wait for it: the key's holder reads, before the key signs, that the
    /// launch is taken back and which units go with it, and the answer says so too.
    #[test]
    fn a_drop_that_takes_a_launch_back_and_what_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, _) = three_units(&kit).await;
            let keys = SoftKeys::default();
            let key = kit.state().join("id_ed25519_sk");
            keys.make(&key, Made::Ed25519Sk);
            host.keys = Box::new(keys.clone());
            // No answer is scripted, so flume does not run.
            host.run = Box::new(Scripted::default());
            starts(&host, 1, "bolt/the-bolt").await;
            let dropped = drop(&mut host, Named::Unit("first"), None, Some(&key)).await;
            let answer = dropped.unwrap().returned(&host);
            for said in [flat(&keys.told()), flat(&answer.text())] {
                for part in [
                    "these wait for it and go with it: second, third",
                    "Flume never confirmed its launch, so the launch is taken back.",
                ] {
                    assert!(said.contains(part), "{part}: {said}");
                }
            }
            assert_eq!(answer.json["dependents"], json!([id(0xc2), id(0xc3)]));
            let (standing, _) = host.store.read().await.unwrap();
            let states = standing.plan.units.iter().map(|unit| unit.state);
            assert_eq!(states.collect::<Vec<_>>(), [UnitState::Dropped; 3]);
        });
    }

    /// A member drops the one unit of a bolt, whose launch flume never confirmed,
    /// and the one unit of another bolt waits for its work to run: the key's holder
    /// reads that the launch is taken back and that both bolts close, and the
    /// answer names both.
    #[test]
    fn a_drop_that_takes_a_launch_back_and_closes_two_bolts() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let key = kit.state().join("id_ed25519_sk");
            keys.make(&key, Made::Ed25519Sk);
            host.keys = Box::new(keys.clone());
            // No answer is scripted, so flume does not run.
            host.run = Box::new(Scripted::default());
            let (bolt, other, first) = (id(0xb1), id(0xb2), id(0xc1));
            let mut waits = unit(&id(0xc2), Some(&other), "second", &[]);
            waits["waits"] = json!([{
                "type": "channel", "unit": first, "repository": support::ROLLWAY,
                "component": "rollway", "channel": "stable",
            }]);
            let units = [unit(&first, Some(&bolt), "first", &[]), waits];
            let bolts = [
                made_bolt(&bolt, "the-bolt"),
                made_bolt(&other, "other-bolt"),
            ];
            approved(&host, id(0xa1), &bolts, &units).await;
            starts(&host, 1, "bolt/the-bolt").await;
            let dropped = drop(&mut host, Named::Unit("first"), None, Some(&key)).await;
            let answer = dropped.unwrap().returned(&host);
            for said in [flat(&keys.told()), flat(&answer.text())] {
                for part in [
                    format!("Your drop closes bolt the-bolt of {}", support::ROLLWAY),
                    format!("Your drop closes bolt other-bolt of {}", support::ROLLWAY),
                    "so the launch is taken back.".to_owned(),
                ] {
                    assert!(said.contains(&part), "{part}: {said}");
                }
            }
            let closed = answer.json["closed_bolts"].as_array().unwrap().iter();
            let closed: Vec<&Value> = closed.map(|closed| &closed["bolt"]).collect();
            assert_eq!(closed, [&json!(bolt), &json!(other)]);
        });
    }

    /// On a drive with the cloud the broker takes an offer back, so the rules
    /// refuse the drop of a started unit: no key signs, and flume is asked
    /// nothing.
    #[test]
    fn a_started_unit_dropped_on_a_drive_with_the_cloud() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let _cloud = support::with_the_cloud(&kit, &mut host).await;
            let keys = SoftKeys::default();
            let key = kit.state().join("id_ed25519_sk");
            keys.make(&key, Made::Ed25519Sk);
            host.keys = Box::new(keys.clone());
            let flume = Scripted::default();
            host.run = Box::new(flume.clone());
            let bolt = id(0xb1);
            let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            starts(&host, 1, "bolt/the-bolt").await;
            let refused = drop(&mut host, Named::Unit("first"), None, Some(&key)).await;
            let Err(Refused::Rules(refusal)) = refused else {
                panic!("{refused:?}")
            };
            assert_eq!(refusal.rule, Rule::UnitNotQueued);
            assert_eq!(keys.signatures(), 0);
            assert_eq!(flume.calls().len(), 0);
        });
    }

    /// A key that a member's hand does not touch in time.
    struct Untouched(PublicKey);

    impl Keys for Untouched {
        fn signer(&self, _: &Key) -> Result<Box<dyn Signer + '_>, SignError> {
            Ok(Box::new(Untouched(self.0.clone())))
        }
    }

    impl Signer for Untouched {
        fn public_key(&self) -> &PublicKey {
            &self.0
        }

        fn sign(&self, _: &str, _: &[u8]) -> Result<String, SignError> {
            Err(SignError::NotSigned {
                program: "ssh-keygen".into(),
                why: "no hand touched it".to_owned(),
            })
        }

        fn tell(&self, _: &str) {}
    }

    /// Where the member's key does not sign, the launch is not taken back
    /// either: the log is as it was, and the unit is still started.
    #[test]
    fn a_drop_whose_key_does_not_sign() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, key) = three_units(&kit).await;
            let public = SoftKeys::default().make(&key, Made::Ed25519Sk);
            host.keys = Box::new(Untouched(public));
            host.run = Box::new(Scripted::default());
            starts(&host, 1, "bolt/the-bolt").await;
            let before = support::events(&kit).await;
            let refused = drop(&mut host, Named::Unit("first"), None, Some(&key)).await;
            let Err(Refused::Words(why)) = refused else {
                panic!("{refused:?}")
            };
            assert!(why.contains("no hand touched it"), "{why}");
            assert_eq!(support::events(&kit).await, before);
            let (standing, _) = host.store.read().await.unwrap();
            let first = standing.plan.unit(&id(0xc1)).unwrap();
            assert_eq!(first.state, UnitState::Started);
        });
    }

    /// A bolt dropped goes with each unit of it that is queued or came
    /// back, and the answer names the command that gives up its place.
    #[test]
    fn a_bolt_dropped() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, key) = three_units(&kit).await;
            let _ = followed(&mut host).await;
            let dropped = drop(&mut host, Named::Bolt("the-bolt"), None, Some(&key)).await;
            let answer = dropped.unwrap().returned(&host);
            for part in ["second, third", "flume drop bolt--the-bolt"] {
                assert!(answer.text().contains(part), "{part}: {}", answer.text());
            }
            let launch = launch_id("local", WorkType::Bolt, &id(0xb1), 1);
            assert_eq!(answer.json["launch"], launch);
            let reads = world.calls("launches").len();
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(said, "");
            assert!(outcome.unwrap().starts_with("done: "));
            // No launch was taken back, so nothing is looked for once more.
            assert_eq!(world.calls("launches").len(), reads + 1);
        });
    }

    /// A bolt dropped takes the one unit of another bolt that waits for its
    /// work to run, and the answer names the other bolt as closed with it.
    #[test]
    fn a_bolt_dropped_that_leaves_nothing_of_another() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            host.run = Box::new(World::default());
            let keys = SoftKeys::default();
            let key = kit.state().join("id_ed25519_sk");
            keys.make(&key, Made::Ed25519Sk);
            host.keys = Box::new(keys);
            let (bolt, other, first) = (id(0xb1), id(0xb2), id(0xc1));
            let mut waits = unit(&id(0xc2), Some(&other), "second", &[]);
            waits["waits"] = json!([{
                "type": "installation", "unit": first, "repository": support::ROLLWAY,
                "component": "rollway", "installation": "production", "soak_seconds": null,
            }]);
            let units = [unit(&first, Some(&bolt), "first", &[]), waits];
            let bolts = [
                made_bolt(&bolt, "the-bolt"),
                made_bolt(&other, "other-bolt"),
            ];
            approved(&host, id(0xa1), &bolts, &units).await;
            let dropped = drop(&mut host, Named::Bolt("the-bolt"), None, Some(&key)).await;
            let answer = dropped.unwrap().returned(&host);
            let named = format!(
                "Your drop closes bolt other-bolt of {}: nothing of it is left.",
                support::ROLLWAY
            );
            let said = flat(&answer.text());
            assert!(said.contains(&named), "{said}");
            let closed = answer.json["closed_bolts"].as_array().unwrap();
            let [closed] = &closed[..] else {
                panic!("{closed:?}")
            };
            assert_eq!(closed["bolt"], other);
            assert_eq!(closed["name"], "other-bolt");
            assert_eq!(closed["repository"], support::ROLLWAY);
            let (standing, _) = host.store.read().await.unwrap();
            assert!(standing
                .plan
                .bolts
                .iter()
                .all(|bolt| bolt.state == BoltState::Dropped));
        });
    }

    /// A bolt that has not started has no place, so a drop of it names none,
    /// also where flume holds one of its name.
    #[test]
    fn a_bolt_dropped_before_it_started() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, key) = three_units(&kit).await;
            let folder = std::path::Path::new("/clones/rollway");
            let held = flume::status(&world, folder, "bolt--the-bolt").unwrap();
            assert!(held.is_some());
            let dropped = drop(&mut host, Named::Bolt("the-bolt"), None, Some(&key)).await;
            let answer = dropped.unwrap().returned(&host);
            assert!(!answer.text().contains("flume drop"), "{}", answer.text());
            assert_eq!(answer.json["give_up"], Value::Null);
        });
    }

    /// A drop that is refused for the ask for the bolt's merge says how the bolt goes
    /// on: by a resident that the person starts, or by the one that runs.
    #[test]
    fn a_refused_drop_while_the_resident_runs() {
        let landed = "it has landed; ";
        let unsure = "go on with: rollway drop --bolt the-bolt --repository boomdrivedev/rollway; or keep the bolt";
        for (lands, is_kept, words) in [
            (true, false, format!("{landed}go on with: rollway host")),
            (
                true,
                true,
                format!("{landed}Rollway goes on with it by itself. See it: rollway run --follow"),
            ),
            (
                false,
                false,
                format!("{unsure}, and have its merge asked for again where the ask was taken back: rollway host"),
            ),
            (
                false,
                true,
                format!("{unsure}: Rollway goes on with it by itself. See it: rollway run --follow"),
            ),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = under_test(&kit, true).await;
                {
                    let mut state = world.0.lock().unwrap();
                    state.landed = lands.then_some(B);
                    state.pending = if lands { 0 } else { usize::MAX };
                }
                let _resident = match is_kept {
                    true => Some(support::resident(&host).await),
                    false => None,
                };
                let refused = dropped(&kit, &mut host).await;
                let Err(Refused::Words(why)) = refused else {
                    panic!("{refused:?}");
                };
                assert!(why.ends_with(&words), "{why}");
            });
        }
    }
}
