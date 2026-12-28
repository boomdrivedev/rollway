//! The signing of a member's act on the host, which an answer to a
//! proposal and an approval of a bolt share, so that each is made and
//! checked alike
//! (a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key;
//! a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed;
//! weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//!
//! The first step finds the key and checks its type. The second checks the
//! whole event as the store does at the commit, so nobody touches a key for
//! an act that is then refused. It then tells the key's holder what the act
//! does, has the key sign the RFC 8785 JSON of the event's arguments without
//! `signature`, and checks the signature with weir-sign. A command calls
//! them with no store open, so no store is held while the key waits for its
//! touch
//! (a-rollway-command-opens-its-store-only-to-read-or-write-it).

use std::path::Path;

use serde_json::{json, Value};
use weir_terminal::Page;

use super::{Host, Refused};
use crate::events::Event;
use crate::settings;
use crate::sign::{self, Key, Signer, NAMESPACE};
use crate::store::drive_store::Head;

/// A signature of the schema's form that no key made, which stands in an
/// event for the one to come while the event is checked.
const TO_COME: &str = "-----BEGIN SSH SIGNATURE-----\nAAAA\n-----END SSH SIGNATURE-----\n";

/// The signer of the key `key`, else of the key of Rollway's settings,
/// once its type is a security key's. `act` names the act in a refusal,
/// such as `the answer`. Refused naming `--key` and the settings file where
/// neither names a key, and naming the key's type where it signs with no
/// one present; no signing program runs.
pub fn signer<'a>(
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
    Ok(signer)
}

/// The event `name` of the arguments `args`, signed by `signer`, the key's,
/// on `host`, which a command writes after the events `before` in one write.
///
/// It checks them all at `head` as the store does at the commit, tells the
/// key's holder what `told` holds, has `signer` sign the RFC 8785 JSON of `args`
/// without `signature` in the namespace `rollway`, and checks the signature
/// with weir-sign. `act` names the act in a refusal, such as `the answer`.
/// Refused with the key told and asked nothing where the store would not
/// take the events, and else where the key does not sign or the check does
/// not take its signature.
pub fn signed(
    host: &Host,
    signer: &dyn Signer,
    head: &Head,
    before: &[Event],
    (name, mut args): (&str, Value),
    told: &[Page],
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

    let told: String = told.iter().map(|page| page.render(&host.tells)).collect();
    signer.tell(&told);
    let signature = signer
        .sign(NAMESPACE, &signed)
        .map_err(|error| Refused::Words(error.to_string()))?;
    sign::verify(signer.public_key(), &signed, &signature)
        .map_err(|why| Refused::Words(format!("{act} is not written: {why}")))?;
    event(&signature)
}
