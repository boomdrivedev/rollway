//! How the work of the plan stands now: where flume says that each started unit stands,
//! and the merge of each bolt whose units have ended, with what each waits for and since
//! when (each-wait-names-whom-or-what-it-waits-on). The store alone gives the waits of a
//! queued unit, of work that came back, of a bolt that a setting holds and of one whose
//! merge nobody asked for. Each command that shows the plan takes them from here, so that
//! no two of them differ.

use std::collections::BTreeMap;

use rollway_rules::act::WorkType;
use rollway_rules::long_waits::{self, For, MadeBy, Since, Waits, WaitsOn};
use rollway_rules::records::branch;
use rollway_rules::{Bolt, Plan, Policy, Standing, Unit, UnitState};
use serde_json::{json, Value};
use time::OffsetDateTime;

use super::bolts::{self, goal_of, since_or, OfMerge, Stands, Unanswered};
use super::plan::glance::title;
use super::run::Clones;
use super::unit::word_for;
use super::{back, next_command, Host, STATUS};
use crate::draft::is_id;
use crate::store::drive_store::{BoltSince, MergedUnit, Reading, Runs, WaitedSince};
use crate::store::tables::PassedOver;

/// What the store holds beside the plan by which its work is read.
pub(super) struct Read {
    pub(super) runs: Runs,
    pub(super) since: WaitedSince,
    /// Each unit that merged, the newest last.
    pub(super) landed: Vec<MergedUnit>,
    pub(super) over: Vec<PassedOver>,
}

