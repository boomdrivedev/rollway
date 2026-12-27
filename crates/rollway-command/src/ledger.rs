//! The host's copy of its account's ledger, read for the member whom it
//! holds a key for: Rollway reads the member from the key, never from its
//! settings or an option
//! (rollway-keeps-the-members-key-in-its-own-settings;
//! who-signed-is-read-from-the-key;
//! timbers-ledger-is-one-object-for-each-account).
//!
//! No tool of the family keeps a host's copy of its account's ledger yet,
//! so the host's reader fails saying so, and a command that names a member
//! from its key is refused before any key signs. The change that gives a
//! host its copy changes [`host`], and the signer that
//! [`crate::store::acts`] tells acts apart by, which is the key till then.

use crate::sign::PublicKey;

/// Why the host's reader reads no member while no tool keeps a host's copy
/// of its account's ledger.
pub const NO_COPY: &str = "this host holds no copy of its account's ledger";

/// A reader of the host's copy of its account's ledger: given a key's
/// public half, the member id that the copy holds the key for, none where
/// it holds the key for no member, or why the copy cannot be read.
pub type Ledger = Box<dyn Fn(&PublicKey) -> Result<Option<String>, String>>;

/// The host's reader of its copy of its account's ledger. No tool keeps a
/// host's copy yet, so it fails for every key, saying so.
pub fn host(_key: &PublicKey) -> Result<Option<String>, String> {
    Err(NO_COPY.to_owned())
}

/// The member whom `ledger` holds `key` for, or why none is read: the
/// copy cannot be read, or it holds the key for no member. Each refusal
/// names the key's fingerprint, and ends with `then`, what the person does
/// instead.
pub fn member(ledger: &Ledger, key: &PublicKey, then: &str) -> Result<String, String> {
    let fingerprint = crate::sign::fingerprint(key);
    match ledger(key) {
        Ok(Some(member)) => Ok(member),
        Ok(None) => Err(format!(
            "the host's copy of its account's ledger holds the key {fingerprint} for no member; {then}"
        )),
        Err(why) => Err(format!(
            "{why}, so it reads no member for the key {fingerprint}; {then}"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::soft::{Made, SoftKey};

    /// The host's reader fails for a security key, saying that the host
    /// holds no copy of its account's ledger.
    #[test]
    fn the_hosts_reader_reads_no_copy() {
        let key = SoftKey::new(Made::Ed25519Sk, 1).public_key();
        assert_eq!(host(&key), Err(NO_COPY.to_owned()));
    }
}
