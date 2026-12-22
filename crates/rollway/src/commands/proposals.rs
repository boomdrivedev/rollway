//! `rollway proposals`: the proposals that wait, or with `--all` every
//! proposal, each answered one with its answer, and each with its parts,
//! each with its owner and its state
//! (a-proposal-takes-a-yes-for-each-owners-part).

use serde_json::json;

use super::{Answer, Host, Outcome, Refused};
use crate::sheet;
use crate::store::tables::ProposalColumns;

/// The proposals of the host's store that wait, or every one where `all`,
/// in the order of their ids: each with its id, its state, the
/// repositories that it covers, how many units it adds, changes, moves and
/// drops, why it is due, and its parts.
pub async fn proposals(host: &mut Host, all: bool) -> Outcome {
    let (standing, columns) = host
        .store
        .reading(|reading| Ok((reading.standing()?, reading.proposals()?)))
        .await
        .map_err(Refused::Words)?;
    let mut text = String::new();
    let mut listed = Vec::new();
    for proposal in &standing.proposals {
        if !all && !proposal.waits() {
            continue;
        }
        let line = sheet::listed(&standing, proposal, &own(&columns, &proposal.proposal));
        text.push_str(&line.text);
        listed.push(line.json);
    }
    if listed.is_empty() {
        text.push_str(if all {
            "no proposal is made\n"
        } else {
            "no proposal waits\n"
        });
    }
    Ok(Answer {
        text,
        json: json!({ "proposals": listed }),
    })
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
    use crate::commands::support::{self, id, made_bolt, unit, AT, SIGNATURE};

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

            let listed = proposals(&mut host, false).await.unwrap();
            assert_eq!(
                listed.text,
                format!(
                    "{waiting}   waiting   {}   adds 2, changes 0, moves 0, drops 0   due: asked, the move of the drive from crew   parts: no owner waiting\n",
                    support::ROLLWAY
                )
            );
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
                all.text.contains(&format!("{answered}   approved")),
                "{}",
                all.text
            );
        });
    }

    /// A waiting proposal of member A's part, approved, and member B's
    /// part, sent back: the list gives its parts as A approved and B sent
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
                "v5.ProposalPartsSet",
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
                (
                    ada,
                    "approved",
                    json!([{"unit": id(0xc1), "claims": [support::CLAIM]}]),
                ),
                (sam, "sent-back", json!([])),
            ] {
                support::write(
                    &host,
                    "v5.PartAnswered",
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
                listed
                    .text
                    .ends_with(&format!("   parts: {ada} approved, {sam} sent back\n")),
                "{}",
                listed.text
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
                proposals(&mut host, false).await.unwrap().text,
                "no proposal waits\n"
            );
            assert_eq!(
                proposals(&mut host, true).await.unwrap().text,
                "no proposal is made\n"
            );
        });
    }
}
