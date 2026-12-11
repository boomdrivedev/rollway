//! A member's signature of an answer, made on the host by their security
//! key and checked before Rollway writes it, as Boom makes and checks a
//! person's, in the namespace `rollway`
//! (a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key;
//! a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key).
//!
//! An answer signs the RFC 8785 JSON of its event's arguments without
//! `signature`. The signer is a seam: the member's `ssh-keygen`, or a key
//! made in software for the crate's unit tests. The check reads no file
//! and runs no program.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use ssh_key::{Algorithm, HashAlg, PublicKey, SshSig};

/// The namespace that every member's signature in Rollway is made in.
pub const NAMESPACE: &str = "rollway";

/// The two key types that sign an answer: security keys, whose signatures
/// carry the authenticator's user-presence flag.
pub const TYPES: [&str; 2] = [
    "sk-ssh-ed25519@openssh.com",
    "sk-ecdsa-sha2-nistp256@openssh.com",
];

/// The user-presence bit of a security key signature's flags.
const USER_PRESENT: u8 = 0x01;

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

/// The file that a key's public half is read from: `<key>.pub`.
pub fn public_key_path(key: &Path) -> PathBuf {
    let mut path = key.as_os_str().to_owned();
    path.push(".pub");
    PathBuf::from(path)
}

/// Reads an OpenSSH public key file, refused in words where it cannot be
/// read.
pub fn read_public_key(path: &Path) -> Result<PublicKey, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("the public key {} is not read: {error}", path.display()))?;
    PublicKey::from_openssh(text.trim())
        .map_err(|error| format!("{} is not an OpenSSH public key: {error}", path.display()))
}

/// Refuses a key of any type but the two security key types, naming its
/// type and the two that sign an answer.
pub fn check_key_type(key: &PublicKey) -> Result<(), String> {
    match key.algorithm() {
        Algorithm::SkEd25519 | Algorithm::SkEcdsaSha2NistP256 => Ok(()),
        other => Err(format!(
            "a key of type {} signs without showing its member present; an answer is signed by {} or {}",
            other.as_str(),
            TYPES[0],
            TYPES[1]
        )),
    }
}

/// The public key that an armored SSH signature carries, where it reads.
pub fn signing_key(signature: &str) -> Option<PublicKey> {
    let signature = SshSig::from_pem(signature.trim_end().as_bytes()).ok()?;
    Some(PublicKey::new(signature.public_key().clone(), ""))
}

/// Verifies `signature`, an armored SSH signature, over `signed` by
/// `public_key`: one of the two security key types, in the namespace
/// `rollway`, hashed with SHA-512, by that key, verifying, and with its
/// user-presence flag set. Says why where it does not.
pub fn verify(public_key: &PublicKey, signed: &[u8], signature: &str) -> Result<(), String> {
    check_key_type(public_key)?;
    let signature = SshSig::from_pem(signature.trim_end().as_bytes())
        .map_err(|error| format!("its signature is not an SSH signature: {error}"))?;
    if signature.namespace() != NAMESPACE {
        return Err(format!(
            "its signature is in the namespace {}, not {NAMESPACE}",
            signature.namespace()
        ));
    }
    if signature.hash_alg() != HashAlg::Sha512 {
        return Err(format!(
            "its signature hashes with {}, not sha512",
            signature.hash_alg().as_str()
        ));
    }
    if signature.public_key() != public_key.key_data() {
        return Err("its signature is by another key".to_owned());
    }
    public_key
        .verify(NAMESPACE, signed, &signature)
        .map_err(|error| format!("its signature does not verify: {error}"))?;
    let bytes = signature.signature().as_bytes();
    let flags = bytes
        .len()
        .checked_sub(5)
        .map(|at| bytes[at])
        .ok_or("its signature carries no security key flags")?;
    if flags & USER_PRESENT == 0 {
        return Err(
            "the signature does not show its member present: its user-presence flag is unset"
                .to_owned(),
        );
    }
    Ok(())
}

/// A public key's fingerprint, `SHA256:<base64>`, as `ssh-keygen -l`
/// gives it, which names a key to a member.
pub fn fingerprint(key: &PublicKey) -> String {
    key.fingerprint(HashAlg::Sha256).to_string()
}

/// The member's own `ssh-keygen`, which signs with the key that a path
/// names and reads its public half from the file beside it, `<key>.pub`.
#[derive(Clone, Debug)]
pub struct SshKeygen {
    /// The program run to sign, `ssh-keygen`.
    pub program: PathBuf,
}

impl Default for SshKeygen {
    fn default() -> Self {
        SshKeygen {
            program: PathBuf::from("ssh-keygen"),
        }
    }
}

impl SshKeygen {
    /// The command that signs with `key`, not yet run:
    /// `ssh-keygen -Y sign -n rollway -f <key>`, the bytes on standard input
    /// and the signature on standard output, with the key's passphrase
    /// program as `SSH_ASKPASS` and `SSH_ASKPASS_REQUIRE=force` where the
    /// key has one, so that `ssh-keygen` runs it even where a terminal
    /// could ask.
    pub fn command(&self, key: &Key) -> Command {
        let mut command = Command::new(&self.program);
        let mut arguments: Vec<OsString> = ["-Y", "sign", "-n", NAMESPACE, "-f"]
            .into_iter()
            .map(OsString::from)
            .collect();
        arguments.push(key.path.as_os_str().to_owned());
        command.args(arguments);
        if let Some(askpass) = &key.askpass {
            command
                .env("SSH_ASKPASS", askpass)
                .env("SSH_ASKPASS_REQUIRE", "force");
        }
        command
    }
}

