//! What `rollway milestones` says of milestones in a store, where a script
//! stands for timber, Boom, flume and git, and how often it asks each.

use rollway_rules::signed::milestones_hash;
use rollway_rules::UnitState;
use serde_json::{json, Value};
use weir_resident::kit::{self, Answer as Gives, Kit, Scripted, Setup};

use super::*;
use crate::commands::status::status;
use crate::commands::support::{
    self, id, kind, logged, made_bolt, no_bolt, tagged, AT, CLAIM, OTHER, PLACE, ROLLWAY, SIGNATURE,
};
use crate::commands::{printed, Answer};
use crate::drive::local;
use crate::timber::script::Script;

/// Another repository of the plan.
const BOOM: &str = "boomdrivedev/boom";
/// A claim that no unit names unless a test says so.
const OTHER_CLAIM: &str = "a-plan-is-read-at-a-glance@0123456789ab";
/// An older version of [`CLAIM`].
const OLDER: &str = "rollway-keeps-the-plan@ba9876543210";
const MEMBER: &str = "member-7f3a";
const FOLDER: &str = "/clones/rollway";
/// What is said where nothing listens on timber's socket.
const NO_ANSWER: &str = "timber's process on this computer gave no answer on its socket";

const FIRST: u8 = 0xd1;
const SECOND: u8 = 0xd2;
const THIRD: u8 = 0xd3;

/// A host with what stands for its programs.
struct World {
    host: Host,
    timber: Script,
    run: Scripted,
}

impl World {
    fn new(kit: &Kit) -> World {
        let (timber, run) = (Script::default(), support::empty_flume());
        let mut host = support::host(kit, "");
        host.timber = Box::new(timber.clone());
        host.run = Box::new(run.clone());
        World { host, timber, run }
    }

    /// Changes the drive's milestones by `changes`.
    async fn change(&self, changes: &[Value]) {
        let standing = self.standing().await;
        let changed = json!({
            "milestones_hash": milestones_hash(&standing), "changes": changes,
            "signature": SIGNATURE, "at": AT,
        });
        support::write(&self.host, "v1.MilestonesChanged", changed).await;
    }

    async fn standing(&self) -> Standing {
        let read = self.host.store.reading(|reading| reading.standing());
        read.await.unwrap()
    }

    /// Writes that the milestone `n` was reached with the targets that it has, at
    /// `at`.
    async fn reach(&self, n: u8, at: &str) {
        let standing = self.standing().await;
        let targets = &standing.milestone(&id(n)).unwrap().targets;
        let reached = json!({"milestone": id(n), "targets": targets, "at": at});
        support::write(&self.host, "v1.MilestoneReached", reached).await;
    }

    /// The member of the target `target` in words of the milestone `n` ends it.
    async fn end(&self, n: u8, target: u8) {
        let standing = self.standing().await;
        let ended = json!({
            "milestone": id(n), "target": id(target),
            "milestones_hash": milestones_hash(&standing), "words": "It is.",
            "signature": SIGNATURE, "at": AT,
        });
        support::write(&self.host, "v1.MilestoneTargetEnded", ended).await;
    }

    /// Plans `units` by the proposal `n`, which is approved.
    async fn plans(&self, n: u8, units: &[Value]) {
        support::approved(&self.host, id(n), &[], units).await;
    }

    /// The unit `n`, in no bolt, starts and lands as [`landing`] of `n`.
    async fn lands(&self, n: u8) {
        let seq = 20 + 2 * u64::from(n);
        let started = json!({
            "unit": id(n), "place": PLACE, "branch": "main", "at": AT, "seq": seq,
        });
        support::write(&self.host, "v1.UnitStarted", started).await;
        let merged = json!({
            "unit": id(n), "revision": landing(n), "branch": "main", "at": AT, "seq": seq + 1,
        });
        support::write(&self.host, "v1.UnitMerged", merged).await;
    }

    /// A member drops the unit `n`, which never started.
    async fn drops(&self, n: u8) {
        let work = json!({"type": "unit", "id": id(n)});
        let removal = support::removal(&self.host, work, Value::Null).await;
        self.host.store.write(&removal).await.unwrap();
    }

    /// Plans and lands one unit for [`CLAIM`] in Rollway, `0xc1`.
    async fn has_landed(&self) {
        self.plans(0xa1, &[work(0xc1, ROLLWAY, CLAIM)]).await;
        self.lands(0xc1).await;
    }

    /// Has flume give Rollway's clone, and git say there whether the tag
    /// `v0.3.0` holds the landings of `units`.
    fn git_holds(&self, units: &[u8], holds: bool) {
        let clone = json!({"clone": {"folder": FOLDER}}).to_string();
        let gives = Gives::code(0).stdout(clone);
        self.run
            .script("flume", &["clone", "--json", ROLLWAY], gives);
        let landings: Vec<String> = units.iter().map(|n| landing(*n)).collect();
        let mut arguments = vec!["-C", FOLDER, "rev-list", "--max-count=1"];
        arguments.extend(landings.iter().map(String::as_str));
        arguments.extend(["--not", "refs/tags/v0.3.0", "--"]);
        let past = if holds { "" } else { landings[0].as_str() };
        self.run
            .script("git", &arguments, Gives::code(0).stdout(past.to_owned()));
    }

    /// Has Boom register both repositories, and give `rules` for the other one.
    fn boom_gives(&self, rules: &[&str]) {
        let registered = json!({"repositories": [
            {"name": "rollway", "remote": format!("https://github.com/{ROLLWAY}.git")},
            {"name": "boom", "remote": format!("https://github.com/{BOOM}.git")},
        ]});
        let rules = rules
            .iter()
            .map(|name| json!({"name": name, "kind": "decision", "version": "0123456789ab"}));
        let claims = json!({"claims": rules.collect::<Vec<_>>()});
        for (arguments, answer) in [
            (&["repo", "show", "--json"][..], registered),
            (&["query", "--repository", "boom", "--json"], claims),
        ] {
            let gives = Gives::code(0).stdout(answer.to_string());
            self.run.script("boom", arguments, gives);
        }
    }

    /// How often `program` was called with `first` as its first argument.
    fn called(&self, program: &str, first: &str) -> usize {
        let calls = self.run.calls().into_iter();
        calls
            .filter(|call| call.program == program)
            .filter(|call| call.arguments.first().is_some_and(|given| given == first))
            .count()
    }

