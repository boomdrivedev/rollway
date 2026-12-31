//! The command line as a program with a build's name of its own, which the
//! library's tests start in place of `rollway`, whose own is another at
//! each commit. It counts each member's act by the tests' own ledger, or, where
//! [`OWNER`] holds a key's OpenSSH line, by a computer's own ledger of that key. Where
//! [`TIMBER`] is set, it counts as `rollway` itself does, by the ledger that timber
//! gives. Its commands take a resident as it is and start none, so that no test leaves a
//! process, unless [`RESIDENT`] is set, which has them do as those of `rollway`.

use std::process::ExitCode;
use std::sync::Arc;

use rollway_command::ledger::Ledger;
use rollway_rules::counted::Holder;
use weir_sign::PublicKey;

#[path = "../tests/end_to_end/members.rs"]
mod members;

/// The variable that names the owner's key.
const OWNER: &str = "ROLLWAY_TESTS_OWNER";

/// The variable that has the program ask timber.
const TIMBER: &str = "ROLLWAY_TESTS_TIMBER";

/// The variable that has the program's commands start the resident, and have an older one
/// end.
const RESIDENT: &str = "ROLLWAY_TESTS_RESIDENT";

/// A computer's own ledger, which holds its owner's key alone.
struct Own(PublicKey);

impl Ledger for Own {
    fn named(&self) -> String {
        "the own ledger of the tests".to_owned()
    }

    fn holder(&self, asked: &PublicKey) -> Result<Option<Holder>, String> {
        let is_owners = asked.key_data() == self.0.key_data();
        Ok(is_owners.then(|| Holder {
            member: "prn-owner".to_owned(),
            after: 0,
            until: None,
            unsure: None,
        }))
    }

    fn is_own(&self) -> bool {
        true
    }
}

fn main() -> ExitCode {
    let build = rollway_command::Build {
        tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        built_by: "rustc 0.0.0 for a-test",
    };
    let keeps_a_resident = std::env::var_os(RESIDENT).is_some();
    if std::env::var_os(TIMBER).is_some() {
        return rollway_command::main(build, keeps_a_resident);
    }
    let ledger: Arc<dyn Ledger> = match std::env::var(OWNER) {
        Ok(line) => Arc::new(Own(PublicKey::from_openssh(&line).expect("a key's line"))),
        Err(_) => Arc::new(members::Members),
    };
    rollway_command::main_by_ledger(build, keeps_a_resident, ledger)
}
