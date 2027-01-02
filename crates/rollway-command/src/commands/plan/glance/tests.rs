use rollway_rules::act::WorkType;
use rollway_rules::long_waits::{For, InLine, Since};
use rollway_rules::{
    AmendedTry, Approval, BoltState, Does, Policy, Proposal, ProposalState, ProposedUnit, Try,
    TryEnd,
};
use serde_json::{json, Value};
use time::OffsetDateTime;
use weir_resident::kit::{self, Kit, Setup};

use super::*;
use crate::commands::follow::world::{Step, World};
use crate::commands::follow::{Change, Hold, What};
use crate::commands::plain_look;
use crate::commands::plan::plan;
use crate::commands::run::tests::{bolt, unit};
use crate::commands::support::{self, flat, id, plain, tagged, AT, CLAIM, PLACE, ROLLWAY};
use crate::commands::unit::named;

const HEAD: &str = "4e1f0a29c0de4e1f0a29c0de4e1f0a29c0de4e1f";
const FIXED: &str = "9b7d5c3a1f0e9b7d5c3a1f0e9b7d5c3a1f0e9b7d";

/// What a [`Glance`] is made of.
struct Made {
    standing: Standing,
    merged: Vec<MergedBolt>,
    landed: Vec<MergedUnit>,
    stands: BTreeMap<String, Stands>,
    /// What waits beside what `stands` gives.
    waits: BTreeMap<String, Wait>,
    over: Vec<PassedOver>,
    is_slow: bool,
    idle: Option<String>,
}

impl Made {
    /// `bolts`, each in the line of its repository in their order, and
    /// `units`.
    fn of(bolts: Vec<Bolt>, units: Vec<Unit>) -> Made {
        let mut standing = Standing::default();
        for bolt in bolts.iter().filter(|bolt| bolt.is_open()) {
            let line = standing.plan.lines.entry(bolt.repository.clone());
            line.or_default().push(bolt.bolt.clone());
        }
        standing.plan.bolts = bolts;
        standing.plan.units = units;
        Made {
            standing,
            merged: Vec::new(),
            landed: Vec::new(),
            stands: BTreeMap::new(),
            waits: BTreeMap::new(),
            over: Vec::new(),
            is_slow: false,
            idle: None,
        }
    }

    fn glance(&self) -> Glance {
        self.on(&str::to_owned)
    }

    fn on(&self, on_drive: &dyn Fn(&str) -> String) -> Glance {
        let stands = self.stands.iter();
        let mut waits: BTreeMap<String, Wait> = stands
            .filter_map(|(id, stands)| Some((id.clone(), stands.wait.clone()?)))
            .collect();
        waits.extend(self.waits.clone());
        Glance::of(&Given {
            waits: &waits,
            now: crate::commands::Now {
                at: moment(16, 30),
                offset: Some(time::UtcOffset::UTC),
            },
            standing: &self.standing,
            merged: &self.merged,
            landed: &self.landed,
            stands: &self.stands,
            over: &self.over,
            is_slow: self.is_slow,
            idle: self.idle.clone(),
            held_back: None,
            joins: None,
            is_cloud: false,
            on_drive,
        })
    }

    /// The unit `0xc0 + n` merged as `revision`, after those before it.
    fn lands(&mut self, n: u8, revision: &str) {
        self.landed.push(MergedUnit {
            unit: id(0xc0 + n),
            revision: revision.to_owned(),
        });
    }
}

/// The moment of the day on which a [`Made`] is read at 4:30 PM.
fn moment(hour: u8, minute: u8) -> OffsetDateTime {
    let day = time::Date::from_calendar_date(2027, time::Month::January, 2).unwrap();
    day.with_hms(hour, minute, 0).unwrap().assume_utc()
}

/// `unit` in `state`.
fn is(state: UnitState, unit: Unit) -> Unit {
    Unit { state, ..unit }
}

/// `unit` with the title `title`.
fn titled(title: &str, unit: Unit) -> Unit {
    Unit {
        words: format!("{title}\n\nMore words of it."),
        ..unit
    }
}

/// `unit` in `repository`.
fn of_repository(repository: &str, unit: Unit) -> Unit {
    Unit {
        repository: repository.to_owned(),
        ..unit
    }
}

/// The proposal `proposal`, which waits, and adds one unit to `ROLLWAY`.
fn a_proposal(proposal: &str) -> Proposal {
    Proposal {
        proposal: proposal.to_owned(),
        repositories: vec![ROLLWAY.into()],
        bolts: Vec::new(),
        units: vec![ProposedUnit {
            does: Does::Add,
            id: proposal.to_owned(),
            repository: ROLLWAY.into(),
            bolt: None,
            name: "a-new-one".into(),
            kind: "chore".into(),
            words: "The words of a new one.".into(),
            points: 1,
            claims: Vec::new(),
            waits: Vec::new(),
        }],
        no_work: Vec::new(),
        milestones: Default::default(),
        left_out: Vec::new(),
        member_signed: false,
        withdrawn: None,
        changes: Vec::new(),
        must_read: 0,
        found: None,
        state: ProposalState::Waiting,
        parts: Vec::new(),
        answers: Vec::new(),
    }
}

/// That a place waits on `on` since 4:02 PM.
fn waits_on(on: WaitsOn) -> Stands {
    Stands {
        wait: Some(Wait {
            on,
            since: Since::At(moment(16, 2)),
        }),
        ..Stands::default()
    }
}