    /// That no place was asked for: timber, flume's clones and git.
    fn asked_for_no_place(&self) {
        assert_eq!(self.timber.asked_versions(), Vec::<String>::new());
        assert_eq!(self.called("flume", "clone"), 0);
        assert_eq!(self.called("git", "-C"), 0);
    }

    /// That Boom was not asked either.
    fn asked_for_nothing(&self) {
        self.asked_for_no_place();
        assert_eq!(self.called("boom", "repo"), 0);
        assert_eq!(self.called("boom", "query"), 0);
    }

    /// The list, which is an answer with exit 0 as text and as JSON.
    async fn listed(&mut self) -> Answer {
        let outcome = milestones(&mut self.host).await;
        for json in [false, true] {
            assert_eq!(printed(&outcome, json).exit, 0);
        }
        outcome.unwrap()
    }
}

/// The commit that the unit `n` lands as.
fn landing(n: u8) -> String {
    format!("{n:02x}").repeat(20)
}

/// The unit `n` of `repository`, in no bolt, for `claim`.
fn work(n: u8, repository: &str, claim: &str) -> Value {
    let mut unit = no_bolt(&id(n), &format!("unit-{n:x}"));
    unit["repository"] = json!(repository);
    unit["claims"] = json!([claim]);
    unit
}

/// The target `n`: that the work of `claim` is on Rollway's channel `stable`.
fn on_stable(n: u8, claim: &str) -> Value {
    json!({
        "type": "channel", "id": id(n), "claim": claim, "repository": ROLLWAY,
        "component": "rollway", "channel": "stable",
    })
}

/// The target `n`, a sentence that [`MEMBER`] ends.
fn in_words(n: u8) -> Value {
    json!({
        "type": "words", "id": id(n), "words": "The sender's address is confirmed", "by": MEMBER,
    })
}

/// The change that makes the milestone `n` of `targets`, after `after`.
fn makes(n: u8, name: &str, targets: &[Value], after: Option<u8>) -> Value {
    json!({
        "act": "make", "after": after.map(id),
        "milestone": {
            "milestone": id(n), "name": name, "says": format!("The sentence of {name}"),
            "targets": targets,
        },
    })
}

/// timber's answer: `stable` of Rollway is at 0.3.0, which `production` runs.
fn at_0_3_0() -> Value {
    json!({"drive": "local", "repositories": [{
        "repository": {"owner": "boomdrivedev", "name": "rollway"},
        "read": "source",
        "channels": [{"component": "rollway", "channel": "stable", "head": {
            "answer": "ok",
            "value": {"version": "0.3.0", "index": "sha256:03", "moved_at": AT},
        }}],
        "versions": [
            {
                "component": "rollway", "version": "0.2.0", "index": "sha256:02",
                "tag": "v0.2.0", "runs": {"answer": "ok", "value": []},
            },
            {
                "component": "rollway", "version": "0.3.0", "index": "sha256:03",
                "tag": "v0.3.0",
                "runs": {"answer": "ok", "value": [
                    {"installation": "production", "converged_at": AT},
                ]},
            },
        ],
    }]})
}

/// The state and the reason of the target `at` of the milestone `of`, each by its
/// place in the list.
fn target(listed: &Answer, of: usize, at: usize) -> (String, String) {
    let target = &listed.json["milestones"][of]["targets"][at];
    let text = |field: &str| target[field].as_str().unwrap().to_owned();
    (text("state"), text("why"))
}

fn is(state: &str, why: &str) -> (String, String) {
    (state.to_owned(), why.to_owned())
}

/// The open milestone stands before the reached one, though the drive's order has
/// it after, and a dropped one is not there. The day is the computer's.
#[test]
fn two_milestones_one_reached() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[
                makes(FIRST, "the-plan-is-kept", &[on_stable(1, CLAIM)], None),
                makes(
                    SECOND,
                    "the-plan-is-read",
                    &[
                        on_stable(1, OTHER_CLAIM),
                        in_words(2),
                        on_stable(3, "a-plan-has-an-order@0123456789ab"),
                    ],
                    Some(FIRST),
                ),
                makes(THIRD, "the-plan-is-sung", &[in_words(1)], Some(SECOND)),
            ])
            .await;
        world.reach(FIRST, "2026-12-23T20:00:00Z").await;
        let drop = json!({"act": "drop", "milestone": id(THIRD)});
        world.change(&[drop]).await;
        world.host.offset = Some(UtcOffset::from_hms(9, 0, 0).unwrap());

        let listed = world.listed().await;
        let text = listed.text();
        let places = [
            "Your milestones 1 open, 1 reached",
            "the-plan-is-read 0 of 3 met The sentence of the-plan-is-read",
            "a-plan-is-read-at-a-glance",
            "The sender's address is confirmed",
            "a-plan-has-an-order",
            "the-plan-is-kept reached on 2026-12-24 The sentence of the-plan-is-kept",
            "rollway-keeps-the-plan met On rollway/stable.",
        ]
        .map(|words| {
            text.find(words)
                .unwrap_or_else(|| panic!("{words}: {text}"))
        });
        assert!(places.is_sorted(), "{text}");
        assert!(!text.contains("the-plan-is-sung"), "{text}");
        let named = listed.json["milestones"].as_array().unwrap().iter();
        let named: Vec<&str> = named.map(|each| each["name"].as_str().unwrap()).collect();
        assert_eq!(named, ["the-plan-is-read", "the-plan-is-kept"]);
        world.asked_for_nothing();
    });
}

/// A claim with no unit has no work planned, and a place that nobody can tell is
/// not known. Each is an answer.
#[test]
fn a_claim_with_no_unit_and_a_place_nobody_can_tell() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let targets = [on_stable(1, OTHER_CLAIM), on_stable(2, CLAIM)];
        world
            .change(&[makes(FIRST, "the-plan-is-kept", &targets, None)])
            .await;
        world.has_landed().await;
        let listed = world.listed().await;
        assert_eq!(target(&listed, 0, 0), is("no-work", "No unit names it"));
        let why = format!("Its 1 unit landed, and {NO_ANSWER}");
        assert_eq!(target(&listed, 0, 1), is("not-known", &why));
        let text = listed.text();
        for words in [
            "a-plan-is-read-at-a-glance no work planned On rollway/stable.",
            &format!("rollway-keeps-the-plan not known On rollway/stable. {why}."),
        ] {
            assert!(text.contains(words), "{words}: {text}");
        }
    });
}

