//! What a person asks of the milestones: what is refused before anything is
//! asked, the changes that the rest makes, and what the answers of Boom and
//! timber say of a claim and a place.

use proptest::prelude::*;
use rollway_rules::changing::{
    accepted, changes, claims_to_ask, may_ask, spot, to_end, Asked, AskedTarget, At, By, Change,
    Facts, Make, NoSpot, On, Place, Spot, What,
};
use rollway_rules::generate;
use rollway_rules::{judge, judge_at, Act, Rule, Standing};
use serde_json::{json, Value};

use crate::acts::{id, in_words, makes, milestones, on_channel, takes, AT, LOADS, SAYS};

const ADA: &str = "mbr-ada";

/// Three open milestones, `milestone-1` to `milestone-3`, each with one target
/// under ten times its number, `milestone-4`, which was reached, and
/// `milestone-5`, which is dropped and stands last.
fn drive() -> Standing {
    let mut standing = Standing::default();
    let made = [
        makes(1, &[on_channel(10, SAYS, "stable")], None),
        makes(2, &[in_words(20, ADA)], Some(1)),
        makes(3, &[on_channel(30, LOADS, "stable")], Some(2)),
        makes(4, &[on_channel(40, SAYS, "beta")], Some(3)),
        makes(5, &[on_channel(50, SAYS, "beta")], Some(4)),
        json!({"act": "drop", "milestone": id(5)}),
    ];
    let made = milestones(&standing, &made);
    takes(&mut standing, "v1.MilestonesChanged", made);
    let reached = json!({"milestone": id(4), "targets": [on_channel(40, SAYS, "beta")], "at": AT});
    takes(&mut standing, "v1.MilestoneReached", reached);
    standing
}

/// `drive` with the word on `milestone-2` ended.
fn drive_with_an_ended_word() -> Standing {
    let mut standing = drive();
    for held in &mut standing.milestones {
        if held.milestone == id(2) {
            held.ended.insert(id(20));
        }
    }
    standing
}

fn channel(name: &str) -> Spot {
    Spot {
        repository: "acme/atlas".to_owned(),
        component: "site".to_owned(),
        at: At::Channel(name.to_owned()),
    }
}

/// The work of `claim` on the channel `on` of the component of the tests.
fn work(claim: &str, on: &str) -> AskedTarget {
    AskedTarget::Work {
        claim: claim.to_owned(),
        on: On::Whole(channel(on)),
    }
}

/// The work of `claim` on a place by its name.
fn named(claim: &str, place: &str) -> AskedTarget {
    AskedTarget::Work {
        claim: claim.to_owned(),
        on: on(place, None),
    }
}

fn on(place: &str, repository: Option<&str>) -> On {
    On::Named {
        component: "site".to_owned(),
        place: place.to_owned(),
        repository: repository.map(str::to_owned),
    }
}

/// The sentence of the target that `in_words` gives, which the signer ends.
fn word() -> AskedTarget {
    AskedTarget::Words {
        words: "The address is confirmed.".to_owned(),
        by: By::Signer,
    }
}

fn make(name: &str, targets: Vec<AskedTarget>, place: Option<Place>) -> Make {
    Make {
        name: name.to_owned(),
        says: "It is new.".to_owned(),
        targets,
        place,
    }
}

fn after(milestone: &str) -> Option<Place> {
    Some(Place::After(milestone.to_owned()))
}

/// A change of `milestone` that leaves each part as it stands.
fn set() -> What {
    What::Set {
        name: None,
        says: None,
        targets: None,
        place: None,
    }
}

fn renamed(to: &str) -> What {
    What::Set {
        name: Some(to.to_owned()),
        says: None,
        targets: None,
        place: None,
    }
}

fn described(to: &str) -> What {
    What::Set {
        name: None,
        says: Some(to.to_owned()),
        targets: None,
        place: None,
    }
}

fn listed(to: Vec<AskedTarget>) -> What {
    What::Set {
        name: None,
        says: None,
        targets: Some(to),
        place: None,
    }
}

fn placed(to: Option<Place>) -> What {
    What::Set {
        name: None,
        says: None,
        targets: None,
        place: to,
    }
}

fn of(milestone: &str, what: What) -> Change {
    Change {
        milestone: milestone.to_owned(),
        what,
    }
}

fn asks(makes: Vec<Make>, changes: Vec<Change>) -> Asked {
    Asked { makes, changes }
}

