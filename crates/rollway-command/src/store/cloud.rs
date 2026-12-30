//! How long a command waits for the cloud. One that only reads answers at
//! once from the host's copy where the cloud is out of reach or does not
//! answer in its usual time, and one that writes or signs waits for the
//! cloud's word (a-rollway-command-opens-its-store-only-to-read-or-write-it).
//!
//! weir asks again for seconds before it says that an ask failed, so a
//! command that only reads tries one connection itself, before its asks: with
//! no network that fails in a few milliseconds.

use std::path::Path;
use std::time::Duration;

use tokio::net::TcpStream;
use weir_attach::Attachment;

/// How long a command that only reads waits for a connection to the cloud.
pub const REACHED_IN: Duration = Duration::from_millis(1000);

/// The cloud's usual time for one answer, with room: a whole read took about
/// 950 ms on 2026-12-28. A command that only reads waits this long for the
/// ledger's head and for the plan's events, each, and any other command says
/// after it that it waits.
pub const USUALLY_IN: Duration = Duration::from_millis(2000);

/// How a command waits for one answer of the cloud.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    /// To the end of the bound, for a command that writes or signs.
    Whole,
    /// For the cloud's usual time, for a command that only reads.
    Usual,
    /// Not at all, for a command that only reads while the cloud is out of
    /// reach.
    None,
    /// Not at all, for any command of a computer that keeps no key for the
    /// cloud, which gives it nothing however long it waits.
    NoKey,
}

impl Wait {
    /// How long the wait is of one whose bound is `whole`. A command that only
    /// reads waits it whole where the copy `was_read` never, as it then has
    /// no last reading to answer from.
    pub fn bound(self, whole: Duration, was_read: bool) -> Duration {
        match self {
            Wait::None | Wait::NoKey => Duration::ZERO,
            Wait::Usual if was_read => whole.min(USUALLY_IN),
            Wait::Usual | Wait::Whole => whole,
        }
    }
}

/// What a person is told on a computer that keeps no key for the cloud of
/// `attachment`, with what to do. The account's page gives the command that
/// attaches a computer, so no command of another tool is named here
/// (a-wait-or-a-failure-shows-where-the-person-acted,
/// a-machine-attaches-once-through-weir-attach-for-every-tool).
pub fn no_key(attachment: &Attachment) -> String {
    format!(
        "this computer has no key for the cloud, so it can't sign in there. Attach it again: take \
         an attach code at {}/a/{}/machines, and run the command that the page shows with it",
        attachment.cloud_origin, attachment.account_id
    )
}

/// Tries one connection to the cloud that `host_toml` names, and gives why
/// there is none within [`REACHED_IN`]. A file that does not read says
/// nothing of the cloud: the opening of the store says that.
pub async fn reach(host_toml: &Path) -> Result<(), String> {
    let Ok(Some(attachment)) = weir_attach::read_attachment(host_toml) else {
        return Ok(());
    };
    let Some(address) = address(attachment.cloud_origin.as_str()) else {
        return Ok(());
    };
    match tokio::time::timeout(REACHED_IN, TcpStream::connect(&address)).await {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(error)) => Err(format!("no connection to {address}: {error}")),
        Err(_) => Err(format!(
            "no connection to {address} within {} ms",
            REACHED_IN.as_millis()
        )),
    }
}

/// The host and the port of `origin`, as `host:port`; none where it is no
/// origin of the web.
fn address(origin: &str) -> Option<String> {
    let (scheme, host) = origin.split_once("://")?;
    let port = match scheme {
        "https" => 443,
        "http" => 80,
        _ => return None,
    };
    let host = host.split('/').next()?;
    let has_port = host
        .rsplit_once(':')
        .is_some_and(|(_, port)| port.parse::<u16>().is_ok() && !host.ends_with(']'));
    Some(if has_port {
        host.to_owned()
    } else {
        format!("{host}:{port}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_of_an_origin() {
        for (origin, expected) in [
            ("https://cloud.example", Some("cloud.example:443")),
            ("http://cloud.example/", Some("cloud.example:80")),
            ("http://127.0.0.1:9", Some("127.0.0.1:9")),
            ("https://[::1]", Some("[::1]:443")),
            ("http://[::1]:8787", Some("[::1]:8787")),
            ("cloud.example", None),
        ] {
            assert_eq!(address(origin).as_deref(), expected, "{origin}");
        }
    }

    /// A command that only reads waits the cloud's usual time, and the whole
    /// bound only where the host has no last reading; one that writes waits
    /// the whole bound.
    #[test]
    fn the_bound_of_a_wait() {
        let whole = Duration::from_secs(10);
        for (wait, was_read, expected) in [
            (Wait::Whole, true, whole),
            (Wait::Whole, false, whole),
            (Wait::Usual, true, USUALLY_IN),
            (Wait::Usual, false, whole),
            (Wait::None, true, Duration::ZERO),
            (Wait::None, false, Duration::ZERO),
            (Wait::NoKey, true, Duration::ZERO),
            (Wait::NoKey, false, Duration::ZERO),
        ] {
            assert_eq!(wait.bound(whole, was_read), expected, "{wait:?} {was_read}");
        }
        let short = Duration::from_millis(5);
        assert_eq!(Wait::Usual.bound(short, true), short);
    }
}