/// That a place waits for a seat, second of three in flume's line.
fn for_a_seat() -> Stands {
    waits_on(WaitsOn::Room {
        room: Some("host".to_owned()),
        line: Some(InLine { place: 2, of: 3 }),
        until: None,
    })
}

/// That a submission waits for an approval that the policy of `main` asks.
fn by_its_branch() -> Stands {
    waits_on(WaitsOn::Person {
        act: For::Approval,
        command: Some("rollway show first".to_owned()),
        made_by: Some(MadeBy::Branch {
            branch: "main".to_owned(),
            approvers: vec!["@release".to_owned()],
        }),
    })
}

/// That a place waits for the person, for `act`.
fn for_the_person(act: For) -> Stands {
    Stands {
        is_for_a_person: true,
        ..waits_on(WaitsOn::Person {
            act,
            command: Some("flume retry a-place".to_owned()),
            made_by: None,
        })
    }
}

/// That the agent of a unit asks the person.
fn asks() -> Stands {
    for_the_person(For::Answer)
}

/// That a merge came back, and that flume waits on the person for it.
fn came_back() -> Stands {
    Stands {
        is_sent_back: true,
        ..for_the_person(For::Move)
    }
}

fn under_test() -> Stands {
    Stands {
        is_under_test: true,
        ..Stands::default()
    }
}

/// That flume does not say where the work stands.
fn not_known() -> Stands {
    Stands {
        not_known: Some("flume host answers on no socket".to_owned()),
        ..Stands::default()
    }
}

/// Each line of the first repository of `glance`: its title and its note.
fn lines(glance: &Glance) -> Vec<(&str, &str)> {
    let lines = glance.repositories[0].lines.iter();
    lines.map(|line| (&*line.title, &*line.note)).collect()
}

/// A queued unit whose ended try had an amendment that planning has not answered
/// says that it waits for planning, and nothing of it waits for the person.
#[test]
fn a_unit_that_waits_for_planning() {
    let mut made = Made::of(Vec::new(), vec![unit(1, None, "again", &[])]);
    let launch = "lch-1".to_owned();
    let ended = Try {
        launch: launch.clone(),
        outcome: TryEnd::Dropped,
        words: None,
        head: None,
        asked: None,
        asked_member: None,
        asked_place: None,
    };
    made.standing.tries.insert(id(0xc1), vec![ended]);
    assert_eq!(lines(&made.glance()), [("again", "next")]);
    let amendment = json!({
        "id": id(0x61), "follows": null, "made_by": PLACE,
        "claims": [{"claim": "a-newer-rule@222222222222", "replaces": CLAIM}],
        "words": "The new words.", "change": "What to change.",
    });
    let amendment = serde_json::from_value(amendment).unwrap();
    made.standing.amended = vec![AmendedTry { launch, amendment }];
    let glance = made.glance();
    let note = "waits for planning: a rule of it changed";
    assert_eq!(lines(&glance), [("again", note)]);
    let (_, command) = glance.repositories[0].lines[0].goes_on.as_ref().unwrap();
    let ask = format!("rollway ask {ROLLWAY} a-newer-rule");
    assert!(command.contains(&ask), "{command}");
    assert_eq!(glance.waits, []);
}

/// Where each unit that has not ended stands: its state, its words, and what
/// it needs, by which it is sorted.
#[test]
fn each_unit_says_where_it_stands() {
    use UnitState::{Dropped, Merged, Started};
    let mut back = bolt(2, "a-bolt-that-came-back");
    back.came_back = true;
    let mut closed = bolt(3, "a-closed-bolt");
    closed.state = BoltState::Closed;
    let units = vec![
        is(Started, unit(1, Some(1), "asks", &[])),
        is(Started, unit(2, Some(1), "works", &[])),
        is(Started, unit(3, Some(1), "tested", &[])),
        is(Started, unit(4, Some(1), "unsaid", &[])),
        is(Started, unit(5, Some(1), "back", &[])),
        unit(6, Some(1), "turn", &[]),
        unit(7, Some(1), "one-wait", &[6]),
        unit(8, Some(1), "two-waits", &[9, 6, 7]),
        is(Merged, unit(9, Some(1), "merged", &[])),
        is(Dropped, unit(10, Some(1), "dropped", &[])),
        unit(11, Some(2), "in-a-bolt-that-came-back", &[]),
        unit(12, Some(3), "left", &[]),
        is(UnitState::CameBack, unit(13, Some(1), "returned", &[])),
        unit(14, None, "with-no-bolt", &[]),
        is(Started, unit(15, Some(1), "seat", &[])),
        is(Started, unit(16, Some(1), "queue", &[])),
        is(Started, unit(17, Some(1), "branch", &[])),
    ];
    let mut made = Made::of(vec![bolt(1, "the-bolt"), back, closed], units);
    for (n, stands) in [
        (1, asks()),
        (2, Stands::default()),
        (3, under_test()),
        (4, not_known()),
        (5, came_back()),
        (15, for_a_seat()),
        (16, waits_on(WaitsOn::MergeQueue)),
        (17, by_its_branch()),
    ] {
        made.stands.insert(id(0xc0 + n), stands);
    }
    let glance = made.glance();
    let expected = [
        (State::Waits, "asks", "asks you", Need::Person),
        (State::AtWork, "works", "at work", Need::Nothing),
        (State::AtWork, "tested", "checks run", Need::Nothing),
        (State::Next, "unsaid", "not known", Need::Another),
        (
            State::Next,
            "seat",
            "waits for a free seat, 2 of 3 in line",
            Need::Another,
        ),
        (
            State::Next,
            "queue",
            "waits for the merge queue",
            Need::Another,
        ),
        (
            State::Waits,
            "branch",
            "needs approval by the policy of main, since 4:02 PM",
            Need::Person,
        ),
        (State::Failed, "back", "came back", Need::Person),
        (State::Next, "turn", "next", Need::Turn),
        (State::Next, "one wait", "after turn", Need::Later),
        (
            State::Next,
            "two waits",
            "after turn and 1 more",
            Need::Later,
        ),
        (
            State::Next,
            "in a bolt that came back",
            "after its bolt",
            Need::Later,
        ),
        (
            State::Failed,
            "left",
            "its bolt landed without it",
            Need::Person,
        ),
        (State::Failed, "returned", "came back", Need::Person),
        (State::Next, "with no bolt", "next", Need::Turn),
    ];
    let lines = &glance.repositories[0].lines;
    assert_eq!(lines.len(), expected.len(), "{lines:?}");
    for (state, title, note, need) in expected {
        let line = lines.iter().find(|line| line.title == title).unwrap();
        let found = (line.state, &*line.note, line.need);
        assert_eq!(found, (state, note, need), "{title}");
    }
    let started = (glance.at_work, glance.waiting, glance.not_known);
    assert_eq!(started, (2, 5, 1));
    let others = (glance.done, glance.to_come, glance.came_back);
    assert_eq!(others, (1, 6, 1));
}

