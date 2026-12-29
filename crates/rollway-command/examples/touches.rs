//! A stand-in for `ssh-keygen -Y sign` with a security key that has a
//! passphrase, for a test that has no such key: the tests' own member's, made in
//! software. It asks the program of `SSH_ASKPASS` for the passphrase, then gives
//! it the notice of the touch as OpenSSH does, with `SSH_ASKPASS_PROMPT=none`
//! and its answer left unread. The signature shows a touch, unless
//! `<key>.untouched` lies beside the key.

use std::io::{Read as _, Write as _};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use weir_sign::soft::{Made, SoftKey, ABSENT};

/// The key's passphrase.
const PASSPHRASE: &str = "only-for-this-test";

fn main() -> ExitCode {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let [_, _, _, namespace, _, key] = &given[..] else {
        panic!("it takes -Y sign -n <namespace> -f <key>: {given:?}");
    };
    let mut act = Vec::new();
    std::io::stdin().read_to_end(&mut act).expect("the act");
    assert_eq!(std::env::var("SSH_ASKPASS_REQUIRE").as_deref(), Ok("force"));
    let program = std::env::var_os("SSH_ASKPASS").expect("a program for the passphrase");

    let mut asks = Command::new(&program);
    let answer = asks
        .arg(format!("Enter passphrase for \"{key}\": "))
        .output()
        .expect("it runs");
    if String::from_utf8_lossy(&answer.stdout).trim_end() != PASSPHRASE {
        eprintln!("Load key: incorrect passphrase supplied to decrypt private key");
        return ExitCode::from(255);
    }
    let mut notice = Command::new(&program);
    notice.arg("Confirm user presence for key");
    notice.env("SSH_ASKPASS_PROMPT", "none");
    let _ = notice.stdout(Stdio::null()).status();

    let mut signs = SoftKey::new(Made::Ed25519Sk, 1);
    if Path::new(&format!("{key}.untouched")).exists() {
        signs = signs.with_flags(ABSENT);
    }
    let signature = signs.sign(namespace, &act);
    let written = std::io::stdout().write_all(signature.as_bytes());
    written.expect("the signature is written");
    ExitCode::SUCCESS
}
