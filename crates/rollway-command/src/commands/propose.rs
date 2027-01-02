//! `rollway propose`: an agent's proposal from a draft, read from a file or
//! standard input and resolved against the host's copy ([`crate::draft`]). What
//! it gives for a repository of a proposal that waits joins that proposal, and
//! the rest makes one new proposal. Every event of it is in one write, judged
//! by the rules at the head
//! (an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name;
//! a-repository-is-in-at-most-one-waiting-proposal).

use std::path::Path;

use rollway_rules::joining::LeftUnit;
use rollway_rules::secret::first_in_json;
use rollway_rules::signed::Maker;
use rollway_rules::{Refusal, Standing};
use serde_json::json;
use weir_terminal::Weight;

use super::{lands, moment, Answer, Host, Outcome, Refused};
use crate::draft::{self, Against, Given, Resolved};
use crate::ledger::Told;
use crate::pages;
use crate::sheet::{self, Look, Statements};
use crate::store::acts::Acts;
use crate::store::tables::ProposalColumns;

/// Proposes the draft of the file `file`, else of standard input, made by
/// the place `place`: it reads the store, resolves the draft with the
/// clock and fresh ids, checks with flume that each unit's kind lands,
/// writes its events, and answers each proposal that it makes or joins with
/// its sheet, and what stays as a member made it.
pub async fn propose(host: &mut Host, place: Option<&str>, file: Option<&Path>) -> Outcome {
    let text = match file {
        Some(file) => std::fs::read_to_string(file).map_err(|error| {
            Refused::InvalidInput(format!("the draft {} is not read: {error}", file.display()))
        })?,
        None => (host.stdin)().map_err(|error| {
            Refused::InvalidInput(format!("the draft on standard input is not read: {error}"))
        })?,
    };
    // Before the draft is read as one, since that refusal can repeat a value. A
    // text that is no JSON is refused as such below, in words that repeat none.
    if let Some(found) = first_in_json(&text) {
        return Err(Refused::Secret(found));
    }
    let read = host
        .store
        .reading(|reading| {
            reading.judged()?;
            Ok(Read {
                standing: reading.standing()?,
                acts: reading.acts()?,
                columns: reading.proposals()?,
            })
        })
        .await
        .map_err(Refused::Words)?;
    drafted(host, &text, place, &read).await
}

/// What a draft is resolved against, of one read of the store.
pub(super) struct Read {
    pub(super) standing: Standing,
    pub(super) acts: Acts,
    pub(super) columns: Vec<ProposalColumns>,
}

/// Writes what the draft `text` of the place `place` gives against `read`,
/// where the rules take each event of it and flume says of no kind in it that
/// it lands nothing, and answers it.
pub(super) async fn drafted(
    host: &mut Host,
    text: &str,
    place: Option<&str>,
    read: &Read,
) -> Outcome {
    let at = moment((host.clock)());
    let against = Against {
        standing: &read.standing,
        maker: &read.acts.maker(None),
        named: host.store.named(),
        columns: &read.columns,
        place,
        at: &at,
        ids: &mut *host.ids,
    };
    let resolved = draft::resolved(text, against).map_err(Refused::InvalidInput)?;
    let unread = lands::check(host, &resolved)?;
    let mut answer = written(host, &resolved, &read.acts).await?;
    unread.put(&mut answer.json);
    Ok(answer)
}

/// Writes the events of `resolved`, judged at the head, and answers what they
/// make or join, by `acts`, those of the store that it was resolved against.
async fn written(host: &Host, resolved: &Resolved, acts: &Acts) -> Outcome {
    let after = resolved.after.as_ref().map_err(Refusal::clone)?;
    host.store.write_all(&resolved.events).await?;
    answered(host, resolved, after, acts).await
}

