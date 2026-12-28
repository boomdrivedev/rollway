//! A member's signature of an answer, made on the host by their own
//! key and checked before Rollway writes it, through weir's signing crate
//! in the namespace `rollway`
//! (a-members-answer-in-rollway-is-signed-on-the-host-with-their-own-key;
//! weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//! Rollway holds no code that makes or checks a signature: weir-sign's
//! `ssh-keygen` signs, and its check reads no file and runs no program.
//!
//! The rules hold Rollway's own part, which the cloud runs too: the
//! namespace, the bytes that an act signs
//! ([`rollway_rules::signed::signed_bytes`]), and the touch that a signature
//! needs on an account's drive, as weir-sign takes a plain key and answers
//! whether a touch signed ([`rollway_rules::counted`]). The signer is a seam: weir-sign's [`SshKeygen`], or keys
//! made in software for the crate's unit tests.

pub use rollway_rules::counted::{check_key_type, verify, verify_any, NAMESPACE};
pub use weir_sign::{fingerprint, signing_key, Key, Keys, PublicKey, SignError, Signer, SshKeygen};

/// Whether `key` signs with no touch, for any program that can read its file:
/// a plain SSH key, or one of a type that signs no act.
pub fn is_plain(key: &PublicKey) -> bool {
    !matches!(weir_sign::check_key_type(key), Ok(weir_sign::Touch::Yes))
}

/// weir-sign's keys made in software, each from a seed of a test's, behind
/// the seam that a command signs through.
#[cfg(test)]
pub(crate) mod soft {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    use weir_sign::public_key_path;
    pub(crate) use weir_sign::soft::{Made, SoftKey, ABSENT};

    use super::{Key, Keys, PublicKey, SignError, Signer};

    #[derive(Default)]
    struct Held {
        keys: RefCell<HashMap<PathBuf, SoftKey>>,
        asked: RefCell<Vec<Key>>,
        told: RefCell<String>,
        signatures: Cell<usize>,
    }

    /// Keys made in software, each at a path that a test names, which
    /// count each signature, keep each key asked for and each word told.
    #[derive(Clone, Default)]
    pub(crate) struct SoftKeys(Rc<Held>);

    impl SoftKeys {
        /// Makes a key of `made` at `path`, and gives its public half.
        pub(crate) fn make(&self, path: &Path, made: Made) -> PublicKey {
            let mut keys = self.0.keys.borrow_mut();
            let seed = u8::try_from(keys.len() + 1).expect("a seed for a test's key");
            let key = SoftKey::new(made, seed);
            let public_key = key.public_key();
            keys.insert(path.to_path_buf(), key);
            public_key
        }

        /// Sets the flags that the key at `path` signs with.
        pub(crate) fn set_flags(&self, path: &Path, flags: u8) {
            if let Some(key) = self.0.keys.borrow_mut().get_mut(path) {
                *key = key.with_flags(flags);
            }
        }

        /// Each key asked for, in order.
        pub(crate) fn asked(&self) -> Vec<Key> {
            self.0.asked.borrow().clone()
        }

        /// What the member was told.
        pub(crate) fn told(&self) -> String {
            self.0.told.borrow().clone()
        }

        /// How many signatures the keys made.
        pub(crate) fn signatures(&self) -> usize {
            self.0.signatures.get()
        }
    }

    impl Keys for SoftKeys {
        fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, SignError> {
            self.0.asked.borrow_mut().push(key.clone());
            let made = self
                .0
                .keys
                .borrow()
                .get(&key.path)
                .copied()
                .ok_or_else(|| SignError::PublicKey {
                    path: public_key_path(&key.path),
                    why: "no key is made there".to_owned(),
                })?;
            Ok(Box::new(SoftSigner {
                public_key: made.public_key(),
                key: made,
                held: self.0.clone(),
            }))
        }
    }

    struct SoftSigner {
        key: SoftKey,
        public_key: PublicKey,
        held: Rc<Held>,
    }

    impl Signer for SoftSigner {
        fn public_key(&self) -> &PublicKey {
            &self.public_key
        }

        fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
            self.held.signatures.set(self.held.signatures.get() + 1);
            Ok(self.key.sign(namespace, act))
        }

        fn tell(&self, words: &str) {
            self.held.told.borrow_mut().push_str(words);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use ssh_key::HashAlg;

    use super::soft::{Made, SoftKey, ABSENT};
    use super::*;

    /// The bytes that the table's cases sign.
    const SIGNED: &[u8] = br#"{"answer":"approved","changes":0}"#;

    /// Each case of the signature's table: a signature, and the bytes and
    /// the key that it is checked against, each key made in software from a
    /// seed (no-credential-in-the-repository).
    fn cases() -> Vec<(&'static str, PublicKey, Vec<u8>, String)> {
        let member = SoftKey::new(Made::Ed25519Sk, 1);
        let signed = |key: &SoftKey| key.sign(NAMESPACE, SIGNED);
        let plain = SoftKey::new(Made::Plain, 2);
        let ecdsa = SoftKey::new(Made::Ecdsa, 3);
        let other = SoftKey::new(Made::Ed25519Sk, 4);
        let absent = SoftKey::new(Made::Ed25519Sk, 5).with_flags(ABSENT);
        vec![
            (
                "a-signature-that-verifies",
                member.public_key(),
                SIGNED.to_vec(),
                signed(&member),
            ),
            (
                "a-key-of-type-ssh-ed25519",
                plain.public_key(),
                SIGNED.to_vec(),
                signed(&plain),
            ),
            (
                "a-key-of-type-ecdsa-sha2-nistp256",
                ecdsa.public_key(),
                SIGNED.to_vec(),
                signed(&ecdsa),
            ),
            (
                "a-signature-that-does-not-read",
                member.public_key(),
                SIGNED.to_vec(),
                "-----BEGIN SSH SIGNATURE-----\nU1NIU0lH\n-----END SSH SIGNATURE-----\n".into(),
            ),
            (
                "a-signature-in-another-namespace",
                member.public_key(),
                SIGNED.to_vec(),
                member.sign("boom", SIGNED),
            ),
            (
                "a-signature-hashed-with-sha256",
                member.public_key(),
                SIGNED.to_vec(),
                member.sign_hashed(NAMESPACE, HashAlg::Sha256, SIGNED),
            ),
            (
                "a-signature-by-another-key",
                member.public_key(),
                SIGNED.to_vec(),
                signed(&other),
            ),
            (
                "a-signature-over-other-bytes",
                member.public_key(),
                br#"{"answer":"dropped","changes":0}"#.to_vec(),
                signed(&member),
            ),
            (
                "a-signature-with-no-user-presence-flag",
                absent.public_key(),
                SIGNED.to_vec(),
                signed(&absent),
            ),
        ]
    }

    /// Each case of the table answers as its snapshot: `verified`, or the
    /// refusal's words, which name no key.
    #[test]
    fn each_case_answers_as_its_snapshot() {
        for (name, key, signed, signature) in cases() {
            let answer = match verify(&key, &signed, &signature) {
                Ok(()) => "verified".to_owned(),
                Err(why) => format!("refused: {why}"),
            };
            insta::assert_snapshot!(name, answer);
        }
    }

    /// The bytes that an answer signs are the RFC 8785 JSON of its
    /// arguments without `signature`: keys in order, no space.
    #[test]
    fn the_bytes_that_an_answer_signs() {
        let args = json!({
            "proposal": "0a",
            "answer": "approved",
            "units": [{"unit": "01", "claims": []}],
            "changes": 2,
            "notes": "Yes.",
            "signature": "-----BEGIN SSH SIGNATURE-----\n",
            "at": "2026-12-11T09:00:00Z",
        });
        assert_eq!(
            String::from_utf8(rollway_rules::signed::signed_bytes(&args)).unwrap(),
            r#"{"answer":"approved","at":"2026-12-11T09:00:00Z","changes":2,"notes":"Yes.","proposal":"0a","units":[{"claims":[],"unit":"01"}]}"#
        );
    }
}
