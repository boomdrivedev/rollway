//! A member's signature of an answer: the seam that signs it
//! (a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key;
//! a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key).

use std::path::PathBuf;

use ssh_key::PublicKey;

/// A member's key as a command names it: the path of its private half,
/// from `--key` or Rollway's settings, and the program that gives its
/// passphrase, where the settings name one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    /// The private key file; its public half is `<path>.pub`.
    pub path: PathBuf,
    /// The program that `ssh-keygen` runs for the key's passphrase, as
    /// `SSH_ASKPASS`.
    pub askpass: Option<PathBuf>,
}

/// Turns the key that a command names into a [`Signer`].
pub trait Keys {
    /// The signer of `key`, refused in words where its public half cannot
    /// be read.
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, String>;
}

/// Something that signs with one key: a member's security key, through
/// their `ssh-keygen`, or a test's key made in software.
pub trait Signer {
    /// The key's public half.
    fn public_key(&self) -> &PublicKey;

    /// Signs `message` in the namespace `rollway`, giving the armored SSH
    /// signature, or why the key's program did not sign.
    fn sign(&self, message: &[u8]) -> Result<String, String>;

    /// Tells the member `words` before the key asks for a touch: what the
    /// answer that it signs takes. The member's terminal gets them on
    /// standard error.
    fn tell(&self, words: &str) {
        use std::io::Write as _;
        let mut stderr = std::io::stderr();
        let _ = stderr.write_all(words.as_bytes());
        let _ = stderr.flush();
    }
}