/// The new proposal that a person's draft `text` makes against `standing`, whose head
/// `maker` read, with the clock and fresh ids of `host`, whatever waits: the
/// rules refuse one for a repository of a proposal that waits. It writes
/// nothing.
pub(super) fn made(
    host: &mut Host,
    text: &str,
    standing: &Standing,
    maker: &Maker,
) -> Result<Resolved, Refused> {
    let at = moment((host.clock)());
    let against = Against {
        standing,
        maker,
        named: host.store.named(),
        columns: &[],
        place: None,
        at: &at,
        ids: &mut *host.ids,
    };
    draft::proposal(text, against).map_err(Refused::InvalidInput)
}

/// The answer to what `resolved` wrote: each proposal that it made or joined
/// with its sheet, drawn from the standing `after` that its events leave, and
/// each unit that it left as a member made it.
async fn answered(host: &Host, resolved: &Resolved, after: &Standing, acts: &Acts) -> Outcome {
    let ledger = host.store.ledger().await;
    let told = Told::of(&*ledger);
    let mut answer = Answer {
        pages: Vec::new(),
        json: json!(null),
        record: None,
    };
    let mut proposals = Vec::new();
    for (at, given) in resolved.proposals.iter().enumerate() {
        let id = &given.columns.proposal;
        let statements = Statements::of(host, after, id, &*ledger);
        let look = Look::of(host, after, id, false, None);
        let answers = acts.answers(id);
        let columns = &given.columns;
        let sheet = sheet::drawn(after, id, columns, &statements, &answers, &[], "", &look);
        let mut said = pages::plain(&said(given));
        if at == 0 {
            for left in &resolved.left {
                pages::add(&mut said, Weight::Plain, 0, &left_words(left));
            }
        } else {
            answer.then(pages::plain("\n"));
        }
        said.blank();
        answer.then(said);
        let sheet = sheet.map(|mut sheet| {
            told.put(&mut sheet.json);
            // What a member is told of the ledger holds for every sheet.
            answer
                .pages
                .extend(sheet::ledger_page(&told).filter(|_| at == 0));
            answer.pages.append(&mut sheet.pages);
            sheet.json
        });
        proposals.push(json!({
            "proposal": id,
            "new": given.is_new,
            "added": given.added,
            "changed": given.changed,
            "taken_out": given.taken_out,
            "sheet": sheet,
        }));
    }
    let left = resolved.left.iter().map(|left| {
        json!({
            "id": left.id,
            "repository": left.repository,
            "name": left.name,
            "drafted": left.drafted,
            "dropped": left.dropped,
        })
    });
    answer.json = json!({
        "proposal": proposals[0]["proposal"],
        "sheet": proposals[0]["sheet"],
        "left": left.collect::<Vec<_>>(),
        "proposals": proposals,
    });
    Ok(answer)
}

/// What a draft did with a proposal, in words.
fn said(given: &Given) -> String {
    let id = &given.columns.proposal;
    let (added, changed, out) = (given.added, given.changed, given.taken_out);
    if given.is_new {
        format!("proposal {id} is made")
    } else if added + changed + out == 0 {
        format!("nothing changed in proposal {id}, which waits")
    } else {
        format!(
            "the draft joined proposal {id}: {added} added, {changed} changed and {out} taken out"
        )
    }
}

/// That `left` stays as a member made it, in words.
fn left_words(left: &LeftUnit) -> String {
    let LeftUnit {
        repository,
        name,
        drafted,
        ..
    } = left;
    let how = if left.dropped {
        ", who dropped it".to_owned()
    } else if name == drafted {
        String::new()
    } else {
        format!(", under the name {name}")
    };
    format!("unit {drafted} of {repository} stays as a member made it{how}")
}