impl Read {
    pub(super) fn of(reading: &Reading<'_>) -> Result<Read, String> {
        Ok(Read {
            runs: reading.runs()?,
            since: reading.waited_since()?,
            landed: reading.merged_units()?,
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

    /// Gives `json`, that of the unit or the bolt `id`, its `wait`, long or not, and why it
    /// is `not_known` where it stands, each null where there is none.
    pub(super) fn tell(&self, id: &str, json: &mut Value) {
        json["wait"] = self.waits.get(id).map_or(Value::Null, Waits::json);
        json["not_known"] = json!(self.not_known(id));
    }

    /// Each unit and each bolt of `plan` that has waited for over ten minutes at `now`, as
    /// JSON, the longest first.
    pub(super) fn long_json(&self, plan: &Plan, now: OffsetDateTime) -> Value {
        let waits = long(plan, &self.waits, now).into_iter();
        let waits = waits.map(|(piece, wait)| {
            let (work, id, repository, name) = match piece {
                Piece::Unit(unit) => (WorkType::Unit, &unit.id, &unit.repository, &unit.name),
                Piece::Bolt(bolt) => (WorkType::Bolt, &bolt.bolt, &bolt.repository, &bolt.name),
            };
            let mut json = wait.json();
            json["work"] = json!(work);
            json["id"] = json!(id);
            json["repository"] = json!(repository);
            json["name"] = json!(name);
            json["title"] = json!(piece.title());
            json
        });
        waits.collect()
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
/// flume nor sluice is asked, and the waits that the store holds are given alone. A run's
/// places belong to the drive, so no window is told of a read.
pub(super) fn of_work(
    host: &Host,
    standing: &Standing,
    read: &Read,
    units: &[&Unit],
    bolts: &[&Bolt],
) -> StandingNow {
    let mut now = StandingNow::default();
    let plan = &standing.plan;
    if host.store.syncing().is_none() {
        let (mut clones, mut unanswered) = (Clones::default(), Unanswered::of(host));
        for bolt in bolts.iter().filter(|bolt| has_ended(plan, bolt)) {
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
    }
    let of = Of {
        host,
        standing,
        read,
        stands: &now.stands,
    };
    let of_units = units
        .iter()
        .filter_map(|unit| Some((unit.id.clone(), of.unit(unit)?)));
    let of_bolts = bolts
        .iter()
        .filter_map(|bolt| Some((bolt.bolt.clone(), of.bolt(bolt)?)));
    now.waits = of_units.chain(of_bolts).collect();
    now
}

/// A unit or a bolt of the plan.
#[derive(Clone, Copy, Debug)]
pub(super) enum Piece<'a> {
    Unit(&'a Unit),
    Bolt(&'a Bolt),
}

impl Piece<'_> {
    /// Its name, as the lines of `rollway status` give it: of a bolt its branch.
    pub(super) fn name(self) -> String {
        match self {
            Piece::Unit(unit) => unit.name.clone(),
            Piece::Bolt(bolt) => branch(&bolt.name),
        }
    }

    /// Its title, as the plan's page gives it.
    pub(super) fn title(self) -> String {
        match self {
            Piece::Unit(unit) => title(unit),
            Piece::Bolt(bolt) => goal_of(bolt),
        }
    }
}

/// Each unit and each bolt of `plan` that has waited by `waits` for over ten minutes at
/// `now`, the longest first.
pub(super) fn long<'a>(
    plan: &'a Plan,
    waits: &BTreeMap<String, Waits>,
    now: OffsetDateTime,
) -> Vec<(Piece<'a>, Waits)> {
    let bolts = plan.bolts.iter();
    let bolts = bolts.map(|bolt| (Piece::Bolt(bolt), &bolt.bolt));
    let units = plan.units.iter();
    let units = units.map(|unit| (Piece::Unit(unit), &unit.id));
    let waiting = bolts.chain(units);
    let waiting = waiting.filter_map(|(piece, id)| Some((piece, waits.get(id)?.clone())));
    long_waits::long(waiting.collect(), now)
}

/// Whether the units of the open `bolt` of `plan` have ended, and it did not come back.
fn has_ended(plan: &Plan, bolt: &Bolt) -> bool {
    bolt.is_open() && !bolt.came_back && plan.has_ended_units(&bolt.bolt)
}

/// Why a wait has no beginning where the store holds no moment of it.
const NOT_HELD: &str = "the store does not hold since when";

/// What the waits of the plan's work are found from.
struct Of<'a> {
    host: &'a Host,
    standing: &'a Standing,
    read: &'a Read,
    stands: &'a BTreeMap<String, Stands>,
}

impl Of<'_> {
    /// What `unit` waits for, or none where it waits for nothing that is known.
    fn unit(&self, unit: &Unit) -> Option<Waits> {
        let since = self.read.since.units.get(&unit.id);
        let (on, since) = match unit.state {
            UnitState::Merged | UnitState::Dropped => return None,
            UnitState::Started => {
                let wait = self.stands.get(&unit.id)?.wait.clone()?;
                (wait.on, wait.since)
            }
            UnitState::CameBack => {
                let back = back::units(self.host, self.standing).into_iter();
                let mut back = back.filter(|(id, _)| *id == unit.id);
                let command = back.next().and_then(|(_, back)| back.command);
                let ended = since.and_then(|since| since.ended);
                (to_move(command), since_or(ended, NOT_HELD))
            }
            UnitState::Queued => {
                let queued = since.and_then(|since| since.queued);
                let on = long_waits::queued(self.standing, unit)?;
                (on, since_or(queued, NOT_HELD))
            }
        };
        let on = with_show(on, || self.show(unit));
        Some(Waits { on, since })
    }

    /// What the open `bolt` waits for, or none where it waits for nothing that is known,
    /// as while a unit of it is in work.
    fn bolt(&self, bolt: &Bolt) -> Option<Waits> {
        let plan = &self.standing.plan;
        let held = self.read.since.bolts.get(&bolt.bolt);
        let held = held.cloned().unwrap_or_default();
        if bolt.is_open() && bolt.came_back {
            let back = back::bolts(self.host, self.standing).into_iter();
            let mut back = back.filter(|(id, _)| *id == bolt.bolt);
            let command = back.next().and_then(|(_, back)| back.command);
            return Some(Waits {
                on: with_show(to_move(command), || self.status()),
                since: since_or(held.ended, NOT_HELD),
            });
        }
        if !has_ended(plan, bolt) {
            return None;
        }
        let stands = self.stands.get(&bolt.bolt);
        let head = head(plan, bolt, stands, &self.read.landed);
        if needs_a_yes(bolt, head) {
            let yes = yes(plan, bolt, head, &self.read.landed);
            let since = held.policy_at.max(held.units_ended).max(held.approved);
            let on = WaitsOn::Person {
                act: For::Approval,
                command: Some(next_command(self.host, &yes)),
                made_by: set_by(&held),
            };
            return Some(Waits {
                on,
                since: since_or(since, NOT_HELD),
            });
        }
        let stands = stands?;
        let Some(wait) = stands.wait.clone() else {
            let is_for_a_run = stands.is_unasked && stands.not_known.is_none();
            return is_for_a_run.then(|| Waits {
                on: WaitsOn::Run,
                since: since_or(held.units_ended, NOT_HELD),
            });
        };
        // It waits since Rollway asked, and not since the merge queue took it up.
        let asked = held.asked.filter(|_| is_by_its_branch(&wait.on));
        let mut units = plan.units.iter();
        let first = units.find(|unit| unit.bolt.as_ref() == Some(&bolt.bolt));
        let show = || first.map_or_else(|| self.status(), |unit| self.show(unit));
        Some(Waits {
            on: with_show(wait.on, show),
            since: asked.map_or(wait.since, Since::At),
        })
    }

    /// `rollway show` of `unit`, by a word that names it alone.
    fn show(&self, unit: &Unit) -> String {
        let word = word_for(self.standing, &self.read.over, unit);
        next_command(self.host, &format!("rollway show {word}"))
    }

    fn status(&self) -> String {
        next_command(self.host, STATUS)
    }
}

/// A wait for the person's move, by `command`.
fn to_move(command: Option<String>) -> WaitsOn {
    WaitsOn::Person {
        act: For::Move,
        command,
        made_by: None,
    }
}

/// Who set the policy of a bolt of which the store holds `held`: the place of an agent, by
/// its id, or else a member (a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed).
fn set_by(held: &BoltSince) -> Option<MadeBy> {
    let (by, set_at) = (held.policy_by.clone()?, held.policy_at?);
    Some(if is_id(&by) {
        MadeBy::Agent { place: by, set_at }
    } else {
        MadeBy::Member { member: by, set_at }
    })
}

/// Whether the merge of `bolt`, whose head is `head`, waits for an approval that a member
/// or an agent had it wait for.
pub(super) fn needs_a_yes(bolt: &Bolt, head: Option<&str>) -> bool {
    let mut approvals = bolt.approvals.iter();
    bolt.policy == Some(Policy::Manual)
        && !approvals.any(|yes| head.is_none_or(|head| head == yes.artifact))
}

/// The command that approves `bolt` of `plan` at `head`, which it names only where
/// the command would take another by itself, by the merges `landed`.
pub(super) fn yes(plan: &Plan, bolt: &Bolt, head: Option<&str>, landed: &[MergedUnit]) -> String {
    let mut yes = format!("rollway approve --bolt {}", bolt.name);
    let mut others = plan.bolts.iter();
    if others.any(|other| {
        other.is_open() && other.name == bolt.name && other.repository != bolt.repository
    }) {
        yes.push_str(&format!(" --repository {}", bolt.repository));
    }
    if let Some(head) = head.filter(|head| newest(plan, bolt, landed) != Some(head)) {
        yes.push_str(&format!(" --artifact {head}"));
    }
    yes
}

/// The head of `bolt` that its merge is to take: that of `stands`, else the
/// commit of its unit that merged last, of `landed`.
pub(super) fn head<'a>(
    plan: &Plan,
    bolt: &Bolt,
    stands: Option<&'a Stands>,
    landed: &'a [MergedUnit],
) -> Option<&'a str> {
    let given = stands.and_then(|stands| stands.head.as_deref());
    given.or_else(|| newest(plan, bolt, landed))
}

/// The commit of the unit of `bolt` that merged last.
fn newest<'a>(plan: &Plan, bolt: &Bolt, landed: &'a [MergedUnit]) -> Option<&'a str> {
    let is_of_it = |merge: &&MergedUnit| {
        let unit = plan.unit(&merge.unit);
        unit.is_some_and(|unit| unit.bolt.as_ref() == Some(&bolt.bolt))
    };
    let merge = landed.iter().rev().find(is_of_it)?;
    Some(&merge.revision)
}

