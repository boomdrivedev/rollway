//! `rollway show`: the sheet of one proposal, named by its id or a prefix
//! of it
//! (a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources).

use super::proposals::own;
use super::{named, Host, Outcome, Refused};
use crate::sheet;

/// The sheet of the proposal that `given` names.
pub async fn show(host: &mut Host, given: &str) -> Outcome {
    let read = host
        .store
        .reading(|reading| {
            let standing = reading.standing()?;
            let id = match named(&standing, given) {
                Ok(id) => id,
                Err(refused) => return Ok(Err(refused)),
            };
            let columns = own(&reading.proposals()?, &id);
            Ok(Ok((standing, id, columns)))
        })
        .await
        .map_err(Refused::Words)?;
    let (standing, id, columns) = read?;
    sheet::drawn(&standing, &id, &columns)
        .ok_or_else(|| Refused::Words(format!("no proposal {id} is made")))
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::support::{self, chore, id, made_bolt, unit, AT, PLACE, ROLLWAY};

    const FLUME: &str = "boomdrivedev/flume";

    /// A proposal that makes a bolt with two units in `ROLLWAY`, the second
    /// waiting for the first, and adds a chore in `FLUME`: the sheet gives a
    /// section for each repository, the bolt marked new with both units
    /// under it, the waiting unit naming the other, and the chore under its
    /// repository's chores.
    #[test]
    fn the_sheet_of_a_proposal_across_two_repositories() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt, first, second, task) =
                (id(0xa1), id(0xb1), id(0xc1), id(0xc2), id(0xc3));
            let mut flume_chore = chore(&task, "move-to-the-next-parser");
            flume_chore["repository"] = json!(FLUME);
            support::made(
                &host,
                &made,
                &[made_bolt(&bolt, "a-drive-plans-in-rollway")],
                &[
                    unit(&first, Some(&bolt), "rollways-commands", &[]),
                    unit(&second, Some(&bolt), "signed-answers", &[&first]),
                    flume_chore,
                ],
            )
            .await;
            let sheet = show(&mut host, &made).await.unwrap();
            assert_eq!(
                sheet.text,
                format!(
                    "proposal {made}   waiting   2 repositories\n\
                     made by place {PLACE}, after 7 events\n\
                     due: asked, the move of the drive from crew\n\
                     \n\
                     {FLUME}\n\
                     \x20 chores\n\
                     \x20   + move-to-the-next-parser   chore   1 pt\n\
                     {ROLLWAY}\n\
                     \x20 bolt a-drive-plans-in-rollway   new\n\
                     \x20   + rollways-commands   change   3 pts   {claim}\n\
                     \x20   + signed-answers      change   3 pts   {claim}   waits for rollways-commands\n\
                     \n\
                     changes: none\n",
                    claim = support::CLAIM
                )
            );
            let sections = &sheet.json["sections"];
            assert_eq!(sections[0]["repository"], FLUME);
            assert_eq!(sections[0]["chores"][0]["id"], json!(task));
            assert_eq!(sections[1]["bolts"][0]["bolt"], json!(bolt));
            assert_eq!(sections[1]["bolts"][0]["new"], true);
            assert_eq!(
                sections[1]["bolts"][0]["units"][1]["waits"],
                json!([{"id": first, "name": "rollways-commands"}])
            );
        });
    }

    /// A waiting proposal whose changes, committed with no judge, make the
    /// bolt B and move a queued unit of the open bolt A to it: the unit
    /// stands under B, marked moved, naming A as the bolt that it came from.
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

            let sheet = show(&mut host, &waiting).await.unwrap();
            let rollway = format!(
                "{ROLLWAY}\n\
                 \x20 bolt bolt-b   new\n\
                 \x20   > the-moved-unit   change   3 pts   {}   moved from: bolt-a\n",
                support::CLAIM
            );
            assert!(sheet.text.contains(&rollway), "{}", sheet.text);
            assert!(sheet.text.contains("changes:\n  1   {"), "{}", sheet.text);
            let unit = &sheet.json["sections"][0]["bolts"][0]["units"][0];
            assert_eq!(unit["does"], "move");
            assert_eq!(unit["moved_from"], json!({"bolt": a, "name": "bolt-a"}));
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
            let refused = show(&mut host, prefix).await.unwrap_err();
            let Refused::Words(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains(prefix), "{words}");
            assert!(words.contains(&first) && words.contains(&second), "{words}");
            let sheet = show(&mut host, &second[..32]).await.unwrap();
            assert_eq!(sheet.json["proposal"], json!(second));
            let none = show(&mut host, "ffff").await.unwrap_err();
            assert!(
                matches!(&none, Refused::Words(words) if words.contains("ffff")),
                "{none:?}"
            );
        });
    }
}