/// The facts of the tests: both claims accepted as they stand, and the channel
/// `stable` by its name.
fn facts() -> Facts {
    Facts {
        claims: [SAYS, LOADS, "each-page-says-what-it-is@0a1b"]
            .into_iter()
            .map(|claim| {
                let whole = if claim == LOADS { LOADS } else { SAYS };
                (claim.to_owned(), whole.to_owned())
            })
            .collect(),
        spots: [(on("stable", None), channel("stable"))].into(),
        signer: ADA.to_owned(),
    }
}

/// What `asked` makes of `standing`, with the ids from `0xe0`, where the rules
/// take it before and the judge after.
fn given(standing: &Standing, asked: &Asked) -> Value {
    may_ask(standing, asked).unwrap_or_else(|refusal| panic!("{}", refusal.words));
    let mut last = 0xdf;
    let mut ids = || {
        last += 1;
        Ok(id(last))
    };
    let given = changes(standing, asked, &facts(), &mut ids).unwrap();
    let given = json!(given);
    if given != json!([]) {
        let act = milestones(standing, given.as_array().unwrap());
        takes(&mut standing.clone(), "v1.MilestonesChanged", act);
    }
    given
}

/// The change that makes the milestone `n` as [`make`] asks for it.
fn made(n: u8, name: &str, targets: &[Value], after: Option<u8>) -> Value {
    json!({
        "act": "make", "after": after.map(id),
        "milestone": {
            "milestone": id(n), "name": name, "says": "It is new.", "targets": targets,
        },
    })
}

/// Each refusal that the standing alone decides, under its rule, naming what it
/// is about and giving the command that shows the milestones.
#[test]
fn what_is_refused_before_anything_is_asked() {
    let one = || vec![work(SAYS, "stable")];
    let table: Vec<(&str, Asked, Rule, &str)> = vec![
        (
            "a change of none",
            asks(vec![], vec![of("milestone-9", What::Drop)]),
            Rule::MilestoneUnknown,
            "milestone-9",
        ),
        (
            "a change of a dropped one",
            asks(vec![], vec![of("milestone-5", What::Drop)]),
            Rule::MilestoneUnknown,
            "milestone-5",
        ),
        (
            "a make after none",
            asks(vec![make("new", one(), after("milestone-9"))], vec![]),
            Rule::MilestoneUnknown,
            "milestone-9",
        ),
        (
            "a make after a later one of the file",
            asks(
                vec![
                    make("new", one(), after("newer")),
                    make("newer", one(), None),
                ],
                vec![],
            ),
            Rule::MilestoneUnknown,
            "newer",
        ),
        (
            "a move after none",
            asks(
                vec![],
                vec![of("milestone-1", placed(after("milestone-9")))],
            ),
            Rule::MilestoneUnknown,
            "milestone-9",
        ),
        (
            "a move after one that the file dropped",
            asks(
                vec![],
                vec![
                    of("milestone-2", What::Drop),
                    of("milestone-1", placed(after("milestone-2"))),
                ],
            ),
            Rule::MilestoneUnknown,
            "milestone-2",
        ),
        (
            "two changes of one, by its name and by its id",
            asks(
                vec![],
                vec![
                    of("milestone-1", described("One.")),
                    of(&id(1), described("Two.")),
                ],
            ),
            Rule::NamedTwice,
            "milestone-1",
        ),
        (
            "two targets that ask the same, at two versions",
            asks(
                vec![make(
                    "new",
                    vec![
                        named(SAYS, "stable"),
                        named("each-page-says-what-it-is@ffff", "stable"),
                    ],
                    None,
                )],
                vec![],
            ),
            Rule::NamedTwice,
            "each-page-says-what-it-is@ffff",
        ),
        (
            "one sentence twice",
            asks(
                vec![],
                vec![of("milestone-1", listed(vec![word(), word()]))],
            ),
            Rule::NamedTwice,
            "The address is confirmed.",
        ),
        (
            "a make after itself",
            asks(vec![make("new", one(), after("new"))], vec![]),
            Rule::LineAfterItself,
            "new",
        ),
        (
            "a move after itself",
            asks(vec![], vec![of("milestone-1", placed(after(&id(1))))]),
            Rule::LineAfterItself,
            "milestone-1",
        ),
        (
            "other targets for a reached one",
            asks(vec![], vec![of("milestone-4", listed(one()))]),
            Rule::MilestoneReached,
            "milestone-4",
        ),
        (
            "a make with no target",
            asks(vec![make("new", vec![], None)], vec![]),
            Rule::MilestoneWithNoTarget,
            "new",
        ),
        (
            "a change to no target",
            asks(vec![], vec![of("milestone-1", listed(vec![]))]),
            Rule::MilestoneWithNoTarget,
            "milestone-1",
        ),
        (
            "the name of an open one",
            asks(vec![make("milestone-1", one(), None)], vec![]),
            Rule::NameTaken,
            "milestone-1",
        ),
        (
            "the name of a reached one",
            asks(vec![make("milestone-4", one(), None)], vec![]),
            Rule::NameTaken,
            "milestone-4",
        ),
        (
            "one name for two of the file",
            asks(
                vec![make("new", one(), None), make("new", one(), None)],
                vec![],
            ),
            Rule::NameTaken,
            "new",
        ),
        (
            "a rename to the name of another",
            asks(vec![], vec![of("milestone-1", renamed("milestone-2"))]),
            Rule::NameTaken,
            "milestone-2",
        ),
    ];
    let standing = drive();
    for (case, asked, rule, names) in table {
        let refusal = may_ask(&standing, &asked).expect_err(case);
        assert_eq!(refusal.rule, rule, "{case}: {}", refusal.words);
        assert!(refusal.words.contains(names), "{case}: {}", refusal.words);
        assert_eq!(
            refusal.next.as_deref(),
            Some("rollway milestones"),
            "{case}"
        );
    }
}

