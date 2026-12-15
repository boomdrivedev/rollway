//! `rollway show`: the sheet of one proposal, named by its id or a prefix
//! of it, and of an answered one its answer, whose signature it checks as
//! the store's log holds it
//! (a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources;
//! a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key).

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
            let answered = match standing.proposal(&id) {
                Some(proposal) if !proposal.waits() => {
                    reading.event("v1.ProposalAnswered", "proposal", &id)?
                }
                _ => None,
            };
            Ok(Ok((standing, id, columns, answered)))
        })
        .await
        .map_err(Refused::Words)?;
    let (standing, id, columns, answered) = read?;
    sheet::drawn(&standing, &id, &columns, answered.as_ref())
        .ok_or_else(|| Refused::Words(format!("no proposal {id} is made")))
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};
    use weir_resident::kit::{self, Setup};

    use ssh_key::HashAlg;

    use super::*;
    use crate::commands::answer::{answer, Answering};
    use crate::commands::support::{self, chore, id, made_bolt, unit, AT, PLACE, ROLLWAY};
    use crate::sign::{
        self,
        soft::{Made, SoftKey, SoftKeys},
    };

    const FLUME: &str = "boomdrivedev/flume";
    /// A member, by their id.
    const ADA: &str = "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40";

    /// A proposal that makes a bolt with two units in `ROLLWAY`, the second
    /// waiting for the first, and adds a chore in `FLUME`: the sheet gives a
    /// section for each repository, the bolt marked new with no owner
    /// recorded and both units under it, the waiting unit naming the other,
    /// and the chore under its repository's chores.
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
                     \x20   owner: not recorded\n\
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
            assert_eq!(sections[1]["bolts"][0]["owner"], Value::Null);
            assert_eq!(
                sections[1]["bolts"][0]["units"][1]["waits"],
                json!([{"id": first, "name": "rollways-commands"}])
            );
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

            let sheet = show(&mut host, &waiting).await.unwrap();
            let rollway = format!(
                "{ROLLWAY}\n\
                 \x20 bolt bolt-b   new\n\
                 \x20   owner: not recorded\n\
                 \x20   > the-moved-unit   change   3 pts   {}   moved from: bolt-a\n",
                support::CLAIM
            );
            assert!(sheet.text.contains(&rollway), "{}", sheet.text);
            assert!(sheet.text.contains("changes:\n  1   {"), "{}", sheet.text);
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
            support::write(&host, "v4.BoltOwned", owned).await;

            let sheet = show(&mut host, &waiting).await.unwrap();
            let rollway = format!(
                "{ROLLWAY}\n\
                 \x20 bolt the-new-bolt   new\n\
                 \x20   owner: {ADA}, the drive's member for {ROLLWAY}\n\
                 \x20   + second   change   3 pts   {claim}\n\
                 \x20 bolt the-open-bolt   open\n\
                 \x20   owner: not recorded\n\
                 \x20   + third   change   3 pts   {claim}\n",
                claim = support::CLAIM
            );
            assert!(sheet.text.contains(&rollway), "{}", sheet.text);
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

    /// A proposal that a member approved with a security key: the sheet
    /// gives it approved, the changes that the answer read, its notes, the
    /// key's fingerprint, and that the signature verifies.
    #[test]
    fn an_answer_that_verifies() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let path = kit.state().join("id_ed25519_sk");
            let key = keys.make(&path, Made::SecurityKey);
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
                Answering::Approve,
                &made,
                None,
                Some("Yes."),
                Some(&path),
            )
            .await
            .unwrap();
            let sheet = show(&mut host, &made).await.unwrap();
            let fingerprint = sign::fingerprint(&key);
            assert!(
                sheet
                    .text
                    .starts_with(&format!("proposal {made}   approved")),
                "{}",
                sheet.text
            );
            assert!(
                sheet.text.ends_with(&format!(
                    "answer: approved, reading its changes up to 0\nnotes: Yes.\nsigned by {fingerprint}: the signature verifies\n"
                )),
                "{}",
                sheet.text
            );
            assert_eq!(
                sheet.json["answer"],
                json!({
                    "answer": "approved",
                    "changes": 0,
                    "notes": "Yes.",
                    "key": fingerprint,
                    "verifies": true,
                    "why": null,
                })
            );
        });
    }

    /// A proposal whose answer the store holds, committed with no judge,
    /// with a signature over other bytes: the sheet gives the answer, the
    /// key's fingerprint, and that the signature does not verify, saying
    /// why.
    #[test]
    fn an_answer_that_does_not_verify() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (made, bolt) = (id(0xa1), id(0xb1));
            support::made(&host, &made, &[made_bolt(&bolt, "the-bolt")], &[]).await;
            let member = SoftKey::new(Made::SecurityKey);
            let signature = member.sign_as("rollway", HashAlg::Sha512, b"other bytes");
            let dropped = json!({
                "proposal": made,
                "answer": "dropped",
                "changes": 0,
                "units": [],
                "notes": "",
                "signature": signature,
                "at": AT,
            });
            support::commit(&kit, "v1.ProposalAnswered", dropped).await;
            let sheet = show(&mut host, &made).await.unwrap();
            let fingerprint = sign::fingerprint(&member.public_key());
            assert!(
                sheet.text.ends_with(&format!(
                    "answer: dropped, reading its changes up to 0\nnotes: none\nsigned by {fingerprint}: the signature is refused: its signature does not verify: cryptographic error\n"
                )),
                "{}",
                sheet.text
            );
            assert_eq!(sheet.json["answer"]["verifies"], false);
            assert_eq!(sheet.json["answer"]["key"], json!(fingerprint));
            assert_eq!(sheet.json["state"], "dropped");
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