/// Whether a wait on `on` is for an approval that the policy of a branch asks.
fn is_by_its_branch(on: &WaitsOn) -> bool {
    let WaitsOn::Person { act, made_by, .. } = on else {
        return false;
    };
    *act == For::Approval && matches!(made_by, Some(MadeBy::Branch { .. }))
}

/// `on`, with the command that `show` gives where it is for the person and names none:
/// sluice has no command that gives an approval by a branch's policy.
fn with_show(mut on: WaitsOn, show: impl Fn() -> String) -> WaitsOn {
    if let WaitsOn::Person { command, .. } = &mut on {
        command.get_or_insert_with(show);
    }
    on
}

#[cfg(test)]
pub(super) mod tests {
    use rollway_rules::launch_id;
    use rollway_rules::long_waits::InLine;
    use time::format_description::well_known::Rfc3339;
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::follow::world::{in_line, queued, works, Step, World, FIX};
    use crate::commands::support::{self, id, made_bolt, no_bolt, unit};
    use crate::ledger::given::ADA;

    /// A moment in seconds, before which each wait of these tests began.
    pub(in crate::commands) const SINCE: i64 = 1_798_867_213;

    fn at(seconds: i64) -> Since {
        Since::At(OffsetDateTime::from_unix_timestamp(seconds).unwrap())
    }