/// A started unit at work, one that waits and one not known are each counted apart, in the
/// order of the first line, and a plan with one of them alone names how to show it.
#[test]
fn the_counts_of_started_units() {
    use UnitState::{CameBack, Merged, Started};
    let units = vec![
        is(Merged, unit(1, None, "merged", &[])),
        is(Started, unit(2, None, "works", &[])),
        is(Started, unit(3, None, "seat", &[])),
        is(Started, unit(4, None, "unsaid", &[])),
        unit(5, None, "turn", &[]),
        is(CameBack, unit(6, None, "returned", &[])),
    ];
    let mut made = Made::of(Vec::new(), units);
    made.stands.insert(id(0xc2), Stands::default());
    made.stands.insert(id(0xc3), for_a_seat());
    made.stands.insert(id(0xc4), not_known());
    let first = |made: &Made| {
        let text = plain(&[made.glance().page(&plain_look())]);
        flat(text.lines().next().unwrap())
    };
    let all = "1 done, 1 at work, 1 waiting, 1 not known, 1 to come, 1 came back";
    assert_eq!(first(&made), format!("Your plan {all}"));
    for (at, count) in [(1, "1 at work"), (2, "1 waiting"), (3, "1 not known")] {
        let mut alone = Made::of(Vec::new(), vec![made.standing.plan.units[at].clone()]);
        alone.stands = made.stands.clone();
        assert_eq!(first(&alone), format!("Your plan {count}"));
        let text = flat(&plain(&[alone.glance().page(&plain_look())]));
        assert!(text.ends_with("One unit: rollway show <name>"), "{text}");
    }
}

