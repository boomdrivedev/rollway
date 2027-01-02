//! What a member reads once an act on the milestones is written: when it was
//! signed.

use super::{Signed, SHOWS};
use crate::commands::{next_command, waits_for_cloud, Answer, Host};
use crate::pages;
use crate::store::drive_store::Reached;

/// The answer to the act `signed`, which `line` says, or which `waits` names
/// where it waits for the cloud.
pub(super) async fn answered(host: &Host, signed: Signed, waits: &str, line: &str) -> Answer {
    let Signed { args, reached } = signed;
    if reached == Reached::Waits {
        return waits_for_cloud(waits, next_command(host, SHOWS), args);
    }
    Answer::new(pages::plain(line), args)
}