/// A name that two milestones have names neither, and the refusal gives the id
/// of each, by which each is still named.
#[test]
fn a_name_that_two_have() {
    let mut standing = drive();
    for held in &mut standing.milestones {
        if held.milestone == id(3) {
            held.name = "milestone-1".to_owned();
        }
    }
    let refusal = may_ask(
        &standing,
        &asks(vec![], vec![of("milestone-1", What::Drop)]),
    )
    .unwrap_err();
    assert_eq!(refusal.rule, Rule::MilestoneUnknown);
    assert!(refusal.words.contains(&id(1)), "{}", refusal.words);
    assert!(refusal.words.contains(&id(3)), "{}", refusal.words);
    let by_id = asks(vec![], vec![of(&id(3), What::Drop)]);
    assert_eq!(may_ask(&standing, &by_id), Ok(()));
}

/// A name is free where no milestone has it once the whole file is done.
#[test]
fn the_names_that_are_free() {
    let one = || vec![work(SAYS, "stable")];
    let table = [
        (
            "a drop in the file sets it free",
            asks(
                vec![make("milestone-1", one(), None)],
                vec![of("milestone-1", What::Drop)],
            ),
        ),
        (
            "a rename in the file sets it free",
            asks(
                vec![make("milestone-1", one(), None)],
                vec![of("milestone-1", renamed("milestone-0"))],
            ),
        ),
        (
            "two change names",
            asks(
                vec![],
                vec![
                    of("milestone-1", renamed("milestone-2")),
                    of("milestone-2", renamed("milestone-1")),
                ],
            ),
        ),
        (
            "a dropped one has it",
            asks(vec![make("milestone-5", one(), None)], vec![]),
        ),
        (
            "its own",
            asks(vec![], vec![of("milestone-1", renamed("milestone-1"))]),
        ),
    ];
    let standing = drive();
    for (case, asked) in table {
        assert_eq!(may_ask(&standing, &asked), Ok(()), "{case}");
    }
}

