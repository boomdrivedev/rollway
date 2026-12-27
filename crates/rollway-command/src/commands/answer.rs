//! `rollway approve`, `rollway send-back` and `rollway drop`: a member's
//! answer to one part of a waiting proposal, signed on the host by their
//! security key through weir's signing crate
//! (a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key;
//! a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom;
//! a-proposal-takes-a-yes-for-each-owners-part;
//! weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//!
//! The answer reads the store and shuts it, names the proposal and the
//! part, which `--part` names by its owner where the proposal has several,
//! and judges the act against the standing before any key is asked. It
//! then finds the key and checks its type, and tells the member what the
//! answer takes, has the key sign the RFC 8785 JSON of the event's
//! arguments without `signature` and checks the signature, through the two
//! steps of [`signing`] that an approval of a bolt shares, with no store
//! open while the key waits for its touch
//! (a-rollway-command-opens-its-store-only-to-read-or-write-it). It writes
//! `v5.ProposalPartAnswered`, which the rules judge again at the head. It
//! names the proposal and the part by the hashes that the member read, so an
//! answer to a proposal that changed since is refused, and says so.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use livestore_schema::Event as _;
use rollway_rules::act::{Answer as Given, AnswerPart, AnsweredUnit};
use rollway_rules::records::Places;
use rollway_rules::signed::made;
use rollway_rules::{
    judge, turns, Act, PartState, Proposal, ProposalPart, ProposalState, Standing,
};
use serde_json::{json, Value};
use time::{OffsetDateTime, UtcOffset};
use weir_bounded::Halt;
use weir_resident::children::{Call, Run};

use super::planned;
use super::proposals::own;
use super::signing;
use super::{moment, next_command, one_waiting, Answer, Host, Outcome, Refused, PROPOSALS};
use crate::events::{v5, Event};
use crate::flume;
use crate::sheet::{self, Look, Statements};
use crate::sign::{self, Signer};
use crate::store::acts::Acts;

/// A member's answer, as its command names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answering {
    Approve,
    SendBack,
    Drop,
}

impl Answering {
    fn given(self) -> Given {
        match self {
            Answering::Approve => Given::Approved,
            Answering::SendBack => Given::SentBack,
            Answering::Drop => Given::Dropped,
        }
    }

    /// The answer's word in the event, and what it does in words.
    fn words(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Answering::Approve => ("approved", "approves", "is approved"),
            Answering::SendBack => ("sent-back", "sends back", "is sent back"),
            Answering::Drop => ("dropped", "drops", "is dropped"),
        }
    }
}

/// A part by its owner in words: the part of a member, or the part of no
/// owner.
pub(crate) fn part_words(owner: Option<&str>) -> String {
    match owner {
        Some(member) => format!("the part of {member}"),
        None => "the part of no owner".to_owned(),
    }
}

