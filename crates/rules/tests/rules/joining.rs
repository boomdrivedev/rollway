//! How a draft joins the proposal that waits: each change that the joining
//! gives is judged here in turn, as the store judges it at the write.

use std::collections::BTreeSet;

use proptest::prelude::*;
use rollway_rules::act::{ChangeProposal, Propose};
use rollway_rules::generate::{self, Event, Seed};
use rollway_rules::joining::{
    joined, ChangeMaker, Drafted, DraftedBolt, DraftedUnit, Joining, Makers, TakenOut,
};
use rollway_rules::signed::proposal_hash;
use rollway_rules::{
    judge, Act, Change, Does, Milestone, MilestonePlace, MilestoneState, NewUnit, Offered,
    Proposal, Proposed, ProposedUnit, Refusal, Rule, Standing, Target, Wait,
};
use serde_json::json;

use crate::acts::{act, takes, AT};

const ROLLWAY: &str = "boomdrivedev/rollway";
const PROPOSAL: &str = "e0000000000000000000000000000001";
/// The place that made the proposal, and that of each draft here.
const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

/// A waiting proposal and who made each of its changes.
struct Waiting {
    standing: Standing,
    makers: Vec<ChangeMaker>,
}

/// The unit `name` in no bolt, whose id is `id` and which waits for `waits`,
/// by their ids.
fn unit(id: &str, name: &str, waits: &[&str]) -> NewUnit {
    NewUnit {
        id: id.to_owned(),
        repository: ROLLWAY.to_owned(),
        bolt: None,
        name: name.to_owned(),
        kind: "flume/chore".to_owned(),
        words: format!("The words of {name}."),
        points: 3,
        claims: vec![format!("{name}-holds@0123456789ab")],
        waits: waits.iter().map(|wait| Wait::merged(*wait)).collect(),
    }
}

/// The unit `name` as a draft gives it where [`unit`] gives it, with the id
/// `id` where it is new, waiting for `waits` by their names.
fn drafted(id: &str, name: &str, waits: &[&str]) -> DraftedUnit {
    let unit = unit(id, name, waits);
    DraftedUnit {
        id: unit.id,
        repository: unit.repository,
        bolt: unit.bolt,
        name: unit.name,
        kind: unit.kind,
        words: unit.words,
        points: unit.points,
        claims: unit.claims,
        waits: waits.iter().map(|wait| (*wait).to_owned()).collect(),
    }
}

/// A draft of [`PLACE`] with `units`.
fn draft(units: Vec<DraftedUnit>) -> Drafted {
    Drafted {
        place: Some(PLACE.to_owned()),
        units,
        ..Drafted::default()
    }
}

impl Waiting {
    /// The proposal of [`PLACE`] that adds `units`.
    fn of(units: &[NewUnit]) -> Waiting {
        Waiting::over(Standing::default(), units, Offered::default())
    }

    /// The same over `standing`, which offers `milestones`.
    fn over(mut standing: Standing, units: &[NewUnit], milestones: Offered) -> Waiting {
        let propose = Act::Propose(Propose {
            proposal: PROPOSAL.to_owned(),
            repositories: vec![ROLLWAY.to_owned()],
            point: 0,
            no_work: Vec::new(),
            milestones,
            bolts: Vec::new(),
            units: units
                .iter()
                .map(|unit| ProposedUnit::of(unit, Does::Add))
                .collect(),
        });
        judge(&mut standing, &propose).unwrap_or_else(|refusal| panic!("{refusal:?}"));
        Waiting {
            standing,
            makers: Vec::new(),
        }
    }

