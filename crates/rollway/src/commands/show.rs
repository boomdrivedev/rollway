//! `rollway show`: the sheet of one proposal, named by its id or a prefix
//! of it, of an answered one its answer, whose signature it checks as the
//! store's log holds it, and the acts on it that the store passed over; or
//! of a proposal that the store never took, its acts passed over
//! (a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources;
//! a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key;
//! each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).

use std::collections::BTreeSet;

use rollway_rules::Standing;

use super::proposals::own;
use super::{named, Host, Outcome, Refused};
use crate::passed;
use crate::sheet;
use crate::store::tables::PassedOver;

/// The sheet of the proposal that `given` names, among the proposals of the
/// standing and those that the store never took.
pub async fn show(host: &mut Host, given: &str) -> Outcome {
    let read = host
        .store
        .reading(|reading| {
            let standing = reading.standing()?;
            let over = reading.passed_over()?;
            let id = match named(&standing, given, &never_taken(&standing, &over)) {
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
            let over = on_proposal(over, &id);
            let client = reading.client().to_owned();
            Ok(Ok((standing, id, columns, answered, over, client)))
        })
        .await
        .map_err(Refused::Words)?;
    let (standing, id, columns, answered, over, client) = read?;
    if standing.proposal(&id).is_none() {
        return Ok(sheet::never_taken(&id, &over, &standing.plan, &client));
    }
    sheet::drawn(&standing, &id, &columns, answered.as_ref(), &over, &client)
        .ok_or_else(|| Refused::Words(format!("no proposal {id} is made")))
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
    use serde_json::{json, Value};
    use weir_resident::kit::{self, Setup};

    use ssh_key::HashAlg;

    use super::*;
    use crate::commands::answer::{answer, Answering};
    use crate::commands::printed;
    use crate::commands::support::{self, chore, id, made_bolt, unit, AT, OTHER, PLACE, ROLLWAY};
    use crate::sign::{
        self,
        soft::{Made, SoftKey, SoftKeys},
    };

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

            let sheet = show(&mut host, &made).await.unwrap();
            let over = sheet.json["passed_over"].as_array().unwrap();
            assert_eq!(over.len(), 1, "{over:?}");
            let words = over[0]["words"].as_str().unwrap();
            assert!(words.contains(&made), "{words}");
            assert!(
                sheet.text.ends_with(&format!(
                    "changes:\n  1   {{\"act\":\"points\",\"unit\":\"{first}\",\"points\":5}}\n\
                     \n\
                     passed over\n\
                     \x20 3   v1.ProposalChanged   proposal {made}   by place {PLACE}   on host {OTHER}\n\
                     \x20     change-out-of-order: {words}\n"
                )),
                "{}",
                sheet.text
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
            let member = SoftKey::new(Made::SecurityKey);
            let signature = member.sign_as(sign::NAMESPACE, HashAlg::Sha512, b"a change");
            let signed = points_change(&made, 1, &first, 8, None, Some(&signature));
            support::commit(&kit, "v1.ProposalChanged", signed).await;

            let printed = printed(&show(&mut host, &made).await, true);
            assert_eq!(printed.exit, 0);
            let value: Value = serde_json::from_str(&printed.stdout).unwrap();
            let over = value["passed_over"].as_array().unwrap();
            assert_eq!(over.len(), 1, "{over:?}");
            let fingerprint = sign::fingerprint(&member.public_key());
            assert_eq!(over[0]["event"], "v1.ProposalChanged");
            assert_eq!(over[0]["proposal"], json!(made));
            assert_eq!(over[0]["key"], json!(fingerprint));
            assert_eq!(over[0]["place"], Value::Null);
            assert_eq!(over[0]["member"], Value::Null);
            assert_eq!(over[0]["this_host"], true);
            assert_eq!(over[0]["rule"], "change-out-of-order");
            let text = show(&mut host, &made).await.unwrap().text;
            assert!(
                text.contains(&format!(
                    "  3   v1.ProposalChanged   proposal {made}   by key {fingerprint}   on this host\n"
                )),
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

            let outcome = show(&mut host, &second[..31]).await;
            let words = format!(
                "proposal {second} covers {ROLLWAY}, which proposal {first} covers and which waits"
            );
            let text = printed(&outcome, false);
            assert_eq!(text.exit, 0);
            assert_eq!(text.stderr, "");
            assert_eq!(
                text.stdout,
                format!(
                    "proposal {second}   passed over, never taken\n\
                     \n\
                     passed over\n\
                     \x20 2   v1.ProposalMade   proposal {second}   by place {place}   on host {OTHER}\n\
                     \x20     repository-waits: {words}\n"
                )
            );
            let as_json = printed(&outcome, true);
            assert_eq!(as_json.exit, 0);
            let value: Value = serde_json::from_str(&as_json.stdout).unwrap();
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
            let first_sheet = show(&mut host, &first).await.unwrap();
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
            let refused = show(&mut host, prefix).await.unwrap_err();
            let Refused::Words(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains(prefix), "{words}");
            assert!(words.contains(&first) && words.contains(&second), "{words}");
            assert!(words.contains("names 2 proposals"), "{words}");

            let refused = answer(&mut host, Answering::Drop, &second, None, None)
                .await
                .unwrap_err();
            assert!(
                matches!(&refused, Refused::Words(words) if words.contains("names no proposal")),
                "{refused:?}"
            );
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