/// A drive with no milestone, and one whose only one was dropped, say how to make
/// one, on the drive that the command named.
#[test]
fn a_drive_with_no_milestone() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let none = "No milestone yet. Make one: rollway milestone make <file>";
        for is_named in [false, true] {
            let named = is_named.then(local);
            world.host.store = world.host.store.clone().naming(named);
            let listed = world.listed().await;
            let on_drive = if is_named { " --drive local" } else { "" };
            assert_eq!(listed.text(), format!("{none}{on_drive}"));
            assert_eq!(listed.json["milestones"], json!([]));
        }
        world.host.store = world.host.store.clone().naming(None);
        let dropped = json!({"act": "drop", "milestone": id(FIRST)});
        world
            .change(&[
                makes(FIRST, "the-plan-is-kept", &[in_words(1)], None),
                dropped,
            ])
            .await;
        assert_eq!(world.listed().await.text(), none);
    });
}

/// The state is worked out at each read, and no read writes an event.
#[test]
fn a_state_that_changes_with_the_plan() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[makes(
                FIRST,
                "the-plan-is-kept",
                &[on_stable(1, CLAIM)],
                None,
            )])
            .await;
        let (bolt, only) = (id(0xb1), id(0xc1));
        let unit = support::unit(&only, Some(&bolt), "first", &[]);
        let bolts = [made_bolt(&bolt, "the-bolt")];
        support::approved(&world.host, id(0xa1), &bolts, &[unit]).await;
        let before = logged(&kit).await;
        let listed = world.listed().await;
        assert_eq!(target(&listed, 0, 0), is("left", "0 of 1 units landed"));
        world.asked_for_nothing();
        assert_eq!(logged(&kit).await, before);

        support::merges(&world.host, &only).await;
        let revision = "b".repeat(40);
        let closed = json!({"bolt": bolt, "branch": "main", "revision": revision, "at": AT});
        support::write(&world.host, "v1.BoltClosed", closed).await;
        let before = logged(&kit).await;
        let listed = world.listed().await;
        assert_eq!(target(&listed, 0, 0).0, "not-known");
        assert!(!listed.text().contains("units landed"), "{}", listed.text());
        assert_eq!(logged(&kit).await, before);
    });
}

/// A reached milestone stays so: its target is met though the channel moved back,
/// and no place is asked for.
#[test]
fn a_reached_milestone_whose_place_moved_back() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[makes(
                FIRST,
                "the-plan-is-kept",
                &[on_stable(1, CLAIM)],
                None,
            )])
            .await;
        world.has_landed().await;
        world.reach(FIRST, AT).await;
        let mut older = at_0_3_0();
        let head = &mut older["repositories"][0]["channels"][0]["head"]["value"];
        head["version"] = json!("0.2.0");
        head["index"] = json!("sha256:02");
        world.timber.gives_versions(Said::Given(older));
        world.git_holds(&[0xc1], false);
        let listed = world.listed().await;
        assert_eq!(
            target(&listed, 0, 0),
            is("met", "Its milestone was reached")
        );
        world.asked_for_nothing();
    });
}

/// Work on another version is not the target's, and the target says how much
/// there is. Neither that nor a claim with no unit asks anything.
#[test]
fn work_on_another_version() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let targets = [on_stable(1, CLAIM), on_stable(2, OTHER_CLAIM)];
        world
            .change(&[makes(FIRST, "the-plan-is-kept", &targets, None)])
            .await;
        world.plans(0xa1, &[work(0xc1, ROLLWAY, OLDER)]).await;
        world.lands(0xc1).await;
        let listed = world.listed().await;
        let why = "1 unit is for another version of it";
        assert_eq!(target(&listed, 0, 0), is("no-work", why));
        assert_eq!(target(&listed, 0, 1), is("no-work", "No unit names it"));
        assert!(listed
            .text()
            .contains(&format!("On rollway/stable. {why}.")));
        world.asked_for_nothing();
    });
}

/// The names of the units of the first target of the first milestone under `field`.
fn named<'a>(listed: &'a Answer, field: &str) -> Vec<&'a str> {
    let units = &listed.json["milestones"][0]["targets"][0][field];
    let units = units.as_array().unwrap().iter();
    units.map(|unit| unit["name"].as_str().unwrap()).collect()
}

/// A target whose one unit a member dropped names that unit, and does not say that
/// no unit names its claim.
#[test]
fn the_one_unit_was_dropped() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[makes(
                FIRST,
                "the-plan-is-kept",
                &[on_stable(1, CLAIM)],
                None,
            )])
            .await;
        world.plans(0xa1, &[work(0xc1, ROLLWAY, CLAIM)]).await;
        world.drops(0xc1).await;
        let listed = world.listed().await;
        assert_eq!(
            target(&listed, 0, 0),
            is("no-work", "No unit is left for it")
        );
        assert_eq!(named(&listed, "units"), Vec::<&str>::new());
        let dropped = json!([{"unit": id(0xc1), "repository": ROLLWAY, "name": "unit-c1"}]);
        let held = &listed.json["milestones"][0]["targets"][0]["dropped"];
        assert_eq!(*held, dropped);
        let text = listed.text();
        let words = "no work planned On rollway/stable. A member dropped unit-c1.";
        assert!(text.contains(words), "{text}");
        assert!(!text.contains("No unit names it"), "{text}");
        world.asked_for_nothing();
    });
}

/// A dropped unit keeps no target from being met, and the target names it still.
#[test]
fn a_dropped_unit_beside_one_that_landed() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[makes(
                FIRST,
                "the-plan-is-kept",
                &[on_stable(1, CLAIM)],
                None,
            )])
            .await;
        let units = [work(0xc1, ROLLWAY, CLAIM), work(0xc2, ROLLWAY, CLAIM)];
        world.plans(0xa1, &units).await;
        world.lands(0xc1).await;
        world.drops(0xc2).await;
        world.timber.gives_versions(Said::Given(at_0_3_0()));
        world.git_holds(&[0xc1], true);
        let listed = world.listed().await;
        assert_eq!(target(&listed, 0, 0), is("met", "0.3.0 holds its 1 unit"));
        assert_eq!(named(&listed, "units"), ["unit-c1"]);
        assert_eq!(named(&listed, "dropped"), ["unit-c2"]);
        let words = "On rollway/stable, where 0.3.0 holds its 1 unit. A member dropped unit-c2.";
        assert!(listed.text().contains(words), "{}", listed.text());
    });
}