/// The changes that each kind of entry makes, in the order of the act.
#[test]
fn the_changes_that_an_entry_makes() {
    let one = || vec![work(SAYS, "stable")];
    let target = |n: u8| on_channel(n, SAYS, "stable");
    let table: Vec<(&str, Standing, Asked, Value)> = vec![
        (
            "a make with no place on an empty drive",
            Standing::default(),
            asks(vec![make("new", one(), None)], vec![]),
            json!([made(0xe0, "new", &[target(0xe1)], None)]),
        ),
        (
            "makes with no place, after the last that is not dropped and after each other",
            drive(),
            asks(
                vec![make("new", one(), None), make("newer", one(), None)],
                vec![],
            ),
            json!([
                made(0xe0, "new", &[target(0xe1)], Some(4)),
                made(0xe2, "newer", &[target(0xe3)], Some(0xe0)),
            ]),
        ),
        (
            "a make that stands first",
            drive(),
            asks(vec![make("new", one(), Some(Place::First))], vec![]),
            json!([made(0xe0, "new", &[target(0xe1)], None)]),
        ),
        (
            "a make after one that stands, and a move after one of the file",
            drive(),
            asks(
                vec![make("new", one(), after("milestone-1"))],
                vec![of("milestone-3", placed(after("new")))],
            ),
            json!([
                made(0xe0, "new", &[target(0xe1)], Some(1)),
                {"act": "move", "milestone": id(3), "after": id(0xe0)},
            ]),
        ),
        (
            "a make after an earlier one of the file",
            drive(),
            asks(
                vec![
                    make("new", one(), Some(Place::First)),
                    make("newer", one(), None),
                    make("newest", one(), after("new")),
                ],
                vec![],
            ),
            json!([
                made(0xe0, "new", &[target(0xe1)], None),
                made(0xe2, "newer", &[target(0xe3)], Some(0xe0)),
                made(0xe4, "newest", &[target(0xe5)], Some(0xe0)),
            ]),
        ),
        (
            "a claim by the start of its version, a place by its name and the signer's word",
            drive(),
            asks(
                vec![make(
                    "new",
                    vec![named("each-page-says-what-it-is@0a1b", "stable"), word()],
                    Some(Place::First),
                )],
                vec![],
            ),
            json!([made(
                0xe0,
                "new",
                &[target(0xe1), in_words(0xe2, ADA)],
                None
            )]),
        ),
        (
            "another sentence alone",
            drive(),
            asks(vec![], vec![of("milestone-1", described("It is read."))]),
            json!([{
                "act": "describe", "milestone": id(1), "name": "milestone-1", "says": "It is read.",
            }]),
        ),
        (
            "another sentence of a reached one",
            drive(),
            asks(vec![], vec![of("milestone-4", described("It is read."))]),
            json!([{
                "act": "describe", "milestone": id(4), "name": "milestone-4", "says": "It is read.",
            }]),
        ),
        (
            "a list with one new target beside a word that ended",
            drive_with_an_ended_word(),
            asks(
                vec![],
                vec![of(
                    "milestone-2",
                    listed(vec![word(), work(SAYS, "stable")]),
                )],
            ),
            json!([{"act": "add-target", "milestone": id(2), "target": target(0xe0)}]),
        ),
        (
            "a list that lacks a target",
            drive(),
            asks(vec![], vec![of("milestone-2", listed(one()))]),
            json!([
                {"act": "remove-target", "milestone": id(2), "target": id(20)},
                {"act": "add-target", "milestone": id(2), "target": target(0xe0)},
            ]),
        ),
        (
            "every part of one milestone",
            drive(),
            asks(
                vec![],
                vec![of(
                    "milestone-3",
                    What::Set {
                        name: Some("loads".to_owned()),
                        says: Some("It loads.".to_owned()),
                        targets: Some(one()),
                        place: Some(Place::First),
                    },
                )],
            ),
            json!([
                {"act": "describe", "milestone": id(3), "name": "loads", "says": "It loads."},
                {"act": "remove-target", "milestone": id(3), "target": id(30)},
                {"act": "add-target", "milestone": id(3), "target": target(0xe0)},
                {"act": "move", "milestone": id(3), "after": null},
            ]),
        ),
        (
            "a drop",
            drive(),
            asks(vec![], vec![of(&id(4), What::Drop)]),
            json!([{"act": "drop", "milestone": id(4)}]),
        ),
        (
            "entries that say what stands",
            drive(),
            asks(
                vec![],
                vec![
                    of("milestone-1", placed(Some(Place::First))),
                    of(
                        "milestone-2",
                        What::Set {
                            name: Some("milestone-2".to_owned()),
                            says: Some("Each page is read.".to_owned()),
                            targets: Some(vec![word()]),
                            place: after("milestone-1"),
                        },
                    ),
                    of("milestone-3", set()),
                ],
            ),
            json!([]),
        ),
    ];
    for (case, standing, asked, wants) in table {
        assert_eq!(given(&standing, &asked), wants, "{case}");
    }
}

