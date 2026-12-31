//! `rollway approve --bolt`: an approver's approval of one head of a bolt,
//! signed on the host by their own key as a member's answer is, and
//! written as one `v1.BoltApproved`
//! (a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed;
//! an-approval-lets-through-only-the-artifact-it-names).
//!
//! In order, the approval reads the store and shuts it, names the bolt,
//! and finds the artifact: `--artifact`, a full commit id, else the head
//! that the bolt's branch has now, as flume gives it. It judges the
//! approval at the head that it read before any key is asked. It then
//! finds the key and checks its type, reads the member whom the host's
//! copy of the account's ledger holds the key for, the approval's
//! `approver`, and through the answer's own second step checks the whole
//! event as the store does at the commit, tells the key's holder the
//! bolt, its repository, the artifact and the member, has the key sign,
//! and checks the signature, with no store open meanwhile
//! (a-rollway-command-opens-its-store-only-to-read-or-write-it;
//! rollway-signs-with-the-key-that-timber-names). It writes
//! `v1.BoltApproved`, which the rules judge again at the head. On a drive
//! with no cloud it then starts the drive's run in the background, which
//! asks for the merge, as an answer does ([`super::answer`]).

use std::path::Path;

use livestore_schema::Event as _;
use rollway_rules::act::Approve;
use rollway_rules::signed::made;
use rollway_rules::{judge, Act};
use serde_json::json;
use weir_terminal::{Page, Weight, Words};

use super::amendments;
use super::bolts::head_to_approve;
use super::idle::Idle;
use super::starts::Starts;
use super::watch::Written;
use super::{
    bolt_named, moment, next_command, signing, time_of_day, waits_for_cloud, Answer, Host, Refused,
    PLAN,
};
use crate::events::v1;
use crate::ledger;
use crate::pages;
use crate::sign;
use crate::store::drive_store::Reached;