/// Where a bolt stands once its units have ended: its line, by its goal, and
/// what of it waits for the person. No count of units holds it.
#[test]
fn each_ended_bolt_says_where_it_stands() {
    type Case = (fn(&mut Made), State, &'static str, Option<&'static str>);
    fn manual(made: &mut Made) {
        made.standing.plan.bolts[0].policy = Some(Policy::Manual);
    }
    fn approved(made: &mut Made) {
        manual(made);
        let yes = Approval {
            artifact: HEAD.into(),
            approver: "member-7f3a".into(),
        };
        made.standing.plan.bolts[0].approvals.push(yes);
    }
    fn stands(made: &mut Made, stands: Stands) {
        made.stands.insert(id(0xb1), stands);
    }
    /// That the bolt waits since 3:51 PM for the approval that `by` had it wait for at 2:10 PM.
    fn set_by(made: &mut Made, by: fn(OffsetDateTime) -> MadeBy) {
        let on = WaitsOn::Person {
            act: For::Approval,
            command: Some("rollway approve --bolt the-bolt".to_owned()),
            made_by: Some(by(moment(14, 10))),
        };
        let since = Since::At(moment(15, 51));
        made.waits.insert(id(0xb1), Wait { on, since });
    }
    let yes = Some("Send this to main? The goal of the-bolt");
    let asked = Some("An agent asks a question");
    let back = Some("A merge came back");
    let cases: [Case; 17] = [
        (|_| {}, State::Next, "goes to main next", None),
        (manual, State::Waits, "needs approval", yes),
        (approved, State::Next, "goes to main next", None),
        (
            |made| {
                approved(made);
                let head = Some(FIXED.to_owned());
                stands(
                    made,
                    Stands {
                        head,
                        ..Stands::default()
                    },
                );
            },
            State::Waits,
            "needs approval",
            yes,
        ),
        (
            |made| stands(made, under_test()),
            State::AtWork,
            "checks run",
            None,
        ),
        (
            |made| stands(made, came_back()),
            State::Failed,
            "came back",
            back,
        ),
        (
            |made| {
                let is_mended = true;
                stands(
                    made,
                    Stands {
                        is_mended,
                        wait: None,
                        ..came_back()
                    },
                );
            },
            State::AtWork,
            "came back, and an agent mends it",
            None,
        ),
        (
            |made| {
                let (is_mended, is_fix_asking) = (true, true);
                stands(
                    made,
                    Stands {
                        is_mended,
                        is_fix_asking,
                        ..came_back()
                    },
                );
            },
            State::Waits,
            "asks you",
            asked,
        ),
        (
            |made| {
                stands(
                    made,
                    Stands {
                        is_mended: true,
                        fix_state: Some("stalled".into()),
                        ..came_back()
                    },
                );
            },
            State::Waits,
            "stalled",
            Some("An agent does not go on"),
        ),
        (
            |made| made.standing.plan.bolts[0].came_back = true,
            State::Failed,
            "came back",
            Some("A bolt came back"),
        ),
        (
            |made| stands(made, not_known()),
            State::Next,
            "not known",
            None,
        ),
        (
            |made| stands(made, waits_on(WaitsOn::MergeQueue)),
            State::Next,
            "waits for the merge queue",
            None,
        ),
        (
            |made| stands(made, by_its_branch()),
            State::Waits,
            "needs approval by the policy of main, since 4:02 PM",
            yes,
        ),
        (
            |made| {
                let (is_mended, is_sent_back) = (true, true);
                stands(
                    made,
                    Stands {
                        is_mended,
                        is_sent_back,
                        ..for_a_seat()
                    },
                );
            },
            State::Next,
            "came back, and its fix waits for a free seat, 2 of 3 in line",
            None,
        ),
        (
            |made| {
                manual(made);
                set_by(made, |set_at| MadeBy::Member {
                    member: "member-7f3a".to_owned(),
                    set_at,
                });
            },
            State::Waits,
            "needs approval since 3:51 PM: member-7f3a set it to wait at 2:10 PM",
            yes,
        ),
        (
            |made| {
                manual(made);
                set_by(made, |set_at| MadeBy::Agent {
                    place: PLACE.to_owned(),
                    set_at,
                });
            },
            State::Waits,
            "needs approval since 3:51 PM: an agent set it to wait at 2:10 PM",
            yes,
        ),
        (
            |made| {
                made.standing.plan.units[0].state = UnitState::Dropped;
                made.standing.plan.bolts[0].goal = "  A goal with no full stop ".into();
            },
            State::Next,
            "goes to main next",
            None,
        ),
    ];
    for (at, (change, state, note, waits)) in cases.into_iter().enumerate() {
        let units = vec![
            is(UnitState::Merged, unit(1, Some(1), "first", &[])),
            is(UnitState::Merged, unit(2, Some(1), "second", &[])),
        ];
        let mut made = Made::of(vec![bolt(1, "the-bolt")], units);
        made.lands(1, FIXED);
        made.lands(2, HEAD);
        change(&mut made);
        let glance = made.glance();
        let [line] = &glance.repositories[0].lines[..] else {
            panic!("case {at}: {glance:?}");
        };
        assert_eq!((line.state, &*line.note), (state, note), "case {at}");
        assert!(!line.title.ends_with(['.', ' ']), "case {at}: {line:?}");
        let said: Vec<&str> = glance.waits.iter().map(|(words, _)| &**words).collect();
        assert_eq!(said, waits.into_iter().collect::<Vec<_>>(), "case {at}");
        assert_eq!((glance.at_work, glance.to_come), (0, 0), "case {at}");
    }
}

/// What waits for the person or failed stands first, then what is at work, what started and
/// waits for something else or is not known, what has its turn, and what comes later; within each, the bolts by the repository's
/// line and then the units with no bolt.
#[test]
fn the_order_under_a_repository() {
    use UnitState::Started;
    let units = vec![
        unit(1, None, "alone-next", &[]),
        is(Started, unit(2, None, "alone-asks", &[])),
        unit(3, Some(1), "first-later", &[4]),
        unit(4, Some(1), "first-next", &[]),
        is(Started, unit(5, Some(1), "first-works", &[])),
        unit(6, Some(2), "second-next", &[]),
        is(Started, unit(7, Some(2), "second-asks", &[])),
        is(Started, unit(8, Some(2), "second-works", &[])),
        is(Started, unit(9, Some(1), "first-waits", &[])),
        is(Started, unit(10, None, "alone-unsaid", &[])),
    ];
    let mut made = Made::of(vec![bolt(1, "the-first"), bolt(2, "the-second")], units);
    made.stands.insert(id(0xc2), asks());
    made.stands.insert(id(0xc7), asks());
    made.stands.insert(id(0xc9), for_a_seat());
    made.stands.insert(id(0xca), not_known());
    assert_eq!(
        lines(&made.glance()),
        [
            ("second asks", "asks you"),
            ("alone asks", "asks you"),
            ("first works", "at work"),
            ("second works", "at work"),
            ("first waits", "waits for a free seat, 2 of 3 in line"),
            ("alone unsaid", "not known"),
            ("first next", "next"),
            ("second next", "next"),
            ("alone next", "next"),
            ("first later", "after first next"),
        ]
    );
}

/// Two repositories that share their name are headed with their owners, and
/// a third one without; one whose units were all dropped has no heading.
#[test]
fn two_repositories_with_one_name() {
    let units = vec![
        of_repository("example/kit", unit(1, None, "one", &[])),
        of_repository("sample/kit", unit(2, None, "two", &[])),
        of_repository("sample/lantern", unit(3, None, "three", &[])),
        of_repository(
            "other/lantern",
            is(UnitState::Dropped, unit(4, None, "four", &[])),
        ),
    ];
    let glance = Made::of(Vec::new(), units).glance();
    let names: Vec<&str> = glance.repositories.iter().map(|each| &*each.name).collect();
    assert_eq!(names, ["example/kit", "sample/kit", "lantern"]);
}

