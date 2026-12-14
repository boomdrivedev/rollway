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
//! host its copy changes [`host`] alone.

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sign::soft::{Made, SoftKey};

    /// The host's reader fails for a security key, saying that the host
    /// holds no copy of its account's ledger.
    #[test]
    fn the_hosts_reader_reads_no_copy() {
        let key = SoftKey::new(Made::SecurityKey).public_key();
        assert_eq!(host(&key), Err(NO_COPY.to_owned()));
    }
}
