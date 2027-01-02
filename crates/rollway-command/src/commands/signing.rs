//! The signing of a member's act on the host, which an answer to a
//! proposal and an approval of a bolt share, so that each is made and
//! checked alike
//! (a-members-answer-in-rollway-is-signed-on-the-host-with-their-own-key;
//! a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed;
//! weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//!
//! The first step finds the key, which timber names where the command does
//! not (rollway-signs-with-the-key-that-timber-names), checks its type and
//! asks the drive's ledger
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

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use weir_terminal::{Item, Page, State};

use super::{Host, Refused};
use crate::events::Event;
use crate::ledger::Ledger;
use crate::pages;
use crate::settings;
use crate::sign::{self, Key, PublicKey, SignError, Signer, NAMESPACE};
use crate::store::drive_store::Head;
use crate::timber;

/// A signature of the schema's form that no key made, which stands in an
/// event for the one to come while the event is checked.
const TO_COME: &str = "-----BEGIN SSH SIGNATURE-----\nAAAA\n-----END SSH SIGNATURE-----\n";

/// The signer of the key that timber names on this computer, for a command
/// that names none. Refused in the words `nobody`, with why there is none and
/// `or`, what the person can give in its place: where timber names no key or
/// does not answer, where the file that it names is of another key, and where
/// Rollway's settings still hold a key. No signing program runs.
pub(super) fn named<'a>(
    host: &'a Host,
    nobody: &str,
    or: &str,
) -> Result<Box<dyn Signer + 'a>, Refused> {
    // It can quote what timber, a settings file or a key's file holds.
    let refused = |why: String| {
        let why = timber::plain(&why);
        Refused::Words(format!("{nobody}: {why}, or {or}"))
    };
    settings::none(&host.vars).map_err(refused)?;
    let key = timber::signing_key(&*host.timber).map_err(refused)?;
    let named = PublicKey::from_openssh(&key.key)
        .map_err(|error| refused(format!("the key that timber names does not read: {error}")))?;
    // `ssh-keygen` runs the program for the passphrase, in that one call, and
    // Rollway never reads what it gives.
    let signer = host.keys.signer(&Key {
        path: key.file.clone(),
        askpass: key.askpass.clone(),
    });
    let signer = signer.map_err(|error| refused(error.to_string()))?;
    let held = signer.public_key();
    if held.key_data() != named.key_data() {
        return Err(refused(format!(
            "timber names the key {}, and its file {} is now of the key {}: name yours again with `timber init --key <file>`",
            sign::fingerprint(&named),
            key.file.display(),
            sign::fingerprint(held)
        )));
    }
    Ok(match key.askpass {
        Some(program) => Box::new(ByProgram {
            signer,
            file: key.file,
            program,
        }),
        None => signer,
    })
}

/// The signer of a key whose passphrase a program gives, which names that
/// program where the key did not open.
struct ByProgram<'a> {
    signer: Box<dyn Signer + 'a>,
    /// The key's file.
    file: PathBuf,
    program: PathBuf,
}

impl ByProgram<'_> {
    /// Why the key did not open. `ssh-keygen` says the same of a program that
    /// it can't run, of one that failed and of another key's passphrase.
    fn unopened(&self) -> SignError {
        let is = match self.program.metadata() {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => "is not there",
            Ok(held) if !held.is_file() || held.permissions().mode() & 0o111 == 0 => {
                "is no program that can run"
            }
            _ => "failed or gave another one",
        };
        let file = timber::plain(&self.file.display().to_string());
        SignError::NotSigned {
            program: timber::plain(&self.program.display().to_string()).into(),
            why: format!(
                "gives its passphrase, and it {is}; name the program with `timber init --key {file} --askpass <program>`"
            ),
        }
    }
}

impl Signer for ByProgram<'_> {
    fn public_key(&self) -> &PublicKey {
        self.signer.public_key()
    }

    fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
        let signed = self.signer.sign(namespace, act);
        signed.map_err(|error| match &error {
            SignError::NotSigned { why, .. } if why.contains("incorrect passphrase") => {
                self.unopened()
            }
            _ => error,
        })
    }

    fn tell(&self, words: &str) {
        self.signer.tell(words);
    }
}

/// The line that asks for the touch of `key`, the last that its holder is told
/// before it signs; none for a key that asks for none. `ssh-keygen` can give
/// its own notice to the program for the passphrase, where nobody reads it.
pub fn asks_touch(key: &PublicKey) -> Option<Page> {
    (!sign::is_plain(key)).then(|| {
        let mut page = Page::new();
        page.push(Item::new(State::Waits, "Touch your key to sign it.").bold());
        page
    })
}

