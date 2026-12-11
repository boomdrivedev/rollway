//! `rollway approve`, `rollway send-back` and `rollway drop`: a member's
//! answer to a waiting proposal, signed on the host by their security key
//! (a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key;
//! a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom).
//!
//! The answer reads the store and shuts it, names the proposal, and judges
//! the act against the standing before any key is asked. It then finds the
//! key, checks its type, tells the member what the answer takes, and has
//! the key sign the RFC 8785 JSON of the event's arguments without
//! `signature`, with no store open while the key waits for its touch
//! (a-rollway-command-opens-its-store-only-to-read-or-write-it). It checks
//! the signature, and writes `v1.ProposalAnswered`, which the rules judge
//! again at the head. The answer reads the changes up to the last that the
//! member was told, so a change that arrives after the read is no part of
//! a yes.

use std::path::Path;

use rollway_rules::act::{Answer as Given, AnswerProposal};
use rollway_rules::{judge, Act};
use serde_json::json;

use super::proposals::own;
use super::{moment, named, Answer, Host, Outcome, Refused};
use crate::events::Event;
use crate::settings;
use crate::sheet;
use crate::sign::{self, Key};
use crate::store::drive_store::WriteError;

/// A member's answer, as its command names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answering {
    Approve,
    SendBack,
    Drop,
}

impl Answering {
    fn given(self) -> Given {
        match self {
            Answering::Approve => Given::Approved,
            Answering::SendBack => Given::SentBack,
            Answering::Drop => Given::Dropped,
        }
    }

    /// The answer's word in the event, and what it does in words.
    fn words(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Answering::Approve => ("approved", "approves", "is approved"),
            Answering::SendBack => ("sent-back", "sends back", "is sent back"),
            Answering::Drop => ("dropped", "drops", "is dropped"),
        }
    }
}

