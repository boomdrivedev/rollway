//! How the work of the plan stands now: where flume says that each started unit stands,
//! and the merge of each bolt whose units have ended, with what each waits for and since
//! when (each-wait-names-whom-or-what-it-waits-on). Each command that shows the plan
//! takes it from here, so that no two of them differ.

use std::collections::BTreeMap;

use rollway_rules::long_waits::{For, MadeBy, Since, Waits, WaitsOn};
use rollway_rules::{Bolt, Standing, Unit, UnitState};

use super::bolts::{self, OfMerge, Stands, Unanswered};
use super::run::Clones;
use super::unit::word_for;
use super::{next_command, Host};
use crate::store::drive_store::{Reading, Runs, WaitedSince};
use crate::store::tables::PassedOver;

/// What the store holds beside the plan by which its work is read.
pub(super) struct Read {
    pub(super) runs: Runs,
    pub(super) since: WaitedSince,
    pub(super) over: Vec<PassedOver>,
}

impl Read {
    pub(super) fn of(reading: &Reading<'_>) -> Result<Read, String> {
        Ok(Read {
            runs: reading.runs()?,
            since: reading.waited_since()?,
            over: reading.passed_over()?,
        })
    }
}

/// Where the work of the plan stands.
#[derive(Debug, Default)]
pub(super) struct StandingNow {
    /// Where flume says that a started unit or an ended bolt stands, by its id.
    pub(super) stands: BTreeMap<String, Stands>,
    /// What each unit and each bolt waits for, by its id.
    pub(super) waits: BTreeMap<String, Waits>,
    /// Whether flume was slow, so that `stands` lacks what it did not say.
    pub(super) is_slow: bool,
}

impl StandingNow {
    /// Why it is not known where the unit or the bolt `id` stands, or none.
    pub(super) fn not_known(&self, id: &str) -> Option<&str> {
        self.stands.get(id)?.not_known.as_deref()
    }
}

/// How each unit and each open bolt of `standing` stands, of which the store holds `read`.
pub(super) fn gathered(host: &Host, standing: &Standing, read: &Read) -> StandingNow {
    let units: Vec<&Unit> = standing.plan.units.iter().collect();
    let bolts: Vec<&Bolt> = standing.plan.bolts.iter().collect();
    of_work(host, standing, read, &units, &bolts)
}

/// How `units` and `bolts` of `standing` stand, flume being asked of the bolts first and
/// then of the units in their order. Once a place's one line gets no answer in time, no
/// other is asked for. On a drive with the cloud, which runs its work itself, neither
/// flume nor sluice is asked. A run's places belong to the drive, so no window is told of
/// a read.
pub(super) fn of_work(
    host: &Host,
    standing: &Standing,
    read: &Read,
    units: &[&Unit],
    bolts: &[&Bolt],
) -> StandingNow {
    let mut now = StandingNow::default();
    if host.store.syncing().is_some() {
        return now;
    }
    let (mut clones, mut unanswered) = (Clones::default(), Unanswered::of(host));
    let plan = &standing.plan;
    let ended = bolts
        .iter()
        .filter(|bolt| bolt.is_open() && !bolt.came_back && plan.has_ended_units(&bolt.bolt));
    for bolt in ended {
        let of = OfMerge::of(&read.runs, &bolt.bolt);
        let stands = bolts::merge_stands(host, bolt, of, &mut clones, &mut unanswered);
        now.stands.insert(bolt.bolt.clone(), stands);
    }
    let started = units.iter().filter(|unit| unit.state == UnitState::Started);
    for unit in started {
        let stands = bolts::unit_stands(&*host.run, unit, &mut clones, &mut unanswered);
        now.stands.insert(unit.id.clone(), stands);
    }
    now.is_slow = unanswered.is_any();
    for unit in units {
        let wait = now
            .stands
            .get(&unit.id)
            .and_then(|stands| stands.wait.clone());
        let show = || shows(host, standing, read, unit);
        let wait = wait.map(|wait| with_show(wait, show));
        now.waits.extend(wait.map(|wait| (unit.id.clone(), wait)));
    }
    for bolt in bolts {
        let Some(wait) = now
            .stands
            .get(&bolt.bolt)
            .and_then(|stands| stands.wait.clone())
        else {
            continue;
        };
        let first = plan
            .units
            .iter()
            .find(|unit| unit.bolt.as_ref() == Some(&bolt.bolt));
        let show = || first.map_or_else(String::new, |unit| shows(host, standing, read, unit));
        let mut wait = with_show(wait, show);
        // It waits since Rollway asked, and not since the merge queue took it up.
        let asked = read
            .since
            .bolts
            .get(&bolt.bolt)
            .and_then(|since| since.asked);
        if let (true, Some(asked)) = (is_by_its_branch(&wait), asked) {
            wait.since = Since::At(asked);
        }
        now.waits.insert(bolt.bolt.clone(), wait);
    }
    now
}

