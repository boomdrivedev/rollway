//! `rollway bolt policy`: a bolt's promotion policy, `auto` or `manual`,
//! set by a member or by an agent with its place, and written as one
//! `v2.BoltPolicySet` with no signature, judged by the rules at the head
//! (a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed;
//! a-stores-gate-records-use-the-gates-words).
//!
//! On a drive with no cloud, `manual` takes back an ask for the bolt's merge
//! that stands, and says whether that came in time.
//!
//! The command reads the store and shuts it, names the bolt, and judges the
//! policy against the standing. Its `by` is the place of `--place`, else the
//! member whom the host's copy of the account's ledger holds the key of
//! Rollway's settings for. No key signs it, since `manual` only adds a
//! wait, so it takes no `--key`: a key that an option names on an act that
//! no key signs would be a person's word for who they are
//! (who-signed-is-read-from-the-key;
//! rollway-keeps-the-members-key-in-its-own-settings).

use livestore_schema::Event as _;
use rollway_rules::act::SetPolicy;
use rollway_rules::{judge, Act, Policy};
use serde_json::json;

use super::bolts::{self, TakenBack};
use super::{bolt_named, moment, Answer, Host, Outcome, Refused};
use crate::draft::is_id;
use crate::events::{v2, Event};
use crate::ledger;
use crate::settings;
use crate::sign::Signer;
use crate::store::drive_store::WriteError;

/// Sets the promotion policy of the bolt that `given` names, of
/// `repository` where one is given, to `policy`, set by the place `place`,
/// else by the member whom the host's copy of the ledger holds the key of
/// Rollway's settings for.
pub async fn policy(
    host: &mut Host,
    given: &str,
    policy: Policy,
    place: Option<&str>,
    repository: Option<&str>,
) -> Outcome {
    if let Some(place) = place {
        if !is_id(place) {
            return Err(Refused::InvalidInput(format!(
                "the place {place:?} is not 32 lowercase hexadecimal digits"
            )));
        }
    }
    let standing = host
        .store
        .reading(|reading| reading.judged().and_then(|()| reading.standing()))
        .await
        .map_err(Refused::Words)?;
    let bolt = bolt_named(&standing, given, repository)?;
    let act = Act::SetPolicy(SetPolicy {
        bolt: bolt.bolt.clone(),
        policy,
    });
    judge(&mut standing.clone(), &act)?;

    let by = match place {
        Some(place) => place.to_owned(),
        None => member(host).await?,
    };
    let word = match policy {
        Policy::Auto => "auto",
        Policy::Manual => "manual",
    };
    let args = json!({
        "bolt": bolt.bolt,
        "policy": word,
        "by": by,
        "at": moment((host.clock)()),
    });
    let event = Event::write(v2::BoltPolicySet::NAME, args.clone())
        .map_err(|refused| Refused::Words(format!("the policy is refused: {refused}")))?;
    host.store
        .write(&event)
        .await
        .map_err(|error| match error {
            WriteError::Refused { refusal, .. } => Refused::Rules(refusal),
            WriteError::Failed(words) => Refused::Words(words),
        })?;
    let mut answer = Answer {
        text: format!(
            "bolt {} of {}: policy {word}, set by {by}\n",
            bolt.name, bolt.repository
        ),
        json: json!({
            "bolt": bolt.bolt,
            "name": bolt.name,
            "repository": bolt.repository,
            "policy": word,
            "by": by,
            "at": args["at"],
        }),
    };
    if policy == Policy::Manual && host.store.syncing().is_none() {
        let taken = bolts::take_ask_back(host, &bolt).await;
        // The policy stands whatever flume answers.
        let taken = taken.unwrap_or_else(|why| Some(TakenBack::Cannot(why)));
        if let Some(taken) = taken {
            answer.text.push_str(&format!("{}\n", taken.words()));
            answer.json["merge"] = taken.json();
        }
    }
    Ok(answer)
}