/// Each thing that waits, in its order, with the one command that answers
/// it, on the drive that the plan is of; of two proposals each by the start
/// of its id, and of one by none.
#[test]
fn what_waits_has_one_command_each() {
    use UnitState::{Merged, Started};
    let mut manual = bolt(1, "a-manual-bolt");
    manual.policy = Some(Policy::Manual);
    let mut closed = bolt(3, "a-closed-bolt");
    closed.state = BoltState::Closed;
    let units = vec![
        unit(1, Some(3), "left", &[]),
        is(UnitState::CameBack, unit(2, None, "returned", &[])),
        is(Merged, unit(3, Some(2), "in-the-sent-back", &[])),
        is(Started, unit(4, None, "asks", &[])),
        is(Merged, unit(5, Some(1), "in-the-manual", &[])),
    ];
    let mut made = Made::of(vec![manual, bolt(2, "a-sent-back-bolt"), closed], units);
    made.stands.insert(id(0xc4), asks());
    made.stands.insert(id(0xb2), came_back());
    made.idle = Some("Nothing runs on this drive, and 2 units wait for it".into());
    let (one, other) = ("ab12".repeat(8), "ab13".repeat(8));
    made.standing.proposals = vec![a_proposal(&one)];
    let waits = |made: &Made| -> Vec<(String, String)> {
        made.on(&|command| format!("{command} --drive d1")).waits
    };
    let of = |words: &str, command: &str| (words.to_owned(), format!("{command} --drive d1"));
    let expected = [
        // The resident goes on with each drive, so its command names none.
        (
            "Nothing runs on this drive, and 2 units wait for it".to_owned(),
            "rollway host".to_owned(),
        ),
        of("Build this unit?", "rollway approve"),
        of(
            "Send this to main? The goal of a-manual-bolt",
            "rollway approve --bolt a-manual-bolt",
        ),
        of("An agent asks a question", "rollway show asks"),
        of("A merge came back", "rollway show in-the-sent-back"),
        of("A unit came back", "rollway status"),
        of("A bolt landed without its unit", "rollway show left"),
    ];
    assert_eq!(waits(&made), expected);

    made.standing.proposals.push(a_proposal(&other));
    let two = waits(&made);
    assert_eq!(two.len(), expected.len() + 1);
    assert_eq!(two[1], of("Build this unit?", "rollway approve ab12"));
    assert_eq!(two[2], of("Build this unit?", "rollway approve ab13"));
}

/// Two units of one name in two repositories, each of whose agents asks: the
/// command of each names its own by a start of its id. A bolt's yes names
/// the repository where another has an open bolt of its name.
#[test]
fn a_name_of_two_repositories() {
    let (one, other) = ("a1b2".repeat(8), "c3d4".repeat(8));
    let tidy = |id: &str, repository: &str| Unit {
        id: id.to_owned(),
        ..of_repository(
            repository,
            is(UnitState::Started, unit(1, None, "tidy", &[])),
        )
    };
    let units = vec![
        tidy(&one, "example/anchor"),
        tidy(&other, "example/lantern"),
    ];
    let mut made = Made::of(Vec::new(), units);
    made.stands.insert(one.clone(), asks());
    made.stands.insert(other.clone(), asks());
    let glance = made.glance();
    let commands: Vec<&str> = glance.waits.iter().map(|(_, command)| &**command).collect();
    assert_eq!(commands, ["rollway show a1b2", "rollway show c3d4"]);
    for (start, whole) in [("a1b2", &one), ("c3d4", &other)] {
        let found = named(&made.standing.plan, start).unwrap().unwrap();
        assert_eq!(&found.id, whole);
    }

    let mut bolts = vec![bolt(1, "the-bolt"), bolt(2, "the-bolt")];
    bolts[1].repository = "example/anchor".into();
    let units = vec![
        is(UnitState::Merged, unit(1, Some(1), "first", &[])),
        of_repository("example/anchor", unit(2, Some(2), "second", &[])),
    ];
    bolts[0].policy = Some(Policy::Manual);
    let glance = Made::of(bolts, units).glance();
    assert_eq!(
        glance.waits[0].1,
        format!("rollway approve --bolt the-bolt --repository {ROLLWAY}")
    );
}

/// The yes of a bolt names its head only where flume gives another than the
/// commit of the unit that merged last, which the command takes by itself.
#[test]
fn a_fixed_bolts_yes_names_its_head() {
    for (head, more) in [
        (None, String::new()),
        (Some(HEAD), String::new()),
        (Some(FIXED), format!(" --artifact {FIXED}")),
    ] {
        let mut manual = bolt(1, "the-bolt");
        manual.policy = Some(Policy::Manual);
        let units = vec![is(UnitState::Merged, unit(1, Some(1), "first", &[]))];
        let mut made = Made::of(vec![manual], units);
        made.lands(1, HEAD);
        let stands = Stands {
            head: head.map(str::to_owned),
            ..Stands::default()
        };
        made.stands.insert(id(0xb1), stands);
        let command = format!("rollway approve --bolt the-bolt{more}");
        assert_eq!(made.glance().waits[0].1, command);
    }
}