#[cfg(test)]
mod tests {
    use rollway_rules::{ProposedUnit, Rule};
    use serde_json::{json, Value};
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::answer::{answer, Answering, ToAnswer};
    use crate::commands::printed;
    use crate::commands::support::flat;
    use crate::commands::support::{self, id, made_bolt, no_bolt, unit, AT, PLACE, ROLLWAY};
    use crate::ledger::given::ADA;
    use crate::sign::soft::{Made, SoftKeys};
    use crate::store::drive_store::Reading;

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
                     rollway: 1 bolt waits\n\
                     \x20  a-drive-plans-in-rollway   2 units\n\
                     \n\
                     flume: no bolt waits\n\
                     \x20  1 unit with no bolt   a yes to the whole takes it\n\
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
            answer(&mut host, &ToAnswer::of(Answering::Approve, Some(&key)))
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

    /// An agent proposes work for `ROLLWAY` with `--json` under the name of a
    /// queued unit there: exit 1, an `error` of kind `refused` under
    /// `name-taken` with a message that names the queued unit, and the store
    /// holds the events that it held.
    #[test]
    fn a_proposal_that_the_rules_refuse() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, &draft());
            let queued = id(0xc1);
            support::approved(&host, id(0xa1), &[], &[no_bolt(&queued, "signed-answers")]).await;
            let before = support::logged(&kit).await;
            let outcome = propose(&mut host, None, None).await;
            assert!(
                matches!(&outcome, Err(Refused::Rules(refusal)) if refusal.rule == Rule::NameTaken),
                "{outcome:?}"
            );
            let printed = printed(&outcome, true);
            assert_eq!(printed.exit, 1);
            let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
            assert_eq!(value["error"]["kind"], "refused");
            assert_eq!(value["error"]["rule"], "name-taken");
            let words = value["error"]["message"].as_str().unwrap();
            assert!(words.contains(&queued), "{words}");
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// A unit of a draft for `repository`, in `bolt`, waiting for `waits`.
    fn drafted(repository: &str, bolt: Option<&str>, name: &str, waits: &[&str]) -> Value {
        json!({
            "repository": repository,
            "bolt": bolt,
            "name": name,
            "kind": "change",
            "words": format!("The words of {name}."),
            "points": 3,
            "waits": waits,
        })
    }

    /// A draft of `ROLLWAY` with the new bolt `bolt`, where one is given, and
    /// `units`.
    fn of(bolt: Option<&str>, units: &[Value]) -> String {
        let bolts = bolt.map(|name| {
            json!({"repository": ROLLWAY, "name": name, "goal": format!("The goal of {name}.")})
        });
        let bolts: Vec<Value> = bolts.into_iter().collect();
        json!({"bolts": bolts, "units": units}).to_string()
    }

    /// Proposes `draft` by the place `place`.
    async fn proposed(kit: &Kit, place: Option<&str>, draft: &str) -> Outcome {
        let mut host = support::host(kit, draft);
        host.ids = Box::new(crate::commands::new_id);
        propose(&mut host, place, None).await
    }

    /// The unit of the proposal `proposal` of `standing` that is named `name`,
    /// as its last change leaves it.
    fn unit_of(standing: &Standing, proposal: &str, name: &str) -> Option<ProposedUnit> {
        let last = standing.proposal(proposal).unwrap().last_change();
        let units = standing.proposed(proposal, last).unwrap().units;
        units.into_iter().find(|unit| unit.name == name)
    }

    /// New units for a repository whose proposal waits, with a unit in a
    /// member's part and a member's change: the bolt and each unit are the
    /// changes 2 to 4, of the draft's place, the parts are set at change 4,
    /// the member's part as it was, and the new units are in the part of no
    /// owner.
    #[test]
    fn a_draft_joins_the_plan_that_waits() {
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            let (waiting, first) = (id(0xa1), id(0xc1));
            support::made(&host, &waiting, &[], &[no_bolt(&first, "first")]).await;
            let part = json!({"owner": ADA, "intents": [], "bolts": [], "units": [first]});
            let parts = json!({"proposal": waiting, "change": 0, "parts": [part], "at": AT});
            support::write(&host, "v1.ProposalPartsSet", parts).await;
            let points = json!({"act": "points", "unit": first, "points": 5});
            support::a_member_changes(&host, &waiting, points.clone()).await;

            let bolt = Some("a-new-bolt");
            let units = [
                drafted(ROLLWAY, bolt, "second", &["third"]),
                drafted(ROLLWAY, bolt, "third", &[]),
            ];
            let answer = proposed(&kit, Some(PLACE), &of(bolt, &units))
                .await
                .unwrap();
            assert_eq!(answer.json["proposal"], json!(waiting));
            assert_eq!(
                support::logged(&kit).await,
                [
                    "v1.ProposalMade",
                    "v1.ProposalPartsSet",
                    "v1.ProposalChanged",
                    "v1.ProposalChanged",
                    "v1.ProposalChanged",
                    "v1.ProposalChanged",
                    "v1.ProposalPartsSet",
                ]
            );
            let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.proposals()?));
            let (standing, columns) = host.store.reading(read).await.unwrap();
            let proposal = standing.proposal(&waiting).unwrap();
            assert_eq!(json!(proposal.changes[0].change), points);
            let acts: Vec<Value> = proposal.changes[1..]
                .iter()
                .map(|each| json!(each.change))
                .collect();
            let acts: Vec<&Value> = acts.iter().map(|change| &change["act"]).collect();
            assert_eq!(acts, ["new-bolt", "add", "add"]);
            let makers = columns[0].makers.iter();
            let makers: Vec<(Option<&str>, bool)> = makers
                .map(|maker| (maker.place.as_deref(), maker.signed))
                .collect();
            let by_place = (Some(PLACE), false);
            assert_eq!(makers, [(None, true), by_place, by_place, by_place]);
            let second = unit_of(&standing, &waiting, "second").unwrap();
            let third = unit_of(&standing, &waiting, "third").unwrap();
            assert_eq!(second.waits, [rollway_rules::Wait::merged(&third.id)]);
            let set = proposal.parts.last().unwrap();
            assert_eq!(set.change, 4);
            let [adas, rest] = &set.parts[..] else {
                panic!("{set:?}");
            };
            assert_eq!(
                (adas.owner.as_deref(), &adas.units),
                (Some(ADA), &vec![first])
            );
            let mut joined = vec![second.id, third.id];
            joined.sort();
            assert_eq!((&rest.owner, &rest.units), (&None, &joined));
        });
    }

    /// One unit for a repository of a waiting proposal and one for another
    /// repository: one write joins the first and makes a proposal that covers
    /// the other repository alone.
    #[test]
    fn a_draft_across_a_waiting_plan_and_a_free_repository() {
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            let waiting = id(0xa1);
            support::made(&host, &waiting, &[], &[no_bolt(&id(0xc1), "first")]).await;
            let units = [
                drafted(ROLLWAY, None, "second", &["first"]),
                drafted(FLUME, None, "a-free-one", &[]),
            ];
            proposed(&kit, None, &of(None, &units)).await.unwrap();
            assert_eq!(
                support::logged(&kit).await,
                [
                    "v1.ProposalMade",
                    "v1.ProposalChanged",
                    "v1.ProposalPartsSet",
                    "v1.ProposalMade",
                    "v1.ProposalPartsSet",
                ]
            );
            let (standing, _) = host.store.read().await.unwrap();
            let second = unit_of(&standing, &waiting, "second").unwrap();
            assert_eq!(second.waits, [rollway_rules::Wait::merged(id(0xc1))]);
            let mut proposals = standing.proposals.iter();
            let new = proposals.find(|each| each.proposal != waiting).unwrap();
            assert_eq!(new.repositories, [FLUME]);
            assert_eq!(new.units.len(), 1);
            let set = |of: &rollway_rules::Proposal| of.parts.last().unwrap().clone();
            assert_eq!((set(new).change, set(new).parts.len()), (0, 1));
            let joined = set(standing.proposal(&waiting).unwrap());
            assert_eq!((joined.change, joined.parts[0].units.len()), (1, 2));
        });
    }

    /// A draft with a secret in a unit's words, in a bolt's goal, in a reason, as
    /// a unit's name, as a kind and as a field that no draft has: each is
    /// refused by its place, with no part of the secret, and nothing is written.
    #[test]
    fn a_draft_that_holds_a_secret() {
        kit::run(Setup::default(), |kit| async move {
            let secret = support::with_a_secret();
            let bolt = Some("a-new-bolt");
            let units = [drafted(ROLLWAY, bolt, "one", &[])];
            let clean: Value = serde_json::from_str(&of(bolt, &units)).unwrap();
            for (at, field) in [
                ("/units/0/words", "/units/0/words"),
                ("/bolts/0/goal", "/bolts/0/goal"),
                ("/units/0/name", "/units/0/name"),
                ("/units/0/kind", "/units/0/kind"),
            ] {
                let mut draft = clean.clone();
                *draft.pointer_mut(at).unwrap() = json!(format!("Do this.\n{secret}"));
                refuses(&kit, &draft, (field, 2)).await;
            }
            let mut draft = clean.clone();
            draft["reasons"] = json!([{"why": secret, "link": null}]);
            refuses(&kit, &draft, ("/reasons/0/why", 1)).await;
            let mut draft = clean;
            draft["units"][0][&secret] = json!(1);
            refuses(&kit, &draft, ("/units/0", 1)).await;
            assert_eq!(support::logged(&kit).await, Vec::<String>::new());
        });
    }

    /// Proposes `draft`, which holds a secret in the field and on the line of
    /// `place`.
    async fn refuses(kit: &Kit, draft: &Value, place: (&str, usize)) {
        let refused = proposed(kit, Some(PLACE), &draft.to_string()).await;
        for as_json in [false, true] {
            let said = crate::commands::printed(&refused, as_json);
            support::repeats_no_secret(&format!("{}{}", said.stdout(), said.stderr));
        }
        let Err(Refused::Secret(found)) = refused else {
            panic!("{place:?} is taken");
        };
        assert_eq!((found.field.as_str(), found.line), place);
    }

    /// Two units that would join, the second under the name of a queued unit
    /// of the plan: refused under `name-taken`, and nothing of either is
    /// written.
    #[test]
    fn a_joining_unit_that_the_rules_refuse() {
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            let waiting = id(0xa2);
            support::approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "queued")]).await;
            support::made(&host, &waiting, &[], &[no_bolt(&id(0xc2), "first")]).await;
            let before = support::logged(&kit).await;
            let units = [
                drafted(ROLLWAY, None, "second", &[]),
                drafted(ROLLWAY, None, "queued", &[]),
            ];
            let refused = proposed(&kit, None, &of(None, &units)).await;
            assert!(
                matches!(&refused, Err(Refused::Rules(refusal)) if refusal.rule == Rule::NameTaken),
                "{refused:?}"
            );
            assert_eq!(support::logged(&kit).await, before);
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.proposal(&waiting).unwrap().parts, []);
        });
    }

    /// A unit in a bolt that still waits, which a member has renamed, by the
    /// bolt's first name and waiting for a unit there: it joins in that bolt,
    /// no second bolt is made, and the one part holds both units and the bolt.
    #[test]
    fn a_unit_for_a_bolt_that_still_waits() {
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            let bolt = Some("a-new-bolt");
            let first = drafted(ROLLWAY, bolt, "first", &[]);
            let made = proposed(&kit, None, &of(bolt, &[first])).await.unwrap();
            let waiting = made.json["proposal"].as_str().unwrap().to_owned();
            let (standing, _) = host.store.read().await.unwrap();
            let first = unit_of(&standing, &waiting, "first").unwrap();
            let named = first.bolt.clone().unwrap();
            let rename = json!({"act": "rename-bolt", "bolt": named, "name": "a-better-bolt"});
            support::a_member_changes(&host, &waiting, rename).await;

            let second = drafted(ROLLWAY, bolt, "second", &["first"]);
            proposed(&kit, None, &of(None, &[second])).await.unwrap();
            assert_eq!(
                support::logged(&kit).await,
                [
                    "v1.ProposalMade",
                    "v1.ProposalPartsSet",
                    "v1.ProposalChanged",
                    "v1.ProposalChanged",
                    "v1.ProposalPartsSet",
                ]
            );
            let (standing, _) = host.store.read().await.unwrap();
            let second = unit_of(&standing, &waiting, "second").unwrap();
            assert_eq!(second.bolt.as_ref(), Some(&named));
            assert_eq!(second.waits, [rollway_rules::Wait::merged(&first.id)]);
            let set = standing.proposal(&waiting).unwrap().parts.last().unwrap();
            assert_eq!((set.change, set.parts.len()), (2, 1));
            assert_eq!(
                (&set.parts[0].bolts, set.parts[0].units.len()),
                (&vec![named], 2)
            );
            assert_eq!(standing.proposed(&waiting, 2).unwrap().bolts.len(), 1);
        });
    }

    /// A draft for a proposal of which one bolt is work: its unit for that bolt joins
    /// what waits, waiting for a unit of it, and the plan, with the unit that the
    /// draft gives again, stays as it was.
    #[test]
    fn a_draft_for_a_bolt_that_is_work() {
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            let (waiting, work, waits) = (id(0xa1), id(0xb1), id(0xb2));
            let bolts = [(&work, "at-work"), (&waits, "waits")];
            let bolts = bolts.map(|(bolt, name)| support::made_bolt(bolt, name));
            let first = support::unit(&id(0xc1), Some(&work), "first", &[]);
            let second = support::unit(&id(0xc2), Some(&waits), "second", &[]);
            support::made(&host, &waiting, &bolts, &[first, second]).await;
            support::approved_only(&host, &waiting, None, &[&work]).await;
            let (before, _) = host.store.read().await.unwrap();

            let third = drafted(ROLLWAY, Some("at-work"), "third", &["first"]);
            let answer = proposed(&kit, Some(PLACE), &of(None, &[third])).await;
            let answer = answer.unwrap();
            assert_eq!(answer.json["proposal"], json!(waiting));
            let (after, _) = host.store.read().await.unwrap();
            assert_eq!(after.plan, before.plan);
            let third = unit_of(&after, &waiting, "third").unwrap();
            assert_eq!(third.bolt.as_ref(), Some(&work));
            assert_eq!(third.waits, [rollway_rules::Wait::merged(&id(0xc1))]);
            let left = after.waiting_bolts(&waiting).unwrap();
            let left = left
                .bolts
                .iter()
                .map(|bolt| (bolt.name.as_str(), bolt.units.len()));
            assert_eq!(left.collect::<Vec<_>>(), [("waits", 1), ("at-work", 1)]);
            let set = after.proposal(&waiting).unwrap().parts.last().unwrap();
            let mut units = [third.id, id(0xc2)];
            units.sort();
            assert_eq!(set.parts[0].units, units);
        });
    }

    /// `unit` of a draft with the words `words`.
    fn reworded(mut unit: Value, words: &str) -> Value {
        unit["words"] = json!(words);
        unit
    }

    /// A draft of `ROLLWAY` with `units` that takes out each of `out`.
    fn without(units: &[Value], out: &[&str]) -> String {
        let out = out
            .iter()
            .map(|name| json!({"repository": ROLLWAY, "name": name}));
        let out: Vec<Value> = out.collect();
        json!({"bolts": [], "units": units, "take_out": out}).to_string()
    }

    /// Two units more, one with other words and one taken out: the answer
    /// gives each number in its text and its JSON, and the sheet as the
    /// changes leave the proposal.
    #[test]
    fn a_draft_that_adds_changes_and_takes_out() {
        kit::run(Setup::default(), |kit| async move {
            let unit = |name| drafted(ROLLWAY, None, name, &[]);
            let two = of(None, &[unit("first"), unit("second")]);
            let made = proposed(&kit, Some(PLACE), &two);
            let made = made.await.unwrap();
            let id = made.json["proposal"].as_str().unwrap();
            assert_eq!(made.json["proposals"][0]["new"], true);
            assert_eq!(made.json["left"], json!([]));

            let units = [
                reworded(unit("first"), "Other words."),
                unit("third"),
                unit("fourth"),
            ];
            let draft = without(&units, &["second"]);
            let joined = proposed(&kit, Some(PLACE), &draft).await.unwrap();
            let said =
                format!("the draft joined proposal {id}: 2 added, 1 changed and 1 taken out Build");
            assert!(joined.text().starts_with(&said), "{}", joined.text());
            let sheet = &joined.json["sheet"];
            let names = sheet["sections"][0]["no_bolt"].as_array().unwrap().iter();
            let mut names: Vec<(&str, &str)> = names
                .map(|unit| {
                    (
                        unit["name"].as_str().unwrap(),
                        unit["words"].as_str().unwrap(),
                    )
                })
                .collect();
            names.sort_unstable();
            assert_eq!(
                names,
                [
                    ("first", "Other words."),
                    ("fourth", "The words of fourth."),
                    ("third", "The words of third."),
                ]
            );
            assert_eq!(
                joined.json["proposals"],
                json!([{
                    "proposal": id,
                    "new": false,
                    "added": 2,
                    "changed": 1,
                    "taken_out": 1,
                    "sheet": sheet,
                }])
            );
            assert_eq!(joined.json["proposal"], id);
        });
    }

    /// A draft proposed again while its proposal waits: it says that nothing
    /// changed, gives the sheet, and writes nothing.
    #[test]
    fn the_same_draft_twice() {
        kit::run(Setup::default(), |kit| async move {
            let made = proposed(&kit, None, &draft()).await.unwrap();
            let before = support::logged(&kit).await;
            let again = proposed(&kit, None, &draft()).await;
            assert_eq!(printed(&again, true).exit, 0);
            let again = again.unwrap();
            let id = made.json["proposal"].as_str().unwrap();
            let said =
                format!("nothing changed in proposal {id}, which waits Build these 3 units?");
            assert!(again.text().starts_with(&said), "{}", again.text());
            assert_eq!(again.json["sheet"], made.json["sheet"]);
            let given = &again.json["proposals"][0];
            let counts = ["added", "changed", "taken_out"].map(|count| given[count].clone());
            assert_eq!(counts, [0, 0, 0]);
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// A member sets one unit's points, renames a second and drops a third.
    /// The same place then gives all three under their first names with other
    /// words, and a fourth: the fourth joins, the three are as the member left
    /// them, and the answer names each, in its text and in `left`.
    #[test]
    fn what_a_member_changed_stays() {
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            let unit = |name| drafted(ROLLWAY, None, name, &[]);
            let three = ["first", "second", "third"].map(unit);
            let made = proposed(&kit, Some(PLACE), &of(None, &three))
                .await
                .unwrap();
            let waiting = made.json["proposal"].as_str().unwrap().to_owned();
            let (standing, _) = host.store.read().await.unwrap();
            let ids = ["first", "second", "third"]
                .map(|name| unit_of(&standing, &waiting, name).unwrap().id);
            for change in [
                json!({"act": "points", "unit": ids[0], "points": 8}),
                json!({"act": "rename-unit", "unit": ids[1], "name": "a-better-name"}),
                json!({"act": "drop", "unit": ids[2]}),
            ] {
                support::a_member_changes(&host, &waiting, change).await;
            }
            let units = |standing: &Standing| {
                let last = standing.proposal(&waiting).unwrap().last_change();
                standing.proposed(&waiting, last).unwrap().units
            };
            let (standing, _) = host.store.read().await.unwrap();
            let before = units(&standing);

            let mut four = three.map(|unit| reworded(unit, "Other words.")).to_vec();
            four.push(unit("fourth"));
            let joined = proposed(&kit, Some(PLACE), &of(None, &four)).await.unwrap();
            let (standing, _) = host.store.read().await.unwrap();
            let mut after = units(&standing);
            after.retain(|unit| unit.name != "fourth");
            assert_eq!(after, before);
            assert!(unit_of(&standing, &waiting, "fourth").is_some());
            let left = joined.json["left"].as_array().unwrap().iter();
            let left: Vec<[&Value; 4]> = left
                .map(|left| ["id", "drafted", "name", "dropped"].map(|field| &left[field]))
                .collect();
            assert_eq!(
                json!(left),
                json!([
                    [ids[0], "first", "first", false],
                    [ids[1], "second", "a-better-name", false],
                    [ids[2], "third", "third", true],
                ])
            );
            let said = format!(
                "the draft joined proposal {waiting}: 1 added, 0 changed and 0 taken out \
                 unit first of {ROLLWAY} stays as a member made it \
                 unit second of {ROLLWAY} stays as a member made it, under the name a-better-name \
                 unit third of {ROLLWAY} stays as a member made it, who dropped it Build"
            );
            assert!(joined.text().starts_with(&said), "{}", joined.text());
        });
    }

    /// A draft that gives no unit and takes one of two out: the proposal adds
    /// the other alone, and a yes to it puts that one alone in the plan.
    #[test]
    fn one_unit_of_two_taken_out() {
        kit::run(Setup::default(), |kit| async move {
            let two = ["first", "second"].map(|name| drafted(ROLLWAY, None, name, &[]));
            proposed(&kit, Some(PLACE), &of(None, &two)).await.unwrap();
            let out = proposed(&kit, Some(PLACE), &without(&[], &["first"])).await;
            assert_eq!(out.unwrap().json["proposals"][0]["taken_out"], 1);

            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let key = kit.state().join("id_ed25519_sk");
            keys.make(&key, Made::Ed25519Sk);
            host.keys = Box::new(keys);
            let yes = Answering::Approve;
            answer(&mut host, &ToAnswer::of(yes, Some(&key)))
                .await
                .unwrap();
            let (standing, _) = host.store.read().await.unwrap();
            let units = standing.plan.units.iter();
            let units: Vec<&str> = units.map(|unit| unit.name.as_str()).collect();
            assert_eq!(units, ["second"]);
        });
    }

    /// The one unit of a proposal taken out: refused as `invalid_input` in
    /// words that hold a member's `rollway drop` of the proposal, with no next
    /// command for an agent, nothing is written, and the proposal waits.
    #[test]
    fn the_only_unit_taken_out() {
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            let only = drafted(ROLLWAY, None, "only", &[]);
            let made = proposed(&kit, None, &of(None, &[only])).await.unwrap();
            let id = made.json["proposal"].as_str().unwrap();
            let before = support::logged(&kit).await;
            let refused = proposed(&kit, None, &without(&[], &["only"])).await;
            let printed = printed(&refused, true);
            assert_eq!(printed.exit, 1);
            let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
            let words = value["error"]["message"].as_str().unwrap();
            assert!(words.contains(&format!("rollway drop {id}")), "{words}");
            assert_eq!(
                support::kind(refused),
                ("invalid_input".to_owned(), json!([]))
            );
            assert_eq!(support::logged(&kit).await, before);
            let (standing, _) = host.store.read().await.unwrap();
            assert!(standing.proposal(id).unwrap().waits());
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
