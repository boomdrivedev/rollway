//! `rollway show`: the sheet of one proposal, named by its id or a prefix
//! of it, or the one that waits, with each of its parts and its newest
//! answer, of one answered whole its answer, each answer's signature checked
//! as the store's log holds it, and the acts on it that the store passed over;
//! or of a proposal that the store never took, its acts passed over
//! (a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources;
//! a-members-answer-in-rollway-is-signed-on-the-host-with-their-own-key;
//! a-proposal-takes-a-yes-for-each-owners-part;
//! each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
//! Given the name of a unit, it gives what that unit is part of
//! ([`super::unit`]).

use std::collections::BTreeSet;

use rollway_rules::Standing;
use serde_json::json;

use super::amendments;
use super::proposals::own;
use super::{names, next_command, one_waiting, unit, Host, Outcome, Refused, PROPOSALS};
use crate::ledger::Told;
use crate::passed;
use crate::sheet::{self, Look, Statements};
use crate::store::tables::PassedOver;

/// The sheet of the proposal that `given` names, among the proposals of the
/// standing and those that the store never took, or with none given, of the
/// one that waits, with every word where `full`. The sheet of one that waits
/// ends with the command of each answer. Where `given` names no proposal and
/// names a unit of the plan, it gives what that unit is part of.
pub async fn show(host: &mut Host, given: Option<&str>, full: bool) -> Outcome {
    let named = host.store.named();
    let read = host
        .store
        .reading(|reading| {
            let standing = reading.standing()?;
            let over = reading.passed_over()?;
            let never = never_taken(&standing, &over);
            let id = match one_waiting(&standing, given, &never, named) {
                Ok(id) => id,
                Err(refused) => {
                    let found = unit::or_unit(reading, &standing, given, refused)?;
                    return Ok(Err((standing, found)));
                }
            };
            let columns = own(&reading.proposals()?, &id);
            let over = on_proposal(over, &id);
            let client = reading.client().to_owned();
            let ledger = reading.ledger();
            let acts = reading.acts()?;
            let not_yet = reading.not_yet(&acts, |act| names(act, &id))?;
            let read = (over, client, ledger, not_yet);
            Ok(Ok((standing, id, columns, acts, read)))
        })
        .await
        .map_err(Refused::Words)?;
    let (standing, id, columns, acts, read) = match read {
        Ok(proposal) => proposal,
        Err((standing, found)) => {
            let found = found?;
            let known = amendments::known(host, &standing).await?;
            return Ok(unit::shown(host, &known, &found));
        }
    };
    let (over, client, ledger, not_yet) = read;
    let told = Told {
        not_for_good: host.store.told_not_for_good(not_yet),
        ..Told::of(&*ledger)
    };
    if standing.proposal(&id).is_none() {
        let sheet = sheet::never_taken(&id, &over, &standing.plan, &client);
        return Ok(sheet::with_ledger(sheet, &told));
    }
    let statements = Statements::of(host, &standing, &id, &*ledger);
    let mut sheet = sheet::drawn(
        &standing,
        &id,
        &columns,
        &statements,
        &acts.answers(&id),
        &over,
        &client,
        &Look::of(host, &standing, &id, full, None),
    )
    .ok_or_else(|| Refused::NotFound {
        words: format!("no proposal {id} is made"),
        next: vec![PROPOSALS.to_owned()],
    })?;
    if standing.proposal(&id).is_some_and(|given| given.waits()) {
        let mut waiting = standing.proposals.iter().filter(|each| each.waits());
        let yes = match (waiting.next(), waiting.next()) {
            (Some(_), None) => "rollway approve".to_owned(),
            _ => format!("rollway approve {id}"),
        };
        sheet.json["next"] = json!([next_command(host, &yes)]);
    }
    Ok(sheet::with_ledger(sheet, &told))
}

/// The ids of the proposals that an act of `over` names and `standing`
/// does not hold, each once, in order: the proposals that the store never
/// took.
fn never_taken(standing: &Standing, over: &[PassedOver]) -> Vec<String> {
    over.iter()
        .filter_map(|act| act.proposal.as_deref())
        .filter(|id| standing.proposal(id).is_none())
        .map(str::to_owned)
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect()
}

/// The acts of `over` on the proposal `id`, in the store's order.
fn on_proposal(over: Vec<PassedOver>, id: &str) -> Vec<PassedOver> {
    over.into_iter()
        .filter(|act| passed::on_a_proposal(act) && act.proposal.as_deref() == Some(id))
        .collect()
}

#[cfg(test)]
mod tests {
    use rollway_rules::act::Answer as Given;
    use serde_json::{json, Value};
    use weir_resident::kit::{self, Kit, Scripted, Setup};

    use super::*;
    use crate::commands::answer::{answer, Answering, ToAnswer};
    use crate::commands::propose::propose;
    use crate::commands::support::{
        self, flat, id, made_bolt, no_bolt, plain, tagged, unit, AT, OTHER, PLACE, ROLLWAY,
    };
    use crate::commands::{made_up, printed};
    use crate::pages;
    use crate::sign::{
        self,
        soft::{Made, SoftKey, SoftKeys},
    };
    use crate::store::tables::ProposalColumns;

    const FLUME: &str = "boomdrivedev/flume";
    /// A member, by their id.
    const ADA: &str = "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40";
    /// Another member, by their id.
    const SAM: &str = "mbr-7a2c6e1b-8d40-4e8b-9f3d-0b6f4d2e5c1a";
    /// `ADA`'s intent, by its version.
    const INTENT: &str = "every-act-is-signed-with-a-passkey@4b6d8f0a2c1e";
    /// `SAM`'s intent, by its version.
    const OTHER_INTENT: &str = "a-promotion-names-what-it-makes-hold@9e1c3a5f7b2d";