/// Answers the proposal that `given` names as `answering`, with the notes
/// `notes`, signed by the key `key`, else by the key of Rollway's settings.
pub async fn answer(
    host: &mut Host,
    answering: Answering,
    given: &str,
    notes: Option<&str>,
    key: Option<&Path>,
) -> Outcome {
    let read = host
        .store
        .reading(|reading| {
            let standing = reading.standing()?;
            let id = match named(&standing, given, &[]) {
                Ok(id) => id,
                Err(refused) => return Ok(Err(refused)),
            };
            let columns = own(&reading.proposals()?, &id);
            Ok(Ok((standing, id, columns)))
        })
        .await
        .map_err(Refused::Words)?;
    let (standing, id, columns) = read?;
    let proposal = standing
        .proposal(&id)
        .ok_or_else(|| Refused::Words(format!("no proposal {id} is made")))?;
    let changes = proposal.last_change();
    let units = match answering {
        Answering::Approve => standing.yes_units(&id, changes).unwrap_or_default(),
        Answering::SendBack | Answering::Drop => Vec::new(),
    };
    let act = Act::Answer(AnswerProposal {
        proposal: id.clone(),
        answer: answering.given(),
        changes,
        units: units.clone(),
    });
    judge(&mut standing.clone(), &act)?;

    let key = match key {
        Some(path) => Key {
            path: path.to_path_buf(),
            askpass: None,
        },
        None => settings::key(&host.vars)
            .map_err(Refused::Words)?
            .ok_or_else(|| {
                let file = settings::path(&host.vars).map_or_else(
                    || "$XDG_CONFIG_HOME/rollway/config.toml".to_owned(),
                    |file| file.display().to_string(),
                );
                Refused::Words(format!(
                    "no key signs the answer: give --key <key>, or name key.path in Rollway's settings {file}"
                ))
            })?,
    };
    let signer = host.keys.signer(&key).map_err(Refused::Words)?;
    sign::check_key_type(signer.public_key()).map_err(Refused::Words)?;

    let (word, does, done) = answering.words();
    let notes = notes.unwrap_or_default();
    let mut args = json!({
        "proposal": id,
        "answer": word,
        "changes": changes,
        "units": units,
        "notes": notes,
        "at": moment((host.clock)()),
    });
    let signed = sign::signed_bytes(&args).map_err(Refused::Words)?;
    let fingerprint = sign::fingerprint(signer.public_key());
    let sheet = sheet::drawn(&standing, &id, &columns, None, &[], "")
        .map(|sheet| sheet.text)
        .unwrap_or_default();
    signer.tell(&format!(
        "{sheet}\nThis {does} proposal {id}, reading its changes up to {changes}, and makes or changes {} units. The key {fingerprint} signs it now.\n",
        units.len()
    ));
    let signature = signer.sign(&signed).map_err(Refused::Words)?;
    sign::verify(signer.public_key(), &signed, &signature)
        .map_err(|why| Refused::Words(format!("the answer is not written: {why}")))?;
    args["signature"] = json!(signature);
    let event = Event::read("v1.ProposalAnswered", args.clone())
        .map_err(|refused| Refused::Words(format!("the answer is refused: {refused}")))?;
    host.store
        .write(&event)
        .await
        .map_err(|error| match error {
            WriteError::Refused(refusal) => Refused::Rules(refusal),
            WriteError::Failed(words) => Refused::Words(words),
        })?;
    args["key"] = json!(fingerprint);
    Ok(Answer {
        text: format!(
            "proposal {id} {done}, reading its changes up to {changes}, signed by {fingerprint}\n"
        ),
        json: args,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use rollway_rules::{BoltState, Rule, UnitState};
    use serde_json::{json, Value};
    use ssh_key::{PublicKey, SshSig};
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::support::{self, id, made_bolt, unit, AT, PLACE, SIGNATURE};
    use crate::commands::Vars;
    use crate::sign::soft::{Made, SoftKeys, ABSENT};
    use crate::sign::SshKeygen;

    /// The host of a test with keys made in software, and the path of a
    /// security key among them.
    fn host_with_key(kit: &Kit) -> (Host, SoftKeys, PathBuf) {
        let mut host = support::host(kit, "");
        let keys = SoftKeys::default();
        let path = kit.state().join("id_ed25519_sk");
        keys.make(&path, Made::SecurityKey);
        host.keys = Box::new(keys.clone());
        (host, keys, path)
    }

    /// Makes the waiting proposal `0xa1`, which makes the bolt `0xb1` with
    /// the units `0xc1` and `0xc2`.
    async fn waiting(host: &Host) -> String {
        let (proposal, bolt) = (id(0xa1), id(0xb1));
        support::made(
            host,
            &proposal,
            &[made_bolt(&bolt, "the-bolt")],
            &[
                unit(&id(0xc1), Some(&bolt), "first", &[]),
                unit(&id(0xc2), Some(&bolt), "second", &[]),
            ],
        )
        .await;
        proposal
    }

    /// The arguments of the `v1.ProposalAnswered` of `proposal` that the
    /// store's log holds.
    async fn answered(host: &Host, proposal: &str) -> Option<Value> {
        host.store
            .reading(|reading| reading.event("v1.ProposalAnswered", "proposal", proposal))
            .await
            .unwrap()
    }

    /// A yes with `--notes "Yes."`: the store holds one
    /// `v1.ProposalAnswered`, approved, reading the proposal's last change,
    /// with the notes, and the plan holds the bolt open with its two units
    /// queued.
    #[test]
    fn a_yes() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let answer = answer(
                &mut host,
                Answering::Approve,
                &proposal,
                Some("Yes."),
                Some(&path),
            )
            .await
            .unwrap();
            assert_eq!(answer.json["answer"], "approved");
            assert_eq!(
                support::logged(&kit).await,
                ["v1.ProposalMade", "v1.ProposalAnswered"]
            );
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["answer"], "approved");
            assert_eq!(args["changes"], 0);
            assert_eq!(args["notes"], "Yes.");
            assert_eq!(args["at"], support::NOW);
            let (standing, _) = host.store.read().await.unwrap();
            let bolt = standing.plan.bolt(&id(0xb1)).unwrap();
            assert_eq!(bolt.state, BoltState::Open);
            let states: Vec<UnitState> =
                standing.plan.units.iter().map(|unit| unit.state).collect();
            assert_eq!(states, [UnitState::Queued, UnitState::Queued]);
            assert_eq!(keys.signatures(), 1);
            assert!(keys
                .told()
                .contains(&format!("This approves proposal {proposal}")));
        });
    }

    /// A send back: the store holds one `v1.ProposalAnswered`, sent back,
    /// naming no unit, and the plan stands as it stood.
    #[test]
    fn a_proposal_sent_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let (before, _) = host.store.read().await.unwrap();
            answer(&mut host, Answering::SendBack, &proposal, None, Some(&path))
                .await
                .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["answer"], "sent-back");
            assert_eq!(args["units"], json!([]));
            assert_eq!(args["notes"], "");
            let (after, _) = host.store.read().await.unwrap();
            assert_eq!(after.plan, before.plan);
            assert!(!after.proposals[0].waits());
        });
    }

    /// A proposal adds two units, each naming a claim, then a change sets
    /// one unit's points: the yes reads that change and names both units,
    /// each with its claim at the version that the proposal gives it.
    #[test]
    fn a_yes_after_a_change() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let change = json!({
                "proposal": proposal,
                "number": 1,
                "change": {"act": "points", "unit": id(0xc2), "points": 8},
                "place": PLACE,
                "signature": null,
                "at": AT,
            });
            support::write(&host, "v1.ProposalChanged", change).await;
            answer(
                &mut host,
                Answering::Approve,
                &proposal[..31],
                None,
                Some(&path),
            )
            .await
            .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["changes"], 1);
            assert_eq!(
                args["units"],
                json!([
                    {"unit": id(0xc1), "claims": [support::CLAIM]},
                    {"unit": id(0xc2), "claims": [support::CLAIM]},
                ])
            );
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.plan.unit(&id(0xc2)).unwrap().points, 8);
        });
    }

    /// An approve of a proposal that a member dropped: refused under
    /// `proposal-not-waiting`, no key is asked, and the store holds the
    /// events that it held.
    #[test]
    fn an_answer_to_an_answered_proposal() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let dropped = json!({
                "proposal": proposal,
                "answer": "dropped",
                "changes": 0,
                "units": [],
                "notes": "",
                "signature": SIGNATURE,
                "at": AT,
            });
            support::write(&host, "v1.ProposalAnswered", dropped).await;
            let refused = answer(&mut host, Answering::Approve, &proposal, None, Some(&path))
                .await
                .unwrap_err();
            assert!(
                matches!(&refused, Refused::Rules(refusal) if refusal.rule == Rule::ProposalNotWaiting),
                "{refused:?}"
            );
            assert_eq!(keys.asked(), []);
            assert_eq!(keys.signatures(), 0);
            assert_eq!(
                support::logged(&kit).await,
                ["v1.ProposalMade", "v1.ProposalAnswered"]
            );
        });
    }

    /// An approve signed by a security key made in software: the event's
    /// signature verifies by that key, in the namespace `rollway`, over the
    /// RFC 8785 JSON of the event's arguments without `signature`.
    #[test]
    fn the_bytes_that_are_signed() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let path = kit.state().join("id_ed25519_sk");
            let key: PublicKey = keys.make(&path, Made::SecurityKey);
            host.keys = Box::new(keys.clone());
            let proposal = waiting(&host).await;
            answer(&mut host, Answering::Approve, &proposal, None, Some(&path))
                .await
                .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            let mut unsigned = args.clone();
            unsigned.as_object_mut().unwrap().remove("signature");
            let bytes = serde_json_canonicalizer::to_vec(&unsigned).unwrap();
            let signature = SshSig::from_pem(args["signature"].as_str().unwrap()).unwrap();
            assert_eq!(signature.namespace(), "rollway");
            key.verify("rollway", &bytes, &signature).unwrap();
            assert_eq!(
                sign::verify(&key, &bytes, args["signature"].as_str().unwrap()),
                Ok(())
            );
        });
    }

    /// No `--key`, with Rollway's settings naming the key
    /// `~/.ssh/id_ecdsa_sk` and the passphrase program `/bin/askpass`, and
    /// `HOME` set to `/h`: the signer is asked for `/h/.ssh/id_ecdsa_sk` with
    /// `/bin/askpass`, which `ssh-keygen` gets as `SSH_ASKPASS`, with
    /// `SSH_ASKPASS_REQUIRE` set to `force`.
    #[test]
    fn the_key_and_its_passphrase_program_from_the_settings() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let config = kit.state().join("config");
            std::fs::create_dir_all(config.join("rollway")).unwrap();
            std::fs::write(
                config.join("rollway").join("config.toml"),
                "key = { path = \"~/.ssh/id_ecdsa_sk\", askpass = \"/bin/askpass\" }\n",
            )
            .unwrap();
            host.vars = Vars {
                home: Some(PathBuf::from("/h")),
                xdg_config_home: Some(config),
            };
            let keys = SoftKeys::default();
            keys.make(Path::new("/h/.ssh/id_ecdsa_sk"), Made::SecurityKey);
            host.keys = Box::new(keys.clone());
            let proposal = waiting(&host).await;
            answer(&mut host, Answering::Approve, &proposal, None, None)
                .await
                .unwrap();
            let asked = keys.asked();
            assert_eq!(
                asked,
                [Key {
                    path: PathBuf::from("/h/.ssh/id_ecdsa_sk"),
                    askpass: Some(PathBuf::from("/bin/askpass")),
                }]
            );
            let command = SshKeygen::default().command(&asked[0]);
            let arguments: Vec<&std::ffi::OsStr> = command.get_args().collect();
            assert_eq!(arguments.last().unwrap(), &"/h/.ssh/id_ecdsa_sk");
            let variables: Vec<_> = command.get_envs().collect();
            assert_eq!(
                variables,
                [
                    ("SSH_ASKPASS".as_ref(), Some("/bin/askpass".as_ref())),
                    ("SSH_ASKPASS_REQUIRE".as_ref(), Some("force".as_ref())),
                ]
            );
        });
    }

    /// No `--key`, and Rollway's settings name no key: refused naming
    /// `--key` and the settings file, and nothing is written.
    #[test]
    fn no_key() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, _) = host_with_key(&kit);
            host.vars = Vars {
                home: Some(PathBuf::from("/h")),
                xdg_config_home: None,
            };
            let proposal = waiting(&host).await;
            let refused = answer(&mut host, Answering::Approve, &proposal, None, None)
                .await
                .unwrap_err();
            let Refused::Words(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains("--key"), "{words}");
            assert!(words.contains("/h/.config/rollway/config.toml"), "{words}");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, ["v1.ProposalMade"]);
        });
    }

    /// `--key` naming a key whose public half is of the type `ssh-ed25519`:
    /// refused naming `ssh-ed25519`, no signature is made, and nothing is
    /// written.
    #[test]
    fn a_key_that_is_no_security_key() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let path = kit.state().join("id_ed25519");
            keys.make(&path, Made::Plain);
            host.keys = Box::new(keys.clone());
            let proposal = waiting(&host).await;
            let refused = answer(&mut host, Answering::Approve, &proposal, None, Some(&path))
                .await
                .unwrap_err();
            let Refused::Words(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains("ssh-ed25519 signs"), "{words}");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, ["v1.ProposalMade"]);
        });
    }

    /// The key signs with its user-presence flag unset: refused saying that
    /// the signature does not show the member present, and nothing is
    /// written.
    #[test]
    fn a_signature_with_no_user_presence_flag() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            keys.set_flags(&path, ABSENT);
            let proposal = waiting(&host).await;
            let refused = answer(&mut host, Answering::Approve, &proposal, None, Some(&path))
                .await
                .unwrap_err();
            let Refused::Words(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(
                words.contains("does not show its member present"),
                "{words}"
            );
            assert_eq!(keys.signatures(), 1);
            assert_eq!(support::logged(&kit).await, ["v1.ProposalMade"]);
        });
    }
}