/// Another version of a claim takes the old target off and adds a new one, and
/// a list in another order changes nothing.
#[test]
fn a_target_stays_at_its_version_alone() {
    let mut standing = Standing::default();
    let old = "each-page-says-what-it-is@999999999999";
    let targets = [
        on_channel(10, old, "stable"),
        on_channel(11, LOADS, "stable"),
    ];
    let act = milestones(&standing, &[makes(1, &targets, None)]);
    takes(&mut standing, "v1.MilestonesChanged", act);

    let newer = vec![work(SAYS, "stable"), work(LOADS, "stable")];
    let newer = asks(vec![], vec![of("milestone-1", listed(newer))]);
    assert_eq!(
        given(&standing, &newer),
        json!([
            {"act": "remove-target", "milestone": id(1), "target": id(10)},
            {
                "act": "add-target", "milestone": id(1),
                "target": on_channel(0xe0, SAYS, "stable"),
            },
        ])
    );
    let turned = vec![work(LOADS, "stable"), work(old, "stable")];
    let turned = asks(vec![], vec![of("milestone-1", listed(turned))]);
    assert_eq!(given(&standing, &turned), json!([]));
}

/// Boom is asked about each claim but that of a target that stays, which the
/// milestone keeps at its version though a newer one is accepted.
#[test]
fn the_claims_that_boom_is_asked_about() {
    let standing = drive();
    let list = vec![
        named("each-page-says-what-it-is@0a1b", "stable"),
        work(LOADS, "stable"),
        word(),
    ];
    let asked = asks(vec![], vec![of("milestone-1", listed(list.clone()))]);
    let spots = facts().spots;
    assert_eq!(
        claims_to_ask(&standing, &asked, &spots),
        [LOADS.to_owned()].into()
    );
    let elsewhere = vec![work(SAYS, "beta")];
    let asked = asks(vec![], vec![of("milestone-1", listed(elsewhere))]);
    assert_eq!(
        claims_to_ask(&standing, &asked, &spots),
        [SAYS.to_owned()].into()
    );
    let asked = asks(vec![make("new", list, None)], vec![]);
    assert_eq!(claims_to_ask(&standing, &asked, &spots).len(), 2);
}

/// Two targets that turn out to ask one thing, once timber and the key have
/// answered, and a claim or a place of which nothing is known make no change.
#[test]
fn what_makes_no_change_once_all_is_known() {
    let standing = drive();
    let by_ada = AskedTarget::Words {
        words: "The address is confirmed.".to_owned(),
        by: By::Member(ADA.to_owned()),
    };
    let table = [
        (vec![named(SAYS, "stable"), work(SAYS, "stable")], "twice"),
        (vec![word(), by_ada], "twice"),
        (
            vec![work("a-claim@1234", "stable")],
            "nothing says whether a-claim@1234 is accepted",
        ),
        (
            vec![named(SAYS, "beta")],
            "nothing says where the work of each-page-says-what-it-is",
        ),
    ];
    for (targets, says) in table {
        let asked = asks(vec![make("new", targets, None)], vec![]);
        assert_eq!(may_ask(&standing, &asked), Ok(()));
        let why = changes(&standing, &asked, &facts(), &mut || Ok(id(0xe0))).unwrap_err();
        assert!(why.contains(says), "{why}");
    }
}

/// A claim is taken at the accepted version, by the whole of it or its start.
#[test]
fn what_is_accepted() {
    let whole = "each-page-says-what-it-is@0a1b2c3d4e5f";
    let start = "each-page-says-what-it-is@0a1b";
    let version = Some("0a1b2c3d4e5f");
    assert_eq!(accepted(whole, version).as_deref(), Ok(whole));
    assert_eq!(accepted(start, version).as_deref(), Ok(whole));
    assert_eq!(
        accepted("each-page-says-what-it-is@0000", version).unwrap_err(),
        "each-page-says-what-it-is@0000 is not accepted: 0a1b2c3d4e5f is"
    );
    assert_eq!(
        accepted(start, None).unwrap_err(),
        "each-page-says-what-it-is@0a1b is not accepted: each-page-says-what-it-is has no accepted version"
    );
}

