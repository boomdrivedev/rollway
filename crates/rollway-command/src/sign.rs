//! A member's signature of an answer, made on the host by their security
//! key and checked before Rollway writes it, through weir's signing crate
//! in the namespace `rollway`
//! (a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key;
//! weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//! Rollway holds no code that makes or checks a signature: weir-sign's
//! `ssh-keygen` signs, and its check reads no file and runs no program.
//!
//! Rollway's own part is the namespace, the bytes that an answer signs,
//! the RFC 8785 JSON of its event's arguments without `signature`, and the
//! touch that a signature needs: weir-sign takes a plain key too, and
//! answers whether a touch signed, and Rollway takes only a signature that
//! a touch made. The signer is a seam: weir-sign's [`SshKeygen`], or keys
//! made in software for the crate's unit tests.

use serde_json::Value;

use weir_sign::Touch;
pub use weir_sign::{fingerprint, signing_key, Key, Keys, PublicKey, SignError, Signer, SshKeygen};

/// The namespace that every member's signature in Rollway is made in.
pub const NAMESPACE: &str = "rollway";

/// The bytes that an answer signs: the RFC 8785 JSON of its event's
/// arguments `args` without `signature`.
pub fn signed_bytes(args: &Value) -> Result<Vec<u8>, String> {
    let mut args = args.clone();
    if let Some(fields) = args.as_object_mut() {
        fields.remove("signature");
    }
    serde_json_canonicalizer::to_vec(&args).map_err(|error| {
        format!("the answer's arguments are not written as RFC 8785 JSON: {error}")
    })
}

/// Takes `key` only where a touch signs with it, where weir-sign's
/// `check_key_type` answers [`Touch::Yes`]: a key of a security key's type,
/// a passkey's among them
/// (a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key,
/// every-tool-takes-a-passkey-and-both-security-key-types). Refuses every
/// other key, a plain key that weir-sign takes and a key of a type that
/// weir-sign refuses, naming the key's type and the two types that a
/// person's act takes.
pub fn check_key_type(key: &PublicKey) -> Result<(), String> {
    match weir_sign::check_key_type(key) {
        Ok(Touch::Yes) => Ok(()),
        Ok(Touch::No) | Err(_) => Err(no_touch(key)),
    }
}

/// Verifies `signature`, an armored SSH signature, over `signed` by
/// `public_key`: the key's type first, by [`check_key_type`], then
/// weir-sign's check in the namespace `rollway`, and a touch that signed
/// it; and says why where it does not
/// (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
pub fn verify(public_key: &PublicKey, signed: &[u8], signature: &str) -> Result<(), String> {
    check_key_type(public_key)?;
    match weir_sign::verify(NAMESPACE, public_key, signed, signature) {
        Ok(Touch::Yes) => Ok(()),
        Ok(Touch::No) => Err(no_touch(public_key)),
        Err(refusal) => Err(refusal.to_string()),
    }
}

/// Why `key` signs no person's act in Rollway: its type signs with no
/// touch, so no signature of it shows its person present.
fn no_touch(key: &PublicKey) -> String {
    format!(
        "a key of type {} signs without showing its person present; a person's act takes sk-ssh-ed25519@openssh.com or sk-ecdsa-sha2-nistp256@openssh.com",
        key.algorithm().as_str()
    )
}

#[cfg(test)]
pub(crate) mod soft {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    use ed25519_dalek::Signer as _;
    use ssh_key::public::{EcdsaPublicKey, Ed25519PublicKey, KeyData, SkEd25519};
    use ssh_key::sha2::{Digest as _, Sha256};
    use ssh_key::{Algorithm, HashAlg, LineEnding, PublicKey, Signature, SshSig};

    use weir_sign::public_key_path;

    use super::{Key, Keys, SignError, Signer};

    /// The flags of a signature made with its member present.
    pub(crate) const PRESENT: u8 = 0x01;
    /// The flags of a signature made with no one present.
    pub(crate) const ABSENT: u8 = 0x00;

    /// The application that a key made by `ssh-keygen -t ed25519-sk` names.
    const APPLICATION: &str = "ssh:";