/// Approves one head of the bolt that `given` names, of `repository` where
/// one is given: the commit `artifact`, else the head that the bolt's branch
/// has now, signed by the key `key`, else by the key that timber names.
pub async fn approve(
    host: &mut Host,
    given: &str,
    artifact: Option<&str>,
    repository: Option<&str>,
    key: Option<&Path>,
) -> Result<Written, Refused> {
    if let Some(idle) = Idle::read(host).await? {
        idle.tell(host);
    }
    let read = host
        .store
        .reading_to_sign(|reading| {
            let head = reading.head()?;
            let standing = &head.standing;
            let bolt = match bolt_named(standing, given, repository) {
                Ok(bolt) => bolt,
                Err(refused) => return Ok(Err(refused)),
            };
            let units: Vec<&str> = standing
                .plan
                .units
                .iter()
                .filter(|unit| unit.bolt.as_deref() == Some(bolt.bolt.as_str()))
                .map(|unit| unit.id.as_str())
                .collect();
            let has_landed = reading.landed(&units)?.is_some();
            Ok(Ok((head, bolt, has_landed, reading.runs()?)))
        })
        .await
        .map_err(Refused::Words)?;
    let (head, bolt, has_landed, runs) = read?;
    let standing = &head.standing;
    let (artifact, from) = match (artifact, has_landed) {
        (Some(artifact), _) if is_commit(artifact) => (
            artifact.to_owned(),
            "the head that --artifact gives".to_owned(),
        ),
        (Some(artifact), _) => {
            return Err(Refused::InvalidInput(format!(
                "the artifact {artifact:?} is no full commit id: 40 or 64 lowercase hexadecimal digits"
            )));
        }
        (None, true) => head_to_approve(host, &bolt, &runs).map_err(Refused::Words)?,
        (None, false) => {
            return Err(Refused::Words(format!(
                "no unit of bolt {} ({}) has merged, so no head is known: give --artifact <commit>",
                bolt.bolt, bolt.name
            )));
        }
    };
    judge(
        &mut standing.clone(),
        &Act::Approve(Approve {
            bolt: bolt.bolt.clone(),
            artifact: artifact.clone(),
            approver: String::new(),
        }),
    )?;

    let signer = signing::signer(host, key, "the approval").await?;
    let approver = ledger::member(
        &*host.store.ledger().await,
        signer.public_key(),
        "no approval is signed",
    )
    .map_err(Refused::Words)?;
    let now = (host.clock)();
    let own = json!({
        "bolt": bolt.bolt,
        "artifact": artifact,
        "approver": approver,
        "at": moment(now),
    });
    let maker = head.acts.maker(Some(signer.public_key()));
    let args = made(standing, "BoltApproved", own, &maker).map_err(Refused::Words)?;
    let fingerprint = sign::fingerprint(signer.public_key());
    let known = amendments::known(host, standing).await?;
    let starts = Starts::of(host, (&known.standing, &known.standing), None);
    let mut told = Page::new();
    starts.ask(&mut told);
    told.push(Words::new(
        Weight::Plain,
        format!(
            "This approves bolt {} ({}) of {} at {artifact}, {from}, as {approver}. The key {fingerprint} signs it now.",
            bolt.name, bolt.bolt, bolt.repository
        ),
    ));
    let approved = (v1::BoltApproved::NAME, args);
    let touch = signing::asks_touch(signer.public_key());
    let told: Vec<Page> = [told].into_iter().chain(touch).collect();
    let event = signing::signed(
        host,
        signer.as_ref(),
        &head,
        &[],
        approved,
        &told,
        "the approval",
    )?;
    let reached = host.store.write(&event).await?;
    let mut args = event.args();
    args["key"] = json!(fingerprint);
    signing::put_touch(&mut args, signer.public_key());
    if reached == Reached::Waits {
        let act = format!(
            "The approval of the bolt {} at {}, of {},",
            bolt.name,
            &artifact[..7],
            time_of_day(now, host.offset)
        );
        let next = next_command(host, PLAN);
        return Ok(Written::alone(waits_for_cloud(&act, next, args)));
    }
    args["from_before"] = starts.json();
    let yes = format!(
        "Approved, signed at {}. The bolt {} can land at {}.",
        time_of_day(now, host.offset),
        bolt.name,
        &artifact[..7]
    );
    let yes = match starts.not_yet() {
        Some(not_yet) => format!("{yes} {not_yet}"),
        None => yes,
    };
    let answer = Answer::new(pages::plain(&yes), args);
    // On a drive with the cloud the broker asks for the merge.
    if host.store.syncing().is_some() {
        return Ok(Written::alone(answer));
    }
    Ok(Written::begun(host, answer).await)
}