    /// A proposal that makes a bolt with two units in `ROLLWAY`, the second
    /// waiting for the first, and adds a unit with no bolt in `FLUME`: the
    /// sheet asks its question with the points and why, and gives a section for
    /// each repository by its short name, the bolt by its goal and both units
    /// under it, the waiting unit naming the other, and that unit under its
    /// repository. The full sheet adds the names, ids, versions, statements
    /// and the place, and the JSON is one for both, with its one part, of no
    /// owner, waiting with no answer.
    #[test]
    fn the_sheet_of_a_proposal_across_two_repositories() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt, first, second, task) =
                (id(0xa1), id(0xb1), id(0xc1), id(0xc2), id(0xc3));
            let mut of_flume = no_bolt(&task, "move-to-the-next-parser");
            of_flume["repository"] = json!(FLUME);
            support::made(
                &host,
                &made,
                &[made_bolt(&bolt, "a-drive-plans-in-rollway")],
                &[
                    unit(&first, Some(&bolt), "rollways-commands", &[]),
                    unit(&second, Some(&bolt), "signed-answers", &[&first]),
                    of_flume,
                ],
            )
            .await;
            let boom = Scripted::default();
            boom.script(
                "boom",
                &["show", support::CLAIM, "--json"],
                kit::Answer::code(0).stdout(r#"{"statement": "Rollway keeps the plan."}"#),
            );
            host.run = Box::new(boom.clone());
            let sheet = show(&mut host, Some(&made), true).await.unwrap();
            insta::assert_snapshot!("the-full-sheet-of-a-proposal", plain(&sheet.pages));
            assert_eq!(boom.calls().len(), 1, "a claim is asked for once");
            let short = show(&mut host, Some(&made), false).await.unwrap();
            insta::assert_snapshot!("the-sheet-of-a-proposal", plain(&short.pages));
            let text = short.text();
            let asks = "Build these 3 units? 7 points, because you asked \
                        flume: no bolt waits 1 unit with no bolt a yes to the whole takes it \
                        rollway: 1 bolt waits a-drive-plans-in-rollway 2 units \
                        flume 1 move to";
            assert!(text.starts_with(asks), "{text}");
            assert_eq!(short.json, sheet.json);
            assert_eq!(sheet.json["next"], json!(["rollway approve"]));
            let sections = &sheet.json["sections"];
            assert_eq!(sections[0]["repository"], FLUME);
            assert_eq!(sections[0]["no_bolt"][0]["id"], json!(task));
            assert_eq!(sections[1]["bolts"][0]["bolt"], json!(bolt));
            assert_eq!(sections[1]["bolts"][0]["new"], true);
            assert_eq!(sections[1]["bolts"][0]["owner"], Value::Null);
            assert_eq!(
                sections[1]["bolts"][0]["units"][1]["waits"],
                json!([{"id": first, "name": "rollways-commands"}])
            );
            assert_eq!(sheet.json["parts"][0]["owner"], Value::Null);
            assert_eq!(sheet.json["parts"][0]["state"], "waiting");
            assert_eq!(sheet.json["parts"][0]["answer"], Value::Null);
        });
    }

    /// What the sheets of `host` in 80 and in 120 columns give above their sections.
    async fn lists(host: &mut Host) -> String {
        let mut lists = String::new();
        for width in [80, 120] {
            host.look = weir_terminal::Look::plain(width);
            let sheet = show(host, None, false).await.unwrap();
            let text: String = sheet
                .pages
                .iter()
                .map(|page| page.render(&host.look))
                .collect();
            let (list, _) = text.split_once("The goal of").unwrap();
            let end = list.trim_end().rfind("\n\n").unwrap();
            lists.push_str(&format!("== {width} columns\n{}\n", &list[..end]));
        }
        lists
    }

    /// The list under the question: four bolts of two owners and of none, one after
    /// another and one in two parts; and then those of two repositories, one that has
    /// one yes of two, one that only loses a unit, and units with no bolt. Each row is
    /// one line where it fits, and no name or id is cut.
    #[test]
    fn the_list_of_bolts() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::four_bolts(&host, Some([ADA, SAM])).await;
            insta::assert_snapshot!("the-list-of-four-bolts", lists(&mut host).await);
        });
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let open = id(0xb9);
            let held = [0xd1, 0xd2].map(|n| unit(&id(n), Some(&open), &format!("held-{n:x}"), &[]));
            support::approved(&host, id(0xa2), &[made_bolt(&open, "loses-one")], &held).await;
            let mut dropped = held[0].clone();
            dropped["does"] = json!("drop");
            let (shared, other) = (id(0xb1), id(0xb2));
            let mut of_flume = made_bolt(&other, "asks-once");
            let mut in_flume = unit(&id(0xc4), Some(&other), "ask", &[]);
            let mut alone = [0xc5, 0xc6].map(|n| no_bolt(&id(n), &format!("alone-{n:x}")));
            for each in [&mut of_flume, &mut in_flume].into_iter().chain(&mut alone) {
                each["repository"] = json!(FLUME);
            }
            let [first, second] = alone;
            let units = [
                unit(&id(0xc1), Some(&shared), "one", &[]),
                unit(&id(0xc2), Some(&shared), "two", &[]),
                no_bolt(&id(0xc3), "tidy"),
                in_flume,
                first,
                second,
                dropped,
            ];
            let bolts = [made_bolt(&shared, "two-owners-share-it"), of_flume];
            support::made(&host, &id(0xa1), &bolts, &units).await;
            let part = |owner: Option<&str>, bolts: &[&String], units: &[u8]| {
                let units: Vec<String> = units.iter().map(|n| id(*n)).collect();
                json!({"owner": owner, "intents": [], "bolts": bolts, "units": units})
            };
            let parts = [
                part(Some(ADA), &[&shared], &[0xc1]),
                part(Some(SAM), &[&shared], &[0xc2]),
                part(None, &[&open, &other], &[0xc3, 0xc4, 0xc5, 0xc6, 0xd1]),
            ];
            let set = json!({"proposal": id(0xa1), "change": 0, "parts": parts, "at": AT});
            support::write(&host, "v1.ProposalPartsSet", set).await;
            support::approved_only(&host, &id(0xa1), Some(ADA), &[&shared]).await;
            insta::assert_snapshot!("the-list-of-two-repositories", lists(&mut host).await);
        });
    }

    /// The sheet in a terminal of 60 columns has each bolt's name whole on a line, one
    /// that is as long as the line among them, and its end gives the command that takes
    /// one. The name under the first title approves that bolt. Once one bolt waits, and
    /// in a proposal of one, the end gives no such command.
    #[test]
    fn a_name_to_copy() {
        const LONG: &str = "a-name-so-long-that-no-line-of-a-terminal-of-60-columns-has-room";
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let key = with_a_key(&kit, &mut host);
            host.look = weir_terminal::Look::plain(60);
            let bolts = [made_bolt(&id(0xb1), LONG), made_bolt(&id(0xb2), "short")];
            let units = [(0xc1, 0xb1), (0xc2, 0xb2)];
            let units =
                units.map(|(n, bolt)| unit(&id(n), Some(&id(bolt)), &format!("unit-{n:x}"), &[]));
            support::made(&host, &id(0xa1), &bolts, &units).await;
            let drawn = |sheet: &crate::commands::Answer| -> String {
                let look = weir_terminal::Look::plain(60);
                sheet.pages.iter().map(|page| page.render(&look)).collect()
            };
            let sheet = drawn(&show(&mut host, None, false).await.unwrap());
            assert!(
                sheet.contains("Only some of it: rollway approve --only <bolt>\n"),
                "{sheet}"
            );
            let (_, under) = sheet
                .split_once(&format!("The goal of\n {LONG}\n"))
                .unwrap();
            let name = under
                .split_once("new bolt")
                .unwrap()
                .1
                .split_whitespace()
                .next()
                .unwrap();
            assert_eq!(name, LONG);

            let only = [name.to_owned()];
            let asked = ToAnswer {
                only: &only,
                ..ToAnswer::of(Answering::Approve, Some(&key))
            };
            answer(&mut host, &asked).await.unwrap();
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.plan.bolts.len(), 1);
            assert_eq!(standing.plan.bolts[0].name, LONG);
            let sheet = drawn(&show(&mut host, None, false).await.unwrap());
            assert!(!sheet.contains("--only"), "{sheet}");
        });
    }

    /// The names of the bolts that `list` of a sheet's JSON gives.
    fn names(list: &Value) -> Vec<&str> {
        let list = list.as_array().unwrap().iter();
        list.map(|bolt| bolt["name"].as_str().unwrap()).collect()
    }

    /// One bolt of four is work: the sheet and the list of proposals give what still
    /// waits, its units numbered from 1, and how many bolts are work. Once the rest is
    /// approved the sheet gives all of it.
    #[test]
    fn in_part_and_then_whole() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let proposal = support::four_bolts(&host, None).await;
            support::approved_only(&host, &proposal, None, &[&id(0xb1)]).await;
            let part = show(&mut host, None, false).await.unwrap();
            insta::assert_snapshot!("a-sheet-in-part-approved", plain(&part.pages));
            assert_eq!(names(&part.json["bolts_work"]), support::FOUR[..1]);
            assert_eq!(names(&part.json["bolts_waiting"]), support::FOUR[1..]);
            assert_eq!(
                names(&part.json["sections"][0]["bolts"]),
                support::FOUR[1..]
            );
            let listed = crate::commands::proposals::proposals(&mut host, false)
                .await
                .unwrap();
            assert!(
                listed.text().contains("adds 8, changes 0"),
                "{}",
                listed.text()
            );

            let rest = [id(0xb2), id(0xb3), id(0xb4)];
            let rest: Vec<&str> = rest.iter().map(String::as_str).collect();
            support::approved_only(&host, &proposal, None, &rest).await;
            let whole = show(&mut host, Some(&proposal), false).await.unwrap();
            let text = whole.text();
            assert!(
                text.starts_with("Approved: 11 units in 1 repository."),
                "{text}"
            );
            assert!(
                !text.contains("work already") && !text.contains("--only"),
                "{text}"
            );
            assert_eq!(names(&whole.json["sections"][0]["bolts"]), support::FOUR);
            assert_eq!(whole.json["bolts_waiting"], json!([]));
            assert_eq!(names(&whole.json["bolts_work"]), support::FOUR);
        });
    }

    /// One bolt of a member's part is work, and a bolt of two parts has one yes: the
    /// sheet says of no answer that it no longer stands, and gives each part with the
    /// units that wait.
    #[test]
    fn in_part_of_two_owners() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let proposal = support::four_bolts(&host, Some([ADA, SAM])).await;
            support::approved_only(&host, &proposal, Some(ADA), &[&id(0xb3)]).await;
            support::approved_only(&host, &proposal, Some(SAM), &[&id(0xb4)]).await;
            let sheet = show(&mut host, None, false).await.unwrap();
            insta::assert_snapshot!("a-sheet-of-parts-in-part-approved", plain(&sheet.pages));
            let full = show(&mut host, None, true).await.unwrap().text();
            let some = "answer: approved, reading its changes up to 0, for some of its bolts";
            assert!(full.contains(some) && !full.contains("no longer"), "{full}");
        });
    }

    /// The JSON of four bolts of two owners: each bolt that waits in the order of the
    /// text, with its units, what it comes after and its owners.
    #[test]
    fn in_part_json() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::four_bolts(&host, Some([ADA, SAM])).await;
            let json = show(&mut host, None, false).await.unwrap().json;
            assert_eq!(names(&json["bolts_waiting"]), support::FOUR);
            assert_eq!(json["bolts_work"], json!([]));
            assert_eq!(json["no_bolt_waiting"], 0);
            let own = |owner: Option<&str>, units: usize| json!({"owner": owner, "units": units, "approved": false});
            assert_eq!(
                json["bolts_waiting"][1],
                json!({
                    "bolt": id(0xb2), "repository": ROLLWAY, "name": support::FOUR[1],
                    "units": 2, "after": [support::FOUR[0]], "owners": [own(None, 2)],
                    "takes_only": true,
                })
            );
            assert_eq!(
                json["bolts_waiting"][3]["owners"],
                json!([own(Some(ADA), 1), own(Some(SAM), 1)])
            );
        });
    }

    /// The sheet before a yes with `--only`: it asks of the named bolts' units, draws
    /// those bolts and no other, and says how many stay and wait. Of bolts of two parts
    /// it says the units of each, and how many touches there are.
    #[test]
    fn in_part_before_a_yes() {
        let mut sheets = String::new();
        let told = |owners: Option<[&'static str; 2]>, named: &'static [&'static str]| {
            let out = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
            let to = out.clone();
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                let keys = SoftKeys::default();
                let key = kit.state().join("id_ed25519_sk");
                keys.make(&key, Made::Ed25519Sk);
                host.keys = Box::new(keys.clone());
                support::four_bolts(&host, owners).await;
                let only: Vec<String> = named.iter().map(|name| (*name).to_owned()).collect();
                let asked = ToAnswer {
                    only: &only,
                    ..ToAnswer::of(Answering::Approve, Some(&key))
                };
                answer(&mut host, &asked).await.unwrap();
                *to.lock().unwrap() = keys.told();
            });
            let told = out.lock().unwrap().clone();
            told
        };
        sheets.push_str(&format!(
            "== one of four\n{}\n",
            told(None, &support::FOUR[..1])
        ));
        let two = &[support::FOUR[0], support::FOUR[2]];
        sheets.push_str(&format!(
            "== two of two parts\n{}\n",
            told(Some([ADA, SAM]), two)
        ));
        insta::assert_snapshot!("the-sheets-before-a-yes-for-some-bolts", sheets);
    }

    /// A yes for one bolt alone that takes the only unit out of an open bolt: its sheet
    /// draws the open bolt too, and says that the yes closes it, but where a unit that
    /// waits in the proposal goes into the open bolt.
    #[test]
    fn in_part_what_a_yes_closes() {
        for is_filled in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                let keys = SoftKeys::default();
                let key = kit.state().join("id_ed25519_sk");
                keys.make(&key, Made::Ed25519Sk);
                host.keys = Box::new(keys.clone());
                let open = id(0xb9);
                let held = unit(&id(0xd1), Some(&open), "held", &[]);
                let bolts = [made_bolt(&open, "empties")];
                support::approved(&host, id(0xa2), &bolts, std::slice::from_ref(&held)).await;
                let mut moved = held;
                moved["does"] = json!("move");
                moved["bolt"] = json!(id(0xb1));
                let other = if is_filled { open } else { id(0xb2) };
                let units = [moved, unit(&id(0xc1), Some(&other), "stays", &[])];
                let mut bolts = vec![made_bolt(&id(0xb1), "takes-it")];
                if !is_filled {
                    bolts.push(made_bolt(&id(0xb2), "other"));
                }
                support::made(&host, &id(0xa1), &bolts, &units).await;
                let only = ["takes-it".to_owned()];
                let asked = ToAnswer {
                    only: &only,
                    ..ToAnswer::of(Answering::Approve, Some(&key))
                };
                answer(&mut host, &asked).await.unwrap();
                let told = flat(&keys.told());
                let closes = told.contains("Your yes closes this bolt: nothing of it is left.");
                assert_eq!(closes, !is_filled, "{told}");
                assert_eq!(told.contains("open bolt empties"), !is_filled, "{told}");
                assert!(
                    !told.contains("stays 2") && !told.contains("The goal of other"),
                    "{told}"
                );
                assert!(
                    told.contains("1 bolt of this plan stays and waits."),
                    "{told}"
                );
            });
        }
    }

    /// A drive whose ledger does not read: the sheet says so on its first
    /// line, with why, before what it asks, and its JSON says it too. Where
    /// the ledger reads, neither does.
    #[test]
    fn a_sheet_of_a_drive_whose_ledger_does_not_read() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let read = show(&mut host, None, false).await.unwrap();
            assert_eq!(read.json["unread_ledger"], Value::Null);

            let unread = crate::ledger::Unread("its head was refused".to_owned());
            host.store = host.store.clone().by_ledger(std::sync::Arc::new(unread));
            let sheet = show(&mut host, None, false).await.unwrap();
            let line = "No answer counts on this drive now, as its ledger does not read: its head was refused.";
            assert_eq!(
                sheet.text(),
                format!("waits for you {line} {}", read.text())
            );
            assert_eq!(sheet.json["unread_ledger"].as_str().unwrap(), line);
        });
    }

    /// A drive whose ledger is as last read: the sheet says from when on its
    /// first line, and its JSON gives that time.
    #[test]
    fn a_sheet_of_a_drive_whose_ledger_is_as_last_read() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let read = show(&mut host, None, false).await.unwrap();
            assert_eq!(read.json["ledger_as_last_read"], Value::Null);

            let since = support::ledger_as_last_read(&mut host);
            let sheet = show(&mut host, None, false).await.unwrap();
            let text = sheet.text();
            let first = text.strip_suffix(&read.text()).unwrap();
            assert!(
                first.starts_with("waits for you ") && first.contains(since),
                "{first}"
            );
            assert_eq!(sheet.json["ledger_as_last_read"]["since"], since);
        });
    }

    /// A new bolt whose goal opens with a title: the sheet gives the title on a
    /// line of its own and the goal's words on the next, two lines of them, with
    /// the command that prints every word, which the full sheet does. The JSON
    /// gives the goal whole.
    #[test]
    fn a_sheet_of_a_goal_with_a_title() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let words = "Each mail says hello to its reader by name. ".repeat(6);
            let goal = format!("Friends are greeted\n\n{}", words.trim_end());
            let mut bolt = made_bolt(&id(0xb1), "greet-friends");
            bolt["goal"] = json!(goal);
            let units = [unit(&id(0xc1), Some(&id(0xb1)), "say-hello", &[])];
            support::made(&host, &id(0xa1), &[bolt], &units).await;
            let short = show(&mut host, None, false).await.unwrap();
            let full = show(&mut host, None, true).await.unwrap();
            let text = plain(&short.pages);
            let lines: Vec<&str> = text.lines().map(str::trim).collect();
            let at = lines.iter().position(|line| *line == "Friends are greeted");
            let at = at.unwrap_or_else(|| panic!("{text}"));
            assert!(lines[at + 1].starts_with("Each mail says hello"), "{text}");
            assert!(lines[at + 2].ends_with("..."), "{text}");
            assert!(text.contains("rollway show --full"), "{text}");
            assert!(flat(&plain(&full.pages)).contains(words.trim_end()));
            assert_eq!(short.json["sections"][0]["bolts"][0]["goal"], json!(goal));
        });
    }

    /// A unit whose words are longer than two lines: the sheet gives two,
    /// the second ending with `...`, and at its end the command that prints
    /// every word, which the full sheet does. Each line breaks between words
    /// at the 96 columns of the look, or at the 60 of a narrow terminal.
    #[test]
    fn a_sheet_of_words_longer_than_a_line() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (first, second, third) = (id(0xc1), id(0xc2), id(0xc3));
            let long = "the-first-of-two-units-whose-name-is-long-on-purpose";
            let other = "the-second-of-two-units-whose-name-is-long-on-purpose";
            let mut waiting = no_bolt(&third, "waits-for-both");
            waiting["waits"] = json!([
                {"type": "merged", "unit": second},
                {"type": "merged", "unit": first},
            ]);
            let words = "Every word of these stands in the sheet, one line under the other. ";
            waiting["words"] = json!(words.repeat(4).trim_end());
            let units = [no_bolt(&first, long), no_bolt(&second, other), waiting];
            support::made(&host, &id(0xa1), &[], &units).await;
            let mut sheets = String::new();
            for (width, full) in [(96, false), (96, true), (60, false)] {
                host.look = weir_terminal::Look::plain(width);
                let sheet = show(&mut host, None, full).await.unwrap();
                let pages = sheet.pages.iter();
                let text: String = pages.map(|page| page.render(&host.look)).collect();
                assert!(text.lines().all(|line| line.len() <= width), "{text}");
                sheets.push_str(&format!("== {width} columns, full: {full}\n{text}\n"));
            }
            insta::assert_snapshot!("a-sheet-of-long-words", sheets);
        });
    }

    /// A proposal that changes, moves and drops a queued unit of an open bolt
    /// whose policy is `auto`, for two reasons: the sheet says each of these
    /// beside the unit, the points that one has now and had among them, why the
    /// plan is asked for, which bolt is new and which is open, and that each
    /// goes to main by itself. A unit's title is the
    /// first line of its words where an empty line follows it, there and
    /// where another unit comes after it; the unit whose first line is too
    /// long, or has no empty line under it, has its name.
    #[test]
    fn a_sheet_of_what_the_plan_holds() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (open, new) = (id(0xb1), id(0xb2));
            let ids: Vec<String> = (0xc1..0xc6).map(id).collect();
            let units = [
                unit(&ids[0], Some(&open), "to-change", &[]),
                unit(&ids[1], Some(&open), "to-move", &[]),
                unit(&ids[2], Some(&open), "to-drop", &[]),
            ];
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&open, "the-open-bolt")],
                &units,
            )
            .await;
            support::write(
                &host,
                "v1.BoltPolicySet",
                json!({"bolt": open, "policy": "auto", "by": PLACE, "at": AT}),
            )
            .await;
            let [mut change, mut moved, mut dropped] = units;
            change["does"] = json!("change");
            change["points"] = json!(5);
            change["words"] = json!("A greeting says your name\n\nIt reads the name.\nIt says it.");
            moved["does"] = json!("move");
            moved["bolt"] = json!(new);
            dropped["does"] = json!("drop");
            let mut long = unit(&ids[3], Some(&new), "a-long-first-line", &[]);
            long["words"] = json!(format!("{}\n\nThe rest.", "x".repeat(73)));
            let mut joined = unit(&ids[4], Some(&open), "no-empty-line", &[&ids[0]]);
            joined["words"] = json!("A first line\nand a second.");
            let mut proposal = support::proposal_made(
                &id(0xa2),
                &[made_bolt(&new, "the-new-bolt")],
                &[change, moved, dropped, long, joined],
            );
            proposal["reasons"] = json!([
                {"why": "not-holding", "link": support::CLAIM},
                {"why": "asked", "link": null},
            ]);
            support::write(&host, "v1.ProposalMade", proposal).await;
            let sheet = show(&mut host, None, false).await.unwrap();
            insta::assert_snapshot!("the-sheet-of-what-the-plan-holds", plain(&sheet.pages));
        });
    }

    /// A proposal that changes the words of three units with no bolt: one
    /// past its first two sentences, one in its second sentence, and one in
    /// its title alone. The sheet gives two lines of the words as they are now
    /// and says that they are new, and the full sheet gives the whole of both.
    /// The proposal that made the units compares nothing.
    #[test]
    fn a_sheet_of_changed_words() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let unit = |n: u8, name: &str, words: &str| {
                let mut unit = no_bolt(&id(n), name);
                unit["words"] = json!(words);
                unit["claims"] = json!([]);
                unit
            };
            let held = [
                unit(0xc1, "late", "One. Two. Three."),
                unit(0xc2, "second", "A title\n\nOne\nand more. Two.\n\nThree."),
                unit(0xc3, "titled", "The old title\n\nOne."),
            ];
            support::approved(&host, id(0xa1), &[], &held).await;
            let mut now = [
                unit(0xc1, "late", "One. Two. Four."),
                unit(
                    0xc2,
                    "second",
                    "A title\n\nOne\nand less! 2.5 is two.\n\nThree.",
                ),
                unit(0xc3, "titled", "The new title\n\nOne."),
            ];
            for unit in &mut now {
                unit["does"] = json!("change");
            }
            support::made(&host, &id(0xa2), &[], &now).await;
            let mut sheets = String::new();
            for full in [false, true] {
                let sheet = show(&mut host, None, full).await.unwrap();
                let was = &sheet.json["sections"][0]["no_bolt"][0]["was"];
                assert_eq!(was, &json!({"name": "late", "words": "One. Two. Three."}));
                sheets.push_str(&format!("== full: {full}\n{}\n", plain(&sheet.pages)));
            }
            insta::assert_snapshot!("a-sheet-of-changed-words", sheets);
            let first = show(&mut host, Some(&id(0xa1)), false).await.unwrap();
            let text = first.text();
            assert!(
                !text.contains("was:") && !text.contains("are new"),
                "{text}"
            );
        });
    }

    /// A proposal that changes, adds and drops units of an open bolt: the
    /// sheet's JSON gives what the rules' one reading says of it, the same
    /// before its yes and after it, and why the unit is dropped, as Boom says
    /// which rule another replaces; and the sheet gives the words as they were
    /// after the yes too.
    #[test]
    fn a_sheet_says_what_a_plan_changes_before_its_yes_and_after() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let bolt = id(0xb1);
            let [old, new] = ["the-old-rule@111111111111", "the-new-rule@222222222222"];
            let mut changed = unit(&id(0xc1), Some(&bolt), "changed", &[]);
            changed["claims"] = json!([]);
            let mut dropped = unit(&id(0xc2), Some(&bolt), "dropped", &[]);
            dropped["claims"] = json!([old]);
            let stays = unit(&id(0xc3), Some(&bolt), "stays", &[]);
            let held = [changed.clone(), dropped.clone(), stays];
            support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &held).await;
            changed["does"] = json!("change");
            changed["words"] = json!("Other words.");
            changed["points"] = json!(5);
            dropped["does"] = json!("drop");
            let mut added = unit(&id(0xc4), Some(&bolt), "added", &[]);
            added["claims"] = json!([new]);
            let units = [changed, dropped, added];

            let boom = Scripted::default();
            let said = json!({
                "statement": "The new rule.",
                "supersedes": [{"claim": "the-old-rule", "version": "111111111111"}],
            });
            for (claim, said) in [(new, said), (old, json!({"statement": "The old rule."}))] {
                let said = kit::Answer::code(0).stdout(said.to_string());
                boom.script("boom", &["show", claim, "--json"], said);
            }
            host.run = Box::new(boom);
            support::made(&host, &id(0xa2), &[], &units).await;
            let before = show(&mut host, Some(&id(0xa2)), false).await.unwrap();
            let guide = &before.json["bolt_changes"][0];
            assert_eq!(guide["is"], "changed");
            assert_eq!(guide["more_points"], 5);
            assert_eq!(guide["stays"][0]["name"], "stays");
            let why = json!({"claim": old, "by": new});
            assert_eq!(before.json["unit_changes"][1]["why"], why);
            let new = "Its words are new too.";
            assert!(before.text().contains(new), "{}", before.text());

            let yes = support::yes_of(&host, &id(0xa2), &support::a_key()).await;
            support::write(&host, "v1.ProposalAnswered", yes).await;
            let after = show(&mut host, Some(&id(0xa2)), false).await.unwrap();
            assert_eq!(after.json["state"], "approved");
            for changes in ["bolt_changes", "unit_changes"] {
                assert_eq!(after.json[changes], before.json[changes]);
            }
            assert!(after.text().contains(new), "{}", after.text());
            let whole = show(&mut host, Some(&id(0xa2)), true).await.unwrap();
            assert!(whole.text().contains("was: "), "{}", whole.text());
        });
    }

    /// A unit that lacks two things, with words of more than two lines, and a
    /// change of what another lacks alone: each missing thing stands whole
    /// above its unit's title, however long, and no line of it counts among the
    /// two. So does the intent that the units serve, whole.
    /// The full sheet gives what was missing before too.
    #[test]
    fn a_sheet_that_cuts_no_missing_thing() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let unit = |n: u8, name: &str, words: &str| {
                let mut unit = no_bolt(&id(n), name);
                unit["words"] = json!(words);
                unit["claims"] = json!([]);
                unit
            };
            let held = unit(0xc1, "held", "Missing: Which tax.\nThe price.");
            support::approved(&host, id(0xa1), &[], &[held]).await;
            let mut changed = unit(0xc1, "held", "The price.");
            changed["does"] = json!("change");
            let long = "Which of the many taxes a price shows. ".repeat(6);
            let words = format!("Missing: {long}\nMissing: Who pays.\nOne.\nTwo.\nThree.");
            let added = unit(0xc2, "added", &words);
            support::made(&host, &id(0xa2), &[], &[changed, added]).await;

            let short = show(&mut host, None, false).await.unwrap();
            assert!(short.text().contains(long.trim()), "{}", short.text());
            for says in [
                "waits for you  missing: Which of the many",
                "waits for you  missing: Who pays.\n2  added   chore, 1 point\n   One.\n   Two...\n",
                "1  held   changed\n   The price.\n   changed: less is missing\n",
                "Every word that the agents get: rollway show --full\n",
            ] {
                assert!(
                    short.text().contains(&flat(says)),
                    "{says}: {}",
                    short.text()
                );
            }
            for says in ["Three.", "was:", "further on"] {
                assert!(
                    !short.text().contains(&flat(says)),
                    "{says}: {}",
                    short.text()
                );
            }
            let full = show(&mut host, None, true).await.unwrap().text();
            for says in [
                "was: Missing: Which tax. held The price.",
                "now: held The price.",
                "Three.",
            ] {
                assert!(full.contains(says), "{says}: {full}");
            }
        });
    }

    /// An intent of many lines, which each unit serves, stands whole under the
    /// question.
    #[test]
    fn a_sheet_that_cuts_no_intent() {
        const WHOLE: &str = "Each reader knows whom a page greets. ";
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let boom = Scripted::default();
            let words = WHOLE.repeat(12);
            let said = json!({
                "statement": "Rollway keeps the plan.",
                "intents": [{
                    "intent": "each-page-greets", "version": "3c1d9e0a7b52",
                    "subject": words.trim(),
                }],
            });
            boom.script(
                "boom",
                &["show", support::CLAIM, "--json"],
                kit::Answer::code(0).stdout(said.to_string()),
            );
            host.run = Box::new(boom);
            let units = [unit(&id(0xc1), None, "first", &[])];
            support::made(&host, &id(0xa1), &[], &units).await;
            let text = show(&mut host, None, false).await.unwrap().text();
            assert!(text.contains(&format!("for: {}", words.trim())), "{text}");
        });
    }

    /// A unit added to an open bolt whose policy is `manual`: the bolt waits
    /// for the person, and does not go to main by itself.
    #[test]
    fn a_sheet_of_a_manual_bolt() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let bolt = id(0xb1);
            let first = [unit(&id(0xc1), Some(&bolt), "first", &[])];
            support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &first).await;
            let policy = json!({"bolt": bolt, "policy": "manual", "by": PLACE, "at": AT});
            support::write(&host, "v1.BoltPolicySet", policy).await;
            let second = [unit(&id(0xc2), Some(&bolt), "second", &[])];
            support::made(&host, &id(0xa2), &[], &second).await;
            for full in [false, true] {
                let text = show(&mut host, None, full).await.unwrap().text();
                assert!(text.contains(" The bolt needs approval. "), "{text}");
                assert!(!text.contains("goes to main by itself"), "{text}");
            }
        });
    }

    /// Words that hold an escape, a carriage return or a mark that turns
    /// the text around stand in the sheet without it, so that nothing hides
    /// from the person who signs.
    #[test]
    fn a_sheet_of_words_that_would_hide_some() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let mut tidy = no_bolt(&id(0xc1), "tidy");
            tidy["words"] =
                json!("Drop the store.\u{1b}[2K\rTidy up.\u{9b}1A\u{202e}\n\tThen test.");
            support::made(&host, &id(0xa1), &[], &[tidy]).await;
            for full in [false, true] {
                let sheet = show(&mut host, None, full).await.unwrap();
                let words = "      Drop the store.[2KTidy up.1A\n      \tThen test.\n";
                assert!(sheet.text().contains(&flat(words)), "{:?}", sheet.text());
            }
            // So does each text that a command prints, an error's too.
            let words = "Drop.\u{1b}[2K\rTidy.\n".to_owned();
            let answer = crate::commands::Answer::new(pages::plain(&words), json!({}));
            assert_eq!(printed(&Ok(answer), false).stdout(), " Drop. Tidy.\n");
            let error = printed(&Err(Refused::Words(words)), false).stderr;
            assert!(error.contains("Drop. Tidy.\n"), "{error:?}");
        });
    }

    /// A waiting proposal whose changes, committed with no judge, make the
    /// bolt B, with no owner recorded, and move a queued unit of the open
    /// bolt A to it: the unit stands under B, marked moved, naming A as the
    /// bolt that it came from.
    #[test]
    fn a_unit_moved_by_a_change() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (a, b, moved) = (id(0xb1), id(0xb2), id(0xc1));
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&a, "bolt-a")],
                &[unit(&moved, Some(&a), "the-moved-unit", &[])],
            )
            .await;
            let waiting = id(0xa2);
            let mut empty = support::proposal_made(&waiting, &[], &[]);
            empty["repositories"] = json!([ROLLWAY]);
            support::write(&host, "v1.ProposalMade", empty).await;
            let change = |number: u64, change: Value| {
                json!({
                    "proposal": waiting,
                    "number": number,
                    "change": change,
                    "place": PLACE,
                    "signature": null,
                    "at": AT,
                })
            };
            let new_bolt = json!({
                "act": "new-bolt",
                "bolt": b,
                "repository": ROLLWAY,
                "name": "bolt-b",
                "goal": "The goal of bolt-b.",
            });
            support::commit(&kit, "v1.ProposalChanged", change(1, new_bolt)).await;
            let move_it = json!({"act": "move", "unit": moved, "bolt": b});
            support::commit(&kit, "v1.ProposalChanged", change(2, move_it)).await;

            let sheet = show(&mut host, Some(&waiting), true).await.unwrap();
            let rollway = format!(
                "rollway\n\
                 The goal of bolt-b\n\
                 new bolt bolt-b, {b}\n\
                 1  the moved unit   moved here from The goal of bolt-a\n\
                 \x20  Changed in this plan later.\n\
                 \x20  unit: the-moved-unit, {moved}, change, 3 points\n\
                 \x20  The words of the-moved-unit.\n\
                 \x20  rule: {}\n\
                 The bolt goes to main by itself when its unit has passed its checks.\n",
                support::CLAIM
            );
            assert!(sheet.text().contains(&flat(&rollway)), "{}", sheet.text());
            assert!(
                sheet.text().contains(&flat("changes:\n  1   {")),
                "{}",
                sheet.text()
            );
            let unit = &sheet.json["sections"][0]["bolts"][0]["units"][0];
            assert_eq!(unit["does"], "move");
            assert_eq!(unit["moved_from"], json!({"bolt": a, "name": "bolt-a"}));
            assert_eq!(sheet.json["sections"][0]["bolts"][0]["owner"], Value::Null);
        });
    }

    /// A proposal that makes a bolt, owned by a member as the drive's
    /// member for its repository, and that adds a unit to an open bolt
    /// whose owner Rollway did not record: the sheet gives the new bolt
    /// with the member as its owner, from the drive's member for its
    /// repository, and the open bolt with no owner recorded.
    #[test]
    fn a_new_bolt_and_an_open_bolt() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (open, made_id) = (id(0xb1), id(0xb2));
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&open, "the-open-bolt")],
                &[unit(&id(0xc1), Some(&open), "first", &[])],
            )
            .await;
            let waiting = id(0xa2);
            support::made(
                &host,
                &waiting,
                &[made_bolt(&made_id, "the-new-bolt")],
                &[
                    unit(&id(0xc2), Some(&made_id), "second", &[]),
                    unit(&id(0xc3), Some(&open), "third", &[]),
                ],
            )
            .await;
            let owned = json!({
                "bolt": made_id,
                "repository": ROLLWAY,
                "branch": "bolt/the-new-bolt",
                "owner": ADA,
                "from": "drive",
                "intent": null,
                "at": AT,
            });
            support::write(&host, "v1.BoltOwnerSet", owned).await;

            let sheet = show(&mut host, Some(&waiting), true).await.unwrap();
            let rollway = format!(
                "rollway\n\
                 The goal of the-new-bolt\n\
                 new bolt the-new-bolt, {made_id}\n\
                 owner: {ADA}, the drive's member for {ROLLWAY}\n\
                 1  second   change, 3 points\n\
                 \x20  unit: second, {}\n\
                 \x20  The words of second.\n\
                 \x20  rule: {claim}\n\
                 The bolt goes to main by itself when its unit has passed its checks.\n\
                 The goal of the-open-bolt\n\
                 open bolt the-open-bolt, {open}\n\
                 2  third   change, 3 points\n\
                 \x20  unit: third, {}\n\
                 \x20  The words of third.\n\
                 \x20  rule: {claim}\n\
                 The bolt goes to main by itself when each of its units has passed its checks.\n",
                id(0xc2),
                id(0xc3),
                claim = support::CLAIM
            );
            assert!(sheet.text().contains(&flat(&rollway)), "{}", sheet.text());
            let bolts = &sheet.json["sections"][0]["bolts"];
            assert_eq!(bolts[0]["bolt"], json!(made_id));
            assert_eq!(
                bolts[0]["owner"],
                json!({"member": ADA, "from": "drive", "intent": null})
            );
            assert_eq!(bolts[1]["bolt"], json!(open));
            assert_eq!(bolts[1]["new"], false);
            assert_eq!(bolts[1]["owner"], Value::Null);
        });
    }

    /// Two repositories whose names differ by their owner alone: each stands by
    /// its owner and its name.
    #[test]
    fn a_sheet_of_two_repositories_with_one_name() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let of = |n: u8, name: &str, repository: &str| {
                let mut unit = no_bolt(&id(n), name);
                unit["repository"] = json!(repository);
                unit
            };
            let units = [
                of(0xc1, "first", "example/kit"),
                of(0xc2, "second", "sample/kit"),
                of(0xc3, "third", "sample/crate"),
            ];
            support::made(&host, &id(0xa1), &[], &units).await;
            let text = show(&mut host, None, false).await.unwrap().text();
            for says in [
                " example/kit 1 first",
                " crate 2 third",
                " sample/kit 3 second",
            ] {
                assert!(text.contains(says), "{says}: {text}");
            }
            assert!(!text.contains("sample/crate"), "{text}");
        });
    }

    /// What a unit comes after: another of the sheet by its number, and one
    /// that the plan alone holds by its title.
    #[test]
    fn a_unit_names_what_it_waits_for_by_number() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let gate = id(0xd1);
            let mut held = no_bolt(&gate, "gate");
            held["words"] = json!("Mend the gate\n\nIt hangs.");
            support::approved(&host, id(0xa1), &[], &[held]).await;
            let (first, second) = (id(0xc1), id(0xc2));
            let waits_for = |n: u8, name: &str, waits: &[&String]| {
                let mut unit = no_bolt(&id(n), name);
                let merged = waits.iter().map(|id| json!({"type": "merged", "unit": id}));
                unit["waits"] = merged.collect();
                unit
            };
            let units = [
                no_bolt(&first, "first"),
                waits_for(0xc2, "second", &[&gate, &first]),
                waits_for(0xc3, "third", &[&gate, &second, &first]),
                waits_for(0xc4, "fourth", &[&gate]),
            ];
            support::made(&host, &id(0xa2), &[], &units).await;
            for full in [false, true] {
                let text = show(&mut host, None, full).await.unwrap().text();
                for says in [
                    "The words of second. after 1 and Mend the gate ",
                    "The words of third. after 1, 2 and Mend the gate ",
                    "The words of fourth. after Mend the gate ",
                ] {
                    assert!(text.contains(says), "{says}: {text}");
                }
            }
        });
    }

    /// What the line of a bolt or of a unit with no bolt says of main: by how
    /// many units a new bolt has, of an open one with no number, of a manual
    /// one that it waits, and none of a held one.
    #[test]
    fn what_goes_to_main_by_itself() {
        const EACH: &str =
            "The bolt goes to main by itself when each of its units has passed its checks.";
        for (count, open, says) in [
            (
                1,
                "",
                "The bolt goes to main by itself when its unit has passed its checks.",
            ),
            (
                2,
                "",
                "The bolt goes to main by itself when both have passed their checks.",
            ),
            (
                6,
                "",
                "The bolt goes to main by itself when all six have passed their checks.",
            ),
            (
                11,
                "",
                "The bolt goes to main by itself when all 11 have passed their checks.",
            ),
            (2, "open", EACH),
            (2, "manual", "The bolt needs approval."),
            (
                1,
                "none",
                "Goes to main by itself when it has passed its checks.",
            ),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                let bolt = id(0xb1);
                if matches!(open, "open" | "manual") {
                    let first = [unit(&id(0xd1), Some(&bolt), "first", &[])];
                    support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &first)
                        .await;
                }
                if open == "manual" {
                    let policy = json!({"bolt": bolt, "policy": "manual", "by": PLACE, "at": AT});
                    support::write(&host, "v1.BoltPolicySet", policy).await;
                }
                let of = (open != "none").then_some(bolt.as_str());
                let units: Vec<Value> = (0..count)
                    .map(|n| unit(&id(0xc1 + n), of, &format!("unit-{n}"), &[]))
                    .collect();
                let made: Vec<Value> = (open.is_empty())
                    .then(|| made_bolt(&bolt, "the-bolt"))
                    .into_iter()
                    .collect();
                support::made(&host, &id(0xa2), &made, &units).await;
                let text = show(&mut host, None, false).await.unwrap().text();
                assert!(text.contains(says), "{says}: {text}");
                let is_said = text.contains("oes to main") || text.contains("needs approval");
                assert_eq!(is_said, !says.is_empty(), "{open}: {text}");
            });
        }
    }

    /// The end of a sheet: the yes and the other answers where it is only
    /// shown, the touch of the key where it is answered, nothing of an answered
    /// one, and a start of the id in each command where two wait.
    #[test]
    fn the_end_of_a_sheet() {
        const TOUCH: &str = "Ctrl-C leaves, and nothing changes. \
                             Every word that the agents get: rollway show --full";
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt) = (id(0xa1), id(0xb1));
            let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
            support::made(&host, &made, &[made_bolt(&bolt, "the-bolt")], &units).await;
            let look = |standing: &Standing, answering| {
                let look = Look::of(&host, standing, &made, false, answering);
                let columns = ProposalColumns::default();
                let said = Statements::default();
                sheet::drawn(standing, &made, &columns, &said, &[], &[], "", &look)
                    .unwrap()
                    .text()
            };
            let (standing, _) = host.store.read().await.unwrap();
            for (answering, end) in [
                (
                    None,
                    "waits for you Approve it with your key: rollway approve \
                     Every word that the agents get: rollway show --full \
                     Not like this: rollway send-back, or rollway drop"
                        .to_owned(),
                ),
                (
                    Some(Given::Approved),
                    format!(
                        "waits for you Touch your key to approve. {TOUCH} \
                         Not like this: rollway send-back, or rollway drop"
                    ),
                ),
                (
                    Some(Given::SentBack),
                    format!(
                        "waits for you Touch your key to send it back. {TOUCH} \
                         Not like this: rollway approve, or rollway drop"
                    ),
                ),
                (
                    Some(Given::Dropped),
                    format!(
                        "waits for you Touch your key to drop it. {TOUCH} \
                         Not like this: rollway approve, or rollway send-back"
                    ),
                ),
            ] {
                let text = look(&standing, answering.map(|given| (given, None)));
                assert!(text.ends_with(&end), "{end}: {text}");
                assert!(!text.contains(&made), "{text}");
            }

            // Another that waits makes each command name its own.
            let other = id(0xd2);
            let mut second = support::proposal_made(&other, &[], &[no_bolt(&id(0xc9), "tidy")]);
            second["repositories"] = json!([FLUME]);
            second["units"][0]["repository"] = json!(FLUME);
            support::write(&host, "v1.ProposalMade", second).await;
            let text = show(&mut host, Some(&other), false).await.unwrap().text();
            let start = &other[..31];
            let end = format!(
                "waits for you Approve it with your key: rollway approve {start} \
                 Not like this: rollway send-back {start}, or rollway drop {start}"
            );
            assert!(text.ends_with(&end), "{text}");
        });
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let units = [unit(&id(0xc1), None, "first", &[])];
            support::approved(&host, id(0xa1), &[], &units).await;
            let text = show(&mut host, Some(&id(0xa1)), false)
                .await
                .unwrap()
                .text();
            assert!(
                text.starts_with("Approved: 1 unit in 1 repository."),
                "{text}"
            );
            for no in ["waits for you", "Not like this", "Touch your key"] {
                assert!(!text.contains(no), "{no}: {text}");
            }
        });
    }

    /// The sheet of the made-up plan, in color and in plain text, in a narrow
    /// terminal and in one wider than a page grows. It names no id, no version
    /// and no owner of a repository.
    #[test]
    fn the_sheet_at_a_glance() {
        use weir_terminal::Look;
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            made_up::proposed(&host).await;
            for width in [80, 120] {
                host.look = Look::color(width);
                let pages = show(&mut host, None, false).await.unwrap().pages;
                let color = tagged(&pages, width);
                host.look = Look::plain(width);
                let pages = show(&mut host, None, false).await.unwrap().pages;
                let plain: String = pages.iter().map(|page| page.render(&host.look)).collect();
                for (look, sheet) in [("in-color", color), ("plain", plain)] {
                    for no in ["00000000", "@", made_up::VERSION, "example/"] {
                        assert!(!sheet.contains(no), "{no}: {sheet}");
                    }
                    let name = format!("the-sheet-at-a-glance-{look}-at-{width}");
                    insta::assert_snapshot!(name, sheet);
                }
            }
        });
    }

    /// A proposal whose one part a member approved with a security key: the
    /// sheet gives the part approved, the changes that the answer read, that
    /// it stands, its notes, the key's fingerprint, and that the signature
    /// verifies.
    #[test]
    fn an_answer_that_verifies() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let path = kit.state().join("id_ed25519_sk");
            let key = keys.make(&path, Made::Ed25519Sk);
            host.keys = Box::new(keys);
            let (made, bolt) = (id(0xa1), id(0xb1));
            support::made(
                &host,
                &made,
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&id(0xc1), Some(&bolt), "first", &[])],
            )
            .await;
            answer(
                &mut host,
                &ToAnswer {
                    proposal: Some(&made),
                    notes: Some("Yes."),
                    ..ToAnswer::of(Answering::Approve, Some(&path))
                },
            )
            .await
            .unwrap();
            let sheet = show(&mut host, Some(&made), true).await.unwrap();
            let fingerprint = sign::fingerprint(&key);
            assert!(
                sheet
                    .text()
                    .starts_with(&flat("Approved: 1 unit in 1 repository.\n")),
                "{}",
                sheet.text()
            );
            assert!(
                sheet.text().contains(&flat(&format!(
                    "  the part of no owner   approved\n\
                     \x20   bolts: the-bolt\n\
                     \x20   units: first\n\
                     \x20   answer: approved, reading its changes up to 0, stands\n\
                     \x20   notes: Yes.\n\
                     \x20   signed by {fingerprint}: the signature verifies\n"
                ))),
                "{}",
                sheet.text()
            );
            assert_eq!(sheet.json["answer"], Value::Null);
            assert_eq!(
                sheet.json["parts"][0]["answer"],
                json!({
                    "answer": "approved",
                    "changes": 0,
                    "stands": true,
                    "notes": "Yes.",
                    "key": fingerprint,
                })
            );
        });
    }

    /// A proposal whose log holds an answer with a signature over other
    /// bytes, as another program could write it: the proposal waits, and the
    /// sheet gives the act among those passed over, with its key and why.
    #[test]
    fn an_answer_that_does_not_count() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt) = (id(0xa1), id(0xb1));
            support::made(
                &host,
                &made,
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&id(0xc1), Some(&bolt), "first", &[])],
            )
            .await;
            let member = SoftKey::new(Made::Ed25519Sk, 1);
            let signature = member.sign("rollway", b"other bytes");
            let dropped = json!({
                "proposal": made,
                "owner": null,
                "answer": "dropped",
                "changes": 0,
                "units": [],
                "notes": "",
                "signature": signature,
                "at": AT,
            });
            support::commit(&kit, "v1.ProposalPartAnswered", dropped).await;
            let sheet = show(&mut host, Some(&made), true).await.unwrap();
            let fingerprint = sign::fingerprint(&member.public_key());
            assert_eq!(sheet.json["state"], "waiting");
            assert_eq!(sheet.json["parts"][0]["answer"], Value::Null);
            let over = sheet.json["passed_over"].as_array().unwrap();
            assert_eq!(over.len(), 1, "{over:?}");
            assert_eq!(over[0]["event"], "v1.ProposalPartAnswered");
            assert_eq!(over[0]["key"], json!(fingerprint));
            assert_eq!(over[0]["rule"], "act-not-counted");
            let words = over[0]["words"].as_str().unwrap();
            assert!(sheet.text().contains(&flat(words)), "{}", sheet.text());
        });
    }

    /// The arguments of the change numbered `number` to the proposal
    /// `proposal`, which gives the unit `unit` `points`, by `place` or
    /// signed by `signature`.
    fn points_change(
        proposal: &str,
        number: u64,
        unit: &str,
        points: u32,
        place: Option<&str>,
        signature: Option<&str>,
    ) -> Value {
        json!({
            "proposal": proposal,
            "number": number,
            "change": {"act": "points", "unit": unit, "points": points},
            "place": place,
            "signature": signature,
            "at": AT,
        })
    }

    /// A waiting proposal changed by a change numbered 1 here, and by
    /// another numbered 1 on another host's copy, as a sync leaves them:
    /// the sheet gives the first among its changes, and the second, after
    /// them, among its acts passed over under `change-out-of-order`, with
    /// the client id of the copy that took it.
    #[test]
    fn two_changes_numbered_1() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt, first) = (id(0xa1), id(0xb1), id(0xc1));
            support::made(
                &host,
                &made,
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&first, Some(&bolt), "first", &[])],
            )
            .await;
            let here = points_change(&made, 1, &first, 5, Some(PLACE), None);
            support::write(&host, "v1.ProposalChanged", here).await;
            let there = points_change(&made, 1, &first, 8, Some(PLACE), None);
            support::commit_on(&kit, OTHER, "v1.ProposalChanged", there).await;

            let sheet = show(&mut host, Some(&made), true).await.unwrap();
            let over = sheet.json["passed_over"].as_array().unwrap();
            assert_eq!(over.len(), 1, "{over:?}");
            let words = over[0]["words"].as_str().unwrap();
            assert!(words.contains(&made), "{words}");
            assert!(
                sheet.text().ends_with(&flat(&format!(
                    "changes:\n  1   {{\"act\":\"points\",\"unit\":\"{first}\",\"points\":5}}\n\
                     \n\
                     passed over\n\
                     \x20 3   v1.ProposalChanged   proposal {made}   by place {PLACE}   on host {OTHER}\n\
                     \x20     change-out-of-order: {words}\n\
                     \n\
                     waits for you  Approve it with your key: rollway approve\n\
                     \x20 Not like this: rollway send-back, or rollway drop\n\
                     \n\
                     {made}\n"
                ))),
                "{}",
                sheet.text()
            );
            assert_eq!(sheet.json["changes"].as_array().unwrap().len(), 1);
            assert_eq!(over[0]["number"], 3);
            assert_eq!(over[0]["rule"], "change-out-of-order");
            assert_eq!(over[0]["client"], OTHER);
            assert_eq!(over[0]["this_host"], false);
        });
    }

    /// `rollway --json show` of a waiting proposal whose second change
    /// numbered 1, signed here by a member's key of the signer in software,
    /// the store passed over: its `passed_over` gives that change with the
    /// SHA-256 fingerprint of the key that its signature carries, no place
    /// and no member, marked as an act of this host.
    #[test]
    fn a_signed_act_passed_over_names_its_key() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt, first) = (id(0xa1), id(0xb1), id(0xc1));
            support::made(
                &host,
                &made,
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&first, Some(&bolt), "first", &[])],
            )
            .await;
            let by_place = points_change(&made, 1, &first, 5, Some(PLACE), None);
            support::write(&host, "v1.ProposalChanged", by_place).await;
            let member = SoftKey::new(Made::Ed25519Sk, 1);
            let signature = member.sign(sign::NAMESPACE, b"a change");
            let signed = points_change(&made, 1, &first, 8, None, Some(&signature));
            support::commit(&kit, "v1.ProposalChanged", signed).await;

            let printed = printed(&show(&mut host, Some(&made), true).await, true);
            assert_eq!(printed.exit, 0);
            let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
            let over = value["passed_over"].as_array().unwrap();
            assert_eq!(over.len(), 1, "{over:?}");
            let fingerprint = sign::fingerprint(&member.public_key());
            assert_eq!(over[0]["event"], "v1.ProposalChanged");
            assert_eq!(over[0]["proposal"], json!(made));
            assert_eq!(over[0]["key"], json!(fingerprint));
            assert_eq!(over[0]["place"], Value::Null);
            assert_eq!(over[0]["member"], Value::Null);
            assert_eq!(over[0]["this_host"], true);
            assert_eq!(over[0]["rule"], "act-not-counted");
            let text = show(&mut host, Some(&made), true).await.unwrap().text();
            assert!(
                text.contains(&flat(&format!(
                    "  3   v1.ProposalChanged   proposal {made}   by key {fingerprint}   on this host\n"
                ))),
                "{text}"
            );
        });
    }

    /// Two proposals made for `boomdrivedev/rollway`, the second by another
    /// place on another host's copy, as a sync leaves them, and the second
    /// shown by a prefix of its id: it exits 0, and gives the second marked
    /// passed over, with its making under `repository-waits`, its place and
    /// the client id of the copy that took it.
    #[test]
    fn the_proposal_of_two_that_the_store_never_took() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (first, second) = (id(0xa1), id(0xd2));
            support::made(&host, &first, &[made_bolt(&id(0xb1), "one")], &[]).await;
            let place = "5e884898da28047151d0e56f8dc62927";
            let mut made = support::proposal_made(&second, &[made_bolt(&id(0xb2), "two")], &[]);
            made["place"] = json!(place);
            support::commit_on(&kit, OTHER, "v1.ProposalMade", made).await;

            let outcome = show(&mut host, Some(&second[..31]), true).await;
            let words = format!(
                "proposal {second} covers {ROLLWAY}, which proposal {first} covers and which waits"
            );
            let text = printed(&outcome, false);
            assert_eq!(text.exit, 0);
            assert_eq!(text.stderr, "");
            assert_eq!(
                text.stdout(),
                format!(
                    " proposal {second}   passed over, never taken\n\
                     \n \
                     passed over\n   \
                     2   v1.ProposalMade   proposal {second}   by place\n   \
                     {place}   on host {OTHER}\n       \
                     repository-waits: proposal {second} covers {ROLLWAY},\n       \
                     which proposal {first} covers and which waits\n"
                )
            );
            let as_json = printed(&outcome, true);
            assert_eq!(as_json.exit, 0);
            let value: Value = serde_json::from_str(&as_json.stdout()).unwrap();
            assert_eq!(
                value,
                json!({
                    "proposal": second,
                    "state": "passed-over",
                    "passed_over": [{
                        "number": 2,
                        "event": "v1.ProposalMade",
                        "proposal": second,
                        "bolt": null,
                        "unit": null,
                        "place": place,
                        "member": null,
                        "key": null,
                        "client": OTHER,
                        "this_host": false,
                        "rule": "repository-waits",
                        "words": words,
                    }],
                })
            );
            let first_sheet = show(&mut host, Some(&first), true).await.unwrap();
            assert_eq!(first_sheet.json["state"], "waiting");
            assert_eq!(first_sheet.json["passed_over"], json!([]));
        });
    }

    /// `rollway show` given a prefix that a waiting proposal's id and the
    /// id of a proposal that the store never took share: refused naming the
    /// prefix and both ids; and an answer names only a proposal of the
    /// standing, so the one never taken is no proposal to it.
    #[test]
    fn a_prefix_of_a_proposal_held_and_one_never_taken() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (first, second) = (id(0xa1), id(0xa2));
            support::made(&host, &first, &[made_bolt(&id(0xb1), "one")], &[]).await;
            let made = support::proposal_made(&second, &[made_bolt(&id(0xb2), "two")], &[]);
            support::commit_on(&kit, OTHER, "v1.ProposalMade", made).await;

            let prefix = &first[..31];
            let refused = show(&mut host, Some(prefix), true).await.unwrap_err();
            let Refused::Ambiguous { words, .. } = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains(prefix), "{words}");
            assert!(words.contains(&first) && words.contains(&second), "{words}");
            assert!(words.contains("names 2 proposals"), "{words}");

            let refused = answer(
                &mut host,
                &ToAnswer {
                    proposal: Some(&second),
                    ..ToAnswer::of(Answering::Drop, None)
                },
            )
            .await
            .unwrap_err();
            assert!(
                matches!(&refused, Refused::NotFound { words, .. } if words.contains("names no proposal")),
                "{refused:?}"
            );
        });
    }

    /// A proposal that a whole `v1.ProposalAnswered` answered draws as it
    /// did: no section of parts, and the answer after its changes.
    #[test]
    fn a_proposal_answered_whole() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt) = (id(0xa1), id(0xb1));
            support::made(&host, &made, &[made_bolt(&bolt, "the-bolt")], &[]).await;
            let dropped = json!({
                "proposal": made,
                "answer": "dropped",
                "changes": 0,
                "units": [],
                "notes": "",
                "signature": support::SIGNATURE,
                "at": AT,
            });
            support::commit(&kit, "v1.ProposalAnswered", dropped).await;
            let sheet = show(&mut host, Some(&made), true).await.unwrap();
            assert!(!sheet.text().contains(&flat("parts:")), "{}", sheet.text());
            assert!(
                sheet
                    .text()
                    .contains(&flat("\n\nanswer: dropped, reading its changes up to 0\n")),
                "{}",
                sheet.text()
            );
            assert_eq!(sheet.json["answer"]["answer"], "dropped");
            assert_eq!(sheet.json.get("parts"), None);
        });
    }

    /// The parts set at change 0 of the waiting proposal `made`, which
    /// makes the bolt `bolt` with the unit `0xc1`, in `ADA`'s part, and the
    /// unit `0xc2`, in `SAM`'s.
    fn two_parts(made: &str, bolt: &str) -> Value {
        json!({
            "proposal": made,
            "change": 0,
            "parts": [
                {"owner": ADA, "intents": [INTENT], "bolts": [bolt], "units": [id(0xc1)]},
                {"owner": SAM, "intents": [OTHER_INTENT], "bolts": [bolt], "units": [id(0xc2)]},
            ],
            "at": AT,
        })
    }

    /// `ADA`'s yes of their part of `made` at `changes`, committed with no
    /// judge.
    fn ada_yes(made: &str, changes: u64) -> Value {
        json!({
            "proposal": made,
            "owner": ADA,
            "answer": "approved",
            "changes": changes,
            "units": [{"unit": id(0xc1), "claims": [support::CLAIM]}],
            "notes": "",
            "signature": support::SIGNATURE,
            "at": AT,
        })
    }

    /// A waiting proposal whose one new bolt holds a unit of `ADA`'s part
    /// and a unit of `SAM`'s part, `ADA`'s part approved: the sheet gives
    /// `ADA`'s part, approved, and `SAM`'s part, waiting, each with its
    /// intents, the bolt and its own unit by name.
    #[test]
    fn a_proposal_of_two_parts_and_a_bolt_in_both() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt) = (id(0xa1), id(0xb1));
            support::made(
                &host,
                &made,
                &[made_bolt(&bolt, "the-bolt")],
                &[
                    unit(&id(0xc1), Some(&bolt), "first", &[]),
                    unit(&id(0xc2), Some(&bolt), "second", &[]),
                ],
            )
            .await;
            support::write(&host, "v1.ProposalPartsSet", two_parts(&made, &bolt)).await;
            support::write(&host, "v1.ProposalPartAnswered", ada_yes(&made, 0)).await;
            let sheet = show(&mut host, Some(&made), true).await.unwrap();
            assert!(
                sheet.text().contains(&flat(&format!(
                    "parts:\n\
                     \x20 the part of {ADA}   approved\n\
                     \x20   intents: {INTENT}\n\
                     \x20   bolts: the-bolt\n\
                     \x20   units: first\n\
                     \x20   answer: approved, reading its changes up to 0, stands\n"
                ))),
                "{}",
                sheet.text()
            );
            assert!(
                sheet.text().contains(&flat(&format!(
                    "  the part of {SAM}   waiting\n\
                     \x20   intents: {OTHER_INTENT}\n\
                     \x20   bolts: the-bolt\n\
                     \x20   units: second\n"
                ))),
                "{}",
                sheet.text()
            );
            let short = show(&mut host, Some(&made), false).await.unwrap();
            assert!(
                short.text().contains(&flat(&format!(
                    "parts:\n\
                     \x20 the part of {ADA}   approved\n\
                     \x20   units: first\n"
                ))),
                "{}",
                short.text()
            );
            assert!(
                short.text().contains(&flat(&format!(
                    "  the part of {SAM}   waiting\n    units: second\n"
                ))),
                "{}",
                short.text()
            );
            let parts = &sheet.json["parts"];
            assert_eq!(parts[0]["owner"], ADA);
            assert_eq!(parts[0]["state"], "approved");
            assert_eq!(
                parts[0]["bolts"],
                json!([{"bolt": bolt, "name": "the-bolt"}])
            );
            assert_eq!(parts[1]["owner"], SAM);
            assert_eq!(parts[1]["state"], "waiting");
            assert_eq!(parts[1]["units"][0]["name"], "second");
            assert_eq!(parts[1]["answer"], Value::Null);
        });
    }

    /// The answer of `boom log` with the accept of each intent of `accepts`,
    /// signed by the key made in software of its seed.
    fn accepts(accepts: &[(&str, u8)]) -> kit::Answer {
        let entries = accepts.iter().map(|(intent, seed)| {
            let (name, version) = intent.split_once('@').unwrap();
            let signed = json!({
                "act": "intent_answered", "actor": {"person": "a-name"},
                "name": name, "version": version, "answer": "accept",
            })
            .to_string();
            let signature = SoftKey::new(Made::Ed25519Sk, *seed).sign("boom", signed.as_bytes());
            json!({
                "act": "intent_answered", "counted": true, "signed": signed,
                "signature": signature,
            })
        });
        let entries: Vec<Value> = entries.collect();
        kit::Answer::code(0).stdout(json!({"entries": entries}).to_string())
    }

    /// The child call that gives a claim of no intent, and `log` as Boom's log.
    fn with_log(log: kit::Answer) -> Scripted {
        let boom = Scripted::default();
        let said = kit::Answer::code(0).stdout(r#"{"statement": "A rule.", "intents": []}"#);
        boom.script("boom", &["show", support::CLAIM, "--json"], said);
        boom.script("boom", &["log", "--json"], log);
        boom
    }

    /// A proposal of one part of no member that names an intent: the sheet
    /// gives the member whose key signed the intent's accept in Boom, and none
    /// where the ledger holds the key for nobody or Boom gives no log.
    #[test]
    fn a_plan_is_wanted_by_the_member_whose_yes_began_its_intent() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt) = (id(0xa1), id(0xb1));
            let first = unit(&id(0xc1), Some(&bolt), "first", &[]);
            support::made(&host, &made, &[made_bolt(&bolt, "the-bolt")], &[first]).await;
            let part = json!({
                "owner": null, "intents": [INTENT], "bolts": [bolt], "units": [id(0xc1)],
            });
            let parts = json!({"proposal": made, "change": 0, "parts": [part], "at": AT});
            support::write(&host, "v1.ProposalPartsSet", parts).await;

            let member = crate::ledger::given::member_of(1);
            host.run = Box::new(with_log(accepts(&[(INTENT, 1)])));
            for full in [false, true] {
                let sheet = show(&mut host, Some(&made), full).await.unwrap();
                let line = format!("wanted by: {member}");
                assert!(sheet.text().contains(&line), "{}", sheet.text());
                assert_eq!(sheet.json["owner"], json!(member));
                assert_eq!(sheet.json["parts"][0]["owner"], Value::Null);
                assert_eq!(sheet.json["parts"][0]["wanted_by"], json!(member));
            }

            let refused = kit::Answer::code(1).stderr("no store");
            for (log, is_read) in [(accepts(&[(INTENT, 77)]), true), (refused, false)] {
                host.run = Box::new(with_log(log));
                let sheet = show(&mut host, Some(&made), true).await.unwrap();
                assert!(!sheet.text().contains("wanted by"), "{}", sheet.text());
                assert_eq!(sheet.json["owner"], Value::Null);
                assert_eq!(sheet.json["unowned"].is_null(), is_read);
            }
        });
    }

    /// A proposal with a part for each of two intents: each part gives the
    /// member who wanted it, and the proposal none.
    #[test]
    fn each_part_is_wanted_by_the_member_of_its_intent() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt) = (id(0xa1), id(0xb1));
            let units = [
                unit(&id(0xc1), Some(&bolt), "first", &[]),
                unit(&id(0xc2), Some(&bolt), "second", &[]),
            ];
            support::made(&host, &made, &[made_bolt(&bolt, "the-bolt")], &units).await;
            support::write(&host, "v1.ProposalPartsSet", two_parts(&made, &bolt)).await;
            host.run = Box::new(with_log(accepts(&[(INTENT, 1), (OTHER_INTENT, 2)])));
            let sheet = show(&mut host, Some(&made), false).await.unwrap();
            assert_eq!(sheet.json["owner"], Value::Null);
            for (part, seed) in [(0, 1), (1, 2)] {
                let member = crate::ledger::given::member_of(seed);
                let line = format!("wanted by: {member}");
                assert!(sheet.text().contains(&line), "{}", sheet.text());
                assert_eq!(sheet.json["parts"][part]["wanted_by"], json!(member));
            }
        });
    }

    /// A waiting proposal of two parts whose `ADA` part another host's copy
    /// approved naming no unit, as a sync leaves it: the sheet gives
    /// `ADA`'s part waiting with no answer, and that answer among its acts
    /// passed over under `answer-units-differ`, with the client id of the
    /// copy that took it.
    #[test]
    fn a_parts_answer_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt) = (id(0xa1), id(0xb1));
            support::made(
                &host,
                &made,
                &[made_bolt(&bolt, "the-bolt")],
                &[
                    unit(&id(0xc1), Some(&bolt), "first", &[]),
                    unit(&id(0xc2), Some(&bolt), "second", &[]),
                ],
            )
            .await;
            support::write(&host, "v1.ProposalPartsSet", two_parts(&made, &bolt)).await;
            let mut yes = ada_yes(&made, 0);
            yes["units"] = json!([]);
            support::commit_on(&kit, OTHER, "v1.ProposalPartAnswered", yes).await;

            let sheet = show(&mut host, Some(&made), true).await.unwrap();
            assert_eq!(sheet.json["parts"][0]["state"], "waiting");
            assert_eq!(sheet.json["parts"][0]["answer"], Value::Null);
            let over = sheet.json["passed_over"].as_array().unwrap();
            assert_eq!(over.len(), 1, "{over:?}");
            assert_eq!(over[0]["event"], "v1.ProposalPartAnswered");
            assert_eq!(over[0]["proposal"], json!(made));
            assert_eq!(over[0]["rule"], "answer-units-differ");
            assert_eq!(over[0]["client"], OTHER);
            assert!(
                sheet.text().contains(&flat(&format!(
                    "\npassed over\n  3   v1.ProposalPartAnswered   proposal {made}   by a signature that names no key   on host {OTHER}\n      answer-units-differ: "
                ))),
                "{}",
                sheet.text()
            );
        });
    }

    /// A waiting proposal whose `ADA` part was approved at change 0, and
    /// whose change 1 then set the points of `ADA`'s unit: the sheet gives
    /// `ADA`'s part waiting, with its yes at change 0 marked as no longer
    /// standing.
    #[test]
    fn an_answer_that_no_longer_stands() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt) = (id(0xa1), id(0xb1));
            support::made(
                &host,
                &made,
                &[made_bolt(&bolt, "the-bolt")],
                &[
                    unit(&id(0xc1), Some(&bolt), "first", &[]),
                    unit(&id(0xc2), Some(&bolt), "second", &[]),
                ],
            )
            .await;
            support::write(&host, "v1.ProposalPartsSet", two_parts(&made, &bolt)).await;
            support::write(&host, "v1.ProposalPartAnswered", ada_yes(&made, 0)).await;
            let points = json!({
                "proposal": made,
                "number": 1,
                "change": {"act": "points", "unit": id(0xc1), "points": 8},
                "place": PLACE,
                "signature": null,
                "at": AT,
            });
            support::write(&host, "v1.ProposalChanged", points).await;
            let sheet = show(&mut host, Some(&made), true).await.unwrap();
            assert!(
                sheet.text().contains(&flat(&format!(
                    "  the part of {ADA}   waiting\n\
                     \x20   intents: {INTENT}\n\
                     \x20   bolts: the-bolt\n\
                     \x20   units: first\n\
                     \x20   answer: approved, reading its changes up to 0, no longer stands\n"
                ))),
                "{}",
                sheet.text()
            );
            assert_eq!(sheet.json["parts"][0]["state"], "waiting");
            assert_eq!(sheet.json["parts"][0]["answer"]["stands"], false);
        });
    }

    /// Proposes `units` of a draft, each a bolt or none, a name, words and
    /// what it waits for, as the place `PLACE`, with the new bolt `the-bolt` where
    /// a unit is in it, taking out `out`; and gives the proposal's id.
    async fn drafted(
        kit: &Kit,
        units: &[(Option<&str>, &str, &str, &[&str])],
        out: &[&str],
    ) -> String {
        let bolts = units.iter().find_map(|unit| unit.0);
        let bolts = bolts
            .iter()
            .map(|name| json!({"repository": ROLLWAY, "name": name, "goal": "The bolt lands."}));
        let units = units.iter().map(|(bolt, name, words, waits)| {
            json!({
                "repository": ROLLWAY,
                "bolt": bolt,
                "name": name,
                "kind": "change",
                "words": words,
                "points": 3,
                "waits": waits,
            })
        });
        let out = out
            .iter()
            .map(|name| json!({"repository": ROLLWAY, "name": name}));
        let draft = json!({
            "bolts": bolts.collect::<Vec<_>>(),
            "units": units.collect::<Vec<_>>(),
            "take_out": out.collect::<Vec<_>>(),
        });
        let mut host = support::host(kit, &draft.to_string());
        host.ids = Box::new(crate::commands::new_id);
        let answer = propose(&mut host, Some(PLACE), None).await.unwrap();
        answer.json["proposal"].as_str().unwrap().to_owned()
    }

    /// The name and the mark of each unit with no bolt of the first section of
    /// `sheet`, in the order of their names.
    fn marks(sheet: &Value) -> Vec<(&str, &Value)> {
        let units = sheet["sections"][0]["no_bolt"].as_array().unwrap();
        let mut marks: Vec<(&str, &Value)> = units
            .iter()
            .map(|unit| (unit["name"].as_str().unwrap(), &unit["since_made"]))
            .collect();
        marks.sort_unstable_by_key(|(name, _)| *name);
        marks
    }

    /// Four units, the fourth waiting for the second. A member sets the points
    /// of the first, and a draft rewords the second, takes out the third and
    /// adds a fifth: the second is marked as changed and the fifth as added, the
    /// third is named as taken out, and the first and the fourth have no mark.
    /// The answered proposal has none.
    #[test]
    fn what_came_in_since_the_plan_was_made() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let units: [(Option<&str>, &str, &str, &[&str]); 4] = [
                (None, "a-first", "One.", &[]),
                (None, "b-second", "Two.", &[]),
                (None, "c-third", "Three.", &[]),
                (None, "d-fourth", "Four.", &["b-second"]),
            ];
            let made = drafted(&kit, &units, &[]).await;
            let sheet = show(&mut host, None, false).await.unwrap();
            assert!(
                !sheet.text().contains("this plan later"),
                "{}",
                sheet.text()
            );
            assert_eq!(sheet.json["taken_out"], json!([]));
            let units = sheet.json["sections"][0]["no_bolt"].as_array().unwrap();
            let of = |name: &str| units.iter().find(|unit| unit["name"] == name).unwrap();
            let (first, third) = (of("a-first")["id"].clone(), of("c-third")["id"].clone());
            let points = json!({"act": "points", "unit": first, "points": 5});
            support::a_member_changes(&host, &made, points).await;
            let units: [(Option<&str>, &str, &str, &[&str]); 2] = [
                (None, "b-second", "Other words.", &[]),
                (None, "e-fifth", "Five.", &[]),
            ];
            assert_eq!(drafted(&kit, &units, &["c-third"]).await, made);

            let sheet = show(&mut host, None, false).await.unwrap();
            assert_eq!(
                marks(&sheet.json),
                [
                    ("a-first", &json!(null)),
                    ("b-second", &json!("changed")),
                    ("d-fourth", &json!(null)),
                    ("e-fifth", &json!("added")),
                ]
            );
            let out = json!([
                {"id": third, "repository": ROLLWAY, "bolt": null, "name": "c-third"},
            ]);
            assert_eq!(sheet.json["taken_out"], out);
            let full = show(&mut host, None, true).await.unwrap();
            for text in [sheet.text(), full.text()] {
                assert_eq!(text.matches("this plan later").count(), 3, "{text}");
            }
            let text = sheet.text();
            for said in [
                "b second change, 3 points Changed in this plan later. Other words.",
                "e fifth change, 3 points Added to this plan later. Five.",
                "Taken out of this plan later: c third.",
            ] {
                assert!(text.contains(said), "{said}: {text}");
            }

            let key = with_a_key(&kit, &mut host);
            let yes = Answering::Approve;
            answer(&mut host, &ToAnswer::of(yes, Some(&key)))
                .await
                .unwrap();
            let sheet = show(&mut host, Some(&made), false).await.unwrap();
            assert!(
                !sheet.text().contains("this plan later"),
                "{}",
                sheet.text()
            );
            assert_eq!(sheet.json["taken_out"], json!([]));
            let mut marks = marks(&sheet.json).into_iter();
            assert!(marks.all(|(_, mark)| mark.is_null()));
        });
    }

    /// Gives `host` a security key made in software, by the path that it names.
    fn with_a_key(kit: &Kit, host: &mut Host) -> std::path::PathBuf {
        let keys = SoftKeys::default();
        let key = kit.state().join("id_ed25519_sk");
        keys.make(&key, Made::Ed25519Sk);
        host.keys = Box::new(keys);
        key
    }

    /// What a planning run writes to a waiting proposal: a unit that it adds
    /// is marked as added, and one that it drops and adds again under its
    /// name and a new id, with one more claim, is marked as changed and not named as
    /// taken out.
    #[test]
    fn work_that_a_planning_run_joined() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let made = id(0xa1);
            support::made(&host, &made, &[], &[no_bolt(&id(0xc1), "first")]).await;
            let add = |id: &str, name: &str, claims: &[&str]| {
                let mut unit = no_bolt(id, name);
                unit.as_object_mut().unwrap().remove("does");
                unit["claims"] = json!(claims);
                json!({"act": "add", "unit": unit})
            };
            let changes = [
                add(&id(0xc2), "second", &[]),
                json!({"act": "drop", "unit": id(0xc1)}),
                add(&id(0xc3), "first", &[support::CLAIM]),
            ];
            for (number, change) in (1..).zip(changes) {
                let change = json!({
                    "proposal": made,
                    "number": number,
                    "change": change,
                    "place": PLACE,
                    "signature": null,
                    "at": AT,
                });
                support::write(&host, "v1.ProposalChanged", change).await;
            }
            let sheet = show(&mut host, None, false).await.unwrap();
            assert_eq!(
                marks(&sheet.json),
                [("first", &json!("changed")), ("second", &json!("added"))]
            );
            assert_eq!(sheet.json["taken_out"], json!([]));
        });
    }

    /// The one unit of a new bolt taken out, beside a unit with no bolt: the
    /// sheet names the unit and does not draw the bolt, and once the proposal
    /// is approved the plan holds no such bolt.
    #[test]
    fn a_new_bolt_whose_one_unit_was_taken_out() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let units: [(Option<&str>, &str, &str, &[&str]); 2] = [
                (Some("the-bolt"), "in-it", "One.", &[]),
                (None, "alone", "Two.", &[]),
            ];
            drafted(&kit, &units, &[]).await;
            let sheet = show(&mut host, None, false).await.unwrap();
            assert!(
                sheet.text().contains("new bolt the-bolt"),
                "{}",
                sheet.text()
            );

            drafted(&kit, &[], &["in-it"]).await;
            let sheet = show(&mut host, None, false).await.unwrap();
            let text = sheet.text();
            assert!(
                text.contains("Taken out of this plan later: in it."),
                "{text}"
            );
            assert!(
                !text.contains("the-bolt") && !text.contains("The bolt"),
                "{text}"
            );
            assert_eq!(sheet.json["sections"][0]["bolts"], json!([]));

            let key = with_a_key(&kit, &mut host);
            let yes = Answering::Approve;
            answer(&mut host, &ToAnswer::of(yes, Some(&key)))
                .await
                .unwrap();
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.plan.bolts, []);
            let units = standing.plan.units.iter();
            let units: Vec<&str> = units.map(|unit| unit.name.as_str()).collect();
            assert_eq!(units, ["alone"]);
        });
    }

    /// A proposal named by a prefix that two proposals' ids share: refused
    /// naming the prefix and both ids; a prefix of one names it.
    #[test]
    fn a_prefix_of_two_proposals() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (first, second) = (id(0xa1), id(0xa2));
            support::made(&host, &first, &[made_bolt(&id(0xb1), "one")], &[]).await;
            let mut other = made_bolt(&id(0xb2), "two");
            other["repository"] = json!(FLUME);
            support::made(&host, &second, &[other], &[]).await;
            let prefix = &first[..31];
            let refused = show(&mut host, Some(prefix), true).await.unwrap_err();
            let Refused::Ambiguous { words, .. } = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains(prefix), "{words}");
            assert!(words.contains(&first) && words.contains(&second), "{words}");
            let sheet = show(&mut host, Some(&second[..32]), true).await.unwrap();
            assert_eq!(sheet.json["proposal"], json!(second));
            let none = show(&mut host, Some("ffff"), true).await.unwrap_err();
            assert!(
                matches!(&none, Refused::NotFound { words, .. } if words.contains("ffff")),
                "{none:?}"
            );
        });
    }
}
