//! The signing of a member's act on the host, which an answer to a
//! proposal and an approval of a bolt share, so that each is made and
//! checked alike
//! (a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key;
//! a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed;
//! weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//!
//! The first step finds the key and checks its type, and the second tells
//! the key's holder what the act does, has the key sign the RFC 8785 JSON
//! of the event's arguments without `signature`, and checks the signature
//! with weir-sign. A command calls them with no store open, so no store is
//! held while the key waits for its touch
//! (a-rollway-command-opens-its-store-only-to-read-or-write-it).

use std::path::Path;

use serde_json::Value;

use super::{Host, Refused};
use crate::settings;
use crate::sign::{self, Key, Signer, NAMESPACE};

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
    sign::check_key_type(signer.public_key())
        .map_err(|refusal| Refused::Words(refusal.to_string()))?;
    Ok(signer)
}

/// Tells the key's holder `words`, has `signer` sign the RFC 8785 JSON of
/// `args` without `signature` in the namespace `rollway`, and checks the
/// signature with weir-sign, giving it. `act` names the act in a refusal,
/// such as `the answer`. Refused where the key does not sign, or where the
/// check does not take the signature.
pub fn signed(
    signer: &dyn Signer,
    args: &Value,
    words: &str,
    act: &str,
) -> Result<String, Refused> {
    let signed = sign::signed_bytes(args).map_err(Refused::Words)?;
    signer.tell(words);
    let signature = signer
        .sign(NAMESPACE, &signed)
        .map_err(|error| Refused::Words(error.to_string()))?;
    sign::verify(signer.public_key(), &signed, &signature)
        .map_err(|why| Refused::Words(format!("{act} is not written: {why}")))?;
    Ok(signature)
}