/// The page of a plan whose units have all merged says so and that nothing
/// is left; one with an ended bolt that is still to land does not.
#[test]
fn a_plan_with_nothing_left() {
    let mut closed = bolt(1, "the-bolt");
    closed.state = BoltState::Closed;
    let units = || {
        vec![
            is(UnitState::Merged, unit(1, Some(1), "first", &[])),
            is(UnitState::Dropped, unit(2, Some(1), "second", &[])),
        ]
    };
    let page = Made::of(vec![closed], units()).glance().page(&plain_look());
    assert_eq!(
        flat(&plain(&[page])),
        "Your plan 1 done Nothing is left to do. rollway 1 done \
         The done ones: rollway plan --done"
    );
    let page = Made::of(vec![bolt(1, "the-bolt")], units())
        .glance()
        .page(&plain_look());
    assert_eq!(
        flat(&plain(&[page])),
        "Your plan 1 done rollway 1 done next The goal of the-bolt goes to main next \
         The done ones: rollway plan --done"
    );
    let page = Made::of(Vec::new(), Vec::new())
        .glance()
        .page(&plain_look());
    assert_eq!(flat(&plain(&[page])), "Your plan Nothing is left to do.");
}

/// The done units alone, in the order in which they merged, each with where
/// it landed; and that there is none.
#[test]
fn the_done_units() {
    use UnitState::Merged;
    let mut closed = bolt(1, "a-closed-bolt");
    closed.state = BoltState::Closed;
    let units = vec![
        is(Merged, unit(1, Some(1), "on-the-branch", &[])),
        is(Merged, unit(2, Some(2), "in-an-open-bolt", &[])),
        is(Merged, unit(3, None, "with-no-bolt", &[])),
        unit(4, None, "still-queued", &[]),
        of_repository("example/anchor", unit(5, None, "queued-too", &[])),
    ];
    let mut made = Made::of(vec![closed, bolt(2, "an-open-bolt")], units);
    made.merged = vec![MergedBolt {
        bolt: id(0xb1),
        branch: "main".into(),
        revision: HEAD.into(),
        at: AT.into(),
    }];
    for n in [3, 1, 2] {
        made.lands(n, HEAD);
    }
    assert_eq!(
        flat(&plain(&[made.glance().done_page()])),
        "Your plan 3 done, 2 to come rollway 3 done done with no bolt landed \
         done on the branch on main done in an open bolt in its bolt"
    );
    let none = Made::of(Vec::new(), Vec::new()).glance().done_page();
    assert_eq!(flat(&plain(&[none])), "Your plan No unit is done yet.");
}

/// Since when each work of [`made_up`] waits and for what: one of each kind, and of each
/// source of an approval.
fn long_waits_of_each_kind() -> BTreeMap<String, Wait> {
    let person = |act: For, made_by: Option<MadeBy>| WaitsOn::Person {
        act,
        command: Some("rollway show a-unit".to_owned()),
        made_by,
    };
    let named = |work: WorkType, id: String| Named {
        work,
        id,
        name: "a-name".to_owned(),
        runs: None,
    };
    let after = |units: &[u8]| {
        let units = units.iter();
        let work = units.map(|n| named(WorkType::Unit, id(0xc0 + n))).collect();
        WaitsOn::Work { work }
    };
    let set_at = moment(14, 10);
    let by_a_member = MadeBy::Member {
        member: "member-7f3a".to_owned(),
        set_at,
    };
    let by_an_agent = MadeBy::Agent {
        place: PLACE.to_owned(),
        set_at,
    };
    let bolt = vec![named(WorkType::Bolt, id(0xb2))];
    let of_design = WaitsOn::Agent {
        role: "design".to_owned(),
        act: For::Answer,
    };
    let by = Some("planner".to_owned());
    let waits = [
        (0xb2, (9, 30), person(For::Move, None)),
        (0xb4, (10, 0), person(For::Move, None)),
        (0xc2, (11, 20), person(For::Answer, None)),
        (0xc5, (12, 0), WaitsOn::Run),
        (0xc6, (13, 5), after(&[5])),
        (0xc7, (13, 5), after(&[5, 6])),
        (0xc8, (13, 20), WaitsOn::Work { work: bolt }),
        (0xd1, (14, 0), of_design),
        (0xd3, (14, 30), WaitsOn::Hold { by }),
        (0xd6, (15, 0), WaitsOn::Planning),
        (0xd7, (15, 10), WaitsOn::Boom),
        (0xd8, (15, 20), WaitsOn::Join),
        (0xb3, (15, 51), person(For::Approval, Some(by_a_member))),
        (0xb7, (15, 55), person(For::Approval, Some(by_an_agent))),
        (0xd2, (16, 10), WaitsOn::MergeQueue),
        // Ten minutes and no more.
        (0xcf, (16, 20), person(For::Move, None)),
    ];
    let waits = waits.into_iter().map(|(n, (hour, minute), on)| {
        let since = Since::At(moment(hour, minute));
        (id(n), Wait { on, since })
    });
    waits.collect()
}