/// The member who sets a policy with no place: the member whom the host's
/// copy of the ledger holds the key of Rollway's settings for. The key
/// signs nothing. Refused naming `--place`, the settings' `key` and the
/// settings file where the settings name no key.
async fn member(host: &Host) -> Result<String, Refused> {
    let signer = signer(host, "no one sets the policy")?;
    ledger::member(
        &*host.store.ledger().await,
        signer.public_key(),
        "give --place to set the policy as a place",
    )
    .map_err(Refused::Words)
}

/// The signer of the key of Rollway's settings, which says who acts and signs
/// nothing. Refused in the words `nobody`, naming `--place`, the settings'
/// `key` and the settings file, where the settings name no key.
pub(super) fn signer<'a>(host: &'a Host, nobody: &str) -> Result<Box<dyn Signer + 'a>, Refused> {
    let key = settings::key(&host.vars)
        .map_err(Refused::Words)?
        .ok_or_else(|| {
            let file = settings::path(&host.vars).map_or_else(
                || "$XDG_CONFIG_HOME/rollway/config.toml".to_owned(),
                |file| file.display().to_string(),
            );
            Refused::Words(format!(
                "{nobody}: give --place <place id>, or name key.path in Rollway's settings {file}, whose key the host's copy of its account's ledger holds for you"
            ))
        })?;
    let signer = host.keys.signer(&key);
    signer.map_err(|error| Refused::Words(error.to_string()))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use rollway_rules::Rule;
    use serde_json::{json, Value};
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::follow::world::{under_test, withdrawn};
    use crate::commands::support::{self, id, made_bolt, unit, PLACE, ROLLWAY};
    use crate::commands::Vars;
    use crate::sign::soft::{Made, SoftKeys};
    use crate::sign::{fingerprint, PublicKey};

    const SLUICE: &str = "boomdrivedev/sluice";

    /// Makes and approves a proposal that makes the open bolt `0xb1` of
    /// `ROLLWAY`, `the-bolt`, with one unit.
    async fn the_bolt(host: &Host) -> String {
        let bolt = id(0xb1);
        support::approved(
            host,
            id(0xa1),
            &[made_bolt(&bolt, "the-bolt")],
            &[unit(&id(0xc1), Some(&bolt), "the-unit", &[])],
        )
        .await;
        bolt
    }

    /// Makes and approves a proposal that makes an open bolt named
    /// `the-bolt` of `ROLLWAY`, `0xb1`, and one of `SLUICE`, `0xb2`, each
    /// with one unit.
    async fn two_bolts_of_one_name(host: &Host) {
        let mut sluice = made_bolt(&id(0xb2), "the-bolt");
        sluice["repository"] = json!(SLUICE);
        let mut sluices = unit(&id(0xc2), Some(&id(0xb2)), "the-unit", &[]);
        sluices["repository"] = json!(SLUICE);
        support::approved(
            host,
            id(0xa1),
            &[made_bolt(&id(0xb1), "the-bolt"), sluice],
            &[unit(&id(0xc1), Some(&id(0xb1)), "the-unit", &[]), sluices],
        )
        .await;
    }

    /// A host whose settings, under `XDG_CONFIG_HOME`, name a security key
    /// made in software, with the keys and the key's public half.
    fn host_with_settings(kit: &Kit) -> (Host, SoftKeys, PublicKey) {
        let mut host = support::host(kit, "");
        let path = kit.state().join("id_ed25519_sk");
        let keys = SoftKeys::default();
        let key = keys.make(&path, Made::Ed25519Sk);
        host.keys = Box::new(keys.clone());
        let config = kit.state().join("config");
        std::fs::create_dir_all(config.join("rollway")).unwrap();
        std::fs::write(
            config.join("rollway").join("config.toml"),
            format!("key = {{ path = {:?} }}\n", path.display().to_string()),
        )
        .unwrap();
        host.vars = Vars {
            home: Some(PathBuf::from("/h")),
            xdg_config_home: Some(config),
        };
        (host, keys, key)
    }

    /// A host that names no key in any settings.
    fn host_with_no_key(kit: &Kit) -> Host {
        let mut host = support::host(kit, "");
        host.vars = Vars {
            home: Some(PathBuf::from("/h")),
            xdg_config_home: None,
        };
        host
    }

    /// A bolt whose merge is asked for and that a member sets manual has the
    /// ask taken back by its number, and the merge waits for an approval.
    #[test]
    fn a_manual_policy_takes_the_ask_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = under_test(&kit, true).await;
            world.0.lock().unwrap().withdrawn = vec![withdrawn()];
            let set = policy(&mut host, "the-bolt", Policy::Manual, Some(PLACE), None);
            let answer = set.await.unwrap();
            assert_eq!(answer.json["merge"]["taken_back"], true, "{}", answer.text);
            assert!(answer.text.contains("taken back in time"));
            let made = crate::commands::run::run(&mut host, None).await.unwrap();
            assert!(
                made.text.contains("rollway approve --bolt"),
                "{}",
                made.text
            );
            assert_eq!(world.calls("merge").len(), 2, "one ask and one cancel");
        });
    }

    /// The arguments of each `v2.BoltPolicySet` of the store's log.
    async fn policies(host: &Host) -> Vec<Value> {
        let (standing, _) = host.store.read().await.unwrap();
        let mut set = Vec::new();
        for bolt in &standing.plan.bolts {
            let found = host
                .store
                .reading(|reading| reading.event(v2::BoltPolicySet::NAME, "bolt", &bolt.bolt))
                .await
                .unwrap();
            set.extend(found);
        }
        set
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

    /// Rollway's settings name a key that the host's copy of the ledger
    /// holds for `member-7f3a`, and the open bolt `the-bolt`, with no
    /// policy, is set manual: the store holds one `v2.BoltPolicySet` of
    /// the bolt, `manual`, by `member-7f3a`, the plan holds the bolt
    /// manual, and no key was asked to sign.
    #[test]
    fn a_member_sets_a_bolt_manual() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, key) = host_with_settings(&kit);
            support::by_ledger(&mut host, &[(key, "member-7f3a")]);
            let bolt = the_bolt(&host).await;
            let answer = policy(&mut host, "the-bolt", Policy::Manual, None, None)
                .await
                .unwrap();
            assert_eq!(
                answer.text,
                format!("bolt the-bolt of {ROLLWAY}: policy manual, set by member-7f3a\n")
            );
            assert_eq!(answer.json["bolt"], json!(bolt));
            assert_eq!(
                policies(&host).await,
                [
                    json!({"bolt": bolt, "policy": "manual", "by": "member-7f3a", "at": support::NOW})
                ]
            );
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(
                standing.plan.bolt(&bolt).unwrap().policy,
                Some(Policy::Manual)
            );
            assert_eq!(keys.signatures(), 0);
        });
    }

    /// `--place` of a place, with no key in Rollway's settings: the store
    /// holds one `v2.BoltPolicySet` of the bolt by the place.
    #[test]
    fn an_agent_sets_a_bolts_policy_with_its_place() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = host_with_no_key(&kit);
            let bolt = the_bolt(&host).await;
            policy(&mut host, "the-bolt", Policy::Manual, Some(PLACE), None)
                .await
                .unwrap();
            let set = policies(&host).await;
            assert_eq!(set.len(), 1, "{set:?}");
            assert_eq!(set[0]["bolt"], json!(bolt));
            assert_eq!(set[0]["by"], PLACE);
        });
    }

    /// `auto` for a bolt whose policy is manual: refused under
    /// `bolt-manual`, and the store holds the events that it held.
    #[test]
    fn a_manual_bolt_set_back_to_auto() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = host_with_no_key(&kit);
            let bolt = the_bolt(&host).await;
            support::write(
                &host,
                "v2.BoltPolicySet",
                json!({"bolt": bolt, "policy": "manual", "by": PLACE, "at": support::AT}),
            )
            .await;
            let before = support::logged(&kit).await;
            let refused = policy(&mut host, "the-bolt", Policy::Auto, Some(PLACE), None)
                .await
                .unwrap_err();
            assert!(
                matches!(&refused, Refused::Rules(refusal) if refusal.rule == Rule::BoltManual),
                "{refused:?}"
            );
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// No `--place`, and Rollway's settings name no key: refused naming
    /// `--place`, the settings' `key` and the settings file, and nothing is
    /// written.
    #[test]
    fn no_place_and_no_key() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = host_with_no_key(&kit);
            the_bolt(&host).await;
            let before = support::logged(&kit).await;
            let words = words(
                policy(&mut host, "the-bolt", Policy::Manual, None, None)
                    .await
                    .unwrap_err(),
            );
            for named in ["--place", "key.path", "/h/.config/rollway/config.toml"] {
                assert!(words.contains(named), "{named}: {words}");
            }
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// `--place p1`: refused naming `p1`, and nothing is written.
    #[test]
    fn a_place_of_no_places_form() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = host_with_no_key(&kit);
            the_bolt(&host).await;
            let before = support::logged(&kit).await;
            let words = words(
                policy(&mut host, "the-bolt", Policy::Manual, Some("p1"), None)
                    .await
                    .unwrap_err(),
            );
            assert!(words.contains("\"p1\""), "{words}");
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// A place of no id's form is of kind `invalid_input`, with no command
    /// that helps.
    #[test]
    fn a_place_of_no_ids_form_is_invalid_input() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = host_with_no_key(&kit);
            the_bolt(&host).await;
            let outcome = policy(&mut host, "the-bolt", Policy::Manual, Some("p1"), None).await;
            assert_eq!(
                support::kind(outcome),
                ("invalid_input".to_owned(), json!([]))
            );
        });
    }

    /// No `--place`, and the host's copy of the ledger holds the key of
    /// Rollway's settings for no member: refused naming the key's
    /// fingerprint, and nothing is written.
    #[test]
    fn a_policy_set_with_a_key_the_ledger_holds_for_no_member() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, key) = host_with_settings(&kit);
            support::by_ledger(&mut host, &[]);
            the_bolt(&host).await;
            let before = support::logged(&kit).await;
            let words = words(
                policy(&mut host, "the-bolt", Policy::Manual, None, None)
                    .await
                    .unwrap_err(),
            );
            assert!(words.contains(&fingerprint(&key)), "{words}");
            assert!(words.contains("for no member"), "{words}");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// Open bolts named `the-bolt` of `ROLLWAY` and of `SLUICE`: refused
    /// naming `the-bolt` and both repositories, and nothing is written.
    #[test]
    fn a_name_that_two_repositories_share() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = host_with_no_key(&kit);
            two_bolts_of_one_name(&host).await;
            let before = support::logged(&kit).await;
            let words = words(
                policy(&mut host, "the-bolt", Policy::Manual, Some(PLACE), None)
                    .await
                    .unwrap_err(),
            );
            for named in ["the-bolt", ROLLWAY, SLUICE] {
                assert!(words.contains(named), "{named}: {words}");
            }
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// The same, with `--repository boomdrivedev/sluice`: the store holds
    /// one `v2.BoltPolicySet` of `SLUICE`'s bolt.
    #[test]
    fn the_repository_given() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = host_with_no_key(&kit);
            two_bolts_of_one_name(&host).await;
            policy(
                &mut host,
                "the-bolt",
                Policy::Manual,
                Some(PLACE),
                Some(SLUICE),
            )
            .await
            .unwrap();
            let set = policies(&host).await;
            assert_eq!(set.len(), 1, "{set:?}");
            assert_eq!(set[0]["bolt"], json!(id(0xb2)));
        });
    }

    /// The id of an open bolt: the store holds one `v2.BoltPolicySet` of
    /// that bolt.
    #[test]
    fn a_bolt_by_its_id() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = host_with_no_key(&kit);
            two_bolts_of_one_name(&host).await;
            policy(&mut host, &id(0xb1), Policy::Manual, Some(PLACE), None)
                .await
                .unwrap();
            let set = policies(&host).await;
            assert_eq!(set.len(), 1, "{set:?}");
            assert_eq!(set[0]["bolt"], json!(id(0xb1)));
        });
    }
}
