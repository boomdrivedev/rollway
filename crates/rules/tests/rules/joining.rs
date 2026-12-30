//! How a draft joins the proposal that waits: each change that the joining
//! gives is judged here in turn, as the store judges it at the write.

use rollway_rules::act::{ChangeProposal, Propose};
use rollway_rules::joining::{
    joined, ChangeMaker, Drafted, DraftedBolt, DraftedUnit, Joining, Makers, TakenOut,
};
use rollway_rules::signed::proposal_hash;
use rollway_rules::{
    judge, Act, Change, Does, NewUnit, Proposed, ProposedUnit, Refusal, Rule, Standing,
};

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
        waits: waits.iter().map(|wait| (*wait).to_owned()).collect(),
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
        waits: unit.waits,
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
        let mut standing = Standing::default();
        let propose = Act::Propose(Propose {
            proposal: PROPOSAL.to_owned(),
            repositories: vec![ROLLWAY.to_owned()],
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
        (Some("b1"), vec!["a4".to_owned()])
    );
    assert_eq!(waiting.unit("a5").unwrap().waits, ["a1"]);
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
        (Some("b1"), vec!["a1".to_owned()])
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
    assert_eq!(waiting.unit("a2").unwrap().waits, ["a1"]);

    // A circle is refused by its own rule.
    let circle = draft(vec![drafted("f3", "first", &["second"])]);
    let joining = waiting.joining(&circle).unwrap();
    let mut changes = joining.changes.into_iter();
    let refused = changes.find_map(|change| waiting.change(change, false).err());
    assert_eq!(refused.unwrap().rule, Rule::WaitsCircle);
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