/// Where planning said that a repository needs no work for a claim that no unit
/// names, the target shows that reason and is not met.
#[test]
fn planning_said_that_no_work_is_needed() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[makes(
                FIRST,
                "the-plan-is-kept",
                &[on_stable(1, CLAIM)],
                None,
            )])
            .await;
        let units = [work(0xc2, BOOM, OTHER_CLAIM)];
        let mut made = support::proposal_made(&id(0xa1), &[], &units);
        made["no_work"] = json!([{
            "repository": BOOM, "claim": CLAIM, "why": "It holds no plan.",
            "looked_at": {"revision": "a".repeat(40), "paths": []},
        }]);
        support::write(&world.host, "v1.ProposalMade", made).await;
        let yes = support::yes_of(&world.host, &id(0xa1), &support::a_key()).await;
        support::write(&world.host, "v1.ProposalAnswered", yes).await;
        let listed = world.listed().await;
        let why = format!("{BOOM} needs no work for it: It holds no plan");
        assert_eq!(target(&listed, 0, 0), is("no-work", &why));
        let met = &listed.json["milestones"][0]["targets"][0]["met"];
        assert_eq!(*met, false);
        let words = format!("no work planned On rollway/stable. {why}.");
        assert!(listed.text().contains(&words), "{}", listed.text());
        world.asked_for_nothing();
    });
}

/// The sentences for what does not count: for two and for three dropped units, and
/// for a unit that nobody can judge, which the page gives once.
#[test]
fn what_does_not_count_in_words() {
    let target: Target = serde_json::from_value(on_stable(1, CLAIM)).unwrap();
    let units: Vec<Unit> = [1, 2, 3].map(|n| held(n, &format!("unit-{n}"))).into();
    let known = |why: Why<'static>, dropped: usize, is_judged: bool| {
        let why_not = "the cloud judges its amendment".to_owned();
        let not_judged = (!is_judged).then(|| (&units[2], why_not));
        let known = Known {
            target: &target,
            state: TargetState::NotKnown,
            why,
            units: Vec::new(),
            dropped: units[..dropped].iter().collect(),
            not_judged: not_judged.into_iter().collect(),
            no_work: Vec::new(),
            ended_at: None,
        };
        known.words(Some("rollway/stable"), None)
    };
    let left = || Why::Landed { landed: 0, of: 1 };
    let whether = "Whether unit-3 counts is not known: the cloud judges its amendment.";
    for (why, dropped, is_judged, expected) in [
        (
            left(),
            2,
            true,
            "0 of 1 units landed. A member dropped unit-1 and unit-2.".to_owned(),
        ),
        (
            left(),
            3,
            true,
            "0 of 1 units landed. A member dropped unit-1, unit-2 and unit-3.".to_owned(),
        ),
        (left(), 0, false, format!("0 of 1 units landed. {whether}")),
        (Why::NotJudged, 0, false, whether.to_owned()),
        (
            Why::NotJudged,
            1,
            false,
            format!("A member dropped unit-1. {whether}"),
        ),
    ] {
        let words = known(why, dropped, is_judged);
        assert_eq!(words, format!("On rollway/stable. {expected}"));
    }
}

/// A unit that merged into a bolt which is still open has not landed.
#[test]
fn a_unit_merged_into_an_open_bolt() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[makes(
                FIRST,
                "the-plan-is-kept",
                &[on_stable(1, CLAIM)],
                None,
            )])
            .await;
        let (bolt, in_it) = (id(0xb1), id(0xc2));
        let units = [
            work(0xc1, ROLLWAY, CLAIM),
            support::unit(&in_it, Some(&bolt), "first", &[]),
        ];
        let bolts = [made_bolt(&bolt, "the-bolt")];
        support::approved(&world.host, id(0xa1), &bolts, &units).await;
        support::merges(&world.host, &in_it).await;
        world.lands(0xc1).await;
        let listed = world.listed().await;
        assert_eq!(target(&listed, 0, 0), is("left", "1 of 2 units landed"));
        let landed = listed.json["milestones"][0]["targets"][0]["units"]
            .as_array()
            .unwrap()
            .iter()
            .map(|unit| (unit["state"].as_str(), unit["landed"].as_bool()));
        let merged = Some("merged");
        assert_eq!(
            landed.collect::<Vec<_>>(),
            [(merged, Some(true)), (merged, Some(false))]
        );
        world.asked_for_nothing();
    });
}

/// A waiting proposal with one more unit for the claim keeps the target open.
#[test]
fn a_proposal_that_waits() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[makes(
                FIRST,
                "the-plan-is-kept",
                &[on_stable(1, CLAIM)],
                None,
            )])
            .await;
        world.has_landed().await;
        let more = [work(0xc2, ROLLWAY, CLAIM)];
        support::made(&world.host, &id(0xa2), &[], &more).await;
        let listed = world.listed().await;
        let why = "A proposal waits for its answer";
        assert_eq!(target(&listed, 0, 0), is("left", why));
        world.asked_for_nothing();
    });
}

/// The world in which the work of a target landed in Rollway, the plan has work
/// of Boom's repository for another claim, and Boom gives [`CLAIM`] for it. With
/// `is_answered`, the plan's proposal says why that repository needs none.
async fn of_two_repositories(kit: &Kit, is_answered: bool) -> World {
    let world = World::new(kit);
    world
        .change(&[makes(
            FIRST,
            "the-plan-is-kept",
            &[on_stable(1, CLAIM), on_stable(2, CLAIM)],
            None,
        )])
        .await;
    let units = [work(0xc1, ROLLWAY, CLAIM), work(0xc2, BOOM, OTHER_CLAIM)];
    let mut made = support::proposal_made(&id(0xa1), &[], &units);
    if is_answered {
        made["no_work"] = json!([{
            "repository": BOOM, "claim": CLAIM, "why": "It holds no plan.",
            "looked_at": {"revision": "a".repeat(40), "paths": []},
        }]);
    }
    support::write(&world.host, "v1.ProposalMade", made).await;
    let yes = support::yes_of(&world.host, &id(0xa1), &support::a_key()).await;
    support::write(&world.host, "v1.ProposalAnswered", yes).await;
    world.lands(0xc1).await;
    world.boom_gives(&["rollway-keeps-the-plan"]);
    world.timber.gives_versions(Said::Given(at_0_3_0()));
    world.git_holds(&[0xc1], true);
    world
}

