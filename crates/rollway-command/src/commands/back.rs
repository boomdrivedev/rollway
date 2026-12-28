//! Work that came back, and the two answers that it waits for: `rollway
//! retry` tries a unit again with what is known, and `rollway drop --unit`
//! or `--bolt` takes work out of the plan
//! (a-unit-that-came-back-is-tried-again-or-dropped).
//!
//! A retry changes nothing that a member approved, so it has no signature: a
//! member asks for it, or an agent with its place. A drop is a member's act
//! alone, signed on the host by their security key. It takes each queued
//! unit that waits for the dropped one with it, and names each before the
//! key signs. A dropped bolt whose merge is asked for has the ask taken back
//! first, and stays in the plan where the merge came before that
//! ([`super::bolts::take_ask_back`]). On a drive with no cloud each then starts the drive's run in
//! the background, as an approval does ([`super::watch`]).

use std::path::Path;

use livestore_schema::Event as _;
use rollway_rules::act::{Work, WorkType};
use rollway_rules::signed::made;
use rollway_rules::{judge, launch_id, Act, Bolt, BoltState, Standing, Unit};
use serde_json::{json, Value};

use super::bolts::TakenBack;
use super::follow::{Change, What};
use super::start::Session;
use super::watch::Written;
use super::{
    bolt_named, bolts, moment, next_command, policy, signing, time_of_day, waits_for_cloud, Answer,
    Host, Refused, FOLLOW, STATUS,
};
use crate::draft::is_id;
use crate::events::{v5, Event};
use crate::ledger;
use crate::sign;
use crate::store::drive_store::Reached;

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

/// Asks for the unit that `given` names, of `repository` where one is given,
/// to be tried again, with `words` for its next try, as the person or as the
/// place of `session`.
pub async fn retry(
    host: &mut Host,
    session: &Session,
    given: &str,
    repository: Option<&str>,
    words: Option<&str>,
) -> Result<Written, Refused> {
    let read = host
        .store
        .reading(|reading| reading.judged().and_then(|()| reading.standing()));
    let read = read.await;
    let standing = read.map_err(Refused::Words)?;
    let unit = unit_named(&standing, given, repository)?;
    let words = words.map(str::trim).filter(|words| !words.is_empty());
    let last = standing.tries(&unit.id).last();
    let next = launch_id(host.store.drive().as_str(), WorkType::Unit, &unit.id, 1);
    let mut args = json!({
        "work": {"type": "unit", "id": unit.id},
        "launch": last.map_or(next, |last| last.launch.clone()),
        "words": words,
        "member": null,
        "place": null,
        "request_number": null,
        "at": moment((host.clock)()),
    });
    judged(&standing, v5::WorkRetryRequested::NAME, &args)?;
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
    let event = Event::write(v5::WorkRetryRequested::NAME, args.clone())
        .map_err(|refused| Refused::Words(format!("the retry is refused: {refused}")))?;
    host.store.write(&event).await?;
    let answer = Answer {
        text: format!("{} is tried again.\n", unit.name),
        json: args,
    };
    Ok(goes_on(host, answer).await)
}