/// `rollway show` of `unit`, by a word that names it alone, on the drive of `host`.
fn shows(host: &Host, standing: &Standing, read: &Read, unit: &Unit) -> String {
    let word = word_for(standing, &read.over, unit);
    next_command(host, &format!("rollway show {word}"))
}

/// Whether `wait` is for an approval that the policy of a branch asks.
fn is_by_its_branch(wait: &Waits) -> bool {
    let WaitsOn::Person { act, made_by, .. } = &wait.on else {
        return false;
    };
    *act == For::Approval && matches!(made_by, Some(MadeBy::Branch { .. }))
}

/// `wait`, with the command `show` where it is for the person and names none, as sluice
/// has no command that gives an approval by a branch's policy.
fn with_show(mut wait: Waits, show: impl Fn() -> String) -> Waits {
    if let WaitsOn::Person { command, .. } = &mut wait.on {
        command.get_or_insert_with(show);
    }
    wait
}

#[cfg(test)]
mod tests {
    use rollway_rules::long_waits::InLine;
    use serde_json::{json, Value};
    use time::OffsetDateTime;
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::follow::world::{in_line, queued, works, Step, World, FIX};
    use crate::commands::support::{self, id, made_bolt, no_bolt, unit};

    /// A moment in seconds, before which each wait of these tests began.
    const SINCE: i64 = 1_798_867_213;

    fn at(seconds: i64) -> Since {
        Since::At(OffsetDateTime::from_unix_timestamp(seconds).unwrap())
    }

    /// A host over a flume where the chores `names` have started.
    async fn started(kit: &Kit, names: &[&str]) -> (Host, World) {
        let mut host = support::host(kit, "");
        let world = World::default();
        host.run = Box::new(world.clone());
        let units: Vec<Value> = (1..)
            .zip(names)
            .map(|(n, name)| no_bolt(&id(0xc0 + n), name))
            .collect();
        support::approved(&host, id(0xa1), &[], &units).await;
        for name in names {
            world.goes(&format!("chore--{name}"), &[works(1)]);
        }
        crate::commands::run::run(&mut host, None).await.unwrap();
        (host, world)
    }

    /// How the work of the plan of `host` stands.
    async fn now(host: &Host) -> StandingNow {
        let read = host
            .store
            .reading(|reading| Ok((reading.standing()?, Read::of(reading)?)));
        let (standing, read) = read.await.unwrap();
        gathered(host, &standing, &read)
    }

    fn for_a_seat(line: Option<InLine>, since: Since) -> Waits {
        Waits {
            on: WaitsOn::Room {
                room: line.map(|_| "host".to_owned()),
                line,
                until: None,
            },
            since,
        }
    }

    /// The step of a place whose submission 7 to `main` stands at `state`.
    fn submitted(state: &str) -> Step {
        let Step::Is(mut status) = queued("7", json!(state)) else {
            unreachable!("a step that stands");
        };
        status["submission"]["read"]["found"]["submission"]["target"] = json!("main");
        Step::Is(status)
    }

    /// A place that waits for a move `why` since `since`, whose agent asked `role`.
    fn waits(why: &str, since: i64, role: Option<&str>) -> Step {
        Step::Is(json!({
            "current": "code",
            "stages": [{
                "name": "code", "state": "delivered", "starts": 1,
                "end": {"head": null, "addressee": role},
            }],
            "waiting_on": {
                "act": "retry", "stage": "code", "why": why, "since": since, "words": "Which?",
            },
        }))
    }