/// A second repository for which the claim stands and planning has not answered
/// keeps the target not known. Boom is asked once for two such targets, and no
/// place is asked for.
#[test]
fn a_second_repository_with_no_answer() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = of_two_repositories(&kit, false).await;
        let listed = world.listed().await;
        let why = format!("Planning has not said whether {BOOM} needs work for it");
        for at in [0, 1] {
            assert_eq!(target(&listed, 0, at), is("not-known", &why));
        }
        assert_eq!(world.called("boom", "query"), 1);
        world.asked_for_no_place();
    });
}

/// An approved reason is planning's answer for the second repository.
#[test]
fn a_reason_for_the_second_repository() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = of_two_repositories(&kit, true).await;
        let listed = world.listed().await;
        assert_eq!(target(&listed, 0, 0), is("met", "0.3.0 holds its 1 unit"));
        assert_eq!(world.called("boom", "query"), 0);
    });
}

/// Where Boom gives no answer for the second repository, the target says so in
/// Boom's words.
#[test]
fn a_boom_that_gives_no_answer() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = of_two_repositories(&kit, false).await;
        let silent = support::empty_flume();
        let refused = json!({"refused": {"reason": "the store is shut."}});
        silent.script(
            "boom",
            &["repo", "show", "--json"],
            Gives::code(2).stdout(refused.to_string()),
        );
        world.run = silent.clone();
        world.host.run = Box::new(silent);
        let listed = world.listed().await;
        let (state, why) = target(&listed, 0, 0);
        assert_eq!(state, "not-known");
        let says = format!("Boom does not say which rules stand for {BOOM}: ");
        assert!(why.starts_with(&says), "{why}");
        assert!(why.ends_with("the store is shut"), "{why}");
        assert_eq!(world.called("boom", "repo"), 1);
        world.asked_for_no_place();
    });
}

/// The world in which both units of two targets landed, and timber says that the
/// place of each is at 0.3.0, whose tag holds their landings where `holds`.
async fn at_a_version(kit: &Kit, holds: bool) -> World {
    let world = World::new(kit);
    let mut on_production = on_stable(2, CLAIM);
    on_production["type"] = json!("installation");
    let fields = on_production.as_object_mut().unwrap();
    fields.remove("channel");
    fields.insert("installation".to_owned(), json!("production"));
    world
        .change(&[makes(
            FIRST,
            "the-plan-is-kept",
            &[on_stable(1, CLAIM), on_production],
            None,
        )])
        .await;
    let units = [work(0xc1, ROLLWAY, CLAIM), work(0xc2, ROLLWAY, CLAIM)];
    world.plans(0xa1, &units).await;
    world.lands(0xc1).await;
    world.lands(0xc2).await;
    world.timber.gives_versions(Said::Given(at_0_3_0()));
    world.git_holds(&[0xc1, 0xc2], holds);
    world
}

/// The version at the channel and the one that the installation runs hold both
/// landings. timber and flume are asked once for the two.
#[test]
fn a_channel_that_holds_the_work() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = at_a_version(&kit, true).await;
        let listed = world.listed().await;
        for at in [0, 1] {
            assert_eq!(target(&listed, 0, at), is("met", "0.3.0 holds its 2 units"));
        }
        let text = listed.text();
        for place in ["stable", "production"] {
            let words = format!("met On rollway/{place}, where 0.3.0 holds its 2 units.");
            assert!(text.contains(&words), "{text}");
        }
        assert_eq!(world.timber.asked_versions(), [ROLLWAY]);
        assert_eq!(world.called("flume", "clone"), 1);
    });
}

/// A version whose own commit lacks a landing can hold it through a pin, so the
/// target is not known, and never not met.
#[test]
fn a_version_whose_commit_lacks_a_landing() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = at_a_version(&kit, false).await;
        let listed = world.listed().await;
        for (at, place) in ["rollway/stable", "rollway/production"].iter().enumerate() {
            let why = format!(
                "0.3.0 is on {place}, its own commit lacks this work, and timber does not say what it pins"
            );
            assert_eq!(target(&listed, 0, at), is("not-known", &why));
        }
    });
}

/// A clone that lacks the version's tag, which git then refuses, says so.
#[test]
fn a_clone_with_no_such_tag() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = at_a_version(&kit, true).await;
        let run = support::empty_flume();
        let clone = json!({"clone": {"folder": FOLDER}}).to_string();
        let gives = Gives::code(0).stdout(clone);
        run.script("flume", &["clone", "--json", ROLLWAY], gives);
        world.host.run = Box::new(run);
        let listed = world.listed().await;
        let why = "Its 2 units landed, and this computer's clone does not hold the tag v0.3.0";
        assert_eq!(target(&listed, 0, 0), is("not-known", why));
    });
}

/// A unit of another repository reaches the channel only through a pin, of which
/// nobody says anything, so git is not asked.
#[test]
fn work_of_another_repository() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[makes(
                FIRST,
                "the-plan-is-kept",
                &[on_stable(1, CLAIM)],
                None,
            )])
            .await;
        let units = [work(0xc1, ROLLWAY, CLAIM), work(0xc2, BOOM, CLAIM)];
        world.plans(0xa1, &units).await;
        world.lands(0xc1).await;
        world.lands(0xc2).await;
        world.timber.gives_versions(Said::Given(at_0_3_0()));
        let listed = world.listed().await;
        let why = format!("{BOOM} holds work of it, and timber does not say what a version pins");
        assert_eq!(target(&listed, 0, 0), is("not-known", &why));
        assert_eq!(world.called("git", "-C"), 0);
    });
}

/// With no timber on the computer each target says so. timber is asked once, and
/// no program of its name is started.
#[test]
fn no_timber_on_the_computer() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let targets = [on_stable(1, CLAIM), on_stable(2, CLAIM)];
        world
            .change(&[makes(FIRST, "the-plan-is-kept", &targets, None)])
            .await;
        world.has_landed().await;
        let listed = world.listed().await;
        let why = format!("Its 1 unit landed, and {NO_ANSWER}");
        for at in [0, 1] {
            assert_eq!(target(&listed, 0, at), is("not-known", &why));
        }
        assert_eq!(world.timber.asked_versions(), [ROLLWAY]);
        let calls = world.run.calls();
        assert!(calls.iter().all(|call| call.program != "timber"));
    });
}