/// The signer of the key `key`, else of the key that timber names, once its
/// type is one that the drive's ledger takes: a security key's, and on a
/// computer's own ledger a plain SSH key's too. `act` names the act in a
/// refusal, such as `the answer`. Refused naming `--key` where neither names a
/// key, naming the key's type where it signs with no one present and the
/// ledger takes none such, and naming the drive's page where the ledger holds
/// the key for no member; no signing program runs.
pub async fn signer<'a>(
    host: &'a Host,
    key: Option<&Path>,
    act: &str,
) -> Result<Box<dyn Signer + 'a>, Refused> {
    let signer = match key {
        Some(path) => host
            .keys
            .signer(&Key::at(path))
            .map_err(|error| Refused::Words(error.to_string()))?,
        None => named(host, &format!("no key signs {act}"), "give --key <key>")?,
    };
    let ledger = host.store.ledger().await;
    if !ledger.is_own() {
        sign::check_key_type(signer.public_key()).map_err(Refused::Words)?;
    }
    is_a_members(host, &*ledger, signer.public_key())?;
    Ok(signer)
}

/// Refuses `key` with the address of the drive's page, where the drive's
/// ledger was read just now and holds the key for no member. Any other ledger
/// that does not count the key, and a drive with no page, is left to the
/// check of the act, which says why.
fn is_a_members(host: &Host, ledger: &dyn Ledger, key: &PublicKey) -> Result<(), Refused> {
    if ledger.as_last_read().is_some() || !matches!(ledger.holder(key), Ok(None)) {
        return Ok(());
    }
    host.store.page().map_or(Ok(()), |page| {
        Err(Refused::Words(format!(
            "This key isn't yours on this drive yet. Answer on the drive's page: {page}"
        )))
    })
}

/// The event `name` of the arguments `args` with the form of a signature that is still to
/// come, by which it is checked before its key signs. `act` names it in a refusal.
pub(super) fn unsigned(name: &str, mut args: Value, act: &str) -> Result<Event, Refused> {
    args["signature"] = json!(TO_COME);
    Event::write(name, args)
        .map_err(|refused| Refused::Words(format!("{act} is refused: {refused}")))
}

/// The event `name` of the arguments `args`, signed by `signer`, the key's,
/// on `host`, which a command writes after the events `before` in one write.
///
/// It checks them all at `head` as the store does at the commit, tells the
/// key's holder what `told` holds, and that a key that asks for no touch signs
/// at once, has `signer` sign the RFC 8785 JSON of `args` without `signature`
/// in the namespace `rollway`, and checks the signature with weir-sign. `act`
/// names the act in a refusal, such as `the answer`.
/// Refused with the key told and asked nothing where the store would not
/// take the events, and else where the key does not sign or the check does
/// not take its signature.
pub fn signed(
    host: &Host,
    signer: &dyn Signer,
    head: &Head,
    before: &[Event],
    (name, args): (&str, Value),
    told: &[Page],
    act: &str,
) -> Result<Event, Refused> {
    let mut events = before.to_vec();
    let unsigned = unsigned(name, args.clone(), act)?;
    let signed = rollway_rules::signed::signed_bytes(&unsigned.args());
    events.push(unsigned);
    head.takes(&events, signer.public_key())?;

    let at_once = sign::is_plain(signer.public_key()).then(|| {
        let words = "It is a plain SSH key, which asks for no touch and signs at once.";
        pages::plain(words)
    });
    let told = told.iter().chain(&at_once);
    let told: String = told.map(|page| page.render(&host.tells)).collect();
    signer.tell(&told);
    let signature = signer
        .sign(NAMESPACE, &signed)
        .map_err(|error| Refused::Words(error.to_string()))?;
    let verified = if head.acts.is_of_own_ledger() {
        sign::verify_any(signer.public_key(), &signed, &signature).map(|_| ())
    } else {
        sign::verify(signer.public_key(), &signed, &signature)
    };
    verified.map_err(|why| Refused::Words(format!("{act} is not written: {why}")))?;
    let mut args = args;
    args["signature"] = json!(signature);
    Event::write(name, args)
        .map_err(|refused| Refused::Words(format!("{act} is refused: {refused}")))
}