    /// One unit that waits for a seat beside one at work, and then with a whole status
    /// that flume gives too late and with a line for room that does not hold it.
    #[test]
    fn a_unit_queued_for_a_seat() {
        kit::run(Setup::default(), |kit| async move {
            let (host, world) = started(&kit, &["lens", "bell"]).await;
            {
                let mut state = world.0.lock().unwrap();
                state.for_room = vec!["chore--bell"];
                state.line = vec![
                    in_line("chore--other", SINCE - 60, "host"),
                    in_line("chore--bell", SINCE, "host"),
                ];
            }
            let standing = now(&host).await;
            let bell = id(0xc2);
            let second = InLine { place: 2, of: 2 };
            let seat = for_a_seat(Some(second), at(SINCE));
            assert_eq!(standing.waits, BTreeMap::from([(bell.clone(), seat)]));
            assert!(!standing.is_slow);
            assert_eq!(standing.not_known(&bell), None);

            world.0.lock().unwrap().line.remove(1);
            let wait = now(&host).await.waits[&bell].clone();
            let why = Since::Unread("flume's line for room does not hold it".to_owned());
            assert_eq!(wait, for_a_seat(None, why));

            world.0.lock().unwrap().takes = Some(weir_bounded::TRY_FOR * 2);
            let standing = now(&host).await;
            let wait = &standing.waits[&bell];
            assert!(standing.is_slow);
            assert_eq!(wait.on, for_a_seat(None, at(0)).on);
            let Since::Unread(why) = &wait.since else {
                panic!("{wait:?}")
            };
            assert!(why.contains("flume status"), "{why}");
        });
    }

    /// Two units in the merge queue of one branch, untested: sluice is asked once, and
    /// not once both are under test. Where it gives no answer its words say why no
    /// moment is known, and one that awaits an approval waits by the branch's policy.
    #[test]
    fn a_submission_that_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (host, world) = started(&kit, &["lens", "bell"]).await;
            let goes = |state: &str| {
                for name in ["chore--lens", "chore--bell"] {
                    world.goes(name, &[submitted(state)]);
                }
            };
            goes("waiting");
            let submitted_at = "2027-01-02T05:20:13Z";
            let waiting = json!({"id": 7, "state": "waiting", "submitted": submitted_at});
            world.0.lock().unwrap().submissions = vec![waiting];
            let lens = id(0xc1);
            let in_queue = |since| Waits {
                on: WaitsOn::MergeQueue,
                since,
            };
            let standing = now(&host).await;
            assert_eq!(standing.waits.len(), 2);
            assert_eq!(standing.waits[&lens], in_queue(at(SINCE)));
            assert_eq!(world.calls("queue").len(), 1);

            let awaits = json!([{"submission": 7, "approvers": ["@release"]}]);
            world.0.lock().unwrap().awaiting = awaits;
            let by_its_branch = Waits {
                on: WaitsOn::Person {
                    act: For::Approval,
                    command: Some("rollway show lens".to_owned()),
                    made_by: Some(MadeBy::Branch {
                        branch: "main".to_owned(),
                        approvers: vec!["@release".to_owned()],
                    }),
                },
                since: at(SINCE),
            };
            assert_eq!(now(&host).await.waits[&lens], by_its_branch);

            world.0.lock().unwrap().no_queue = Some("the queue is being moved");
            let wait = now(&host).await.waits[&lens].clone();
            assert_eq!(
                wait,
                in_queue(Since::Unread("the queue is being moved".to_owned()))
            );

