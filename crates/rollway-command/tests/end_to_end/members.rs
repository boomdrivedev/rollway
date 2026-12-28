//! The ledger of the tests' program and of the stores that they write
//! beside it: it holds one member's key, made in software, since no drive of
//! a scratch folder has a ledger of its own. The rules' own check counts each
//! act by it.

use rollway_command::ledger::Ledger;
use rollway_rules::counted::Holder;
use weir_sign::soft::{Made, SoftKey};
use weir_sign::PublicKey;

/// The key of the ledger's one member.
pub fn key() -> SoftKey {
    SoftKey::new(Made::Ed25519Sk, 1)
}

/// The ledger that holds [`key`] and no other.
pub struct Members;

impl Ledger for Members {
    fn named(&self) -> String {
        "the members of the tests".to_owned()
    }

    fn holder(&self, asked: &PublicKey) -> Result<Option<Holder>, String> {
        let is_ours = asked.key_data() == key().public_key().key_data();
        Ok(is_ours.then(|| Holder {
            member: "mbr-ada".to_owned(),
            after: 0,
            until: None,
            unsure: None,
        }))
    }
}