/// What a drop takes out of the plan, as its command names it.
#[derive(Clone, Copy, Debug)]
pub enum Dropping<'a> {
    Unit(&'a str),
    Bolt(&'a str),
}

/// Drops the work that `given` names, of `repository` where one is given,
/// with each unit that goes with it, signed by the key `key`, else by the
/// key of Rollway's settings.
pub async fn drop(
    host: &mut Host,
    given: Dropping<'_>,
    repository: Option<&str>,
    key: Option<&Path>,
) -> Result<Written, Refused> {
    let read = host
        .store
        .reading_to_sign(|reading| Ok((reading.head()?, reading.entered()?)));
    let (head, entered) = read.await.map_err(Refused::Words)?;
    let (standing, acts) = (&head.standing, &head.acts);
    let (work, named, launch, bolt) = match given {
        Dropping::Unit(given) => {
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
        Dropping::Bolt(given) => {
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
                launch_of(host, &bolt, since.map_or("", String::as_str))?,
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
        v5::WorkRemoved::NAME,
        &act.map_err(Refused::Words)?,
    )?;

    let signer = signing::signer(host, key, "the drop").await?;
    let maker = acts.maker(Some(signer.public_key()));
    let args = made(standing, "WorkRemoved", own(&signed_at), &maker).map_err(Refused::Words)?;
    let dependents = standing.dependents(&work);
    let dependents = dependents.iter().filter_map(|id| standing.plan.unit(id));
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
    let words = format!("This drops {named}; {with}.{last} Your key signs it now.\n");
    let removal = (v5::WorkRemoved::NAME, args);
    let event = signing::signed(signer.as_ref(), &head, &[], removal, &words, "the drop")?;
    let whole = bolt.as_ref().filter(|_| work.kind == WorkType::Bolt);
    let mut taken = match whole {
        Some(bolt) => asked_back(host, bolt).await?,
        None => None,
    };
    let reached = host.store.write(&event).await?;
    if let Some(bolt) = whole {
        taken = bolts::take_later_ask_back(host, bolt, taken).await;
    }

    let mut args = event.args();
    args["key"] = json!(sign::fingerprint(signer.public_key()));
    let time = time_of_day((host.clock)(), host.offset);
    if reached == Reached::Waits {
        let act = format!("The drop of {named}, of {time},");
        let next = next_command(host, STATUS);
        return Ok(Written::alone(waits_for_cloud(&act, next, args)));
    }
    let mut text = format!("Dropped, signed at {time}: {named}; {with}.{last}\n");
    if let Some(taken) = taken {
        text.push_str(&format!("Of its merge: {}.\n", taken.words()));
        args["merge"] = taken.json();
    }
    let is_over = |bolt: &&Bolt| {
        let held = after.plan.bolt(&bolt.bolt);
        held.is_some_and(|held| held.state == BoltState::Dropped)
    };
    if let Some(bolt) = bolt.as_ref().filter(is_over) {
        // Its place is flume's, and holds what no plan asks for any more.
        if let Some(command) = bolts::dropped(host, bolt) {
            text.push_str(&format!("Its place still stands; give it up: {command}\n"));
            args["give_up"] = json!(command);
        }
    }
    Ok(goes_on(host, Answer { text, json: args }).await)
}

/// Takes back the ask for the merge of `bolt` before its drop is written, and
/// gives what became of it, or none where none stood. The drop is refused
/// where the bolt landed first, and where flume does not say whether it did.
async fn asked_back(host: &Host, bolt: &Bolt) -> Result<Option<TakenBack>, Refused> {
    let taken = bolts::take_ask_back(host, bolt).await;
    let next = |what: &str| next_command(host, what);
    let (words, next) = match taken.map_err(Refused::Words)? {
        Some(taken @ TakenBack::TooLate) => (taken.words(), next(FOLLOW)),
        Some(taken @ TakenBack::Unsure) => {
            let again = format!(
                "rollway drop --bolt {} --repository {}",
                bolt.name, bolt.repository
            );
            (taken.words(), next(&again))
        }
        taken => return Ok(taken),
    };
    Err(Refused::Words(format!(
        "nothing is dropped, for bolt {}: {words}; go on with: {next}",
        bolt.name
    )))
}

/// The launch whose end a drop of `bolt`, in the plan since `since`, answers:
/// its last by flume's records, or none where it had none.
fn launch_of(host: &Host, bolt: &Bolt, since: &str) -> Result<Option<String>, Refused> {
    if host.store.syncing().is_some() {
        return Err(Refused::Words(
            "the drive's broker launches its bolts, so a bolt is dropped where the broker runs"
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
/// the key of Rollway's settings for (who-signed-is-read-from-the-key).
async fn person(host: &Host) -> Result<String, Refused> {
    let signer = policy::signer(host, "no one asks for the retry")?;
    let key = signer.public_key();
    let ledger = host.store.ledger().await;
    ledger::member(&*ledger, key, "give --place to ask as a place").map_err(Refused::Words)
}

#[cfg(test)]
mod tests {
    use std::future::pending;
    use std::path::PathBuf;

    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::follow::follow;
    use crate::commands::follow::world::{
        queued, screen, under_test, withdrawn, works, Step, World,
    };
    use crate::commands::run;
    use crate::commands::status::status;
    use crate::commands::support::{self, approved, id, logged, made_bolt, unit, PLACE};
    use crate::commands::Outcome;
    use crate::ledger::given::member_of;
    use crate::sign::soft::{Made, SoftKeys};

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
        let said = told.iter().map(|each| each.text.clone()).collect();
        let outcome = match outcome {
            Ok(answer) => Ok(answer.text),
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
            assert!(said.ends_with(&format!("came back {BACK}\n")), "{said}");
            let words = outcome.unwrap_err();
            let left = BACK.replacen("  ", ": ", 1);
            let left = format!("only a person can take the plan further, and this is left:\n  {left}\n  third: it waits for second\n");
            assert!(words.starts_with(&left), "{words}");
            assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());

            let shown = status(&mut host).await.unwrap();
            let expected = format!("came back {BACK}\nqueued    third  waits for second\n");
            assert_eq!(shown.text, expected);
            assert_eq!(shown.json["waiting"][0]["change"], "came_back");

            let dropped = drop(&mut host, Dropping::Unit("second"), None, Some(&key)).await;
            let answer = dropped.unwrap().returned();
            assert!(
                answer
                    .text
                    .contains("these wait for it and go with it: third"),
                "{}",
                answer.text
            );
            let steps = [queued("3", json!("under_test")), Step::Lands(B)];
            world.goes("bolt--the-bolt", &steps);
            let (said, outcome) = followed(&mut host).await;
            assert!(said.contains("landed    bolt/the-bolt"), "{said}");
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
            let asked = retry(&mut host, &agent, "second", None, words).await;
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
            let again = retry(&mut host, &agent, "second", None, None).await;
            assert!(matches!(again, Err(Refused::NotFound { .. })), "{again:?}");
        });
    }

    /// The retry of a person names the member of the key of Rollway's
    /// settings, which signs nothing, and is refused where the ledger holds
    /// the key for no member. An agent with no place's id is refused.
    #[test]
    fn who_asks_for_a_retry() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, key) = three_units(&kit).await;
            let _ = followed(&mut host).await;
            let nobody = Session::Place(None);
            let refused = retry(&mut host, &nobody, "second", None, None).await;
            assert!(matches!(refused, Err(Refused::InvalidInput(_))));
            let folder = kit.state().join("config");
            std::fs::create_dir_all(folder.join("rollway")).unwrap();
            let set = |key: &Path| {
                let settings = format!("[key]\npath = {:?}\n", key.to_str().unwrap());
                std::fs::write(folder.join("rollway/config.toml"), settings).unwrap();
            };
            host.vars.xdg_config_home = Some(folder.clone());
            // The ledger holds the first four keys that a test makes.
            let keys = SoftKeys::default();
            let paths = (1..=5).map(|seed| kit.state().join(format!("key-{seed}")));
            let paths: Vec<PathBuf> = paths.collect();
            for path in &paths {
                keys.make(path, Made::Ed25519Sk);
            }
            let of_a_member = std::mem::replace(&mut host.keys, Box::new(keys));
            set(&paths[4]);
            let refused = retry(&mut host, &Session::Person, "second", None, None).await;
            let Err(Refused::Words(why)) = refused else {
                panic!("a key of no member asked for the retry");
            };
            assert!(why.contains("for no member"), "{why}");

            host.keys = of_a_member;
            set(&key);
            let asked = retry(&mut host, &Session::Person, "second", None, None).await;
            let answer = asked.unwrap().returned();
            assert_eq!(answer.json["member"], member_of(1));
            assert_eq!(logged(&kit).await.pop().unwrap(), "v5.WorkRetryRequested");
        });
    }

    /// A member drops `the-bolt`, whose merge is under test, with a key made
    /// in software.
    async fn dropped(kit: &Kit, host: &mut Host) -> Result<Answer, Refused> {
        let keys = SoftKeys::default();
        let key = kit.state().join("id_ed25519_sk");
        keys.make(&key, Made::Ed25519Sk);
        host.keys = Box::new(keys);
        let dropped = drop(host, Dropping::Bolt("the-bolt"), None, Some(&key)).await;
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
                    answer.text.contains("taken back in time"),
                    "{}",
                    answer.text
                );
                assert_eq!(answer.json["merge"]["taken_back"], true);
                assert_eq!(state(&host).await, BoltState::Dropped);
                let logged = logged(&kit).await;
                assert!(logged.contains(&"v5.BoltMergeCancelRequested".to_owned()));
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

    /// With a flume that knows no `flume merge`, the drop says that the ask
    /// stands.
    #[test]
    fn a_bolt_dropped_whose_ask_has_no_number() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = under_test(&kit, false).await;
            assert_eq!(world.calls("retry").len(), 1);
            let answer = dropped(&kit, &mut host).await.unwrap();
            assert!(answer.text.contains("it can still land"), "{}", answer.text);
            assert_eq!(answer.json["merge"]["taken_back"], false);
            assert_eq!(world.calls("merge").len(), 0);
            assert_eq!(state(&host).await, BoltState::Dropped);
        });
    }

    /// A bolt dropped goes with each unit of it that is queued or came
    /// back, and the answer names the command that gives up its place.
    #[test]
    fn a_bolt_dropped() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, key) = three_units(&kit).await;
            let _ = followed(&mut host).await;
            let dropped = drop(&mut host, Dropping::Bolt("the-bolt"), None, Some(&key)).await;
            let answer = dropped.unwrap().returned();
            for part in ["second, third", "flume drop bolt--the-bolt"] {
                assert!(answer.text.contains(part), "{part}: {}", answer.text);
            }
            let launch = launch_id("local", WorkType::Bolt, &id(0xb1), 1);
            assert_eq!(answer.json["launch"], launch);
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(said, "");
            assert!(outcome.unwrap().starts_with("done: "));
        });
    }
}
