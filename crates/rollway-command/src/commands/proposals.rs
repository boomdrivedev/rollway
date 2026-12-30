//! `rollway proposals`: the proposals that wait, or with `--all` every
//! proposal, each answered one with its answer, and each with its parts,
//! each with its owner and its state, then the acts on them that the store
//! passed over. It says first where approved work is left and nothing runs
//! it ([`super::idle`])
//! (a-proposal-takes-a-yes-for-each-owners-part;
//! each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).

use rollway_rules::Standing;
use serde_json::json;
use weir_terminal::Page;

use super::amendments;
use super::idle::Idle;
use super::{Answer, Host, Outcome, Refused};
use crate::pages;
use crate::passed;
use crate::sheet;
use crate::store::tables::{PassedOver, ProposalColumns};

/// The proposals of the host's store that wait, or every one where `all`,
/// in the order of their ids: each with its id, its state, the
/// repositories that it covers, how many units it adds, changes, moves and
/// drops, why it is due, and its parts. Then, in the store's order, each act on a
/// proposal that the store passed over whose proposal waits, is none that
/// the store took, or is none; or, where `all`, each act on a proposal.
pub async fn proposals(host: &mut Host, all: bool) -> Outcome {
    let (standing, columns, over, client) = host
        .store
        .reading(|reading| {
            Ok((
                reading.standing()?,
                reading.proposals()?,
                reading.passed_over()?,
                reading.client().to_owned(),
            ))
        })
        .await
        .map_err(Refused::Words)?;
    let standing = amendments::known(host, &standing).await?.standing;
    let idle = Idle::of(host, &standing);
    if let Some(idle) = &idle {
        idle.tell(host);
    }
    let mut answer = Answer::new(Page::new(), json!(null));
    let mut listed = Vec::new();
    for proposal in &standing.proposals {
        if !all && !proposal.waits() {
            continue;
        }
        let line = sheet::listed(&standing, proposal, &own(&columns, &proposal.proposal));
        answer.pages.extend(line.pages);
        listed.push(line.json);
    }
    if listed.is_empty() {
        answer.then(pages::plain(if all {
            "no proposal is made"
        } else {
            "no proposal waits"
        }));
    }
    let section = passed::section(
        over.iter().filter(|act| listed_with(&standing, act, all)),
        Some(&standing.plan),
        &client,
    );
    answer.then(section.page);
    answer.json = json!({
        "proposals": listed,
        "passed_over": section.json,
        "run": idle.map(|idle| idle.json(host)),
    });
    Ok(answer)
}

/// Whether the list gives `act`: an act on a proposal, and, but where
/// `all`, one whose proposal waits, is none that `standing` holds, or is
/// none.
fn listed_with(standing: &Standing, act: &PassedOver, all: bool) -> bool {
    passed::on_a_proposal(act)
        && (all
            || act
                .proposal
                .as_deref()
                .and_then(|id| standing.proposal(id))
                .is_none_or(|proposal| proposal.waits()))
}