impl Keys for SshKeygen {
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, String> {
        let public_key = read_public_key(&public_key_path(&key.path))?;
        Ok(Box::new(SshKeygenSigner {
            program: self,
            key: key.clone(),
            public_key,
        }))
    }
}

/// The signer of one key through `ssh-keygen`.
struct SshKeygenSigner<'a> {
    program: &'a SshKeygen,
    key: Key,
    public_key: PublicKey,
}

impl Signer for SshKeygenSigner<'_> {
    fn public_key(&self) -> &PublicKey {
        &self.public_key
    }

    fn sign(&self, message: &[u8]) -> Result<String, String> {
        use std::io::{Read, Write};
        use std::process::Stdio;

        let did_not_sign = |words: &str| {
            format!(
                "the key's program did not sign: {} {}",
                self.program.program.display(),
                words.trim()
            )
        };
        let mut child = self
            .program
            .command(&self.key)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| did_not_sign(&format!("could not be run: {error}")))?;
        // The key's own prompt, a touch asked for, reaches the member as the
        // program writes it, and its words are kept for a failure.
        let mut stderr = child.stderr.take().expect("standard error is piped");
        let echo = std::thread::spawn(move || {
            let mut words = Vec::new();
            let mut buffer = [0u8; 1024];
            while let Ok(read) = stderr.read(&mut buffer) {
                if read == 0 {
                    break;
                }
                let _ = std::io::stderr().write_all(&buffer[..read]);
                words.extend_from_slice(&buffer[..read]);
            }
            String::from_utf8_lossy(&words).into_owned()
        });
        let written = child
            .stdin
            .take()
            .expect("standard input is piped")
            .write_all(message);
        let output = child.wait_with_output();
        let words = echo.join().unwrap_or_default();
        let output = output.map_err(|error| did_not_sign(&format!("did not finish: {error}")))?;
        if let Err(error) = written {
            return Err(did_not_sign(&format!(
                "did not read the answer: {error} {words}"
            )));
        }
        if !output.status.success() {
            return Err(did_not_sign(&format!(
                "exited with {}: {words}",
                output.status
            )));
        }
        String::from_utf8(output.stdout)
            .map_err(|_| did_not_sign("wrote a signature that is not text"))
    }
}

/// Keys made in software for the crate's unit tests, each made at random
/// when its test runs (no-credential-in-the-repository): a security key
/// that signs as `sk-ssh-ed25519@openssh.com` does with the flags that a
/// test chooses, and keys of other types, which are refused.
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

    use super::{Key, Keys, Signer, NAMESPACE};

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
        fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, String> {
            self.0.asked.borrow_mut().push(key.clone());
            let made = self
                .0
                .keys
                .borrow()
                .get(&key.path)
                .cloned()
                .ok_or_else(|| format!("the public key {}.pub is not read", key.path.display()))?;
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

        fn sign(&self, message: &[u8]) -> Result<String, String> {
            self.held.signatures.set(self.held.signatures.get() + 1);
            Ok(self.key.sign_as(NAMESPACE, HashAlg::Sha512, message))
        }

        fn tell(&self, words: &str) {
            self.held.told.borrow_mut().push_str(words);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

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

    /// `ssh-keygen`'s signer for a key with a passphrase program, shown
    /// without running it: `ssh-keygen -Y sign -n rollway -f <key>`, with
    /// `SSH_ASKPASS` the program and `SSH_ASKPASS_REQUIRE` `force`; and with
    /// no passphrase program, neither variable.
    #[test]
    fn the_command_of_ssh_keygens_signer() {
        let key = Key {
            path: PathBuf::from("/h/.ssh/id_ecdsa_sk"),
            askpass: Some(PathBuf::from("/bin/askpass")),
        };
        let command = SshKeygen::default().command(&key);
        assert_eq!(command.get_program(), "ssh-keygen");
        let arguments: Vec<&std::ffi::OsStr> = command.get_args().collect();
        assert_eq!(
            arguments,
            ["-Y", "sign", "-n", "rollway", "-f", "/h/.ssh/id_ecdsa_sk"]
        );
        let variables: Vec<(&std::ffi::OsStr, Option<&std::ffi::OsStr>)> =
            command.get_envs().collect();
        assert_eq!(
            variables,
            [
                ("SSH_ASKPASS".as_ref(), Some("/bin/askpass".as_ref())),
                ("SSH_ASKPASS_REQUIRE".as_ref(), Some("force".as_ref())),
            ]
        );
        let bare = SshKeygen::default().command(&Key {
            path: PathBuf::from("/k"),
            askpass: None,
        });
        assert_eq!(bare.get_envs().count(), 0);
    }

    /// A key's fingerprint is its SHA-256 as `ssh-keygen -l` gives it, and a
    /// signature carries the key that made it.
    #[test]
    fn a_keys_fingerprint_and_the_key_of_a_signature() {
        let member = SoftKey::new(Made::SecurityKey);
        let key = member.public_key();
        let fingerprint = fingerprint(&key);
        assert!(fingerprint.starts_with("SHA256:"), "{fingerprint}");
        assert_eq!(fingerprint.len(), 7 + 43, "{fingerprint}");
        let signature = member.sign_as(NAMESPACE, HashAlg::Sha512, SIGNED);
        assert_eq!(signing_key(&signature).unwrap().key_data(), key.key_data());
        assert_eq!(signing_key("no signature"), None);
    }
}