/// A channel that timber names no head of is one of which it knows no version.
#[test]
fn a_channel_that_timber_has_no_record_of() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[makes(
                FIRST,
                "the-plan-is-kept",
                &[on_stable(1, CLAIM)],
                None,
            )])
            .await;
        world.has_landed().await;
        let mut given = at_0_3_0();
        given["repositories"][0]["channels"] = json!([]);
        world.timber.gives_versions(Said::Given(given));
        let listed = world.listed().await;
        let why = "Its 1 unit landed, and timber on this computer knows of no version there";
        assert_eq!(target(&listed, 0, 0), is("not-known", why));
    });
}

/// On a drive with the cloud no place is asked for, and the target names the
/// cloud.
#[test]
fn a_synced_drive() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let _cloud = support::with_the_cloud(&kit, &mut world.host).await;
        world
            .change(&[makes(
                FIRST,
                "the-plan-is-kept",
                &[on_stable(1, CLAIM)],
                None,
            )])
            .await;
        world.has_landed().await;
        let listed = world.listed().await;
        let why = "Its 1 unit landed, and the cloud knows where it runs";
        assert_eq!(target(&listed, 0, 0), is("not-known", why));
        world.asked_for_no_place();
    });
}

/// A target in words waits for its member's word, and then says who ended it and
/// when.
#[test]
fn a_target_in_words_before_and_after_the_word() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let targets = [in_words(1), on_stable(2, OTHER_CLAIM)];
        world
            .change(&[makes(FIRST, "the-plan-is-kept", &targets, None)])
            .await;
        let listed = world.listed().await;
        let waits = format!("Ends by the word of {MEMBER}");
        assert_eq!(target(&listed, 0, 0), is("left", &waits));
        let text = listed.text();
        let words = format!("The sender's address is confirmed left {waits}.");
        assert!(text.contains(&words), "{text}");

        world.end(FIRST, 1).await;
        let listed = world.listed().await;
        let ended = format!("{MEMBER} ended it on 2026-12-10");
        assert_eq!(target(&listed, 0, 0), is("met", &ended));
        world.asked_for_nothing();
    });
}

/// A milestone whose targets are all met stays open until somebody writes that it
/// was reached.
#[test]
fn each_target_met_and_not_written_as_reached() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let targets = [in_words(1), in_words(2)];
        world
            .change(&[makes(FIRST, "the-plan-is-kept", &targets, None)])
            .await;
        world.end(FIRST, 1).await;
        world.end(FIRST, 2).await;
        let listed = world.listed().await;
        let text = listed.text();
        let words = "Your milestones 1 open the-plan-is-kept 2 of 2 met \
                     The sentence of the-plan-is-kept \
                     Each target is met. Nobody has written it as reached yet.";
        assert!(text.starts_with(words), "{text}");
        assert_eq!(listed.json["milestones"][0]["state"], "open");
        assert_eq!(listed.json["milestones"][0]["left"], 0);
    });
}

/// The JSON counts what is left and what of that is not known, and gives each
/// target as the store holds it.
#[test]
fn one_met_one_left_and_one_not_known() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let targets = [in_words(1), in_words(2), on_stable(3, CLAIM)];
        world
            .change(&[makes(FIRST, "the-plan-is-kept", &targets, None)])
            .await;
        world.end(FIRST, 1).await;
        world.has_landed().await;
        let listed = world.listed().await;
        let milestone = &listed.json["milestones"][0];
        assert_eq!(milestone["milestone"], id(FIRST));
        assert_eq!(milestone["says"], "The sentence of the-plan-is-kept");
        assert_eq!(milestone["left"], 2);
        assert_eq!(milestone["not_known"], 1);
        assert_eq!(milestone["reached_at"], Value::Null);
        for (at, state) in ["met", "left", "not-known"].iter().enumerate() {
            let known = &milestone["targets"][at];
            assert_eq!(known["state"], *state);
            assert_eq!(known["met"], *state == "met");
            assert_eq!(known["target"], targets[at]);
        }
        let units = json!([{
            "unit": id(0xc1), "repository": ROLLWAY, "name": "unit-c1", "state": "merged",
            "landed": true,
        }]);
        assert_eq!(milestone["targets"][0]["units"], json!([]));
        assert_eq!(milestone["targets"][2]["units"], units);
    });
}

/// A change of the milestones that another host made while they changed is
/// passed over, and stands after them. An act on a bolt is not there.
#[test]
fn two_changes_at_once() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[makes(FIRST, "the-plan-is-kept", &[in_words(1)], None)])
            .await;
        let late = json!({
            "milestones_hash": milestones_hash(&Standing::default()),
            "changes": [makes(SECOND, "the-plan-is-sung", &[in_words(1)], None)],
            "signature": SIGNATURE, "at": AT,
        });
        support::commit_on(&kit, OTHER, "v1.MilestonesChanged", late).await;
        let of_bolt = json!({"bolt": id(0xb9), "policy": "manual", "by": MEMBER, "at": AT});
        support::commit_on(&kit, OTHER, "v1.BoltPolicySet", of_bolt).await;

        let listed = world.listed().await;
        let over = listed.json["passed_over"].as_array().unwrap();
        assert_eq!(over.len(), 1, "{over:?}");
        assert_eq!(over[0]["event"], "v1.MilestonesChanged");
        assert_eq!(over[0]["rule"], "milestones-changed-since");
        assert_eq!(over[0]["client"], OTHER);
        let text = listed.text();
        let words = format!(
            "passed over 2 v1.MilestonesChanged the milestones by a signature that names no key \
             on host {OTHER} milestones-changed-since: {}",
            over[0]["words"].as_str().unwrap()
        );
        assert!(text.ends_with(&words), "{text}");
        assert!(text.find("the-plan-is-kept") < text.find("passed over"));
        assert!(!text.contains("the-plan-is-sung"), "{text}");
        assert!(!text.contains("BoltPolicySet"), "{text}");
    });
}

/// A target of the work of `claim` at `place`, `<component>/<name>`, where
/// production is the one installation.
fn at_place(claim: &str, place: &str) -> Target {
    let (component, name) = place.split_once('/').unwrap();
    let field = if name == "production" {
        "installation"
    } else {
        "channel"
    };
    let mut target = json!({
        "type": field, "id": id(1), "claim": format!("{claim}@0123456789ab"),
        "repository": format!("lantern/{component}"), "component": component,
    });
    target[field] = json!(name);
    serde_json::from_value(target).unwrap()
}