    /// Changes the proposal by `change`, as a member where `signed`, else as
    /// [`PLACE`].
    fn change(&mut self, change: Change, signed: bool) -> Result<(), Refusal> {
        let last = self.standing.proposal(PROPOSAL).unwrap().last_change();
        let act = Act::Change(ChangeProposal {
            proposal: PROPOSAL.to_owned(),
            proposal_hash: proposal_hash(&self.standing, PROPOSAL).unwrap(),
            number: last + 1,
            change,
            by_member: signed,
        });
        judge(&mut self.standing, &act)?;
        self.makers.push(ChangeMaker {
            number: last + 1,
            place: (!signed).then(|| PLACE.to_owned()),
            signed,
        });
        Ok(())
    }

    /// A member's `change`, which the rules take.
    fn member(&mut self, change: Change) {
        self.change(change, true)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }

    fn joining(&self, draft: &Drafted) -> Result<Joining, String> {
        let makers = Makers {
            place: Some(PLACE),
            changes: &self.makers,
        };
        joined(&self.standing, PROPOSAL, makers, draft)
    }

    /// Joins `draft`, each of whose changes the rules take.
    fn join(&mut self, draft: &Drafted) -> Joining {
        let joining = self.joining(draft).unwrap();
        for change in &joining.changes {
            self.change(change.clone(), false)
                .unwrap_or_else(|refusal| panic!("{change:?} of {joining:?}: {refusal:?}"));
        }
        joining
    }

    fn proposed(&self) -> Proposed {
        let last = self.standing.proposal(PROPOSAL).unwrap().last_change();
        self.standing.proposed(PROPOSAL, last).unwrap()
    }

    /// The unit whose id is `id` as the proposal leaves it.
    fn unit(&self, id: &str) -> Option<ProposedUnit> {
        let units = self.proposed().units;
        units.into_iter().find(|unit| unit.id == id)
    }
}

/// How many units a joining adds, changes and takes out.
fn counts(joining: &Joining) -> (usize, usize, usize) {
    (joining.added, joining.changed, joining.taken_out)
}