    /// A host over a flume where the chores `names` have started.
    pub(in crate::commands) async fn started(kit: &Kit, names: &[&str]) -> (Host, World) {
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
    pub(in crate::commands) fn waits(why: &str, since: i64, role: Option<&str>) -> Step {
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

    /// The hour `hour` of the day on which the work of these tests is done.
    fn hour(hour: u8) -> String {
        format!("2026-12-30T{hour:02}:00:00Z")
    }

    fn since_hour(of: u8) -> Since {
        Since::At(OffsetDateTime::parse(&hour(of), &Rfc3339).unwrap())
    }

    /// Starts the unit `unit` from `branch` at 2 o'clock, by its first launch.
    pub(in crate::commands) async fn starts(host: &Host, unit: &str, branch: &str) -> String {
        let launch = launch_id(host.store.drive().as_str(), WorkType::Unit, unit, 1);
        let start = json!({
            "work": {"type": "unit", "id": unit}, "launch": launch, "attempt": 1,
            "branch": branch, "at": hour(2),
        });
        support::write(host, "v1.WorkAttemptStarted", start).await;
        launch
    }

    /// Since when `id` was approved, as the store holds it.
    async fn approved_at(host: &Host, id: &str) -> Since {
        let read = host.store.reading(|reading| reading.waited_since());
        Since::At(read.await.unwrap().units[id].queued.unwrap())
    }

    /// A unit that waits for a run, one that waits for that unit, and the first once its
    /// launch ended without its work and once it is tried again.
    #[test]
    fn a_queued_unit_and_one_tried_again() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            host.run = Box::new(World::default());
            let (tidy, lamp) = (id(0xc1), id(0xc2));
            let mut waits = no_bolt(&lamp, "lamp");
            waits["waits"] = json!([{"type": "merged", "unit": tidy}]);
            support::approved(&host, id(0xa1), &[], &[no_bolt(&tidy, "tidy"), waits]).await;
            let yes = approved_at(&host, &tidy).await;
            let standing = now(&host).await;
            let a_run = |since| Waits {
                on: WaitsOn::Run,
                since,
            };
            assert_eq!(standing.waits[&tidy], a_run(yes.clone()));
            let wait = &standing.waits[&lamp];
            let WaitsOn::Work { work } = &wait.on else {
                panic!("{wait:?}")
            };
            let names: Vec<&str> = work.iter().map(|one| one.name.as_str()).collect();
            assert_eq!((names, &wait.since), (vec!["tidy"], &yes));

            let launch = starts(&host, &tidy, "main").await;
            let work = json!({"type": "unit", "id": tidy});
            let end = json!({
                "work": work, "launch": launch, "outcome": "dropped", "words": null,
                "head": null, "branch": null, "revision": null, "seq": 21, "at": hour(4),
            });
            support::write(&host, "v1.WorkAttemptFinished", end).await;
            let to_try_again = Waits {
                on: to_move(Some("rollway retry tidy".to_owned())),
                since: since_hour(4),
            };
            assert_eq!(now(&host).await.waits[&tidy], to_try_again);

            let retry = json!({
                "work": work, "launch": launch, "words": null, "member": ADA,
                "place": null, "request_number": null, "at": hour(5),
            });
            support::write(&host, "v1.WorkRetryRequested", retry).await;
            assert_eq!(now(&host).await.waits[&tidy], a_run(since_hour(5)));
        });
    }

    /// A bolt whose unit merged at 3 o'clock: with no setting it waits for a run that
    /// asks for its merge, and one set to manual for the approval, since the later of the
    /// setting and that merge, by the member or the agent's place that set it.
    #[test]
    fn a_bolt_whose_units_ended() {
        for (by, set, since) in [
            (None, 0, 3),
            (Some("member-7f3a"), 1, 3),
            (Some("member-7f3a"), 4, 4),
            (Some(support::PLACE), 1, 3),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                host.run = Box::new(World::default());
                let (bolt, first) = (id(0xb1), id(0xc1));
                let units = [unit(&first, Some(&bolt), "first", &[])];
                support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
                let sets = by
                    .map(|by| json!({"bolt": bolt, "policy": "manual", "by": by, "at": hour(set)}));
                if let Some(sets) = sets.clone().filter(|_| set < 3) {
                    support::write(&host, "v1.BoltPolicySet", sets).await;
                }
                starts(&host, &first, "bolt/the-bolt").await;
                assert_eq!(now(&host).await.waits.get(&bolt), None);
                let merged = json!({
                    "unit": first, "branch": "bolt/the-bolt", "revision": "a".repeat(40),
                    "seq": 20, "at": hour(3),
                });
                support::write(&host, "v1.UnitMerged", merged).await;
                if let Some(sets) = sets.filter(|_| set > 3) {
                    support::write(&host, "v1.BoltPolicySet", sets).await;
                }
                let on = by.map_or(WaitsOn::Run, |by| {
                    let set_at = OffsetDateTime::parse(&hour(set), &Rfc3339).unwrap();
                    let by_a_place = by == support::PLACE;
                    let by = by.to_owned();
                    WaitsOn::Person {
                        act: For::Approval,
                        // The fake flume gives each place the head `base`.
                        command: Some("rollway approve --bolt the-bolt --artifact base".to_owned()),
                        made_by: Some(if by_a_place {
                            MadeBy::Agent { place: by, set_at }
                        } else {
                            MadeBy::Member { member: by, set_at }
                        }),
                    }
                });
                let expected = Waits {
                    on,
                    since: since_hour(since),
                };
                assert_eq!(now(&host).await.waits.get(&bolt), Some(&expected), "{by:?}");
            });
        }
    }

    /// On a drive with the cloud a started unit has no wait, the unit queued behind it has
    /// its own, and neither flume nor sluice is asked.
    #[test]
    fn a_drive_with_the_cloud() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let (tidy, lamp) = (id(0xc1), id(0xc2));
            let mut waits = no_bolt(&lamp, "lamp");
            waits["waits"] = json!([{"type": "merged", "unit": tidy}]);
            support::approved(&host, id(0xa1), &[], &[no_bolt(&tidy, "tidy"), waits]).await;
            starts(&host, &tidy, "main").await;
            let yes = approved_at(&host, &lamp).await;
            support::with_a_silent_cloud(&kit, &mut host);
            let standing = now(&host).await;
            assert!(standing.stands.is_empty());
            let waits: Vec<&String> = standing.waits.keys().collect();
            assert_eq!(waits, [&lamp]);
            assert!(matches!(standing.waits[&lamp].on, WaitsOn::Work { .. }));
            assert_eq!(standing.waits[&lamp].since, yes);
            assert!(world.0.lock().unwrap().calls.is_empty());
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