/// A place by its name is the one channel or installation that is declared
/// under it, in the repository that it names where it names one.
#[test]
fn where_a_place_is() {
    let of = |repository: &str, at: At| Spot {
        repository: repository.to_owned(),
        component: "site".to_owned(),
        at,
    };
    let stable = || At::Channel("stable".to_owned());
    let other = Spot {
        component: "api".to_owned(),
        ..channel("stable")
    };
    let found = [
        channel("stable"),
        channel("stable"),
        other,
        of("acme/atlas", At::Installation("production".to_owned())),
    ];
    assert_eq!(spot(&on("stable", None), &found), Ok(channel("stable")));
    assert_eq!(
        spot(&on("production", None), &found),
        Ok(of("acme/atlas", At::Installation("production".to_owned())))
    );
    assert_eq!(spot(&on("stabel", None), &found), Err(NoSpot::Nowhere));
    assert_eq!(
        spot(&on("stable", Some("acme/other")), &found),
        Err(NoSpot::Nowhere)
    );
    let two = [channel("stable"), of("acme/other", stable())];
    assert_eq!(
        spot(&on("stable", None), &two),
        Err(NoSpot::Several(two.to_vec()))
    );
    assert_eq!(
        spot(&on("stable", Some("acme/other")), &two),
        Ok(of("acme/other", stable()))
    );
    let whole = On::Whole(channel("beta"));
    assert_eq!(spot(&whole, &[]), Ok(channel("beta")));
}

/// The target that the end of one in words names.
#[test]
fn the_target_that_a_word_ends() {
    let words =
        |n: u8, words: &str| json!({"type": "words", "id": id(n), "words": words, "by": ADA});
    let mut standing = Standing::default();
    let targets = [
        words(10, "The address is confirmed"),
        words(11, "The address is confirmed again"),
        words(12, "The mail is read"),
        on_channel(13, SAYS, "stable"),
    ];
    let made = [
        makes(1, &targets, None),
        makes(2, &[words(20, "It is read"), targets[3].clone()], Some(1)),
        makes(3, &[targets[3].clone()], Some(2)),
    ];
    let act = milestones(&standing, &made);
    takes(&mut standing, "v1.MilestonesChanged", act);
    standing.milestones[0].ended.insert(id(12));
    let to = |n: u8, words: Option<&str>| {
        let held = standing.milestone(&id(n)).unwrap();
        to_end(held, words).map(|target| target.id().to_owned())
    };

    assert_eq!(to(2, None), Ok(id(20)));
    assert_eq!(to(1, Some("The address is confirmed again")), Ok(id(11)));
    assert_eq!(to(1, Some("The address is confirmed")), Ok(id(10)));
    // The judge says of each of these why no word ends it.
    assert_eq!(to(1, Some("The mail")), Ok(id(12)));
    assert_eq!(to(1, Some("each-page-says")), Ok(id(13)));

    for asked in [None, Some("The address")] {
        let several = to(1, asked).unwrap_err();
        assert!(
            several.contains("\nThe address is confirmed\n"),
            "{several}"
        );
        assert!(
            several.contains("\nThe address is confirmed again"),
            "{several}"
        );
        assert!(!several.contains("The mail is read"), "{several}");
    }
    assert!(to(1, Some("A word")).unwrap_err().contains("A word"));
    assert!(to(3, None).unwrap_err().contains("no target in words"));
    standing.milestones[1].ended.insert(id(20));
    let held = standing.milestone(&id(2)).unwrap();
    let ended = to_end(held, None).unwrap_err();
    assert!(ended.contains("has ended"), "{ended}");
}

proptest! {
    /// Over every standing, the judge takes what a file that makes one
    /// milestone gives, with no place, first, or after any one that stands.
    #[test]
    fn the_judge_takes_a_milestone_that_a_file_makes(
        events in generate::sequences(), at in any::<prop::sample::Index>(),
    ) {
        let mut standing = Standing::default();
        for (number, event) in (1..).zip(&events) {
            let act = Act::from_event(&event.name, event.args.clone()).unwrap();
            let _ = judge_at(&mut standing, &act, number);
        }
        let held = standing.milestones.iter().filter(|held| !held.is_dropped());
        let mut places = vec![None, Some(Place::First)];
        places.extend(held.map(|held| after(&held.milestone)));
        let place = at.get(&places).clone();
        let asked = asks(vec![make("a-new-milestone", vec![work(SAYS, "stable")], place)], vec![]);
        prop_assert_eq!(may_ask(&standing, &asked), Ok(()));
        let mut last = 0;
        let mut ids = || {
            last += 1;
            Ok(format!("ff{last:030x}"))
        };
        let given = json!(changes(&standing, &asked, &facts(), &mut ids).unwrap());
        let args = milestones(&standing, given.as_array().unwrap());
        let act = Act::from_event("v1.MilestonesChanged", args).unwrap();
        let taken = judge(&mut standing, &act);
        prop_assert!(taken.is_ok(), "{:?}", taken);
        prop_assert!(standing.milestones.iter().any(|held| held.name == "a-new-milestone"));
    }
}
