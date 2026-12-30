//! `rollway propose`: an agent's proposal from a draft, read from a file or
//! standard input, resolved against the host's copy and written as one
//! `v1.ProposalMade` and its `v1.ProposalPartsSet` in one write, judged by
//! the rules at the head
//! (an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name).
//! A draft names no intent, so its proposal has one part of no owner, which
//! holds every unit and each bolt that holds a unit
//! (a-unit-is-in-the-part-of-each-owner-of-its-intents).

use std::collections::BTreeSet;
use std::path::Path;

use livestore_schema::Event as _;
use rollway_rules::{judge, Act, Refusal, Standing};
use serde_json::{json, Value};

use super::{lands, moment, Answer, Host, Outcome, Refused};
use crate::draft::{self, Against};
use crate::events::{v1, Event};
use crate::ledger::Told;
use crate::pages;
use crate::sheet::{self, Look, Statements};
use crate::store::tables::{ProposalColumns, Reason};

/// Proposes the draft of the file `file`, else of standard input, made by
/// the place `place`: it reads the store, resolves the draft with the
/// clock and fresh ids, checks with flume that each unit's kind lands,
/// writes the proposal, and answers its id and its sheet.
pub async fn propose(host: &mut Host, place: Option<&str>, file: Option<&Path>) -> Outcome {
    let text = match file {
        Some(file) => std::fs::read_to_string(file).map_err(|error| {
            Refused::InvalidInput(format!("the draft {} is not read: {error}", file.display()))
        })?,
        None => (host.stdin)().map_err(|error| {
            Refused::InvalidInput(format!("the draft on standard input is not read: {error}"))
        })?,
    };
    let (standing, count) = host
        .store
        .reading(|reading| {
            reading.judged()?;
            Ok((reading.standing()?, reading.count()?))
        })
        .await
        .map_err(Refused::Words)?;
    let made = made(host, &text, place, &standing, count)?;
    let unread = lands::check(host, &made)?;
    let mut answer = written(host, &made).await?;
    unread.put(&mut answer.json);
    Ok(answer)
}

/// A proposal that a draft makes, not written yet.
pub(super) struct Made {
    /// Its id.
    pub(super) proposal: String,
    /// Its `v1.ProposalMade`, then its `v1.ProposalPartsSet` where it
    /// touches a unit, which one write takes.
    pub(super) events: Vec<Event>,
    /// The standing that the events leave of the one that the draft was
    /// resolved against, or why the rules refuse one of them there.
    pub(super) after: Result<Standing, Refusal>,
    /// Its own columns, as the store will hold them.
    columns: ProposalColumns,
}