    /// What a key made in software is.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Made {
        /// A security key, `sk-ssh-ed25519@openssh.com`.
        SecurityKey,
        /// A plain `ssh-ed25519` key.
        Plain,
        /// A plain `ecdsa-sha2-nistp256` key.
        Ecdsa,
    }

    /// A key made in software from random bytes.
    #[derive(Clone)]
    pub(crate) struct SoftKey {
        secret: [u8; 32],
        made: Made,
        /// The flags that a security key signs with.
        pub(crate) flags: u8,
    }

    impl SoftKey {
        /// A key of `made`, made at random, signing with its member present.
        pub(crate) fn new(made: Made) -> SoftKey {
            loop {
                let mut secret = [0u8; 32];
                getrandom::fill(&mut secret).expect("random bytes for a test's key");
                let key = SoftKey {
                    secret,
                    made,
                    flags: PRESENT,
                };
                if made != Made::Ecdsa || key.ecdsa().is_some() {
                    return key;
                }
            }
        }

        fn ed25519(&self) -> ed25519_dalek::SigningKey {
            ed25519_dalek::SigningKey::from_bytes(&self.secret)
        }

        fn ecdsa(&self) -> Option<p256::ecdsa::SigningKey> {
            p256::ecdsa::SigningKey::from_bytes(&self.secret.into()).ok()
        }

        /// The key's public half.
        pub(crate) fn public_key(&self) -> PublicKey {
            let data = match self.made {
                Made::SecurityKey => KeyData::SkEd25519(SkEd25519::new(
                    Ed25519PublicKey(self.ed25519().verifying_key().to_bytes()),
                    APPLICATION,
                )),
                Made::Plain => {
                    KeyData::Ed25519(Ed25519PublicKey(self.ed25519().verifying_key().to_bytes()))
                }
                Made::Ecdsa => KeyData::Ecdsa(EcdsaPublicKey::NistP256(
                    self.ecdsa()
                        .expect("a test's ECDSA key")
                        .verifying_key()
                        .to_encoded_point(false),
                )),
            };
            PublicKey::new(data, "")
        }

        /// The armored SSH signature of `message` in `namespace`, hashed
        /// with `hash`, as `ssh-keygen -Y sign` writes it with this key.
        pub(crate) fn sign_as(&self, namespace: &str, hash: HashAlg, message: &[u8]) -> String {
            let signed_data = SshSig::signed_data(namespace, hash, message).unwrap();
            let signature = match self.made {
                Made::SecurityKey => {
                    // What an authenticator signs: the application's hash,
                    // the flags, the counter and the signed data's hash.
                    let counter: u32 = 1;
                    let mut data = Sha256::digest(APPLICATION.as_bytes()).to_vec();
                    data.push(self.flags);
                    data.extend_from_slice(&counter.to_be_bytes());
                    data.extend_from_slice(&Sha256::digest(&signed_data));
                    let mut raw = self.ed25519().sign(&data).to_bytes().to_vec();
                    raw.push(self.flags);
                    raw.extend_from_slice(&counter.to_be_bytes());
                    Signature::new(Algorithm::SkEd25519, raw).unwrap()
                }
                Made::Plain => {
                    let raw = self.ed25519().sign(&signed_data).to_bytes().to_vec();
                    Signature::new(Algorithm::Ed25519, raw).unwrap()
                }
                Made::Ecdsa => {
                    let signed: p256::ecdsa::Signature =
                        self.ecdsa().expect("a test's ECDSA key").sign(&signed_data);
                    Signature::try_from(signed).unwrap()
                }
            };
            SshSig::new(
                self.public_key().key_data().clone(),
                namespace,
                hash,
                signature,
            )
            .unwrap()
            .to_pem(LineEnding::LF)
            .unwrap()
        }
    }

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
            let key = SoftKey::new(made);
            let public_key = key.public_key();
            self.0.keys.borrow_mut().insert(path.to_path_buf(), key);
            public_key
        }

        /// Sets the flags that the key at `path` signs with.
        pub(crate) fn set_flags(&self, path: &Path, flags: u8) {
            if let Some(key) = self.0.keys.borrow_mut().get_mut(path) {
                key.flags = flags;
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
                .cloned()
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
            Ok(self.key.sign_as(namespace, HashAlg::Sha512, act))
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
    /// the key that it is checked against, each key made at random when
    /// the test runs (no-credential-in-the-repository).
    fn cases() -> Vec<(&'static str, PublicKey, Vec<u8>, String)> {
        let member = SoftKey::new(Made::SecurityKey);
        let signed = |key: &SoftKey| key.sign_as(NAMESPACE, HashAlg::Sha512, SIGNED);
        let plain = SoftKey::new(Made::Plain);
        let ecdsa = SoftKey::new(Made::Ecdsa);
        let other = SoftKey::new(Made::SecurityKey);
        let mut absent = SoftKey::new(Made::SecurityKey);
        absent.flags = ABSENT;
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
                member.sign_as("boom", HashAlg::Sha512, SIGNED),
            ),
            (
                "a-signature-hashed-with-sha256",
                member.public_key(),
                SIGNED.to_vec(),
                member.sign_as(NAMESPACE, HashAlg::Sha256, SIGNED),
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
            String::from_utf8(signed_bytes(&args).unwrap()).unwrap(),
            r#"{"answer":"approved","at":"2026-12-11T09:00:00Z","changes":2,"notes":"Yes.","proposal":"0a","units":[{"claims":[],"unit":"01"}]}"#
        );
    }
}