/// `items` in words, joined by commas and a last `and`.
fn listed(items: &[String]) -> String {
    match items {
        [] => "none".to_owned(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// The owner of the part of `parts`, the parts of proposal `id`, that
/// `part`, `--part`, names by its owner's member id, or `none` for the
/// part of no owner, or the one part where `part` names none: refused
/// naming each part's owner where it names no part of them, or names none
/// of several.
fn chosen(id: &str, parts: &[ProposalPart], part: Option<&str>) -> Result<Option<String>, Refused> {
    let owners: Vec<String> = parts
        .iter()
        .map(|part| part.owner.as_deref().unwrap_or("none").to_owned())
        .collect();
    let named = match part {
        None if parts.len() == 1 => return Ok(parts[0].owner.clone()),
        None => None,
        Some("none") => Some(None),
        Some(member) => Some(Some(member.to_owned())),
    };
    match named {
        Some(owner) if parts.iter().any(|part| part.owner == owner) => Ok(owner),
        Some(owner) => Err(Refused::NotFound {
            words: format!(
                "proposal {id} has no {}: its parts are of {}; name one with --part <member>, or --part none for the part of no owner",
                part_words(owner.as_deref()).trim_start_matches("the "),
                listed(&owners)
            ),
            next: vec![format!("rollway show {id}")],
        }),
        None => Err(Refused::Ambiguous {
            words: format!(
                "proposal {id} has {} parts, of {}: name the part that this answers with --part <member>, or --part none for the part of no owner",
                parts.len(),
                listed(&owners)
            ),
            next: vec![format!("rollway show {id}")],
        }),
    }
}

/// What the answer leaves of proposal `id` in `after`, the standing that
/// it leaves, in words: that the plan changes with it, that the proposal
/// ends dropped, or which of its parts as the change `changes` leaves them
/// still wait.
fn outcome_words(after: &Standing, id: &str, changes: u64) -> String {
    match after.proposal(id).map(|proposal| proposal.state) {
        Some(ProposalState::Approved) => "With it the plan changes.".to_owned(),
        Some(ProposalState::Dropped) => {
            "With it each part is dropped, and the plan stands as it stood.".to_owned()
        }
        _ => {
            let waiting: Vec<String> = after
                .part_standings(id, changes)
                .unwrap_or_default()
                .into_iter()
                .filter(|part| !matches!(part.state, PartState::Approved | PartState::Dropped))
                .map(|part| part_words(part.part.owner.as_deref()))
                .collect();
            format!(
                "The plan does not change with it, and the proposal then waits on {}.",
                listed(&waiting)
            )
        }
    }
}

/// Where proposal `id` stands in `after`, as its answer names it: approved,
/// dropped, or waiting on which of its parts.
fn proposal_words(after: &Standing, id: &str, changes: u64) -> String {
    match after.proposal(id).map(|proposal| proposal.state) {
        Some(ProposalState::Approved) => "the proposal is approved".to_owned(),
        Some(ProposalState::Dropped) => "the proposal is dropped".to_owned(),
        _ => {
            let waiting: Vec<String> = after
                .part_standings(id, changes)
                .unwrap_or_default()
                .into_iter()
                .filter(|part| !matches!(part.state, PartState::Approved | PartState::Dropped))
                .map(|part| part_words(part.part.owner.as_deref()))
                .collect();
            format!("the proposal waits on {}", listed(&waiting))
        }
    }
}

/// The units whose turn comes with the answer, which leaves `after` of
/// `before`, in words, or nothing where it brings none.
fn starts_words(before: &Standing, after: &Standing) -> String {
    let before = turns(before);
    let started = turns(after).into_iter().filter(|unit| {
        let mut before = before.iter();
        !before.any(|each| each.id == unit.id)
    });
    let started: Vec<String> = started.map(|unit| unit.name.clone()).collect();
    if started.is_empty() {
        return String::new();
    }
    format!(" The units that can then start: {}.", listed(&started))
}

/// A member's answer to one part of a proposal, which the rules take on the
/// standing that it was read from, and that no key has signed yet.
pub(super) struct Judged<'a> {
    standing: &'a Standing,
    answering: Answering,
    proposal: &'a str,
    owner: Option<String>,
    /// The last change of the proposal, which the answer reads up to.
    changes: u64,
    /// The units that a yes makes or changes, and none of another answer.
    units: Vec<AnsweredUnit>,
    /// The standing that the answer leaves.
    after: Standing,
}

impl<'a> Judged<'a> {
    /// The answer `answering` to the part of `owner` of the proposal
    /// `proposal`, on `standing`; refused where the rules refuse it.
    pub(super) fn of(
        standing: &'a Standing,
        answering: Answering,
        proposal: &'a str,
        owner: Option<String>,
    ) -> Result<Judged<'a>, Refused> {
        let changes = standing.proposal(proposal);
        let changes = changes.map(Proposal::last_change).unwrap_or_default();
        let units = match answering {
            Answering::Approve => standing
                .part_yes_units(proposal, owner.as_deref(), changes)
                .unwrap_or_default(),
            Answering::SendBack | Answering::Drop => Vec::new(),
        };
        let act = Act::AnswerPart(AnswerPart {
            proposal: proposal.to_owned(),
            proposal_hash: None,
            part_hash: None,
            owner: owner.clone(),
            answer: answering.given(),
            changes,
            units: units.clone(),
        });
        let mut after = standing.clone();
        judge(&mut after, &act)?;
        Ok(Judged {
            standing,
            answering,
            proposal,
            owner,
            changes,
            units,
            after,
        })
    }

    /// The arguments of the answer's `v5.ProposalPartAnswered` with the
    /// notes `notes`, at `at`, after the signed acts `acts` of the store:
    /// it tells the key's holder `words`, and `signer` signs them.
    pub(super) fn signed(
        &self,
        acts: &Acts,
        signer: &dyn Signer,
        (notes, at): (&str, &str),
        words: &str,
    ) -> Result<Value, Refused> {
        let own = json!({
            "proposal": self.proposal,
            "owner": self.owner,
            "answer": self.answering.words().0,
            "changes": self.changes,
            "units": self.units,
            "notes": notes,
            "at": at,
        });
        let maker = acts.maker(Some(signer.public_key()));
        let mut args =
            made(self.standing, "ProposalPartAnswered", own, &maker).map_err(Refused::Words)?;
        args["signature"] = json!(signing::signed(signer, &args, words, "the answer")?);
        Ok(args)
    }
}

/// The `v5.ProposalPartAnswered` of the signed arguments `args`.
pub(super) fn event_of(args: Value) -> Result<Event, Refused> {
    Event::write(v5::ProposalPartAnswered::NAME, args)
        .map_err(|refused| Refused::Words(format!("the answer is refused: {refused}")))
}

/// The host's offset from UTC now, as its program `date` gives it, `+0100`;
/// none where it gives none. No crate that Rollway builds reads the zone.
fn zone(run: &dyn Run) -> Option<UtcOffset> {
    let mut command = Command::new("date");
    command.arg("+%z");
    let call = Call::new("date", command, Duration::from_secs(2));
    let ended = run.output(call, &Halt::default()).ok()?;
    let said = String::from_utf8(ended.stdout).ok()?;
    let (sign, digits) = match said.trim().split_at_checked(1)? {
        ("+", digits) => (1, digits),
        ("-", digits) => (-1, digits),
        _ => return None,
    };
    let (hours, minutes) = digits.split_at_checked(2)?;
    let (hours, minutes): (i8, i8) = (hours.parse().ok()?, minutes.parse().ok()?);
    UtcOffset::from_hms(sign * hours, sign * minutes, 0).ok()
}

/// The time of day of `at` for a person, `3:51 PM`, in `zone`, or in UTC,
/// saying so, where there is none.
fn time_of_day(at: OffsetDateTime, zone: Option<UtcOffset>) -> String {
    let local = at.to_offset(zone.unwrap_or(UtcOffset::UTC));
    let half = if local.hour() < 12 { "AM" } else { "PM" };
    let hour = match local.hour() % 12 {
        0 => 12,
        hour => hour,
    };
    let utc = if zone.is_none() { " UTC" } else { "" };
    format!("{hour}:{:02} {half}{utc}", local.minute())
}

/// Answers the part that `part` names of the proposal that `given` names,
/// or with none given of the one that waits, as `answering`, with the notes `notes`, signed by the key `key`, else by
/// the key of Rollway's settings. The member reads the sheet before they
/// sign, with every word where `full`.
pub async fn answer(
    host: &mut Host,
    answering: Answering,
    given: Option<&str>,
    part: Option<&str>,
    notes: Option<&str>,
    key: Option<&Path>,
    full: bool,
) -> Outcome {
    let read = host
        .store
        .reading(|reading| {
            let standing = reading.standing()?;
            let id = match one_waiting(&standing, given, &[]) {
                Ok(id) => id,
                Err(refused) => return Ok(Err(refused)),
            };
            let columns = own(&reading.proposals()?, &id);
            let has_place = planned::has_place(reading, &id)?;
            Ok(Ok((standing, id, columns, reading.acts()?, has_place)))
        })
        .await
        .map_err(Refused::Words)?;
    let (standing, id, columns, acts, has_place) = read?;
    let proposal = standing.proposal(&id).ok_or_else(|| Refused::NotFound {
        words: format!("no proposal {id} is made"),
        next: vec![PROPOSALS.to_owned()],
    })?;
    let changes = proposal.last_change();
    let parts = standing.parts(&id, changes).unwrap_or_default();
    let owner = if proposal.waits() {
        chosen(&id, &parts, part)?
    } else {
        parts.first().and_then(|part| part.owner.clone())
    };
    let judged = Judged::of(&standing, answering, &id, owner)?;

    let signer = signing::signer(host, key, "the answer")?;

    let (_, does, done) = answering.words();
    let whose = part_words(judged.owner.as_deref());
    let after = &judged.after;
    let at = (host.clock)();
    let fingerprint = sign::fingerprint(signer.public_key());
    let statements = if full {
        Statements::of(host, &standing, &id)
    } else {
        Statements::default()
    };
    let look = Look {
        answering: Some((answering.given(), judged.owner.as_deref())),
        ..Look::of(host, &id, full)
    };
    let sheet = sheet::drawn(
        &standing,
        &id,
        &columns,
        &statements,
        &acts.answers(&id),
        &[],
        "",
        &look,
    )
    .map(|sheet| sheet.text)
    .unwrap_or_default();
    let approves = after
        .proposal(&id)
        .is_some_and(|proposal| proposal.state == ProposalState::Approved);
    let does = if full {
        format!(
            "This {does} {whose} of proposal {id}, reading its changes up to {changes}, and makes or changes {} units. {}{} ",
            judged.units.len(),
            outcome_words(after, &id, changes),
            starts_words(&standing, after)
        )
    } else if approves {
        // The sheet's first line asks it.
        String::new()
    } else {
        format!("{} ", outcome_words(after, &id, changes))
    };
    let key_words = if full {
        format!("The key {fingerprint} signs it now.")
    } else {
        "Your key signs it now.".to_owned()
    };
    let words = format!("{sheet}\n{does}{key_words}\n");
    let signed_at = moment(at);
    let given = (notes.unwrap_or_default(), signed_at.as_str());
    let mut args = judged.signed(&acts, signer.as_ref(), given, &words)?;
    host.store.write(&event_of(args.clone())?).await?;
    args["key"] = json!(fingerprint);
    let state = after.proposal(&id).map(|proposal| proposal.state);
    args["state"] = json!(state);
    let mut text = if full {
        format!("{whose} of proposal {id} {done}, reading its changes up to {changes}, signed by {fingerprint}\n")
    } else {
        String::new()
    };
    let time = time_of_day(at, zone(&*host.run));
    let approved = state == Some(ProposalState::Approved);
    // On a drive with the cloud the broker starts the units.
    let clouds = host.store.syncing().is_some();
    if approved && clouds {
        text.push_str(&format!(
            "Yes, signed at {time}. The drive's cloud starts it.\n"
        ));
    } else if approved {
        // A yes alone starts nothing, and this line is where it says so.
        text.push_str(&format!("Yes, signed at {time}. "));
    } else {
        text.push_str(&format!(
            "Signed at {time}: {whose} {done}, and {}.\n",
            proposal_words(after, &id, changes)
        ));
    }
    let next = if approved && !clouds {
        Some(("Start it and watch", "rollway run --follow"))
    } else if state == Some(ProposalState::Waiting) {
        Some(("See what still waits", "rollway show"))
    } else {
        None
    };
    if let Some((words, command)) = next {
        let command = next_command(host, command);
        text.push_str(&format!("{words}: {command}\n"));
        args["next"] = json!([command]);
    }
    // The answer stands whatever flume says.
    if has_place && planned::is_answered(after, &id) {
        if let Err(why) = end_place(host).await {
            let again = match host.store.syncing() {
                None => ", and the next `rollway run` asks again",
                Some(_) => "",
            };
            text.push_str(&format!(
                "the planning run's place is still open in flume{again}: {why}\n"
            ));
        }
    }
    Ok(Answer { text, json: args })
}

/// Ends the place of each planning run whose proposal is answered, or gives
/// why one stays open.
async fn end_place(host: &Host) -> Result<(), String> {
    let mut places = Places::default();
    let drive = host.store.drive().as_str();
    places.take(&flume::launches(&*host.run, drive, 0)?.records);
    let left = planned::end(host, &places).await?;
    match left.into_iter().next() {
        Some((_, change)) => Err(change.words.unwrap_or_default()),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use time::format_description::well_known::Rfc3339;

    use rollway_rules::signed::act_hash;
    use rollway_rules::{BoltState, Rule, UnitState};
    use serde_json::{json, Value};
    use ssh_key::{PublicKey, SshSig};
    use weir_resident::kit::{self, Kit, Scripted, Setup};

    use super::*;
    use crate::commands::support::{self, id, made_bolt, unit, AT, PLACE, SIGNATURE};
    use crate::commands::Vars;
    use crate::sign::soft::{Made, SoftKeys, ABSENT};
    use crate::sign::Key;

    /// The host of a test with keys made in software, and the path of a
    /// security key among them.
    fn host_with_key(kit: &Kit) -> (Host, SoftKeys, PathBuf) {
        let mut host = support::host(kit, "");
        let keys = SoftKeys::default();
        let path = kit.state().join("id_ed25519_sk");
        keys.make(&path, Made::Ed25519Sk);
        host.keys = Box::new(keys.clone());
        (host, keys, path)
    }

    /// Member A, who owns the first unit's part of a proposal of two parts.
    const ADA: &str = "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40";
    /// Member B, who owns the second unit's part.
    const SAM: &str = "mbr-7a2c6e1b-8d40-4e8b-9f3d-0b6f4d2e5c1a";

    /// Makes the waiting proposal `0xa1`, which makes the bolt `0xb1` with
    /// the units `0xc1` and `0xc2`, with no parts set, so of one part of no
    /// owner.
    async fn waiting(host: &Host) -> String {
        let (proposal, bolt) = (id(0xa1), id(0xb1));
        support::made(
            host,
            &proposal,
            &[made_bolt(&bolt, "the-bolt")],
            &[
                unit(&id(0xc1), Some(&bolt), "first", &[]),
                unit(&id(0xc2), Some(&bolt), "second", &[]),
            ],
        )
        .await;
        proposal
    }

    /// Makes the waiting proposal of [`waiting`], with its parts set at
    /// change 0: the unit `0xc1` in `ADA`'s part, and the unit `0xc2` in
    /// the part of `second`, a member or none, each part with the bolt.
    async fn of_two_parts(host: &Host, second: Option<&str>) -> String {
        let proposal = waiting(host).await;
        let parts = [
            json!({"owner": ADA, "intents": [], "bolts": [id(0xb1)], "units": [id(0xc1)]}),
            json!({"owner": second, "intents": [], "bolts": [id(0xb1)], "units": [id(0xc2)]}),
        ];
        support::write(
            host,
            "v5.ProposalPartsSet",
            json!({"proposal": proposal, "change": 0, "parts": parts, "at": AT}),
        )
        .await;
        proposal
    }

    /// The arguments of the last `v5.ProposalPartAnswered` of `proposal` that the
    /// store's log holds.
    async fn answered(host: &Host, proposal: &str) -> Option<Value> {
        host.store
            .reading(|reading| reading.event(v5::ProposalPartAnswered::NAME, "proposal", proposal))
            .await
            .unwrap()
    }

    /// A yes of a proposal of one part with `--notes "Yes."`: the store
    /// holds one `v5.ProposalPartAnswered`, approved, naming the part's owner, none,
    /// reading the proposal's last change, with the notes, and the plan
    /// holds the bolt open with its two units queued.
    #[test]
    fn a_yes() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let clock = support::empty_flume();
            clock.script("date", &["+%z"], kit::Answer::code(0).stdout("+0651\n"));
            host.run = Box::new(clock);
            let proposal = waiting(&host).await;
            let answer = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                Some("Yes."),
                Some(&path),
                false,
            )
            .await
            .unwrap();
            assert_eq!(answer.json["answer"], "approved");
            assert_eq!(answer.json["state"], "approved");
            assert_eq!(
                support::logged(&kit).await,
                ["v1.ProposalMade", "v5.ProposalPartAnswered"]
            );
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["answer"], "approved");
            assert_eq!(args["owner"], Value::Null);
            assert_eq!(args["changes"], 0);
            assert_eq!(args["notes"], "Yes.");
            assert_eq!(args["at"], support::NOW);
            assert_eq!(args["format"], "rollway-act/1");
            assert_eq!(args["act"], "ProposalPartAnswered");
            assert_eq!(args["drive"], host.store.drive().as_str());
            assert_eq!(args["read_up_to"]["number"], 1);
            assert_eq!(args["signers_last_act"], Value::Null);
            let (standing, _) = host.store.read().await.unwrap();
            let bolt = standing.plan.bolt(&id(0xb1)).unwrap();
            assert_eq!(bolt.state, BoltState::Open);
            let states: Vec<UnitState> =
                standing.plan.units.iter().map(|unit| unit.state).collect();
            assert_eq!(states, [UnitState::Queued, UnitState::Queued]);
            assert_eq!(keys.signatures(), 1);
            let told = keys.told();
            assert!(told.starts_with("Build these 2 pieces?\n"), "{told}");
            assert!(
                told.ends_with(&format!("\n{proposal}\n\nYour key signs it now.\n")),
                "{told}"
            );
            assert_eq!(
                answer.text,
                "Yes, signed at 3:51 PM. Start it and watch: rollway run --follow\n"
            );
        });
    }

    /// Moments and the offsets that `date` gives: each time as a clock on the
    /// wall shows it, and in UTC, saying so, where `date` gives no offset.
    #[test]
    fn a_time_of_day() {
        for (at, said, time) in [
            ("2026-12-11T20:51:09Z", "-0500\n", "3:51 PM"),
            ("2026-12-11T05:07:00Z", "-0500\n", "12:07 AM"),
            ("2026-12-11T06:30:00Z", "+0530\n", "12:00 PM"),
            ("2026-12-11T09:00:00Z", "", "9:00 AM UTC"),
            ("2026-12-11T09:00:00Z", "EST\n", "9:00 AM UTC"),
        ] {
            let run = Scripted::default();
            run.script("date", &["+%z"], kit::Answer::code(0).stdout(said));
            let at = OffsetDateTime::parse(at, &Rfc3339).unwrap();
            assert_eq!(time_of_day(at, zone(&run)), time, "{said:?}");
        }
    }

    /// The words that the member is told with every word asked for give the
    /// full sheet and what the answer does, and what the key signs is what it
    /// signs without them.
    #[test]
    fn a_yes_that_reads_every_word() {
        let (say, said) = std::sync::mpsc::channel();
        for full in [false, true] {
            let say = say.clone();
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, keys, path) = host_with_key(&kit);
                let proposal = waiting(&host).await;
                let yes = Answering::Approve;
                answer(&mut host, yes, None, None, None, Some(&path), full)
                    .await
                    .unwrap();
                let told = keys.told();
                let does = format!("This approves the part of no owner of proposal {proposal}");
                assert_eq!(told.contains(&does), full, "{told}");
                assert_eq!(told.contains(support::CLAIM), full, "{told}");
                let mut args = answered(&host, &proposal).await.unwrap();
                // Each kit makes a key and a store of its own.
                args["signature"] = Value::Null;
                args["read_up_to"]["head"] = Value::Null;
                say.send(args).unwrap();
            });
        }
        assert_eq!(said.recv().unwrap(), said.recv().unwrap());
    }

    /// A member answers two parts, one after the other: the second answer
    /// names the first by its hash, and both verify.
    #[test]
    fn the_second_answer_names_the_first() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, None).await;
            let mut signed = Vec::new();
            for part in [ADA, "none"] {
                let yes = Answering::Approve;
                let id = Some(&*proposal);
                answer(&mut host, yes, id, Some(part), None, Some(&path), false)
                    .await
                    .unwrap();
                signed.push(answered(&host, &proposal).await.unwrap());
            }
            assert_eq!(signed[0]["signers_last_act"], Value::Null);
            assert_eq!(signed[1]["signers_last_act"], act_hash(&signed[0]));
            let acts = host.store.reading(|reading| reading.acts()).await.unwrap();
            assert_eq!(acts.unverified_unit(&id(0xc1)), None);
        });
    }

    /// A yes that names no proposal: of the one that waits it is the
    /// answer; where none waits or two do, it takes nothing, asks no key and
    /// names each that waits.
    #[test]
    fn a_yes_with_no_id() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let yes = Answering::Approve;
            let none = answer(&mut host, yes, None, None, None, Some(&path), false).await;
            assert_eq!(support::kind(none).0, "not_found");

            let proposal = waiting(&host).await;
            let answered = answer(&mut host, yes, None, None, None, Some(&path), false).await;
            assert_eq!(answered.unwrap().json["proposal"], json!(proposal));
            assert_eq!(keys.signatures(), 1);

            let (first, second) = (id(0xa8), id(0xa9));
            let other = "boomdrivedev/boom";
            for (proposal, repository) in [(&first, support::ROLLWAY), (&second, other)] {
                let mut tidy = support::no_bolt(&id(proposal.as_bytes()[31]), "tidy");
                tidy["repository"] = json!(repository);
                support::made(&host, proposal, &[], &[tidy]).await;
            }
            let two = answer(&mut host, yes, None, None, None, Some(&path), false).await;
            let Err(Refused::Ambiguous { words, .. }) = two else {
                panic!("{two:?}");
            };
            assert!(words.contains(&first) && words.contains(&second), "{words}");
            assert_eq!(keys.signatures(), 1);
        });
    }

    /// A send back of `SAM`'s part of a proposal of two parts: the store
    /// holds one `v5.ProposalPartAnswered`, sent back, naming `SAM` and no unit,
    /// the proposal waits, and the plan stands as it stood.
    #[test]
    fn a_proposal_sent_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, Some(SAM)).await;
            let (before, _) = host.store.read().await.unwrap();
            answer(
                &mut host,
                Answering::SendBack,
                Some(&proposal),
                Some(SAM),
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["answer"], "sent-back");
            assert_eq!(args["owner"], SAM);
            assert_eq!(args["units"], json!([]));
            assert_eq!(args["notes"], "");
            let (after, _) = host.store.read().await.unwrap();
            assert_eq!(after.plan, before.plan);
            assert!(after.proposals[0].waits());
        });
    }

    /// A yes of `ADA`'s part of a proposal of two parts, with `--part`
    /// naming `ADA`: the store holds one `v5.ProposalPartAnswered` of `ADA`'s part,
    /// the answer says that the proposal waits on the other part, and the
    /// plan stands as it stood.
    #[test]
    fn the_first_yes_of_two_parts() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, Some(SAM)).await;
            let (before, _) = host.store.read().await.unwrap();
            let answer = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                Some(ADA),
                Some("Keep it small."),
                Some(&path),
                false,
            )
            .await
            .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["owner"], ADA);
            assert_eq!(
                args["units"],
                json!([{"unit": id(0xc1), "claims": [support::CLAIM]}])
            );
            assert_eq!(answer.json["state"], "waiting");
            assert!(
                answer
                    .text
                    .ends_with(&format!("the part of {ADA} is approved, and the proposal waits on the part of {SAM}.\nSee what still waits: rollway show\n")),
                "{}",
                answer.text
            );
            assert!(keys.told().contains(&format!(
                "Build this piece?\nyou answer the part of {ADA}: first\n"
            )));
            assert!(keys.told().contains(&format!(
                "The plan does not change with it, and the proposal then waits on the part of {SAM}."
            )));
            let (after, _) = host.store.read().await.unwrap();
            assert_eq!(after.plan, before.plan);
            assert!(after.proposals[0].waits());
            // The next one to answer reads the first's yes and its notes.
            let second = super::answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                Some(SAM),
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap();
            assert_eq!(second.json["state"], "approved");
            let told = keys.told();
            let opens = format!("Build this piece?\nyou answer the part of {SAM}: second\n");
            let told = &told[told.find(&opens).unwrap()..];
            let first = format!(
                "  the part of {ADA}   approved\n    units: first\n    notes: Keep it small.\n  the part of {SAM}   waiting\n    units: second\n"
            );
            assert!(told.contains(&first), "{told}");
        });
    }

    /// A yes of a proposal of `ADA`'s and `SAM`'s parts with no `--part`:
    /// refused naming `ADA` and `SAM`, no key is asked to sign, and the
    /// store holds the events that it held.
    #[test]
    fn no_part_named_of_two() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, Some(SAM)).await;
            let refused = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap_err();
            let Refused::Ambiguous { words, .. } = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains(ADA) && words.contains(SAM), "{words}");
            assert!(words.contains("--part"), "{words}");
            assert_eq!(keys.asked(), []);
            assert_eq!(keys.signatures(), 0);
            assert_eq!(
                support::logged(&kit).await,
                ["v1.ProposalMade", "v5.ProposalPartsSet"]
            );
        });
    }

    /// An answer to a part that the proposal does not have, and to no part
    /// of its two: each of its kind, with the command that gives the
    /// proposal's sheet, by its full id though a prefix named it.
    #[test]
    fn a_part_of_none_and_of_several() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, Some(SAM)).await;
            let sheet = json!([format!("rollway show {proposal}")]);
            for (part, expected) in [
                (Some("mbr-nobody"), "not_found"),
                (Some("none"), "not_found"),
                (None, "ambiguous"),
            ] {
                let given = &proposal[..31];
                let yes = Answering::Approve;
                let outcome =
                    answer(&mut host, yes, Some(given), part, None, Some(&path), false).await;
                assert_eq!(
                    support::kind(outcome),
                    (expected.to_owned(), sheet.clone()),
                    "{part:?}"
                );
            }
        });
    }

    /// A yes of a proposal of `ADA`'s part and a part of no owner with
    /// `--part none`: the store holds one `v5.ProposalPartAnswered` whose `owner`
    /// is null, naming the unit of the part of no owner.
    #[test]
    fn the_part_of_no_owner() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, None).await;
            answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                Some("none"),
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap();
            assert_eq!(
                support::logged(&kit).await,
                [
                    "v1.ProposalMade",
                    "v5.ProposalPartsSet",
                    "v5.ProposalPartAnswered"
                ]
            );
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["owner"], Value::Null);
            assert_eq!(
                args["units"],
                json!([{"unit": id(0xc2), "claims": [support::CLAIM]}])
            );
        });
    }

    /// A proposal adds two units, each naming a claim, then a change sets
    /// one unit's points: the yes reads that change and names both units,
    /// each with its claim at the version that the proposal gives it.
    #[test]
    fn a_yes_after_a_change() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let change = json!({
                "proposal": proposal,
                "number": 1,
                "change": {"act": "points", "unit": id(0xc2), "points": 8},
                "place": PLACE,
                "signature": null,
                "at": AT,
            });
            support::write(&host, "v1.ProposalChanged", change).await;
            answer(
                &mut host,
                Answering::Approve,
                Some(&proposal[..31]),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["changes"], 1);
            assert_eq!(
                args["units"],
                json!([
                    {"unit": id(0xc1), "claims": [support::CLAIM]},
                    {"unit": id(0xc2), "claims": [support::CLAIM]},
                ])
            );
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.plan.unit(&id(0xc2)).unwrap().points, 8);
        });
    }

    /// An approve of a proposal that a member dropped whole: refused under
    /// `proposal-not-waiting`, no key is asked, and the store holds the
    /// events that it held.
    #[test]
    fn an_answer_to_an_answered_proposal() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let dropped = json!({
                "proposal": proposal,
                "answer": "dropped",
                "changes": 0,
                "units": [],
                "notes": "",
                "signature": SIGNATURE,
                "at": AT,
            });
            support::write(&host, "v1.ProposalAnswered", dropped).await;
            let refused = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap_err();
            assert!(
                matches!(&refused, Refused::Rules(refusal) if refusal.rule == Rule::ProposalNotWaiting),
                "{refused:?}"
            );
            assert_eq!(keys.asked(), []);
            assert_eq!(keys.signatures(), 0);
            assert_eq!(
                support::logged(&kit).await,
                ["v1.ProposalMade", "v1.ProposalAnswered"]
            );
        });
    }

    /// An approve signed by a security key made in software: the event's
    /// signature verifies by that key, in the namespace `rollway`, over the
    /// RFC 8785 JSON of the event's arguments without `signature`.
    #[test]
    fn the_bytes_that_are_signed() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let path = kit.state().join("id_ed25519_sk");
            let key: PublicKey = keys.make(&path, Made::Ed25519Sk);
            host.keys = Box::new(keys.clone());
            let proposal = waiting(&host).await;
            answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            let mut unsigned = args.clone();
            unsigned.as_object_mut().unwrap().remove("signature");
            let bytes = serde_json_canonicalizer::to_vec(&unsigned).unwrap();
            let signature = SshSig::from_pem(args["signature"].as_str().unwrap()).unwrap();
            assert_eq!(signature.namespace(), "rollway");
            key.verify("rollway", &bytes, &signature).unwrap();
            assert_eq!(
                sign::verify(&key, &bytes, args["signature"].as_str().unwrap()),
                Ok(())
            );
        });
    }

    /// No `--key`, with Rollway's settings naming the key
    /// `~/.ssh/id_ecdsa_sk` and the passphrase program `/bin/askpass`, and
    /// `HOME` set to `/h`: the signer is asked for `/h/.ssh/id_ecdsa_sk` with
    /// `/bin/askpass`, which weir-sign's `ssh-keygen` gets as `SSH_ASKPASS`,
    /// with `SSH_ASKPASS_REQUIRE` set to `force`, as weir-sign's own tests
    /// show.
    #[test]
    fn the_key_and_its_passphrase_program_from_the_settings() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let config = kit.state().join("config");
            std::fs::create_dir_all(config.join("rollway")).unwrap();
            std::fs::write(
                config.join("rollway").join("config.toml"),
                "key = { path = \"~/.ssh/id_ecdsa_sk\", askpass = \"/bin/askpass\" }\n",
            )
            .unwrap();
            host.vars = Vars {
                home: Some(PathBuf::from("/h")),
                xdg_config_home: Some(config),
            };
            let keys = SoftKeys::default();
            keys.make(Path::new("/h/.ssh/id_ecdsa_sk"), Made::Ed25519Sk);
            host.keys = Box::new(keys.clone());
            let proposal = waiting(&host).await;
            answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                None,
                false,
            )
            .await
            .unwrap();
            assert_eq!(
                keys.asked(),
                [Key {
                    path: PathBuf::from("/h/.ssh/id_ecdsa_sk"),
                    askpass: Some(PathBuf::from("/bin/askpass")),
                }]
            );
        });
    }

    /// No `--key`, and Rollway's settings name no key: refused naming
    /// `--key` and the settings file, and nothing is written.
    #[test]
    fn no_key() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, _) = host_with_key(&kit);
            host.vars = Vars {
                home: Some(PathBuf::from("/h")),
                xdg_config_home: None,
            };
            let proposal = waiting(&host).await;
            let refused = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                None,
                false,
            )
            .await
            .unwrap_err();
            let Refused::Words(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains("--key"), "{words}");
            assert!(words.contains("/h/.config/rollway/config.toml"), "{words}");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, ["v1.ProposalMade"]);
        });
    }

    /// `--key` naming a key whose public half is of the type `ssh-ed25519`:
    /// refused naming `ssh-ed25519`, no signature is made, and nothing is
    /// written.
    #[test]
    fn a_key_that_is_no_security_key() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let path = kit.state().join("id_ed25519");
            keys.make(&path, Made::Plain);
            host.keys = Box::new(keys.clone());
            let proposal = waiting(&host).await;
            let refused = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap_err();
            let Refused::Words(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains("ssh-ed25519 signs"), "{words}");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, ["v1.ProposalMade"]);
        });
    }

    /// The key signs with its user-presence flag unset: refused saying that
    /// the signature does not show its person present, and nothing is
    /// written.
    #[test]
    fn a_signature_with_no_user_presence_flag() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            keys.set_flags(&path, ABSENT);
            let proposal = waiting(&host).await;
            let refused = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap_err();
            let Refused::Words(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(
                words.contains("does not show its person present"),
                "{words}"
            );
            assert_eq!(keys.signatures(), 1);
            assert_eq!(support::logged(&kit).await, ["v1.ProposalMade"]);
        });
    }
}