/// The own columns of `id` among `columns`, or none of them.
pub(crate) fn own(columns: &[ProposalColumns], id: &str) -> ProposalColumns {
    columns
        .iter()
        .find(|row| row.proposal == id)
        .cloned()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::support::flat;
    use crate::commands::support::{self, id, made_bolt, unit, AT, OTHER, ROLLWAY, SIGNATURE};

    /// Approved work that nothing runs is said before the list, and not once
    /// a run is at work.
    #[test]
    fn nothing_runs_what_was_approved() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::approved(&host, id(0xa1), &[], &[support::no_bolt(&id(0xc1), "tidy")]).await;
            support::last_ran(&host, "2026-12-11T08:51:00Z");
            let warned = support::warned(&mut host);
            let listed = proposals(&mut host, false).await.unwrap();
            assert_eq!(
                warned.take(),
                "Nothing runs on this drive since 8:51 AM UTC, and 1 unit waits for it. \
                 Start it: rollway run --follow\n"
            );
            assert_eq!(listed.json["run"]["next"], json!(["rollway run --follow"]));
            assert_eq!(listed.json["run"]["since_at"], "2026-12-11T08:51:00Z");
            let _held = host.store.run().unwrap().take().await.unwrap();
            let listed = proposals(&mut host, false).await.unwrap();
            assert_eq!(warned.take(), "");
            assert_eq!(listed.json["run"]["at_work"], true);
        });
    }

    /// The store holds an approved proposal and a waiting one: the list
    /// gives the waiting one alone, and the list of all gives both, the
    /// approved one marked approved. The answer is committed with no judge.
    #[test]
    fn a_proposal_answered_and_one_that_waits() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (answered, waiting) = (id(0xa1), id(0xa2));
            let (bolt, other) = (id(0xb1), id(0xb2));
            support::made(
                &host,
                &answered,
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&id(0xc1), Some(&bolt), "first", &[])],
            )
            .await;
            let answer = json!({
                "proposal": answered,
                "answer": "approved",
                "changes": 0,
                "units": [{"unit": id(0xc1), "claims": [support::CLAIM]}],
                "notes": "",
                "signature": SIGNATURE,
                "at": AT,
            });
            support::commit(&kit, "v1.ProposalAnswered", answer).await;
            let (branch, revision) = ("bolt/the-bolt", "a".repeat(40));
            for (name, args) in [
                (
                    "v1.UnitStarted",
                    json!({"unit": id(0xc1), "place": support::PLACE, "branch": branch, "at": AT, "seq": 20}),
                ),
                (
                    "v1.UnitMerged",
                    json!({"unit": id(0xc1), "branch": branch, "revision": revision, "at": AT, "seq": 21}),
                ),
                (
                    "v1.BoltClosed",
                    json!({"bolt": bolt, "branch": branch, "revision": revision, "at": AT}),
                ),
            ] {
                support::write(&host, name, args).await;
            }
            support::made(
                &host,
                &waiting,
                &[made_bolt(&other, "the-next-bolt")],
                &[
                    unit(&id(0xc2), Some(&other), "second", &[]),
                    unit(&id(0xc3), Some(&other), "third", &[]),
                ],
            )
            .await;

            let warned = support::warned(&mut host);
            let listed = proposals(&mut host, false).await.unwrap();
            // Its bolt has landed, so no run has anything of it to start.
            assert_eq!(warned.take(), "");
            assert_eq!(listed.json["run"]["next"], json!([]));
            assert_eq!(
                listed.text(),flat(&format!(
                    "{waiting}   waiting   {}   adds 2, changes 0, moves 0, drops 0   due: asked, the move of the drive from crew   parts: no owner waiting\n",
                    support::ROLLWAY
                )));
            assert_eq!(listed.json["proposals"].as_array().unwrap().len(), 1);
            assert_eq!(listed.json["proposals"][0]["proposal"], json!(waiting));

            let all = proposals(&mut host, true).await.unwrap();
            let states: Vec<(&str, &str)> = all.json["proposals"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| {
                    (
                        row["proposal"].as_str().unwrap(),
                        row["state"].as_str().unwrap(),
                    )
                })
                .collect();
            assert_eq!(
                states,
                [
                    (answered.as_str(), "approved"),
                    (waiting.as_str(), "waiting")
                ]
            );
            assert!(
                all.text()
                    .contains(&flat(&format!("{answered}   approved"))),
                "{}",
                all.text()
            );
        });
    }

    /// Two proposals made for `boomdrivedev/rollway`, the second by another
    /// place on another host's copy, as a sync leaves them: the list gives
    /// the first, waiting, and the second's making among its acts passed
    /// over, with its place, the other copy's client id, `repository-waits`
    /// and its words.
    #[test]
    fn a_proposal_made_on_two_hosts() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (first, second) = (id(0xa1), id(0xa2));
            support::made(&host, &first, &[made_bolt(&id(0xb1), "one")], &[]).await;
            let place = "5e884898da28047151d0e56f8dc62927";
            let mut made = support::proposal_made(&second, &[made_bolt(&id(0xb2), "two")], &[]);
            made["place"] = json!(place);
            support::commit_on(&kit, OTHER, "v1.ProposalMade", made).await;

            let listed = proposals(&mut host, false).await.unwrap();
            let words = format!(
                "proposal {second} covers {ROLLWAY}, which proposal {first} covers and which waits"
            );
            assert_eq!(
                listed.text(),flat(&format!(
                    "{first}   waiting   {ROLLWAY}   adds 0, changes 0, moves 0, drops 0   due: asked, the move of the drive from crew\n\
                     \n\
                     passed over\n\
                     \x20 2   v1.ProposalMade   proposal {second}   by place {place}   on host {OTHER}\n\
                     \x20     repository-waits: {words}\n"
                )));
            assert_eq!(listed.json["proposals"].as_array().unwrap().len(), 1);
            assert_eq!(listed.json["proposals"][0]["proposal"], json!(first));
            assert_eq!(
                listed.json["passed_over"],
                json!([{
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
                }])
            );
        });
    }

    /// The store passed over a second answer of an approved proposal: the
    /// list gives no act passed over, and the list of all gives that answer
    /// under `proposal-not-waiting`.
    #[test]
    fn an_answer_passed_over_on_an_answered_proposal() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (approved, bolt) = (id(0xa1), id(0xb1));
            support::approved(
                &host,
                approved.clone(),
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&id(0xc1), Some(&bolt), "first", &[])],
            )
            .await;
            let dropped = json!({
                "proposal": approved,
                "answer": "dropped",
                "changes": 0,
                "units": [],
                "notes": "",
                "signature": SIGNATURE,
                "at": AT,
            });
            support::commit_on(&kit, OTHER, "v1.ProposalAnswered", dropped).await;

            let listed = proposals(&mut host, false).await.unwrap();
            assert_eq!(listed.text(), flat("no proposal waits\n"));
            assert_eq!(listed.json["passed_over"], json!([]));

            let all = proposals(&mut host, true).await.unwrap();
            let over = all.json["passed_over"].as_array().unwrap();
            assert_eq!(over.len(), 1, "{over:?}");
            assert_eq!(over[0]["number"], 3);
            assert_eq!(over[0]["event"], "v1.ProposalAnswered");
            assert_eq!(over[0]["proposal"], json!(approved));
            assert_eq!(over[0]["rule"], "proposal-not-waiting");
            assert_eq!(over[0]["client"], OTHER);
            assert!(
                all.text().contains(&flat(&format!(
                    "\npassed over\n  3   v1.ProposalAnswered   proposal {approved}   by a signature that names no key   on host {OTHER}\n      proposal-not-waiting: "
                ))),
                "{}",
                all.text()
            );
        });
    }

    /// A waiting proposal of member B's part, sent back, and member A's
    /// part, approved after it: the list gives its parts as A approved and B sent
    /// back, and its JSON gives `parts` as A `approved` and B `sent-back`.
    #[test]
    fn a_proposal_of_two_parts() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (ada, sam) = (
                "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40",
                "mbr-7a2c6e1b-8d40-4e8b-9f3d-0b6f4d2e5c1a",
            );
            let (proposal, bolt) = (id(0xa1), id(0xb1));
            support::made(
                &host,
                &proposal,
                &[made_bolt(&bolt, "the-bolt")],
                &[
                    unit(&id(0xc1), Some(&bolt), "first", &[]),
                    unit(&id(0xc2), Some(&bolt), "second", &[]),
                ],
            )
            .await;
            support::write(
                &host,
                "v1.ProposalPartsSet",
                json!({
                    "proposal": proposal,
                    "change": 0,
                    "parts": [
                        {"owner": ada, "intents": [], "bolts": [bolt], "units": [id(0xc1)]},
                        {"owner": sam, "intents": [], "bolts": [bolt], "units": [id(0xc2)]},
                    ],
                    "at": AT,
                }),
            )
            .await;
            for (owner, answer, units) in [
                (sam, "sent-back", json!([])),
                (
                    ada,
                    "approved",
                    json!([{"unit": id(0xc1), "claims": [support::CLAIM]}]),
                ),
            ] {
                support::write(
                    &host,
                    "v1.ProposalPartAnswered",
                    json!({
                        "proposal": proposal,
                        "owner": owner,
                        "answer": answer,
                        "changes": 0,
                        "units": units,
                        "notes": "",
                        "signature": SIGNATURE,
                        "at": AT,
                    }),
                )
                .await;
            }

            let listed = proposals(&mut host, false).await.unwrap();
            assert!(
                listed.text().ends_with(&flat(&format!(
                    "   parts: {ada} approved, {sam} sent back\n"
                ))),
                "{}",
                listed.text()
            );
            let json = proposals(&mut host, false).await.unwrap().json;
            assert_eq!(
                json["proposals"][0]["parts"],
                json!([
                    {"owner": ada, "state": "approved"},
                    {"owner": sam, "state": "sent-back"},
                ])
            );
        });
    }

    #[test]
    fn no_proposal() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            assert_eq!(
                proposals(&mut host, false).await.unwrap().text(),
                flat("no proposal waits\n")
            );
            assert_eq!(
                proposals(&mut host, true).await.unwrap().text(),
                flat("no proposal is made\n")
            );
        });
    }
}