/// The proposal that the draft `text` of the place `place` makes against
/// `standing`, which the first `count` events of the store's log leave,
/// with the clock and fresh ids of `host`. It writes nothing.
pub(super) fn made(
    host: &mut Host,
    text: &str,
    place: Option<&str>,
    standing: &Standing,
    count: u64,
) -> Result<Made, Refused> {
    let at = moment((host.clock)());
    let event = draft::proposal(
        text,
        Against {
            standing,
            count,
            place,
            at: &at,
            ids: &mut *host.ids,
        },
    )
    .map_err(Refused::InvalidInput)?;
    let args = event.args();
    let mut events = vec![event];
    events.extend(parts_set(&args, &at).map_err(Refused::Words)?);
    let proposal = args["proposal"].as_str().unwrap_or_default().to_owned();
    let columns = ProposalColumns {
        proposal: proposal.clone(),
        place: place.map(str::to_owned),
        point: i64::try_from(count).ok(),
        reasons: args["reasons"]
            .as_array()
            .map(|reasons| {
                reasons
                    .iter()
                    .map(|reason| Reason {
                        why: reason["why"].as_str().unwrap_or_default().to_owned(),
                        link: reason["link"].as_str().map(str::to_owned),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        ..ProposalColumns::default()
    };
    let mut after = standing.clone();
    let mut taken = Ok(());
    for event in &events {
        let act = Act::from_event(event.name(), event.args())
            .map_err(|unreadable| Refused::Words(unreadable.to_string()))?;
        taken = taken.and_then(|()| judge(&mut after, &act).map(|_| ()));
    }
    Ok(Made {
        proposal,
        events,
        after: taken.map(|()| after),
        columns,
    })
}

/// Writes the proposal `made`, judged at the head, and answers its id and
/// its sheet.
pub(super) async fn written(host: &Host, made: &Made) -> Outcome {
    host.store.write_all(&made.events).await?;
    let id = &made.proposal;
    let ledger = host.store.ledger().await;
    let told = Told::of(&*ledger);
    // The sheet is drawn from the standing that the read gave with the
    // proposal taken into it; where the head had moved past the read, the
    // answer names the proposal alone.
    let drawn = made.after.as_ref().ok().and_then(|after| {
        let statements = Statements::of(host, after, id, &*ledger);
        let look = Look::of(host, after, id, false, None);
        let sheet = sheet::drawn(after, id, &made.columns, &statements, &[], &[], "", &look)?;
        Some(sheet::with_ledger(sheet, &told))
    });
    let mut made = pages::plain(&format!("proposal {id} is made"));
    let Some(mut sheet) = drawn else {
        return Ok(Answer::new(made, json!({"proposal": id, "sheet": null})));
    };
    made.blank();
    sheet.first(made);
    sheet.json = json!({"proposal": id, "sheet": sheet.json});
    Ok(sheet)
}

/// The `v1.ProposalPartsSet` at change 0 of the proposal that the
/// arguments `made` of its `v1.ProposalMade` make, at `at`: one part of no
/// owner with no intent, every unit, and each bolt that holds a unit, each
/// in the order of their ids; none where the proposal touches no unit.
fn parts_set(made: &Value, at: &str) -> Result<Option<Event>, String> {
    let units = made["units"].as_array().map_or(&[][..], Vec::as_slice);
    let ids: BTreeSet<&str> = units
        .iter()
        .filter_map(|unit| unit["id"].as_str())
        .collect();
    if ids.is_empty() {
        return Ok(None);
    }
    let bolts: BTreeSet<&str> = units
        .iter()
        .filter_map(|unit| unit["bolt"].as_str())
        .collect();
    Event::write(
        v1::ProposalPartsSet::NAME,
        json!({
            "proposal": made["proposal"],
            "change": 0,
            "parts": [{"owner": null, "intents": [], "bolts": bolts, "units": ids}],
            "at": at,
        }),
    )
    .map(Some)
    .map_err(|refused| format!("the proposal's parts are refused: {refused}"))
}

#[cfg(test)]
mod tests {
    use rollway_rules::Rule;
    use serde_json::{json, Value};
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::answer::{answer, Answering};
    use crate::commands::printed;
    use crate::commands::support::flat;
    use crate::commands::support::{self, id, made_bolt, unit, AT, PLACE, ROLLWAY};
    use crate::sign::soft::{Made, SoftKeys};

    const FLUME: &str = "boomdrivedev/flume";

    /// A draft with a new bolt and its two units in `ROLLWAY`, the second
    /// waiting for the first, and a unit with no bolt in `FLUME`.
    fn draft() -> String {
        json!({
            "reasons": [{"why": "asked", "link": "the move of the drive from crew"}],
            "bolts": [{
                "repository": ROLLWAY,
                "name": "a-drive-plans-in-rollway",
                "goal": "A drive plans with Rollway's commands.",
            }],
            "units": [
                {
                    "repository": ROLLWAY,
                    "bolt": "a-drive-plans-in-rollway",
                    "name": "rollways-commands",
                    "kind": "change",
                    "words": "An agent proposes, and a member answers.",
                    "points": 5,
                    "claims": ["a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1"],
                },
                {
                    "repository": ROLLWAY,
                    "bolt": "a-drive-plans-in-rollway",
                    "name": "signed-answers",
                    "kind": "change",
                    "words": "A member's key signs the answer.",
                    "points": 3,
                    "waits": ["rollways-commands"],
                },
                {
                    "repository": FLUME,
                    "bolt": null,
                    "name": "move-to-the-next-parser",
                    "kind": "chore",
                    "words": "",
                    "points": 1,
                },
            ],
        })
        .to_string()
    }

    /// The draft proposed on standard input: the store holds one
    /// `v1.ProposalMade` that covers both repositories, with the bolt new,
    /// its two units in it and the last unit in no bolt, each added, then one
    /// `v1.ProposalPartsSet` at change 0, written with it, whose one part
    /// of no owner names no intent, the bolt and the three units, and the
    /// answer names the proposal's id with its sheet.
    #[test]
    fn a_draft_across_two_repositories() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, &draft());
            let answer = propose(&mut host, None, None).await.unwrap();
            let made = id(0xe4);
            assert_eq!(answer.json["proposal"], json!(made));
            assert_eq!(
                support::logged(&kit).await,
                ["v1.ProposalMade", "v1.ProposalPartsSet"]
            );
            let (standing, _) = host.store.read().await.unwrap();
            let proposal = standing.proposal(&made).unwrap();
            assert_eq!(proposal.repositories, [ROLLWAY, FLUME]);
            assert_eq!(proposal.bolts.len(), 1);
            assert!(proposal.bolts[0].new);
            let bolt = Some(proposal.bolts[0].bolt.clone());
            let units: Vec<(&str, &Option<String>, rollway_rules::Does)> = proposal
                .units
                .iter()
                .map(|unit| (unit.name.as_str(), &unit.bolt, unit.does))
                .collect();
            assert_eq!(
                units,
                [
                    ("rollways-commands", &bolt, rollway_rules::Does::Add),
                    ("signed-answers", &bolt, rollway_rules::Does::Add),
                    ("move-to-the-next-parser", &None, rollway_rules::Does::Add),
                ]
            );
            let mut ids: Vec<String> = proposal.units.iter().map(|unit| unit.id.clone()).collect();
            ids.sort();
            assert_eq!(
                proposal.parts,
                [rollway_rules::PartsSet {
                    change: 0,
                    parts: vec![rollway_rules::Part {
                        owner: None,
                        intents: Vec::new(),
                        bolts: bolt.iter().cloned().collect(),
                        units: ids,
                    }],
                }]
            );
            assert_eq!(
                answer.text(),
                flat(&format!(
                    "proposal {made} is made\n\
                     \n\
                     Build these 3 units?   9 points, because you asked\n\
                     \n\
                     rollway\n\
                     A drive plans with Rollway's commands\n\
                     new bolt a-drive-plans-in-rollway\n\
                     \n\
                     1  rollways commands   change, 5 points\n\
                     \x20  An agent proposes, and a member answers.\n\
                     \x20  rule: a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom\n\
                     \n\
                     2  signed answers   change, 3 points\n\
                     \x20  A member's key signs the answer.\n\
                     \x20  after 1\n\
                     \n\
                     The bolt goes to main by itself when both have passed their checks.\n\
                     \n\
                     flume\n\
                     3  move to the next parser   chore, 1 point\n\
                     \x20  Goes to main by itself when it has passed its checks.\n\
                     \n\
                     waits for you  Approve it with your key: rollway approve\n\
                     \x20 Every word that the agents get: rollway show --full\n\
                     \x20 Not like this: rollway send-back, or rollway drop\n"
                ))
            );
        });
    }

    /// A draft whose repositories, bolts, units and waits stand in no order
    /// of their names, proposed under the host's own ids: the sheet and its
    /// JSON, read from the store, give each in the draft's order, and so
    /// does the plan once the proposal is approved.
    #[test]
    fn the_drafts_order_stands() {
        const LAST: &str = "boomdrivedev/a-tool";
        kit::run(Setup::default(), |kit| async move {
            let bolts = [(ROLLWAY, "the-second"), (ROLLWAY, "a-first"), (LAST, "one")];
            let units: [(&str, &str, &str, &[&str]); 6] = [
                (ROLLWAY, "a-first", "zinc", &[]),
                (ROLLWAY, "a-first", "iron", &[]),
                (ROLLWAY, "a-first", "gold", &[]),
                (ROLLWAY, "a-first", "tin", &["gold", "zinc", "iron"]),
                (ROLLWAY, "the-second", "lead", &[]),
                (LAST, "one", "brass", &[]),
            ];
            let draft = json!({
                "bolts": bolts.map(|(repository, name)| {
                    json!({"repository": repository, "name": name, "goal": "A goal."})
                }),
                "units": units.map(|(repository, bolt, name, waits)| json!({
                    "repository": repository,
                    "bolt": bolt,
                    "name": name,
                    "kind": "change",
                    "words": "",
                    "points": 1,
                    "waits": waits,
                })),
            });
            let mut host = support::host(&kit, &draft.to_string());
            host.ids = Box::new(crate::commands::new_id);
            let made = propose(&mut host, None, None).await.unwrap();
            let named = |sections: &Value| -> Vec<String> {
                let mut names = Vec::new();
                for section in sections.as_array().unwrap() {
                    names.push(section["repository"].as_str().unwrap().to_owned());
                    for bolt in section["bolts"].as_array().unwrap() {
                        names.push(bolt["name"].as_str().unwrap().to_owned());
                        for unit in bolt["units"].as_array().unwrap() {
                            names.push(unit["name"].as_str().unwrap().to_owned());
                            for wait in unit["waits"].as_array().unwrap() {
                                names.push(format!("< {}", wait["name"].as_str().unwrap()));
                            }
                        }
                    }
                }
                names
            };
            let order = [
                ROLLWAY,
                "the-second",
                "lead",
                "a-first",
                "zinc",
                "iron",
                "gold",
                "tin",
                "< gold",
                "< zinc",
                "< iron",
                LAST,
                "one",
                "brass",
            ];
            let sheet = crate::commands::show::show(&mut host, None, false)
                .await
                .unwrap();
            assert_eq!(named(&made.json["sheet"]["sections"]), order);
            assert_eq!(named(&sheet.json["sections"]), order);
            assert_eq!(sheet.json["repositories"], json!([ROLLWAY, LAST]));

            let keys = SoftKeys::default();
            let key = kit.state().join("id_ed25519_sk");
            keys.make(&key, Made::Ed25519Sk);
            host.keys = Box::new(keys);
            answer(
                &mut host,
                Answering::Approve,
                None,
                None,
                None,
                Some(&key),
                false,
            )
            .await
            .unwrap();
            let plan = crate::commands::plan::plan(&mut host, false).await.unwrap();
            assert_eq!(named(&plan.json["repositories"]), order);
        });
    }

    /// A proposal with `--place`, to a store whose log holds three events:
    /// its place is that id, and its point is 3.
    #[test]
    fn a_place_and_a_point() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, &draft());
            let bolt = id(0xb1);
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&id(0xc1), Some(&bolt), "first", &[])],
            )
            .await;
            let policy = json!({"bolt": bolt, "policy": "manual", "by": "member-7f3a", "at": AT});
            support::write(&host, "v1.BoltPolicySet", policy).await;
            let answer = propose(&mut host, Some(PLACE), None).await.unwrap();
            let made = answer.json["proposal"].as_str().unwrap().to_owned();
            let columns = host
                .store
                .reading(|reading| reading.proposals())
                .await
                .unwrap();
            let columns = columns.iter().find(|row| row.proposal == made).unwrap();
            assert_eq!(columns.place.as_deref(), Some(PLACE));
            assert_eq!(columns.point, Some(3));
            assert_eq!(answer.json["sheet"]["point"], 3);
            assert_eq!(answer.json["sheet"]["place"], PLACE);
        });
    }

    /// A draft whose unit is in a bolt that names no bolt of the draft and
    /// no open bolt of its repository: refused naming the unit, the bolt's
    /// name and the repository, and the store holds what it held.
    #[test]
    fn a_bolt_that_names_nothing() {
        let draft = json!({
            "bolts": [],
            "units": [{
                "repository": ROLLWAY,
                "bolt": "the-drive-page",
                "name": "key-settings",
                "kind": "change",
                "words": "",
                "points": 2,
            }],
        })
        .to_string();
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, &draft);
            let refused = propose(&mut host, None, None).await.unwrap_err();
            let Refused::InvalidInput(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains("unit key-settings"), "{words}");
            assert!(words.contains("the-drive-page"), "{words}");
            assert!(words.contains(ROLLWAY), "{words}");
            assert_eq!(support::logged(&kit).await, Vec::<String>::new());
        });
    }

    /// An agent proposes work for `ROLLWAY` with `--json` while a proposal
    /// that covers it waits: exit 1, an `error` of kind `refused` under
    /// `repository-waits` with a message that names the waiting proposal, and the store holds the
    /// events that it held.
    #[test]
    fn a_proposal_that_the_rules_refuse() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, &draft());
            let (waiting, bolt) = (id(0xa1), id(0xb1));
            support::made(
                &host,
                &waiting,
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&id(0xc1), Some(&bolt), "first", &[])],
            )
            .await;
            let outcome = propose(&mut host, None, None).await;
            assert!(
                matches!(&outcome, Err(Refused::Rules(refusal)) if refusal.rule == Rule::RepositoryWaits),
                "{outcome:?}"
            );
            let printed = printed(&outcome, true);
            assert_eq!(printed.exit, 1);
            let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
            assert_eq!(value["error"]["kind"], "refused");
            assert_eq!(value["error"]["rule"], "repository-waits");
            let words = value["error"]["message"].as_str().unwrap();
            assert!(words.contains(&waiting), "{words}");
            assert_eq!(support::logged(&kit).await, ["v1.ProposalMade"]);
        });
    }

    /// A draft's file that is not there, a draft that is not JSON, and a
    /// place of no id's form: each of kind `invalid_input`, with no command
    /// that helps, and nothing is written.
    #[test]
    fn what_was_given_does_not_read() {
        kit::run(Setup::default(), |kit| async move {
            let absent = kit.state().join("no-draft.json");
            for (stdin, place, file) in [
                ("", None, Some(absent.as_path())),
                ("no draft", None, None),
                (&draft(), Some("p1"), None),
            ] {
                let mut host = support::host(&kit, stdin);
                assert_eq!(
                    support::kind(propose(&mut host, place, file).await),
                    ("invalid_input".to_owned(), json!([])),
                    "{place:?} {file:?}"
                );
            }
            assert_eq!(support::logged(&kit).await, Vec::<String>::new());
        });
    }

    /// A draft named by a file that is not there is refused naming it.
    #[test]
    fn a_draft_file_that_is_not_there() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let file = kit.state().join("no-draft.json");
            let refused = propose(&mut host, None, Some(&file)).await.unwrap_err();
            let Refused::InvalidInput(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains("no-draft.json"), "{words}");
        });
    }
}