/// A made-up plan with a line of each kind, in three repositories.
fn made_up() -> Made {
    use UnitState::{Dropped, Merged, Started};
    const LANTERN: &str = "example/lantern";
    const ANCHOR: &str = "example/anchor";
    const HARBOR: &str = "example/harbor";
    let bolt = |n: u8, repository: &str, name: &str, goal: &str| Bolt {
        repository: repository.to_owned(),
        goal: goal.to_owned(),
        ..bolt(n, name)
    };
    let unit =
        |n: u8, repository: &str, bolt: Option<u8>, name: &str, waits: &[u8], words: &str| {
            of_repository(repository, titled(words, unit(n, bolt, name, waits)))
        };
    let lit = "The lamp is lit at dusk.";
    let mut back = bolt(2, LANTERN, "a-spare-lamp", "A spare lamp stands by.");
    back.came_back = true;
    let mut manual = bolt(3, ANCHOR, "a-chain", "A chain holds in a storm.");
    manual.policy = Some(Policy::Manual);
    let mut float = bolt(7, ANCHOR, "a-float", "A float marks the anchor.");
    float.policy = Some(Policy::Manual);
    let mut closed = bolt(8, HARBOR, "a-pier", "A pier stands.");
    closed.state = BoltState::Closed;
    let bolts = vec![
        bolt(1, LANTERN, "a-lit-lamp", lit),
        back,
        manual,
        bolt(4, ANCHOR, "a-lighter-anchor", "The anchor is lighter."),
        bolt(5, ANCHOR, "a-dry-rope", "The rope stays dry."),
        bolt(6, ANCHOR, "a-bell", "A bell rings in fog."),
        float,
        closed,
    ];
    let anchor = |n: u8, bolt: u8, name: &str| {
        is(
            Merged,
            unit(n, ANCHOR, Some(bolt), name, &[], "An ended unit"),
        )
    };
    let units = vec![
        is(
            Merged,
            unit(1, LANTERN, Some(1), "a-wick", &[], "The wick burns evenly"),
        ),
        is(
            Started,
            unit(
                2,
                LANTERN,
                Some(1),
                "an-oil",
                &[],
                "The lamp burns one kind of oil",
            ),
        ),
        is(
            Started,
            unit(
                3,
                LANTERN,
                Some(1),
                "a-lens",
                &[],
                "A lens throws the light twice as far",
            ),
        ),
        is(
            Started,
            unit(
                4,
                LANTERN,
                Some(1),
                "a-flint",
                &[],
                "A flint lights the lamp",
            ),
        ),
        unit(5, LANTERN, Some(1), "a-hook", &[], "A hook holds the lamp"),
        unit(
            6,
            LANTERN,
            Some(1),
            "a-shade",
            &[5],
            "A shade turns the light down",
        ),
        unit(
            7,
            LANTERN,
            Some(1),
            "a-guard",
            &[5, 6],
            "A guard keeps a hand from the glass while the lamp burns",
        ),
        unit(
            8,
            LANTERN,
            Some(2),
            "a-spare",
            &[],
            "A spare lamp hangs beside the first",
        ),
        anchor(9, 3, "a-link"),
        anchor(10, 4, "a-lighter-shank"),
        anchor(11, 5, "a-cover"),
        anchor(12, 6, "a-clapper"),
        anchor(13, 7, "a-cork"),
        unit(
            14,
            HARBOR,
            Some(8),
            "a-ladder",
            &[],
            "A ladder goes down to the water",
        ),
        is(
            UnitState::CameBack,
            unit(15, HARBOR, None, "a-sign", &[], "A sign names the harbor"),
        ),
        is(
            Dropped,
            unit(0, HARBOR, None, "a-flag", &[], "A flag flies"),
        ),
    ];
    let mut units: Vec<Unit> = units;
    for (n, name, words) in [
        (16, "a-wire", "A wire holds the glass"),
        (17, "a-mirror", "A mirror stands behind the flame"),
        (18, "a-vent", "A vent lets the smoke out"),
        (19, "a-key", "A key winds the clockwork"),
        (20, "a-rope", "A rope stays dry"),
        (21, "a-stand", "A stand bears the lamp"),
    ] {
        units.push(is(Started, unit(n, LANTERN, Some(1), name, &[], words)));
    }
    for (n, name, words) in [
        (22, "a-gauge", "A gauge shows how much oil is left"),
        (23, "a-flue", "A flue draws the heat away"),
        (24, "a-bracket", "A bracket bears the spare lamp"),
    ] {
        units.push(unit(n, LANTERN, Some(1), name, &[], words));
    }
    let mut made = Made::of(bolts, units);
    let held = Change {
        hold: Some(Hold {
            by: Some("planner".to_owned()),
            until: "it is started".to_owned(),
            ..Hold::default()
        }),
        ..Change::of(LANTERN, "a-key", What::Held)
    };
    for (id, stands) in [
        (id(0xd0), for_a_seat()),
        (
            id(0xd1),
            Stands {
                role: Some("design".to_owned()),
                ..Stands::default()
            },
        ),
        (
            id(0xd3),
            Stands {
                hold: Some(held),
                ..Stands::default()
            },
        ),
        (id(0xd2), waits_on(WaitsOn::MergeQueue)),
        (id(0xd4), not_known()),
        (id(0xd5), by_its_branch()),
        (id(0xc2), asks()),
        (id(0xc4), under_test()),
        (id(0xb4), came_back()),
        (id(0xb5), under_test()),
        (
            id(0xb6),
            Stands {
                is_mended: true,
                wait: None,
                ..came_back()
            },
        ),
    ] {
        made.stands.insert(id, stands);
    }
    for n in [1, 9, 10, 11, 12, 13] {
        made.lands(n, HEAD);
    }
    made.waits = long_waits_of_each_kind();
    let mut first = a_proposal(&id(0xa1));
    first.repositories = vec![LANTERN.into(), ANCHOR.into(), HARBOR.into()];
    first.state = ProposalState::Approved;
    made.standing.proposals = vec![first, a_proposal(&id(0xa2))];
    made.idle = Some(
        "Nothing runs on this drive since 3:51 PM, and 4 units and 3 bolts wait for it".into(),
    );
    made.over = vec![PassedOver {
        bolt: Some(id(0xb2)),
        words: format!(
            "bolt {} (a-spare-lamp) is manual, and a manual bolt keeps its policy",
            id(0xb2)
        ),
        ..PassedOver::default()
    }];
    made
}

