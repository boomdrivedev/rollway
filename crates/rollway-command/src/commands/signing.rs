//! The signing of a member's act on the host, which an answer to a
//! proposal and an approval of a bolt share, so that each is made and
//! checked alike
//! (a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key;
//! a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed;
//! weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//!
//! The first step finds the key, checks its type and asks the drive's ledger
//! whose it is, so a key of no member is told where to answer instead
//! (who-signed-is-read-from-the-key;
//! a-wait-or-a-failure-shows-where-the-person-acted). The second checks the
//! whole event as the store does at the commit, so nobody touches a key for
//! an act that is then refused. It then tells the key's holder what the act
//! does, has the key sign the RFC 8785 JSON of the event's arguments without
//! `signature`, and checks the signature with weir-sign. A command calls
//! them with no store open, so no store is held while the key waits for its
//! touch
//! (a-rollway-command-opens-its-store-only-to-read-or-write-it).

use std::path::Path;

use serde_json::{json, Value};

use super::{Host, Refused};
use crate::events::Event;
use crate::settings;
use crate::sign::{self, Key, PublicKey, Signer, NAMESPACE};
use crate::store::drive_store::Head;

/// A signature of the schema's form that no key made, which stands in an
/// event for the one to come while the event is checked.
const TO_COME: &str = "-----BEGIN SSH SIGNATURE-----\nAAAA\n-----END SSH SIGNATURE-----\n";

/// The signer of the key `key`, else of the key of Rollway's settings,
/// once its type is a security key's. `act` names the act in a refusal,
/// such as `the answer`. Refused naming `--key` and the settings file where
/// neither names a key, naming the key's type where it signs with no
/// one present, and naming the drive's page where the ledger holds the key
/// for no member; no signing program runs.
pub async fn signer<'a>(
    host: &'a Host,
    key: Option<&Path>,
    act: &str,
) -> Result<Box<dyn Signer + 'a>, Refused> {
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
                    "no key signs {act}: give --key <key>, or name key.path in Rollway's settings {file}"
                ))
            })?,
    };
    let signer = host
        .keys
        .signer(&key)
        .map_err(|error| Refused::Words(error.to_string()))?;
    sign::check_key_type(signer.public_key()).map_err(Refused::Words)?;
    is_a_members(host, signer.public_key()).await?;
    Ok(signer)
}

/// Refuses `key` with the address of the drive's page, where the drive's
/// ledger was read just now and holds the key for no member. Any other ledger
/// that does not count the key, and a drive with no page, is left to the
/// check of the act, which says why.
async fn is_a_members(host: &Host, key: &PublicKey) -> Result<(), Refused> {
    let ledger = host.store.ledger().await;
    if ledger.as_last_read().is_some() || !matches!(ledger.holder(key), Ok(None)) {
        return Ok(());
    }
    host.store.page().map_or(Ok(()), |page| {
        Err(Refused::Words(format!(
            "This key isn't yours on this drive yet. Answer on the drive's page: {page}"
        )))
    })
}

/// The event `name` of the arguments `args`, signed by `signer`, which a
/// command writes after the events `before` in one write.
///
/// It checks them all at `head` as the store does at the commit, tells the
/// key's holder `words`, has `signer` sign the RFC 8785 JSON of `args`
/// without `signature` in the namespace `rollway`, and checks the signature
/// with weir-sign. `act` names the act in a refusal, such as `the answer`.
/// Refused with the key told and asked nothing where the store would not
/// take the events, and else where the key does not sign or the check does
/// not take its signature.
pub fn signed(
    signer: &dyn Signer,
    head: &Head,
    before: &[Event],
    (name, mut args): (&str, Value),
    words: &str,
    act: &str,
) -> Result<Event, Refused> {
    let mut event = |signature: &str| {
        args["signature"] = json!(signature);
        Event::write(name, args.clone())
            .map_err(|refused| Refused::Words(format!("{act} is refused: {refused}")))
    };
    let mut events = before.to_vec();
    let unsigned = event(TO_COME)?;
    let signed = rollway_rules::signed::signed_bytes(&unsigned.args());
    events.push(unsigned);
    head.takes(&events, signer.public_key())?;

    signer.tell(&crate::sheet::shown(words));
    let signature = signer
        .sign(NAMESPACE, &signed)
        .map_err(|error| Refused::Words(error.to_string()))?;
    sign::verify(signer.public_key(), &signed, &signature)
        .map_err(|why| Refused::Words(format!("{act} is not written: {why}")))?;
    event(&signature)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::support;
    use crate::ledger::given::Given;
    use crate::ledger::{AsLastRead, Unread};
    use crate::sign::soft::{Made, SoftKeys};

    /// The first step of every command that signs, by a ledger that holds the
    /// key for no member: refused with the drive's page. A key of a member, a
    /// ledger as last read, one that does not read and a drive with no cloud
    /// are left to the check of the act.
    #[test]
    fn a_key_that_the_ledger_lacks() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let path = kit.state().join("id_ed25519_sk");
            keys.make(&path, Made::Ed25519Sk);
            host.keys = Box::new(keys.clone());

            support::by_ledger(&mut host, &[]);
            assert!(signer(&host, Some(&path), "the answer").await.is_ok());

            support::with_a_silent_cloud(&kit, &mut host);
            assert!(signer(&host, Some(&path), "the answer").await.is_ok());

            support::by_ledger(&mut host, &[]);
            let Err(Refused::Words(words)) = signer(&host, Some(&path), "the answer").await else {
                panic!("a key of no member is taken");
            };
            assert_eq!(
                words,
                "This key isn't yours on this drive yet. Answer on the drive's page: http://127.0.0.1:9/a/a/d/local"
            );

            let old = Given {
                as_last_read: Some(AsLastRead { since: None }),
                ..Given::default()
            };
            host.store = host.store.clone().by_ledger(Arc::new(old));
            assert!(signer(&host, Some(&path), "the answer").await.is_ok());
            let unread = Unread("its head was refused".to_owned());
            host.store = host.store.clone().by_ledger(Arc::new(unread));
            assert!(signer(&host, Some(&path), "the answer").await.is_ok());
            assert_eq!(keys.signatures(), 0);
        });
    }
}