/// A milestone with what is known of each of its targets.
fn made(name: &str, says: &str, state: MilestoneState, targets: &[Target]) -> Milestone {
    Milestone {
        milestone: id(FIRST),
        name: name.to_owned(),
        says: says.to_owned(),
        targets: targets.to_vec(),
        state,
        ended: std::collections::BTreeSet::new(),
    }
}

/// The made-up milestones, one of them with a target in each state but one, one
/// whose place nobody can tell, and one that was reached.
fn made_up() -> [Milestone; 3] {
    let words = serde_json::from_value(in_words(2)).unwrap();
    [
        made(
            "sign-in-by-code",
            "A person signs in with a code",
            MilestoneState::Open,
            &[
                at_place("a-person-signs-in-with-a-code", "client/stable"),
                at_place("the-api-gives-one-code-per-sign-in", "api/production"),
                at_place("the-api-sends-codes", "api/production"),
                words,
            ],
        ),
        made(
            "codes-by-message",
            "A person gets the code as a message",
            MilestoneState::Open,
            &[at_place("the-client-shows-the-code", "client/stable")],
        ),
        made(
            "the-plan-is-kept",
            "The plan is kept",
            MilestoneState::Reached,
            &[at_place("rollway-keeps-the-plan", "rollway/stable")],
        ),
    ]
}

/// The merged unit `n`, named `name`, as the plan holds it.
fn held(n: u8, name: &str) -> Unit {
    let mut unit = work(n, ROLLWAY, CLAIM);
    let fields = unit.as_object_mut().unwrap();
    fields.remove("does");
    fields.insert("name".to_owned(), json!(name));
    fields.insert("state".to_owned(), json!("merged"));
    serde_json::from_value(unit).unwrap()
}

/// What is known of the made-up `milestones`, whose work is `units`, and of whose
/// one target with no work a member dropped the unit `dropped`.
fn known_of<'a>(
    milestones: &'a [Milestone; 3],
    units: &'a [Unit],
    dropped: &'a Unit,
) -> Vec<Found<'a>> {
    let landed = format!("Its 1 unit landed, and {NO_ANSWER}");
    let whys = [
        vec![
            (
                TargetState::Met,
                Why::Holds {
                    version: "0.3.0".to_owned(),
                },
            ),
            (TargetState::Left, Why::Landed { landed: 1, of: 2 }),
            (TargetState::NoWork, Why::NoWork { other_versions: 0 }),
            (TargetState::Left, Why::WaitsForWord { by: MEMBER }),
        ],
        vec![(TargetState::NotKnown, Why::NotKnown { why: landed })],
        vec![(TargetState::Met, Why::Reached)],
    ];
    let each = milestones.iter().zip(whys).map(|(milestone, whys)| {
        let left = whys.iter().filter(|(state, _)| *state != TargetState::Met);
        let is_reached = milestone.state == MilestoneState::Reached;
        Found {
            milestone,
            left: left.count(),
            reached_at: is_reached.then_some("2026-12-24T09:00:00Z"),
            targets: milestone
                .targets
                .iter()
                .zip(whys)
                .map(|(target, (state, why))| {
                    let is_dropped = state == TargetState::NoWork;
                    Known {
                        target,
                        state,
                        why,
                        units: units.iter().filter(|_| !is_dropped).collect(),
                        dropped: is_dropped.then_some(dropped).into_iter().collect(),
                        not_judged: Vec::new(),
                        no_work: Vec::new(),
                        ended_at: None,
                    }
                })
                .collect(),
        }
    });
    each.collect()
}

/// The page of the made-up milestones, in color and in plain text, in a narrow
/// terminal and in one wider than a page grows. Each is written from the look and
/// from what the page is to say.
#[test]
fn the_milestones_in_the_one_look() {
    use weir_terminal::Look;
    let milestones = made_up();
    let units: Vec<Unit> = [1, 2].map(|n| held(n, &format!("unit-{n}"))).into();
    let dropped = Unit {
        state: UnitState::Dropped,
        ..held(3, "the-code-mail")
    };
    let page = page(&known_of(&milestones, &units, &dropped), None);
    let look = |width: usize| page.render(&Look::plain(width));
    let color = |width: usize| tagged(std::slice::from_ref(&page), width);
    insta::assert_snapshot!("the-milestones-in-color-at-80", color(80));
    insta::assert_snapshot!("the-milestones-in-color-at-120", color(120));
    insta::assert_snapshot!("the-milestones-plain-at-80", look(80));
    insta::assert_snapshot!("the-milestones-plain-at-120", look(120));
}

/// A store that does not open refuses the command.
#[test]
fn a_store_that_does_not_open() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        std::fs::write(kit.data().join("stores"), "").unwrap();
        let outcome = milestones(&mut world.host).await;
        assert_eq!(kind(outcome).0, "failed");
    });
}

/// What is at a place by each part of timber's answer that can differ. Where it
/// gives no version with a tag, the reason is in timber's words or names what is
/// missing.
#[test]
fn the_version_at_a_place() {
    let channel: Target = serde_json::from_value(on_stable(1, CLAIM)).unwrap();
    let installation = at_place("rollway-keeps-the-plan", "rollway/production");
    let changed = |pointer: &str, to: Value| {
        let mut value = at_0_3_0();
        *value.pointer_mut(pointer).unwrap() = to;
        value
    };
    let refused =
        json!({"error": {"kind": "unreachable", "message": "the registry gave no answer"}});
    let none = "timber on this computer knows of no version there";
    let no_tag = "timber on this computer gives no tag of 0.3.0";
    let silent = "timber on this computer does not say which version is there";
    let head = "/repositories/0/channels/0/head";
    for (what, value, target, expected) in [
        ("a channel", at_0_3_0(), &channel, Ok(())),
        ("an installation", at_0_3_0(), &installation, Ok(())),
        (
            "no head of the channel",
            changed("/repositories/0/channels", json!([])),
            &channel,
            Err(none),
        ),
        (
            "a head that is an error",
            changed(head, refused.clone()),
            &channel,
            Err("the registry gave no answer"),
        ),
        (
            "a head of no known form",
            changed(head, json!({})),
            &channel,
            Err(silent),
        ),
        (
            "a version with no tag",
            changed("/repositories/0/versions/1/tag", Value::Null),
            &channel,
            Err(no_tag),
        ),
        (
            "a running version with no tag",
            changed("/repositories/0/versions/1/tag", Value::Null),
            &installation,
            Err(no_tag),
        ),
        (
            "a head that no version has",
            changed("/repositories/0/versions", json!([])),
            &channel,
            Err(no_tag),
        ),
        (
            "runs that is an error",
            changed("/repositories/0/versions/1/runs", refused),
            &installation,
            Err("the registry gave no answer"),
        ),
        (
            "an installation that runs none",
            changed("/repositories/0/versions/1/runs/value", json!([])),
            &installation,
            Err(none),
        ),
        (
            "a repository that timber does not know",
            changed("/repositories", json!([])),
            &channel,
            Err(none),
        ),
    ] {
        let at = At {
            version: "0.3.0".to_owned(),
            tag: "v0.3.0".to_owned(),
        };
        let expected = expected.map(|()| at).map_err(str::to_owned);
        assert_eq!(version_at(&value, target), expected, "{what}");
    }
}