/// A new bolt and its units come in the draft's order, but a unit that
/// another waits for before it.
#[test]
fn new_units_join_in_the_drafts_order() {
    let mut waiting = Waiting::of(&[unit("a1", "first", &[])]);
    let in_bolt = |unit: DraftedUnit| DraftedUnit {
        bolt: Some("the-bolt".to_owned()),
        ..unit
    };
    let bolt = DraftedBolt {
        id: "b1".to_owned(),
        repository: ROLLWAY.to_owned(),
        name: "the-bolt".to_owned(),
        goal: "The bolt lands.".to_owned(),
    };
    let draft = Drafted {
        bolts: vec![bolt],
        ..draft(vec![
            in_bolt(drafted("a2", "zinc", &[])),
            in_bolt(drafted("a3", "tin", &["lead"])),
            in_bolt(drafted("a4", "lead", &[])),
            drafted("a5", "iron", &["first"]),
        ])
    };
    let joining = waiting.join(&draft);
    let asked: Vec<&str> = joining
        .changes
        .iter()
        .map(|change| match change {
            Change::NewBolt { bolt, .. } => bolt.as_str(),
            Change::Add { unit } => unit.id.as_str(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(asked, ["b1", "a2", "a4", "a3", "a5"]);
    assert_eq!(counts(&joining), (4, 0, 0));
    let tin = waiting.unit("a3").unwrap();
    assert_eq!(
        (tin.bolt.as_deref(), tin.waits),
        (Some("b1"), vec![Wait::merged("a4")])
    );
    assert_eq!(waiting.unit("a5").unwrap().waits, [Wait::merged("a1")]);
}

/// The first name of a unit and of a bolt that a member renamed finds each:
/// the unit stays, and new work waits for it and goes into the bolt.
#[test]
fn a_name_finds_what_a_member_renamed() {
    let mut waiting = Waiting::of(&[]);
    let bolt = DraftedBolt {
        id: "b1".to_owned(),
        repository: ROLLWAY.to_owned(),
        name: "the-bolt".to_owned(),
        goal: "The bolt lands.".to_owned(),
    };
    let first = DraftedUnit {
        bolt: Some("the-bolt".to_owned()),
        ..drafted("a1", "first", &[])
    };
    let made = Drafted {
        bolts: vec![bolt],
        ..draft(vec![first.clone()])
    };
    waiting.join(&made);
    waiting.member(Change::RenameUnit {
        unit: "a1".to_owned(),
        name: "the-start".to_owned(),
    });
    waiting.member(Change::RenameBolt {
        bolt: "b1".to_owned(),
        name: "the-best-bolt".to_owned(),
    });
    let second = DraftedUnit {
        bolt: Some("the-bolt".to_owned()),
        ..drafted("a2", "second", &["first"])
    };
    let again = Drafted {
        units: vec![first, second],
        ..made
    };
    let joining = waiting.join(&again);
    assert_eq!(counts(&joining), (1, 0, 0));
    let [left] = &joining.left[..] else {
        panic!("{joining:?}");
    };
    assert_eq!(
        (
            left.id.as_str(),
            left.name.as_str(),
            left.drafted.as_str(),
            left.dropped
        ),
        ("a1", "the-start", "first", false)
    );
    assert_eq!(waiting.unit("a1").unwrap().name, "the-start");
    let second = waiting.unit("a2").unwrap();
    assert_eq!(
        (second.bolt.as_deref(), second.waits),
        (Some("b1"), vec![Wait::merged("a1")])
    );
    assert_eq!(waiting.proposed().bolts.len(), 1);
}

/// A unit that another waits for gets other words, claims and points under
/// its id, and the one that waits is as it was; and so are two units of
/// which one waits for the other, both given again.
#[test]
fn new_words_for_a_unit_that_another_waits_for() {
    let mut waiting = Waiting::of(&[unit("a1", "first", &[]), unit("a2", "second", &["a1"])]);
    let second = waiting.unit("a2");
    let reworded = DraftedUnit {
        words: "Other words.".to_owned(),
        points: 8,
        claims: vec!["another-holds@0123456789ab".to_owned()],
        ..drafted("f1", "first", &[])
    };
    let joining = waiting.join(&draft(vec![reworded.clone()]));
    assert_eq!(counts(&joining), (0, 1, 0));
    let first = waiting.unit("a1").unwrap();
    assert_eq!(
        (first.words, first.points, first.claims),
        (reworded.words, 8, reworded.claims)
    );
    assert_eq!(waiting.unit("a2"), second);
    assert_eq!(waiting.unit("f1"), None);

    let both = ["second", "first"].map(|name| {
        let waits: &[&str] = if name == "second" { &["first"] } else { &[] };
        DraftedUnit {
            kind: "flume/change".to_owned(),
            ..drafted("f2", name, waits)
        }
    });
    let joining = waiting.join(&draft(both.to_vec()));
    assert_eq!(counts(&joining), (0, 2, 0));
    assert_eq!(waiting.unit("a2").unwrap().kind, "flume/change");
    assert_eq!(waiting.unit("a2").unwrap().waits, [Wait::merged("a1")]);

    // A circle is refused by its own rule.
    let circle = draft(vec![drafted("f3", "first", &["second"])]);
    let joining = waiting.joining(&circle).unwrap();
    let mut changes = joining.changes.into_iter();
    let refused = changes.find_map(|change| waiting.change(change, false).err());
    assert_eq!(refused.unwrap().rule, Rule::WaitsCircle);
}

/// A draft names a unit alone, so a wait for where that unit's work runs stays
/// whole where the draft gives the one that waits other words.
#[test]
fn a_wait_for_where_work_runs_stays_at_new_words() {
    let runs = Wait::Channel {
        unit: "a1".to_owned(),
        repository: ROLLWAY.to_owned(),
        component: "rollway".to_owned(),
        channel: "stable".to_owned(),
    };
    let second = NewUnit {
        waits: vec![runs.clone()],
        ..unit("a2", "second", &[])
    };
    let mut waiting = Waiting::of(&[unit("a1", "first", &[]), second]);
    let same = draft(vec![drafted("f1", "second", &["first"])]);
    assert_eq!(waiting.joining(&same), Ok(Joining::default()));
    let reworded = DraftedUnit {
        words: "Other words.".to_owned(),
        ..drafted("f1", "second", &["first"])
    };
    let joining = waiting.join(&draft(vec![reworded]));
    assert_eq!(counts(&joining), (0, 1, 0));
    let second = waiting.unit("a2").unwrap();
    assert_eq!(
        (second.words.as_str(), second.waits),
        ("Other words.", vec![runs])
    );
}

/// A wait for where a unit's work runs stays whole, so a draft that puts both
/// units into one bolt asks for a wait that no landing ends, and the rules
/// refuse it. The one that waits can stay in no bolt.
#[test]
fn a_draft_that_puts_a_unit_beside_the_one_whose_work_must_run() {
    let second = NewUnit {
        waits: vec![Wait::Channel {
            unit: "a1".to_owned(),
            repository: ROLLWAY.to_owned(),
            component: "rollway".to_owned(),
            channel: "stable".to_owned(),
        }],
        ..unit("a2", "second", &[])
    };
    for (beside, refused) in [(true, Some(Rule::WaitWithinBolt)), (false, None)] {
        let mut waiting = Waiting::of(&[unit("a1", "first", &[]), second.clone()]);
        let bolt = || Some("one-bolt".to_owned());
        let draft = Drafted {
            bolts: vec![DraftedBolt {
                id: "b1".to_owned(),
                repository: ROLLWAY.to_owned(),
                name: "one-bolt".to_owned(),
                goal: String::new(),
            }],
            ..draft(vec![
                DraftedUnit {
                    bolt: bolt(),
                    ..drafted("f1", "first", &[])
                },
                DraftedUnit {
                    bolt: bolt().filter(|_| beside),
                    words: "Other words.".to_owned(),
                    ..drafted("f2", "second", &["first"])
                },
            ])
        };
        let changes = waiting.joining(&draft).unwrap().changes;
        let mut changes = changes.into_iter();
        let refusal = changes.find_map(|change| waiting.change(change, false).err());
        assert_eq!(refusal.map(|refusal| refusal.rule), refused);
    }
}

/// A unit that is dropped and added again keeps the place that the proposal
/// offers its claim in a milestone, and one that is taken out loses it.
#[test]
fn a_claims_place_stays_at_new_words() {
    let place = |target: &str, claim: &String| MilestonePlace::Channel {
        claim: claim.clone(),
        milestone: "c1".to_owned(),
        target: target.to_owned(),
        repository: ROLLWAY.to_owned(),
        component: "rollway".to_owned(),
        channel: "stable".to_owned(),
    };
    let units = [unit("a1", "first", &[]), unit("a2", "second", &[])];
    let places = [
        place("d1", &units[0].claims[0]),
        place("d2", &units[1].claims[0]),
    ];
    let standing = Standing {
        milestones: vec![Milestone {
            milestone: "c1".to_owned(),
            name: "the-start".to_owned(),
            says: "The start holds.".to_owned(),
            targets: vec![Target::Words {
                id: "d0".to_owned(),
                words: "The start is seen.".to_owned(),
                by: "a-member".to_owned(),
            }],
            state: MilestoneState::Open,
            ended: BTreeSet::new(),
        }],
        ..Standing::default()
    };
    let offered = Offered {
        new: Vec::new(),
        places: places.to_vec(),
    };
    let mut waiting = Waiting::over(standing, &units, offered);
    let reworded = DraftedUnit {
        words: "Other words.".to_owned(),
        ..drafted("f1", "first", &[])
    };
    waiting.join(&draft(vec![reworded]));
    assert_eq!(waiting.proposed().milestones.places, places);
    waiting.join(&Drafted {
        take_out: vec![TakenOut {
            repository: ROLLWAY.to_owned(),
            name: "first".to_owned(),
        }],
        ..draft(Vec::new())
    });
    assert_eq!(waiting.proposed().milestones.places, places[1..]);
}

/// A unit that its place took out and gives again comes back under its id.
#[test]
fn a_unit_taken_out_comes_back_under_its_id() {
    let mut waiting = Waiting::of(&[unit("a1", "first", &[]), unit("a2", "second", &[])]);
    let out = Drafted {
        take_out: vec![TakenOut {
            repository: ROLLWAY.to_owned(),
            name: "first".to_owned(),
        }],
        ..draft(Vec::new())
    };
    let joining = waiting.join(&out);
    assert_eq!(counts(&joining), (0, 0, 1));
    assert_eq!(waiting.unit("a1"), None);
    let twice = waiting.joining(&out).unwrap_err();
    assert!(twice.contains("unit first"), "{twice}");
    let joining = waiting.join(&draft(vec![drafted("f1", "first", &[])]));
    assert_eq!(counts(&joining), (1, 0, 0));
    assert!(waiting.unit("a1").is_some());
    assert_eq!(waiting.unit("f1"), None);
}

/// A draft that takes out a renamed unit by one of its names and waits for it
/// by the other is refused, whether or not it gives that unit too.
#[test]
fn a_wait_for_a_unit_taken_out_by_its_other_name() {
    let mut waiting = Waiting::of(&[unit("a1", "first", &[])]);
    let renamed = Change::RenameUnit {
        unit: "a1".to_owned(),
        name: "the-start".to_owned(),
    };
    waiting.change(renamed, false).unwrap();
    for (out, wait) in [("the-start", "first"), ("first", "the-start")] {
        let second = drafted("a2", "second", &[wait]);
        let as_it_stands = DraftedUnit {
            words: "The words of first.".to_owned(),
            claims: vec!["first-holds@0123456789ab".to_owned()],
            ..drafted("f1", "the-start", &[])
        };
        let mut drafts = vec![vec![second.clone()]];
        if out == "first" {
            drafts.push(vec![as_it_stands, second]);
        }
        for units in drafts {
            let draft = Drafted {
                take_out: vec![TakenOut {
                    repository: ROLLWAY.to_owned(),
                    name: out.to_owned(),
                }],
                ..draft(units)
            };
            let refused = waiting.joining(&draft).unwrap_err();
            let words = format!("waits for {wait}, which the draft takes out");
            assert!(refused.contains(&words), "{refused}");
        }
    }
}

/// A unit that a part's drop settled is none of the proposal's, also where the
/// last change before the drop names no unit: a draft can't take it out, and one
/// that gives its name adds a new unit.
#[test]
fn a_unit_that_a_drop_settled_after_a_change_to_a_bolt() {
    let mut waiting = Waiting::of(&[unit("a1", "first", &[]), unit("a2", "second", &[])]);
    waiting.member(Change::NewBolt {
        bolt: "b1".to_owned(),
        repository: ROLLWAY.to_owned(),
        name: "the-bolt".to_owned(),
        goal: "The bolt lands.".to_owned(),
    });
    let part = |owner: &str, unit: &str| json!({"owner": owner, "intents": [], "bolts": [], "units": [unit]});
    let parts = json!({
        "proposal": PROPOSAL, "change": 1, "at": AT,
        "parts": [part("mbr-ada", "a1"), part("mbr-sam", "a2")],
    });
    takes(&mut waiting.standing, "v1.ProposalPartsSet", parts);
    let drop = json!({
        "proposal": PROPOSAL, "owner": "mbr-ada", "answer": "dropped", "changes": 1,
        "units": [], "notes": "",
    });
    let drop = act(&waiting.standing, "ProposalPartAnswered", drop);
    takes(&mut waiting.standing, "v1.ProposalPartAnswered", drop);
    assert_eq!(waiting.unit("a1"), None);

    let out = Drafted {
        take_out: vec![TakenOut {
            repository: ROLLWAY.to_owned(),
            name: "first".to_owned(),
        }],
        ..draft(Vec::new())
    };
    let refused = waiting.joining(&out).unwrap_err();
    assert!(refused.contains("which is no unit"), "{refused}");

    let joining = waiting.join(&draft(vec![drafted("f1", "first", &[])]));
    assert_eq!(counts(&joining), (1, 0, 0));
    assert_eq!(waiting.unit("f1").unwrap().name, "first");
}

/// A unit given as the proposal holds it, and one as a member left it,
/// change nothing, and neither is named as left.
#[test]
fn a_unit_given_as_it_stands_changes_nothing() {
    let mut waiting = Waiting::of(&[unit("a1", "first", &[]), unit("a2", "second", &["a1"])]);
    waiting.member(Change::Points {
        unit: "a1".to_owned(),
        points: 5,
    });
    let first = DraftedUnit {
        points: 5,
        ..drafted("f1", "first", &[])
    };
    let same = draft(vec![first, drafted("f2", "second", &["first"])]);
    assert_eq!(waiting.joining(&same), Ok(Joining::default()));
}

/// The last standing that `events` leave with a proposal that waits, and who
/// made each change of each proposal, by the proposal's id.
fn last_waiting(events: &[Event]) -> Option<(Standing, Vec<(String, ChangeMaker)>)> {
    let mut standing = Standing::default();
    let mut makers = Vec::new();
    let mut last = None;
    for event in events {
        let act = Act::from_event(&event.name, event.args.clone()).unwrap();
        if judge(&mut standing, &act).is_err() {
            continue;
        }
        if let Act::Change(change) = &act {
            let maker = ChangeMaker {
                number: change.number,
                place: event.args["place"].as_str().map(str::to_owned),
                signed: event.args["signature"].is_string(),
            };
            makers.push((change.proposal.clone(), maker));
        }
        if standing.proposals.iter().any(Proposal::waits) {
            last = Some((standing.clone(), makers.clone()));
        }
    }
    last
}

/// The unit that `change` names, if it names one.
fn unit_named(change: &Change) -> Option<&str> {
    match change {
        Change::Add { unit } => Some(&unit.id),
        Change::Move { unit, .. }
        | Change::RenameUnit { unit, .. }
        | Change::Kind { unit, .. }
        | Change::Points { unit, .. }
        | Change::Waits { unit, .. }
        | Change::Drop { unit } => Some(unit),
        Change::NewBolt { .. }
        | Change::RenameBolt { .. }
        | Change::NoWork { .. }
        | Change::Milestones { .. } => None,
    }
}

/// The draft that `seeds` pick for `proposal`, each name one that the
/// proposal or the plan has or had, or a new one. It names nothing twice.
fn drawn(standing: &Standing, proposal: &Proposal, place: Option<&str>, seeds: &[Seed]) -> Drafted {
    let pick = |names: &[String], at: u8| names[usize::from(at) % names.len()].clone();
    let last = proposal.last_change();
    let (mut units, mut bolts) = (vec!["a-new-one".to_owned()], vec!["a-new-bolt".to_owned()]);
    units.extend(standing.plan.units.iter().map(|unit| unit.name.clone()));
    bolts.extend(standing.plan.bolts.iter().map(|bolt| bolt.name.clone()));
    // Each as it was made and at each change: the names that it had too.
    for at in 0..=last {
        let proposed = standing.proposed(&proposal.proposal, at).unwrap();
        units.extend(proposed.units.iter().map(|unit| unit.name.clone()));
        bolts.extend(proposed.bolts.iter().map(|bolt| bolt.name.clone()));
    }
    let mut draft = Drafted {
        place: place.map(str::to_owned),
        ..Drafted::default()
    };
    let mut seen = BTreeSet::new();
    for (at, seed) in seeds.iter().enumerate() {
        let repository = pick(&proposal.repositories, seed.a);
        if seed.kind % 8 == 0 {
            let name = pick(&bolts, seed.b);
            if seen.insert(("bolt", repository.clone(), name.clone())) {
                draft.bolts.push(DraftedBolt {
                    id: format!("d{at:031x}"),
                    repository,
                    name,
                    goal: String::new(),
                });
            }
            continue;
        }
        let name = pick(&units, seed.b);
        if !seen.insert(("unit", repository.clone(), name.clone())) {
            continue;
        }
        if seed.kind % 8 < 3 {
            draft.take_out.push(TakenOut { repository, name });
            continue;
        }
        draft.units.push(DraftedUnit {
            id: format!("f{at:031x}"),
            repository,
            bolt: (seed.c % 3 == 0).then(|| pick(&bolts, seed.d)),
            name,
            kind: "flume/change".to_owned(),
            words: format!("The words {}.", seed.d),
            points: 5,
            claims: Vec::new(),
            waits: (seed.c % 5 == 0)
                .then(|| pick(&units, seed.d))
                .into_iter()
                .collect(),
        });
    }
    draft
}

/// The rules that a draft can break. Any other would say that the joining
/// asked for a change that it had to know better than to ask for.
const OF_A_DRAFT: [Rule; 6] = [
    Rule::NameTaken,
    Rule::UnitWaitedFor,
    Rule::WaitAcrossBolts,
    Rule::WaitWithinBolt,
    Rule::WaitsCircle,
    Rule::PointsOffScale,
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1024))]

    /// Whatever a draft names, the rules take each change that the joining
    /// gives or the whole draft is refused, and each unit that a signed
    /// change names is after it as it was before.
    #[test]
    fn what_a_member_changed_stays(
        events in generate::sequences(),
        seeds in prop::collection::vec(
            any::<(u8, u8, u8, u8, u8)>()
                .prop_map(|(kind, a, b, c, d)| Seed { kind, a, b, c, d }),
            1..6,
        ),
        by in 0u8..6,
    ) {
        let Some((standing, makers)) = last_waiting(&events) else {
            return Ok(());
        };
        let proposal = standing.proposals.iter().find(|each| each.waits()).unwrap();
        let id = proposal.proposal.as_str();
        let mut makers = makers;
        makers.retain(|(of, _)| of == id);
        let changes: Vec<ChangeMaker> = makers.into_iter().map(|(_, maker)| maker).collect();
        let place = |given: bool| given.then_some(generate::PLACE);
        let makers = Makers { place: place(by % 2 == 0), changes: &changes };
        let draft = drawn(&standing, proposal, place((by % 2 == 0) == (by < 4)), &seeds);
        let Ok(joining) = joined(&standing, id, makers, &draft) else {
            return Ok(());
        };
        let mut after = standing.clone();
        for (number, change) in (proposal.last_change() + 1..).zip(joining.changes) {
            let act = Act::Change(ChangeProposal {
                proposal: id.to_owned(),
                proposal_hash: proposal_hash(&after, id).unwrap(),
                number,
                change,
                by_member: false,
            });
            if let Err(refusal) = judge(&mut after, &act) {
                prop_assert!(OF_A_DRAFT.contains(&refusal.rule), "{act:?}: {refusal:?}");
                return Ok(());
            }
        }
        let unit = |standing: &Standing, unit: &str| {
            let last = standing.proposal(id).unwrap().last_change();
            let units = standing.proposed(id, last).unwrap().units;
            units.into_iter().find(|each| each.id == unit)
        };
        for change in &proposal.changes {
            let signed = changes.iter().any(|one| one.number == change.number && one.signed);
            if let Some(named) = unit_named(&change.change).filter(|_| signed) {
                prop_assert_eq!(unit(&standing, named), unit(&after, named));
            }
        }
    }
}