            let asked = world.calls("queue").len();
            goes("under_test");
            let standing = now(&host).await;
            assert_eq!(standing.waits, BTreeMap::new());
            assert!(standing.stands[&lens].is_under_test);
            assert_eq!(world.calls("queue").len(), asked);
        });
    }

    /// A question to the person, one to a role, and an agent that stopped, each since
    /// flume's moment.
    #[test]
    fn a_question_and_a_move() {
        kit::run(Setup::default(), |kit| async move {
            let (host, world) = started(&kit, &["oil", "wick", "glass"]).await;
            world.goes("chore--oil", &[waits("answer", SINCE, None)]);
            world.goes(
                "chore--wick",
                &[waits("answer", SINCE - 9, Some("example/design"))],
            );
            world.goes("chore--glass", &[waits("stopped", SINCE - 5, None)]);
            let standing = now(&host).await;
            let to_the_person = |n: u8| {
                let wait = &standing.waits[&id(n)];
                let WaitsOn::Person {
                    act,
                    command,
                    made_by: None,
                } = &wait.on
                else {
                    panic!("{wait:?}")
                };
                (*act, command.clone().unwrap(), wait.since.clone())
            };
            let (act, command, since) = to_the_person(0xc1);
            assert_eq!((act, since), (For::Answer, at(SINCE)));
            assert!(command.starts_with("flume retry"), "{command}");
            let (act, command, since) = to_the_person(0xc3);
            assert_eq!((act, since), (For::Move, at(SINCE - 5)));
            assert!(command.starts_with("flume retry"), "{command}");
            let to_a_role = Waits {
                on: WaitsOn::Agent {
                    role: "design".to_owned(),
                    act: For::Answer,
                },
                since: at(SINCE - 9),
            };
            assert_eq!(standing.waits[&id(0xc2)], to_a_role);
        });
    }

    /// A bolt with no policy of its own whose submission awaits an approval by the policy
    /// of `main`, since Rollway asked for its merge; and the same with none awaited.
    #[test]
    fn a_bolt_that_its_branch_holds() {
        kit::run(Setup::default(), |kit| async move {
            let (host, world) = crate::commands::follow::world::under_test(&kit, true).await;
            world.goes("bolt--the-bolt", &[submitted("waiting")]);
            let waiting = json!({"id": 7, "submitted": "2027-01-02T05:20:13Z"});
            world.0.lock().unwrap().submissions = vec![waiting];
            let bolt = id(0xb1);
            let wait = now(&host).await.waits[&bolt].clone();
            assert_eq!((wait.on, wait.since), (WaitsOn::MergeQueue, at(SINCE)));

            let awaits = json!([{"submission": 7, "approvers": ["@release"]}]);
            world.0.lock().unwrap().awaiting = awaits;
            let read = host.store.reading(|reading| reading.waited_since());
            let asked = read.await.unwrap().bolts[&bolt].asked.unwrap();
            let held = Waits {
                on: WaitsOn::Person {
                    act: For::Approval,
                    command: Some("rollway show first".to_owned()),
                    made_by: Some(MadeBy::Branch {
                        branch: "main".to_owned(),
                        approvers: vec!["@release".to_owned()],
                    }),
                },
                since: Since::At(asked),
            };
            assert_eq!(now(&host).await.waits[&bolt], held);
        });
    }

    /// A fix of a bolt that the merge queue sent back: while it waits for a seat the bolt
    /// does, and while it works the bolt waits for nothing.
    #[test]
    fn a_fix_that_waits_for_a_seat() {
        kit::run(Setup::default(), |kit| async move {
            let (host, world) = crate::commands::follow::world::under_test(&kit, true).await;
            let sent_back = Step::Is(json!({
                "submission": {"read": {"found": {"submission": {
                    "id": "1", "state": {"failed": {"words": "A test failed."}},
                }}}},
                "fixes": [{"name": "the-bolt-1", "place": FIX, "ended": "live"}],
            }));
            world.goes("bolt--the-bolt", &[sent_back]);
            world.goes(FIX, &[works(1)]);
            let bolt = id(0xb1);
            assert_eq!(now(&host).await.waits, BTreeMap::new());
            {
                let mut state = world.0.lock().unwrap();
                state.for_room = vec![FIX];
                state.line = vec![in_line(FIX, SINCE, "stream")];
            }
            let standing = now(&host).await;
            let WaitsOn::Room { room, line, .. } = &standing.waits[&bolt].on else {
                panic!("{standing:?}")
            };
            assert_eq!(room.as_deref(), Some("stream"));
            assert_eq!(*line, Some(InLine { place: 1, of: 1 }));
            assert!(standing.stands[&bolt].is_fix_waiting);
        });
    }

    /// A flume that refuses to say where one unit stands: its words say why that is not
    /// known, and the unit beside it is asked for all the same.
    #[test]
    fn a_unit_of_which_flume_refuses_to_say_it() {
        kit::run(Setup::default(), |kit| async move {
            let (host, world) = started(&kit, &["rope", "lens"]).await;
            world.0.lock().unwrap().unanswered =
                vec![("status", 0..usize::MAX, "flume host answers on no socket")];
            let standing = now(&host).await;
            for n in [0xc1, 0xc2] {
                let why = standing.not_known(&id(n));
                assert_eq!(why, Some("flume host answers on no socket"));
            }
            assert_eq!(standing.waits, BTreeMap::new());
        });
    }

    /// Two units, one in a bolt and one in none, whose place no run has made.
    #[test]
    fn nothing_started_waits_for_nothing_of_flumes() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let bolt = id(0xb1);
            let units = [
                unit(&id(0xc1), Some(&bolt), "first", &[]),
                no_bolt(&id(0xc2), "tidy"),
            ];
            let made = [made_bolt(&bolt, "the-bolt")];
            support::approved(&host, id(0xa1), &made, &units).await;
            assert!(now(&host).await.stands.is_empty());
            assert_eq!(world.calls("status").len(), 0);
        });
    }
}