/// The page names no id of a milestone, a target or a unit, and no version of a
/// claim.
#[test]
fn the_page_names_no_id_and_no_version_of_a_claim() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = at_a_version(&kit, true).await;
        let text = world.listed().await.text();
        assert!(text.contains("rollway-keeps-the-plan"), "{text}");
        for no in ["00000000", "@", "unit-c1", "0123456789ab"] {
            assert!(!text.contains(no), "{no}: {text}");
        }
    });
}

/// Two places of the same words in two repositories are told apart.
#[test]
fn one_place_in_two_repositories() {
    let (one, mut other) = (on_stable(1, CLAIM), on_stable(2, CLAIM));
    other["repository"] = json!(BOOM);
    let [one, other]: [Target; 2] =
        [one, other].map(|target| serde_json::from_value(target).unwrap());
    let places = [&one, &other].map(|target| Place::of(target).unwrap());
    assert_eq!(places[0].among(&places[..1]), "rollway/stable");
    for (place, repository) in places.iter().zip([ROLLWAY, BOOM]) {
        let words = format!("rollway/stable of {repository}");
        assert_eq!(place.among(&places), words);
    }
}

/// The times of the JSON are RFC 3339 in UTC, whatever the computer's clock says.
#[test]
fn the_times_of_the_json() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world.host.offset = Some(UtcOffset::from_hms(9, 0, 0).unwrap());
        world
            .change(&[makes(FIRST, "the-plan-is-kept", &[in_words(1)], None)])
            .await;
        world.end(FIRST, 1).await;
        world.reach(FIRST, "2026-12-23T20:00:00Z").await;
        let listed = world.listed().await;
        let milestone = &listed.json["milestones"][0];
        assert_eq!(milestone["reached_at"], "2026-12-23T20:00:00Z");
        assert_eq!(milestone["targets"][0]["ended_at"], AT);
        for at in [
            &milestone["reached_at"],
            &milestone["targets"][0]["ended_at"],
        ] {
            let read = OffsetDateTime::parse(at.as_str().unwrap(), &Rfc3339);
            assert!(read.unwrap().offset().is_utc(), "{at}");
        }
    });
}

/// The status names the first open milestone alone, after what is queued, with
/// what is left of it. timber is asked for that one alone.
#[test]
fn status_gives_the_next_of_two_open_milestones() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let second = [in_words(1), in_words(2), on_stable(3, CLAIM)];
        world
            .change(&[
                makes(FIRST, "the-plan-is-made", &[on_stable(1, CLAIM)], None),
                makes(SECOND, "the-plan-is-kept", &second, Some(FIRST)),
                makes(
                    THIRD,
                    "the-plan-is-read",
                    &[on_stable(1, CLAIM)],
                    Some(SECOND),
                ),
            ])
            .await;
        world.reach(FIRST, AT).await;
        world.end(SECOND, 1).await;
        world.has_landed().await;
        world.plans(0xa2, &[work(0xc2, ROLLWAY, OTHER_CLAIM)]).await;
        let answer = status(&mut world.host).await.unwrap();
        let text = answer.text();
        let line = "milestone the-plan-is-kept: 2 of 3 targets left, 1 of them not known";
        assert!(text.contains(line), "{text}");
        assert!(text.find("unit-c2").unwrap() < text.find(line).unwrap());
        for other in ["the-plan-is-made", "the-plan-is-read"] {
            assert!(!text.contains(other), "{text}");
        }
        let milestone = json!({
            "milestone": id(SECOND), "name": "the-plan-is-kept", "targets": 3, "left": 2,
            "not_known": 1,
        });
        assert_eq!(answer.json["milestone"], milestone);
        assert_eq!(world.timber.asked_versions(), [ROLLWAY]);
    });
}

/// A drive with no milestone, and one whose only one was reached: the status names
/// none.
#[test]
fn status_with_no_open_milestone() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        for is_reached in [false, true] {
            if is_reached {
                let made = makes(FIRST, "the-plan-is-kept", &[on_stable(1, CLAIM)], None);
                world.change(&[made]).await;
                world.reach(FIRST, AT).await;
            }
            let answer = status(&mut world.host).await.unwrap();
            assert_eq!(answer.json.get("milestone"), Some(&Value::Null));
            assert!(!answer.text().contains("milestone"), "{}", answer.text());
        }
    });
}

/// An open milestone with nothing left says that it is not yet written as reached.
#[test]
fn status_of_a_milestone_with_nothing_left() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[makes(FIRST, "the-plan-is-kept", &[in_words(1)], None)])
            .await;
        world.end(FIRST, 1).await;
        let answer = status(&mut world.host).await.unwrap();
        let line = "milestone the-plan-is-kept: each target is met, and nobody has written it as \
                    reached yet";
        assert!(answer.text().contains(line), "{}", answer.text());
        assert_eq!(answer.json["milestone"]["left"], 0);
    });
}

/// A first milestone that the plan decides: timber and Boom are asked nothing for
/// it.
#[test]
fn status_of_a_milestone_that_the_plan_decides() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let targets = [on_stable(1, CLAIM), on_stable(2, OTHER_CLAIM), in_words(3)];
        world
            .change(&[makes(FIRST, "the-plan-is-kept", &targets, None)])
            .await;
        world.plans(0xa1, &[work(0xc1, ROLLWAY, CLAIM)]).await;
        let answer = status(&mut world.host).await.unwrap();
        let line = "milestone the-plan-is-kept: 3 of 3 targets left";
        assert!(answer.text().contains(line), "{}", answer.text());
        assert!(!answer.text().contains("not known"), "{}", answer.text());
        world.asked_for_nothing();
    });
}