/// Puts into `json`, the answer to an act that `key` signed, that no touch
/// signed it, where none did. Whoever reads the act later has the same from
/// its signature, which holds the key
/// (a-members-answer-in-rollway-is-signed-on-the-host-with-their-own-key).
pub fn put_touch(json: &mut Value, key: &PublicKey) {
    if sign::is_plain(key) {
        json["touch"] = json!(false);
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;
    use std::sync::Arc;

    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::support;
    use crate::ledger::given::Given;
    use crate::ledger::{AsLastRead, Unread};
    use crate::sign::soft::{Made, SoftKeys};
    use crate::sign::SshKeygen;

    /// A key's file whose name controls a terminal, and that now holds another
    /// key: refused with the name as it is written, before any key signs.
    #[test]
    fn a_file_of_another_key_with_a_name_that_controls_a_terminal() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let path = kit.state().join("key\u{1b}[2J");
            keys.make(&path, Made::Ed25519Sk);
            let other = keys.make(&kit.state().join("other"), Made::Ed25519Sk);
            host.keys = Box::new(keys.clone());
            let timber = crate::timber::script::Script::default();
            timber.names(&path, &other);
            host.timber = Box::new(timber);
            let Err(Refused::Words(words)) = named(&host, "no key signs", "stop").map(|_| ())
            else {
                panic!("the file of another key is taken");
            };
            assert!(words.contains("is now of the key"), "{words}");
            assert!(words.contains(r"key\u{1b}[2J"), "{words}");
            assert!(!words.chars().any(char::is_control), "{words}");
            assert_eq!(keys.signatures(), 0);
        });
    }

    /// A program at `path` that gives `passphrase`. A shell writes it, so no
    /// process that another test starts holds it open for writing when it runs.
    fn gives(path: PathBuf, passphrase: &str) -> PathBuf {
        let write = r#"printf '#!/bin/sh\necho %s\n' "$2" > "$1" && chmod 700 "$1""#;
        let mut shell = Command::new("sh");
        shell.args(["-c", write, "sh"]).arg(&path).arg(passphrase);
        assert!(shell.status().unwrap().success());
        path
    }

    /// `ssh-keygen` signs with a key that has a passphrase by the program that
    /// timber names for it. One that is not there, that can't run, that fails
    /// and that gives another passphrase are refused in one sentence, which
    /// names the program and holds nothing that it gave.
    #[test]
    fn the_program_that_gives_the_passphrase() {
        const RIGHT: &str = "only-for-this-test";
        const WRONG: &str = "of-no-key-at-all";
        kit::run(Setup::default(), |kit| async move {
            let folder = kit.state().join("keys");
            std::fs::create_dir_all(&folder).unwrap();
            let file = folder.join("owner");
            let mut makes = Command::new("ssh-keygen");
            makes.args(["-q", "-t", "ed25519", "-C", "a test's own", "-N", RIGHT]);
            assert!(makes.arg("-f").arg(&file).status().unwrap().success());
            let public = std::fs::read_to_string(folder.join("owner.pub")).unwrap();
            let public = PublicKey::from_openssh(public.trim()).unwrap();
            let mut host = support::host(&kit, "");
            host.keys = Box::new(SshKeygen::default());
            let timber = crate::timber::script::Script::default();
            host.timber = Box::new(timber.clone());
            gives(folder.join("right"), RIGHT);
            gives(folder.join("wrong"), WRONG);
            gives(folder.join("fails"), &format!("{WRONG}; exit 1"));
            std::fs::write(folder.join("text"), RIGHT).unwrap();
            for (name, is) in [
                ("right", None),
                ("wrong", Some("failed or gave another one")),
                ("fails", Some("failed or gave another one")),
                ("text", Some("is no program that can run")),
                ("missing", Some("is not there")),
            ] {
                let program = folder.join(name);
                timber.names_with(&file, &public, Some(&program));
                let signer = named(&host, "no key signs", "stop");
                let signer = signer.unwrap_or_else(|_| panic!("timber names a key"));
                let signed = signer.sign(NAMESPACE, b"an act");
                let Some(is) = is else {
                    sign::verify_any(&public, b"an act", &signed.unwrap()).unwrap();
                    continue;
                };
                assert_eq!(
                    signed.unwrap_err().to_string(),
                    format!(
                        "the key's program did not sign: {} gives its passphrase, and it {is}; name the program with `timber init --key {} --askpass <program>`",
                        program.display(),
                        file.display()
                    )
                );
            }
        });
    }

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
                as_last_read: Some(AsLastRead {
                    since: None,
                    has_no_key: false,
                }),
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