/// The page of the made-up plan, in color and in plain text, in a narrow
/// terminal and in one wider than a page grows. Each is written from the
/// look and from what the page is to say.
#[test]
fn the_plan_at_a_glance() {
    use weir_terminal::Look;
    let glance = made_up().glance();
    let look = |width: usize| {
        let look = Look::plain(width);
        glance.page(&look).render(&look)
    };
    let color = |width: usize| tagged(&[glance.page(&Look::color(width))], width);
    insta::assert_snapshot!("the-plan-in-color-at-80", color(80));
    insta::assert_snapshot!("the-plan-in-color-at-120", color(120));
    insta::assert_snapshot!("the-plan-plain-at-80", look(80));
    insta::assert_snapshot!("the-plan-plain-at-120", look(120));
}

/// No id, commit, event or claim stands on the page, and the words that the
/// person does not use are on none of it.
#[test]
fn the_plan_names_no_id_and_no_stage() {
    let mut made = made_up();
    made.over[0].event = "v1.BoltPolicySet".into();
    let glance = made.glance();
    for page in [glance.page(&plain_look()), glance.done_page()] {
        let text = plain(&[page]);
        for no in [
            "00000000", HEAD, "v1.", "@", CLAIM, PLACE, "piece", "example/",
        ] {
            assert!(!text.contains(no), "{no}: {text}");
        }
        let told = text.replace("waits for you  ", "");
        assert!(!told.contains("for you "), "{text}");
    }
}

/// The plan of two started units with no bolt, `first` and `second`, whose
/// places flume gives so.
async fn of_two(kit: &Kit, first: Value, second: Value) -> crate::commands::Answer {
    let mut host = support::host(kit, "");
    let world = World::default();
    host.run = Box::new(world.clone());
    let (one, other) = (id(0xc1), id(0xc2));
    let units = [
        support::no_bolt(&one, "first"),
        support::no_bolt(&other, "second"),
    ];
    support::approved(&host, id(0xa1), &[], &units).await;
    for unit in [&one, &other] {
        let started = json!({"unit": unit, "place": PLACE, "branch": "main", "at": AT, "seq": 20});
        support::write(&host, "v1.UnitStarted", started).await;
    }
    world.goes("chore--first", &[Step::Is(first)]);
    world.goes("chore--second", &[Step::Is(second)]);
    plan(&mut host, false).await.unwrap()
}

/// What waits for the person where of [`of_two`] the second alone asks them:
/// its question, and that nothing runs the work.
const SECOND_ASKS: &str = "waits for you 2 wait on you \
                           Nothing runs on this drive, and 2 units wait for it rollway host \
                           An agent asks a question rollway show second rollway";

/// The status of a place whose agent asks `words` of `role`, or of nobody.
fn asking(words: &str, role: Option<&str>) -> Value {
    json!({
        "current": "code",
        "stages": [{
            "name": "code", "state": "stopped", "starts": 1, "end": {"addressee": role},
        }],
        "waiting_on": {"act": "retry", "stage": "code", "why": "answer", "words": words},
    })
}

/// A unit that a role holds back beside one whose agent asks the person: one
/// question waits for them, and not two. The hold gives who put it and two lines of its
/// reason, and asks nothing.
#[test]
fn one_on_hold_beside_one_that_asks() {
    kit::run(Setup::default(), |kit| async move {
        let reason = "The oven is cold.\n\nThe baker lights it.\nThe rye goes in then.";
        let held = json!({
            "current": "code",
            "stages": [{"name": "code", "state": "waiting", "starts": 0}],
            "holds": [{
                "on": "stage", "stage": "code", "by": "example/planner", "since": 1_798_321_310,
                "words": reason,
            }],
            "waiting_on": {"act": "retry", "stage": "code", "why": "on_hold", "words": "on hold"},
        });
        let answer = of_two(&kit, held, asking("Which color?", None)).await;
        let text = answer.text();
        assert!(text.contains(SECOND_ASKS), "{text}");
        let line =
            "next first held, by example/planner, since 9:41 PM UTC on 26 December, until it is started \
                    The oven is cold. The baker lights it...";
        assert!(text.contains(line), "{text}");
        assert!(!text.contains("The rye goes in then."), "{text}");
        let units = &answer.json["repositories"][0]["no_bolt"];
        assert_eq!(units[0]["asks"], json!([]));
        assert_eq!(units[0]["hold"]["change"], "held");
        assert_eq!(units[0]["hold"]["hold"]["by"], "example/planner");
        assert_eq!(units[1]["hold"], Value::Null);
        assert_eq!(units[1]["asks"][0]["words"], "Which color?");
    });
}

/// An agent that asks a role beside one that names nobody: one question waits
/// for the person, and not two, and the JSON gives both questions.
#[test]
fn a_question_to_a_role_beside_one_to_nobody() {
    kit::run(Setup::default(), |kit| async move {
        let role = asking("Which font?", Some("example/design"));
        let answer = of_two(&kit, role, asking("Which color?", None)).await;
        let text = answer.text();
        assert!(text.contains(SECOND_ASKS), "{text}");
        assert!(text.contains("next first asks design"), "{text}");
        let units = &answer.json["repositories"][0]["no_bolt"];
        assert_eq!(units[0]["asks"][0]["words"], "Which font?");
        assert_eq!(units[1]["asks"][0]["words"], "Which color?");
    });
}