/// Whether `text` is a full commit id: 40 or 64 lowercase hexadecimal
/// digits, as sluice names a commit.
fn is_commit(text: &str) -> bool {
    matches!(text.len(), 40 | 64) && text.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::rc::Rc;

    use rollway_rules::{Approval, Rule};
    use serde_json::{json, Value};
    use ssh_key::{PublicKey, SshSig};
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::follow::world::{Step, World};
    use crate::commands::support::flat;
    use crate::commands::support::{self, id, made_bolt, unit, AT, PLACE, ROLLWAY};
    use crate::commands::Outcome;
    use crate::flume;
    use crate::sign::fingerprint;
    use crate::sign::soft::{Made, SoftKeys, ABSENT};

    /// A head of the bolt, a full commit id.
    const HEAD: &str = "4e1f0a29c0de4e1f0a29c0de4e1f0a29c0de4e1f";

    /// The approval of a command that returns.
    async fn approve(
        host: &mut Host,
        given: &str,
        artifact: Option<&str>,
        repository: Option<&str>,
        key: Option<&Path>,
    ) -> Outcome {
        let written = super::approve(host, given, artifact, repository, key).await;
        written.map(|written| written.returned(host))
    }

    /// The host of a test with a security key made in software, which the
    /// host's copy of the ledger holds for `member-7f3a`, the keys, the
    /// key's path and its public half.
    fn host_with_key(kit: &Kit) -> (Host, SoftKeys, PathBuf, PublicKey) {
        let mut host = support::host(kit, "");
        let keys = SoftKeys::default();
        let path = kit.state().join("id_ed25519_sk");
        let key = keys.make(&path, Made::Ed25519Sk);
        host.keys = Box::new(keys.clone());
        support::by_ledger(&mut host, &[(key.clone(), "member-7f3a")]);
        (host, keys, path, key)
    }

    /// Makes and approves a proposal that makes the open bolt `0xb1` of
    /// `ROLLWAY`, `the-bolt`, with the units `0xc1` and `0xc2`, and sets it
    /// `policy` where one is given.
    async fn the_bolt(host: &Host, policy: Option<&str>) -> String {
        let bolt = id(0xb1);
        support::approved(
            host,
            id(0xa1),
            &[made_bolt(&bolt, "the-bolt")],
            &[
                unit(&id(0xc1), Some(&bolt), "first", &[]),
                unit(&id(0xc2), Some(&bolt), "second", &[]),
            ],
        )
        .await;
        if let Some(policy) = policy {
            support::write(
                host,
                "v1.BoltPolicySet",
                json!({"bolt": bolt, "policy": policy, "by": PLACE, "at": AT}),
            )
            .await;
        }
        bolt
    }

    /// The arguments of the last `v1.BoltApproved` of `bolt` that the
    /// store's log holds.
    async fn approved(host: &Host, bolt: &str) -> Option<Value> {
        host.store
            .reading(|reading| reading.event(v1::BoltApproved::NAME, "bolt", bolt))
            .await
            .unwrap()
    }

    /// The words of a refusal that is not the rules', of any kind.
    fn words(refused: Refused) -> String {
        let (Refused::Words(words)
        | Refused::InvalidInput(words)
        | Refused::NotFound { words, .. }
        | Refused::Ambiguous { words, .. }) = refused
        else {
            panic!("{refused:?}");
        };
        words
    }

    /// The host's copy of the ledger holds the approver's key for
    /// `member-7f3a`, and a manual bolt is approved with `--artifact` of a
    /// full commit id: the store holds one `v1.BoltApproved` of the bolt
    /// with that artifact and the approver `member-7f3a`, and the plan
    /// holds the bolt approved at that artifact by `member-7f3a`.
    #[test]
    fn a_manual_bolt_approved_at_a_head() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path, key) = host_with_key(&kit);
            let bolt = the_bolt(&host, Some("manual")).await;
            let warned = support::warned(&mut host);
            let answer = approve(&mut host, "the-bolt", Some(HEAD), None, Some(&path))
                .await
                .unwrap();
            assert_eq!(
                warned.take(),
                "Nothing runs on this drive, and 2 units wait for it. \
                 Start it: rollway run --follow\n"
            );
            assert_eq!(
                answer.text(),
                flat(
                    "Approved, signed at 9:00 AM UTC. The bolt the-bolt can land at 4e1f0a2.\n\
                 See it: rollway run --follow\n"
                )
            );
            assert_eq!(answer.json["key"], fingerprint(&key));
            assert_eq!(answer.json["next"], json!(["rollway run --follow"]));
            let args = approved(&host, &bolt).await.unwrap();
            assert_eq!(args["artifact"], HEAD);
            assert_eq!(args["approver"], "member-7f3a");
            assert_eq!(args["format"], "rollway-act/1");
            assert_eq!(args["act"], "BoltApproved");
            assert_eq!(args["drive"], "local");
            assert_eq!(args["read_up_to"]["number"], 3);
            assert_eq!(args["signers_last_act"], Value::Null);
            assert_eq!(args["at"], support::NOW);
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(
                standing.plan.bolt(&bolt).unwrap().approvals,
                [Approval {
                    artifact: HEAD.to_owned(),
                    approver: "member-7f3a".to_owned(),
                }]
            );
            assert_eq!(keys.signatures(), 1);
        });
    }

    /// The merge of a bolt is work under way, so its approval stands during a join, and
    /// it says that the units approved before do not start with it.
    #[test]
    fn joining_starts_no_unit_with_an_approval() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path, _) = host_with_key(&kit);
            the_bolt(&host, Some("manual")).await;
            support::new_work(&mut host, support::joining());
            let given = (Some(HEAD), None, Some(path.as_path()));
            let answer = approve(&mut host, "the-bolt", given.0, given.1, given.2).await;
            let answer = answer.unwrap();
            let says = "Nothing new starts yet: this drive is joining a cloud since 8:15 AM UTC.";
            let line = format!("The bolt the-bolt can land at 4e1f0a2. {says} See it:");
            assert!(answer.text().contains(&line), "{}", answer.text());
            assert_eq!(answer.json["from_before"], json!([]));
            let told = flat(&keys.told());
            assert!(told.starts_with(says), "{told}");
            assert!(!told.contains("also starts"), "{told}");
        });
    }

    /// An approval starts one run, for its own yes, after its event; one
    /// that does not start is said, and the approval stands; and beside the
    /// cloud none is started.
    #[test]
    fn an_approval_starts_the_run() {
        for (fails, has_cloud) in [(false, false), (true, false), (false, true)] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, _, path, _) = host_with_key(&kit);
                the_bolt(&host, Some("manual")).await;
                let begun: Rc<RefCell<Vec<i64>>> = Rc::default();
                let kept = Rc::clone(&begun);
                host.begin = Box::new(move |yes| {
                    kept.borrow_mut().push(yes);
                    if fails {
                        return Err("no program".to_owned());
                    }
                    Ok(())
                });
                let _cloud = if has_cloud {
                    Some(support::with_the_cloud(&kit, &mut host).await)
                } else {
                    None
                };
                let written = super::approve(&mut host, "the-bolt", Some(HEAD), None, Some(&path));
                let written = written.await.unwrap();
                assert_eq!(
                    written.run.as_ref().map(|yes| yes.number),
                    (!fails && !has_cloud).then_some(4)
                );
                assert_eq!(begun.take(), if has_cloud { vec![] } else { vec![4] });
                let text = written.returned(&host).text();
                assert_eq!(
                    text.contains("Nothing started: no program."),
                    fails,
                    "{text}"
                );
                assert_eq!(text.contains("rollway run --follow"), !has_cloud, "{text}");
            });
        }
    }

    /// The key's holder reads each unit that was approved before and never
    /// started, as the run that the approval starts takes it up.
    #[test]
    fn an_approval_names_the_earlier_units_that_it_starts() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path, _) = host_with_key(&kit);
            the_bolt(&host, Some("manual")).await;
            let approved = approve(&mut host, "the-bolt", Some(HEAD), None, Some(&path));
            let approved = approved.await.unwrap();
            let told = flat(&keys.told());
            let also = "This also starts 2 units that you approved before: first, second.\n";
            assert!(
                told.starts_with(&flat(&format!("{also}This approves"))),
                "{told}"
            );
            assert_eq!(approved.json["from_before"][0]["name"], "first");
        });
    }

    /// No `--artifact`, and main taken in after the bolt's units merged: the
    /// approval's artifact is the head that the branch has now, and the key's
    /// holder is told so. Where flume does not say it, or main is being taken
    /// in, no key is asked.
    #[test]
    fn the_head_that_the_branch_has_now() {
        kit::run(Setup::default(), |kit| async move {
            const FIRST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
            const SECOND: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
            let (mut host, keys, path, _) = host_with_key(&kit);
            let world = World::default();
            host.run = Box::new(world.clone());
            let bolt = the_bolt(&host, Some("manual")).await;
            for (place, commit) in [("change--first", FIRST), ("change--second", SECOND)] {
                world.goes(place, &[Step::Lands(commit)]);
            }
            crate::commands::run::run(&mut host, None).await.unwrap();
            for place in ["change--first", "change--second"] {
                let _ = flume::status(&world, "/clones/rollway".as_ref(), place);
            }
            crate::commands::run::run(&mut host, None).await.unwrap();

            world.0.lock().unwrap().no_head = true;
            let refused = approve(&mut host, "the-bolt", None, None, Some(&path));
            let refused = words(refused.await.unwrap_err());
            assert!(refused.contains("--artifact"), "{refused}");
            assert_eq!(keys.asked(), []);

            // Main is taken in for the first time, where the branch still
            // stands at its last landing, or once more: the head moves in a
            // moment.
            for (number, head) in [(1, SECOND), (2, HEAD)] {
                {
                    let mut state = world.0.lock().unwrap();
                    state.no_head = false;
                    state.head = Some(head);
                    state.take = json!({"number": number, "state": "open"});
                }
                let refused = approve(&mut host, "the-bolt", None, None, Some(&path));
                let refused = words(refused.await.unwrap_err());
                assert!(refused.contains("main is being taken into"), "{refused}");
                assert!(refused.contains("approve the bolt after it"), "{refused}");
                assert!(!refused.contains("--artifact"), "{refused}");
                assert_eq!(keys.asked(), []);
                assert_eq!(approved(&host, &bolt).await, None);
            }

            {
                let mut state = world.0.lock().unwrap();
                state.no_head = false;
                state.takes_main(HEAD);
            }
            approve(&mut host, "the-bolt", None, None, Some(&path))
                .await
                .unwrap();
            let args = approved(&host, &bolt).await.unwrap();
            assert_eq!(args["artifact"], HEAD);
            let told = flat(&keys.told());
            assert!(told.contains("where its branch stands now"), "{told}");
        });
    }

    /// No `--artifact`, and none of the bolt's units has merged: refused
    /// naming `--artifact`, no key is asked, and nothing is written.
    #[test]
    fn no_head_known() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path, _) = host_with_key(&kit);
            the_bolt(&host, Some("manual")).await;
            let before = support::logged(&kit).await;
            let words = words(
                approve(&mut host, "the-bolt", None, None, Some(&path))
                    .await
                    .unwrap_err(),
            );
            assert!(words.contains("--artifact"), "{words}");
            assert_eq!(keys.asked(), []);
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// An artifact that is no full commit id is of kind `invalid_input`,
    /// with no command that helps.
    #[test]
    fn an_artifact_of_no_commits_form_is_invalid_input() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path, _) = host_with_key(&kit);
            the_bolt(&host, Some("manual")).await;
            let outcome = approve(&mut host, "the-bolt", Some("4e1f0a2"), None, Some(&path)).await;
            assert_eq!(
                support::kind(outcome),
                ("invalid_input".to_owned(), json!([]))
            );
        });
    }

    /// `--artifact 4e1f0a2`: refused naming `4e1f0a2` and the form of a
    /// full commit id, no key is asked, and nothing is written.
    #[test]
    fn a_short_commit_id() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path, _) = host_with_key(&kit);
            the_bolt(&host, Some("manual")).await;
            let before = support::logged(&kit).await;
            let words = words(
                approve(&mut host, "the-bolt", Some("4e1f0a2"), None, Some(&path))
                    .await
                    .unwrap_err(),
            );
            assert!(words.contains("\"4e1f0a2\""), "{words}");
            assert!(
                words.contains("40 or 64 lowercase hexadecimal digits"),
                "{words}"
            );
            assert_eq!(keys.asked(), []);
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// An approval of a bolt whose policy is auto: refused under
    /// `bolt-auto`, no key is asked, and the store holds the events that it
    /// held.
    #[test]
    fn an_approval_of_an_auto_bolt() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path, _) = host_with_key(&kit);
            the_bolt(&host, Some("auto")).await;
            let before = support::logged(&kit).await;
            let refused = approve(&mut host, "the-bolt", Some(HEAD), None, Some(&path))
                .await
                .unwrap_err();
            assert!(
                matches!(&refused, Refused::Rules(refusal) if refusal.rule == Rule::BoltAuto),
                "{refused:?}"
            );
            assert_eq!(keys.asked(), []);
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// An approval signed by a security key made in software: the event's
    /// signature verifies by that key, in the namespace `rollway`, over the
    /// RFC 8785 JSON of the event's arguments without `signature`, and the
    /// key's holder was told the bolt's name, its repository, the artifact
    /// and the member.
    #[test]
    fn the_bytes_that_are_signed() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path, key) = host_with_key(&kit);
            let bolt = the_bolt(&host, None).await;
            approve(&mut host, &bolt, Some(HEAD), None, Some(&path))
                .await
                .unwrap();
            let args = approved(&host, &bolt).await.unwrap();
            let mut unsigned = args.clone();
            unsigned.as_object_mut().unwrap().remove("signature");
            let bytes = serde_json_canonicalizer::to_vec(&unsigned).unwrap();
            let signature = SshSig::from_pem(args["signature"].as_str().unwrap()).unwrap();
            assert_eq!(signature.namespace(), "rollway");
            key.verify("rollway", &bytes, &signature).unwrap();
            let told = flat(&keys.told());
            assert!(told.ends_with("Touch your key to sign it."), "{told}");
            for named in ["the-bolt", ROLLWAY, HEAD, "member-7f3a"] {
                assert!(told.contains(&flat(named)), "{named}: {told}");
            }
        });
    }

    /// `--key` naming a key whose public half is of the type `ssh-ed25519`:
    /// refused naming `ssh-ed25519`, no signature is made, and nothing is
    /// written.
    #[test]
    fn a_key_that_is_no_security_key() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, _, _) = host_with_key(&kit);
            let path = kit.state().join("id_ed25519");
            keys.make(&path, Made::Plain);
            the_bolt(&host, Some("manual")).await;
            let before = support::logged(&kit).await;
            let words = words(
                approve(&mut host, "the-bolt", Some(HEAD), None, Some(&path))
                    .await
                    .unwrap_err(),
            );
            assert!(words.contains("ssh-ed25519 signs"), "{words}");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// The key signs with its user-presence flag unset: refused saying that
    /// the signature does not show its person present, and nothing is
    /// written.
    #[test]
    fn a_signature_with_no_user_presence_flag() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path, _) = host_with_key(&kit);
            keys.set_flags(&path, ABSENT);
            the_bolt(&host, Some("manual")).await;
            let before = support::logged(&kit).await;
            let words = words(
                approve(&mut host, "the-bolt", Some(HEAD), None, Some(&path))
                    .await
                    .unwrap_err(),
            );
            assert!(
                words.contains("does not show its person present"),
                "{words}"
            );
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// A manual bolt approved with a key that the host's copy of the ledger
    /// holds for no member: refused naming the key's fingerprint, no key is
    /// asked to sign, and nothing is written.
    #[test]
    fn a_key_the_ledger_holds_for_no_member() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path, key) = host_with_key(&kit);
            support::by_ledger(&mut host, &[]);
            the_bolt(&host, Some("manual")).await;
            let before = support::logged(&kit).await;
            let words = words(
                approve(&mut host, "the-bolt", Some(HEAD), None, Some(&path))
                    .await
                    .unwrap_err(),
            );
            assert!(words.contains(&fingerprint(&key)), "{words}");
            assert!(words.contains("for no member"), "{words}");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, before);
        });
    }
}
