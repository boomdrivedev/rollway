//! `rollway milestone`: a person makes, changes, orders and drops the drive's
//! milestones, from one file or by a command's arguments, and ends a target in
//! words, each command by one signature of their own key
//! (a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once;
//! a-target-in-words-ends-by-the-word-of-the-member-it-names;
//! a-members-answer-in-rollway-is-signed-on-the-host-with-their-own-key).
//!
//! In order, a command refuses an agent's session, reads what is asked, reads
//! the store and shuts it, and refuses what the milestones alone refuse. Then it
//! asks timber where each place is and Boom which version of each claim is
//! accepted. Only then does it find the key, and who holds it, and work out the
//! act. It reads the store again, and has the act name the milestones as it
//! first read them, so that the rules refuse it, before the touch and at the
//! write, where they changed meanwhile. No store is open while anything else is
//! asked (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person).
//! Nothing starts by any of these acts, so no command looks for a run.

use std::collections::{BTreeMap, BTreeSet};
use std::iter;
use std::path::Path;

use livestore_schema::Event as _;
use rollway_rules::act::EndTarget;
use rollway_rules::changing::{
    self, Asked, AskedTarget, At, Change, Facts, NoSpot, On, Place, Spot, What,
};
use rollway_rules::milestones::MilestoneChange;
use rollway_rules::plan::intent_name;
use rollway_rules::secret;
use rollway_rules::signed::{made, milestones_hash};
use rollway_rules::{judge, Act, Refusal, Rule, Standing, Target};
use serde_json::{json, Value};
use weir_terminal::Page;

use super::follow::quoted;
use super::run::Clones;
use super::start::Session;
use super::{moment, next_command, signing, time_of_day, Host, Outcome, Refused};
use crate::boom;
use crate::events::v1;
use crate::ledger;
use crate::milestone_file::{self, Unread};
use crate::pages;
use crate::sign::{self, Signer};
use crate::store::drive_store::Reached;
use crate::timber::{self, plain};

mod after;
mod told;

/// The command that shows the milestones.
const SHOWS: &str = "rollway milestones";

/// The change of the milestones, as a refusal names it.
const CHANGE: &str = "the change of the milestones";

/// The end of a target in words, as a refusal names it.
const END: &str = "the end of the target";

/// Who typed a command, and the command as they typed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Typed {
    pub session: Session,
    pub command: String,
}

impl Typed {
    /// The command `rollway` with `arguments`, as a shell reads it back, in
    /// `session`.
    pub fn of(session: Session, arguments: impl Iterator<Item = String>) -> Typed {
        let words = arguments.map(|one| quoted(Path::new(&one)));
        let words: Vec<String> = iter::once("rollway".to_owned()).chain(words).collect();
        Typed {
            session,
            command: words.join(" "),
        }
    }

    /// Refuses an agent's session, with the command for a person to run. It
    /// stands in the words alone, so that no program runs it.
    fn is_a_persons(&self, host: &Host) -> Result<(), Refused> {
        if self.session == Session::Person {
            return Ok(());
        }
        let command = match secret::first_in_words("command", &self.command) {
            Some(_) => "rollway milestone --help",
            None => &self.command,
        };
        Err(Refused::Words(format!(
            "A person changes the milestones, with their own key, and this is an agent's session. Ask a person to run: {}",
            plain(&next_command(host, command))
        )))
    }
}

/// What a milestone is given from now on; none leaves a part as it stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Described<'a> {
    pub name: Option<&'a str>,
    pub says: Option<&'a str>,
    /// The file of its whole list of targets.
    pub targets: Option<&'a Path>,
}

/// Makes and changes the milestones as the file `file` asks, signed once by
/// the key `key`, else by the key that timber names.
pub async fn make(host: &mut Host, typed: &Typed, file: &Path, key: Option<&Path>) -> Outcome {
    typed.is_a_persons(host)?;
    let (name, text) = text_of(file)?;
    let asked = milestone_file::read(&name, &text)?;
    changed(host, asked, key).await
}

/// Gives the milestone `milestone`, by its name or its id, what `described`
/// holds.
pub async fn describe(
    host: &mut Host,
    typed: &Typed,
    milestone: &str,
    described: Described<'_>,
    key: Option<&Path>,
) -> Outcome {
    typed.is_a_persons(host)?;
    for (field, text) in [("name", described.name), ("says", described.says)] {
        text.map_or(Ok(()), |text| is_taken(field, text))?;
    }
    let targets = match described.targets {
        Some(file) => {
            let (name, text) = text_of(file)?;
            Some(milestone_file::read_targets(&name, &text)?)
        }
        None => None,
    };
    let what = What::Set {
        name: described.name.map(str::to_owned),
        says: described.says.map(str::to_owned),
        targets,
        place: None,
    };
    one(host, milestone, what, key).await
}

/// Puts the milestone `milestone` at `place` in the drive's order.
pub async fn move_to(
    host: &mut Host,
    typed: &Typed,
    milestone: &str,
    place: Place,
    key: Option<&Path>,
) -> Outcome {
    typed.is_a_persons(host)?;
    if let Place::After(after) = &place {
        is_taken("after", after)?;
    }
    let what = What::Set {
        name: None,
        says: None,
        targets: None,
        place: Some(place),
    };
    one(host, milestone, what, key).await
}

/// Drops the milestone `milestone`.
pub async fn drop_one(
    host: &mut Host,
    typed: &Typed,
    milestone: &str,
    key: Option<&Path>,
) -> Outcome {
    typed.is_a_persons(host)?;
    one(host, milestone, What::Drop, key).await
}

/// The one change `what` of the milestone `milestone`.
async fn one(host: &mut Host, milestone: &str, what: What, key: Option<&Path>) -> Outcome {
    is_taken("milestone", milestone)?;
    let change = Change {
        milestone: milestone.to_owned(),
        what,
    };
    let asked = Asked {
        makes: Vec::new(),
        changes: vec![change],
    };
    changed(host, asked, key).await
}

async fn changed(host: &mut Host, asked: Asked, key: Option<&Path>) -> Outcome {
    let prepared = prepared(host, asked).await?;
    signed_off(host, prepared, key).await
}

/// The name of `file` as a refusal gives it, and its text.
fn text_of(file: &Path) -> Result<(String, String), Refused> {
    let name = plain(&file.display().to_string());
    match std::fs::read_to_string(file) {
        Ok(text) => Ok((name, text)),
        Err(error) => Err(Refused::InvalidInput(format!(
            "{name} is not read: {error}"
        ))),
    }
}

impl From<Unread> for Refused {
    fn from(unread: Unread) -> Refused {
        match unread {
            Unread::Words(words) => Refused::InvalidInput(words),
            Unread::Secret(found) => Refused::Secret(found),
        }
    }
}

/// Refuses `text`, which a person gave as `field`, where it holds a secret or
/// cannot be shown to the letter, as a file's text is refused.
fn is_taken(field: &str, text: &str) -> Result<(), Refused> {
    if let Some(found) = secret::first_in(&json!({ field: text })) {
        return Err(Refused::Secret(found));
    }
    milestone_file::shows(&format!("`{field}`"), text).map_err(Refused::InvalidInput)
}

/// What is known before a key is asked.
struct Prepared {
    /// The milestones as the command first read them, which the act names.
    first: Standing,
    asked: Asked,
    /// Each claim as it was given, at its accepted version whole.
    claims: BTreeMap<String, String>,
    /// Where each place by its name is.
    spots: BTreeMap<On, Spot>,
}

/// Reads the milestones, and asks timber and Boom what `asked` needs, where the
/// milestones alone refuse none of it.
async fn prepared(host: &Host, asked: Asked) -> Result<Prepared, Refused> {
    let read = host.store.reading(|reading| reading.standing());
    let first = read.await.map_err(Refused::Words)?;
    changing::may_ask(&first, &asked)?;
    let spots = spots(host, &asked)?;
    let claims = claims(host, &changing::claims_to_ask(&first, &asked, &spots))?;
    Ok(Prepared {
        first,
        asked,
        claims,
        spots,
    })
}

/// Each of `claims`, as it was given, at its accepted version whole. Boom is
/// asked once for each name.
fn claims(host: &Host, claims: &BTreeSet<String>) -> Result<BTreeMap<String, String>, Refused> {
    let mut said: BTreeMap<&str, Option<String>> = BTreeMap::new();
    let mut found = BTreeMap::new();
    for claim in claims {
        let name = intent_name(claim);
        if !said.contains_key(name) {
            let accepted = boom::accepted(&*host.run, name, host.store.drive().as_str());
            let accepted = accepted.map_err(|why| {
                Refused::Words(format!(
                    "nothing says whether {claim} is accepted: {}",
                    plain(&why)
                ))
            })?;
            said.insert(name, accepted);
        }
        let accepted = said.get(name).and_then(Option::as_deref);
        let whole = changing::accepted(claim, accepted).map_err(Refused::InvalidInput)?;
        found.insert(claim.clone(), whole);
    }
    Ok(found)
}

/// Where each place is that `asked` gives by its name. Nobody is asked about one
/// that is written whole.
fn spots(host: &Host, asked: &Asked) -> Result<BTreeMap<On, Spot>, Refused> {
    let mut search = Search {
        host,
        clones: Clones::default(),
        registered: None,
        declared: BTreeMap::new(),
    };
    let mut spots = BTreeMap::new();
    for target in asked.targets() {
        if let AskedTarget::Work { on, .. } = target {
            if matches!(on, On::Named { .. }) && !spots.contains_key(on) {
                spots.insert(on.clone(), search.spot(on)?);
            }
        }
    }
    Ok(spots)
}

/// What timber declares, asked once for each component of a repository.
struct Search<'a> {
    host: &'a Host,
    clones: Clones,
    /// The repositories that Boom registers for the drive, once it was asked.
    registered: Option<BTreeSet<String>>,
    /// What each component of each repository has, or why timber does not say.
    declared: BTreeMap<(String, String), Result<Vec<Spot>, String>>,
}

impl Search<'_> {
    /// The one spot that `on` names. One that is found is taken also where
    /// another repository gave no answer, since the member reads it whole before
    /// their key signs.
    fn spot(&mut self, on: &On) -> Result<Spot, Refused> {
        let (component, place, repository) = match on {
            On::Whole(spot) => return Ok(spot.clone()),
            On::Named {
                component,
                place,
                repository,
            } => (component, place, repository),
        };
        let named = format!("{component}/{place}");
        let repositories = match repository {
            Some(repository) => BTreeSet::from([repository.clone()]),
            None => self.registered(&named)?,
        };
        let (mut found, mut silent) = (Vec::new(), String::new());
        for each in &repositories {
            match self.declared(each, component) {
                Ok(spots) => found.extend(spots),
                Err(why) => silent += &format!("\n{each} gave no answer: {why}"),
            }
        }
        let whole = "Name the place whole to take it as it is written, in place of `on`: `repository`, `component`, and `channel` or `installation`.";
        let next = vec![SHOWS.to_owned()];
        changing::spot(on, &found).map_err(|no| match no {
            NoSpot::Nowhere => {
                let looked = repository.as_ref().map_or_else(
                    || "the repositories that Boom registers".to_owned(),
                    Clone::clone,
                );
                Refused::NotFound {
                    words: format!(
                        "timber knows no channel and no installation {named} in {looked}.{silent}\n{whole}"
                    ),
                    next,
                }
            }
            NoSpot::Several(several) => {
                let several: String = several.iter().map(|spot| format!("\n{}", at(spot))).collect();
                Refused::Ambiguous {
                    words: format!(
                        "{named} names several places:{several}{silent}\nGive the target its `repository`. {whole}"
                    ),
                    next,
                }
            }
        })
    }

    /// The repositories that Boom registers for the drive. Where there are
    /// several it says at once that it looks in each for `named`, since that
    /// takes a while.
    fn registered(&mut self, named: &str) -> Result<BTreeSet<String>, Refused> {
        if let Some(registered) = &self.registered {
            return Ok(registered.clone());
        }
        let drive = self.host.store.drive().as_str();
        let registered = boom::registered(&*self.host.run, drive).map_err(|why| {
            Refused::Words(format!(
                "nothing says in which repositories to look for {named}: {}",
                plain(&why)
            ))
        })?;
        let registered = registered.repositories();
        if registered.len() > 1 {
            (self.host.warn)(&pages::plain(&format!(
                "Looking in {} repositories for {named}. A target with its `repository` is looked for there alone.",
                registered.len()
            )));
        }
        self.registered = Some(registered.clone());
        Ok(registered)
    }

    /// The channels and the installations of `component` in `repository`, or
    /// why timber does not say.
    fn declared(&mut self, repository: &str, component: &str) -> Result<Vec<Spot>, String> {
        let asked = (repository.to_owned(), component.to_owned());
        if let Some(declared) = self.declared.get(&asked) {
            return declared.clone();
        }
        let host = self.host;
        let folder = self.clones.folder(&*host.run, repository);
        let declared = folder.and_then(|folder| {
            let drive = host.store.drive().as_str();
            let answer = host.timber.declared(drive, &folder, component);
            places(answer, repository, component)
        });
        let declared = declared.map_err(|why| plain(&why));
        self.declared.insert(asked, declared.clone());
        declared
    }
}

/// `spot` as a page names it.
fn at(spot: &Spot) -> String {
    let (kind, name) = match &spot.at {
        At::Channel(name) => ("channel", name),
        At::Installation(name) => ("installation", name),
    };
    placed(kind, name, &spot.component, &spot.repository)
}

/// The place where the work of a claim must run, as a page names it, or none for
/// a target in words.
fn at_of(target: &Target) -> Option<String> {
    match target {
        Target::Channel {
            repository,
            component,
            channel,
            ..
        } => Some(placed("channel", channel, component, repository)),
        Target::Installation {
            repository,
            component,
            installation,
            ..
        } => Some(placed("installation", installation, component, repository)),
        Target::Words { .. } => None,
    }
}

fn placed(kind: &str, name: &str, component: &str, repository: &str) -> String {
    format!("the {kind} {name} of {component}, in {repository}")
}

/// The places that `answer` gives of `component` in `repository`, or why timber
/// does not say.
fn places(answer: timber::Answer, repository: &str, component: &str) -> Result<Vec<Spot>, String> {
    match answer {
        timber::Answer::Given(value) => declared_in(&value, repository, component),
        timber::Answer::Absent(why) | timber::Answer::Unread(why) => Err(why),
    }
}

/// The channels and the installations of `component` that `value`, what timber
/// says of `repository`, gives; or timber's words where one of the two lists is
/// an error, since a place can then be there unseen.
fn declared_in(value: &Value, repository: &str, component: &str) -> Result<Vec<Spot>, String> {
    let list = |name: &str| -> Result<&Vec<Value>, String> {
        let part = &value[name];
        let list = (part["answer"] == "ok").then(|| part["value"][name].as_array());
        list.flatten().ok_or_else(|| {
            let error = &part["error"];
            let why = error["message"].as_str().or(error["said"].as_str());
            why.map_or_else(|| format!("timber's answer gives no {name}"), str::to_owned)
        })
    };
    let spot = |of: &Value, at: Option<At>| {
        (of == component).then_some(())?;
        Some(Spot {
            repository: repository.to_owned(),
            component: component.to_owned(),
            at: at?,
        })
    };
    let channels = list("channels")?.iter().filter_map(|each| {
        let channel = &each["channel"];
        let name = channel["name"].as_str();
        spot(
            &channel["component"],
            name.map(|name| At::Channel(name.to_owned())),
        )
    });
    let installations = list("installations")?.iter().filter_map(|each| {
        let name = each["installation"].as_str();
        spot(
            &each["component"],
            name.map(|name| At::Installation(name.to_owned())),
        )
    });
    Ok(channels.chain(installations).collect())
}

/// Signs the changes that `prepared` makes and writes them.
async fn signed_off(host: &mut Host, prepared: Prepared, key: Option<&Path>) -> Outcome {
    let Prepared {
        first,
        asked,
        claims,
        spots,
    } = prepared;
    // The signer holds the host, so it gives each id that can be needed before.
    let most = asked.makes.len() + asked.targets().count();
    let ids: Result<Vec<String>, String> = (0..most).map(|_| (host.ids)()).collect();
    let mut ids = ids.map_err(Refused::Words)?.into_iter();
    let host = &*host;

    let signer = signing::signer(host, key, CHANGE).await?;
    let member = member(host, signer.as_ref()).await?;
    let facts = Facts {
        claims,
        spots,
        signer: member.clone(),
    };
    let mut next_id = || ids.next().ok_or_else(|| "no id is left".to_owned());
    let changes =
        changing::changes(&first, &asked, &facts, &mut next_id).map_err(Refused::InvalidInput)?;
    if changes.is_empty() {
        return Err(Refused::Words(
            "Nothing changes: the milestones stand as this asks.".to_owned(),
        ));
    }
    let now = (host.clock)();
    let own = Own {
        act: "MilestonesChanged",
        event: v1::MilestonesChanged::NAME,
        fields: json!({"changes": changes, "at": moment(now)}),
        named: CHANGE,
    };
    let by = told::By::of(&member, signer.public_key());
    let signed = signed(host, signer.as_ref(), &first, own, |args| {
        let changes: Vec<MilestoneChange> = serde_json::from_value(args["changes"].clone())
            .map_err(|error| Refused::Words(format!("{CHANGE} does not read: {error}")))?;
        Ok(told::changes(&first, &changes, &by))
    })
    .await?;
    let at = time_of_day(now, host.offset);
    let waits = format!("The change of the milestones, of {at},");
    let line = format!("Signed at {at}.");
    Ok(after::answered(host, signed, &waits, &line).await)
}

/// The member whose key `signer` has.
async fn member(host: &Host, signer: &dyn Signer) -> Result<String, Refused> {
    let ledger = host.store.ledger().await;
    let then = "nothing of the milestones is signed";
    ledger::member(&*ledger, signer.public_key(), then).map_err(Refused::Words)
}

/// An act on the milestones that a key is yet to sign.
struct Own {
    act: &'static str,
    /// The name of its event.
    event: &'static str,
    /// The act's own fields.
    fields: Value,
    /// The act in a refusal.
    named: &'static str,
}

/// An act that was signed and written.
struct Signed {
    /// The arguments of its event, with the key's fingerprint and whether a touch
    /// signed it.
    args: Value,
    reached: Reached,
}

/// Has `signer` sign `own`, which names the milestones as `first` has them, once
/// its holder was told what `draws` makes of the very arguments that it signs,
/// and writes it. Refused before the key is told anything where the milestones
/// changed since `first`, and at the write where they change while it waits.
async fn signed(
    host: &Host,
    signer: &dyn Signer,
    first: &Standing,
    own: Own,
    draws: impl FnOnce(&Value) -> Result<Page, Refused>,
) -> Result<Signed, Refused> {
    let head = host.store.reading_to_sign(|reading| reading.head()).await;
    let head = head.map_err(Refused::Words)?;
    let maker = head.acts.maker(Some(signer.public_key()));
    let args = made(first, own.act, own.fields, &maker).map_err(Refused::Words)?;
    let told = draws(&args)?;
    let touch = signing::asks_touch(signer.public_key());
    let told: Vec<Page> = [told].into_iter().chain(touch).collect();
    let act = (own.event, args);
    let event = signing::signed(host, signer, &head, &[], act, &told, own.named);
    let event = event.map_err(again)?;
    let reached = host.store.write(&event).await;
    let reached = reached.map_err(|error| again(error.into()))?;
    let mut args = event.args();
    args["key"] = json!(sign::fingerprint(signer.public_key()));
    signing::put_touch(&mut args, signer.public_key());
    Ok(Signed { args, reached })
}

/// `refused` in the command's own words where the milestones changed since it
/// read them: nothing is lost, and the same command asks the same again.
fn again(refused: Refused) -> Refused {
    match refused {
        Refused::Rules(mut refusal) if refusal.rule == Rule::MilestonesChangedSince => {
            "The milestones changed while this ran, so nothing of it is written. Run it again."
                .clone_into(&mut refusal.words);
            refusal.next = Some(SHOWS.to_owned());
            Refused::Rules(refusal)
        }
        refused => refused,
    }
}

/// Ends the target in words of the milestone `milestone` that `words` names, its
/// sentence or the start of it, or the one that is open where there are none.
/// `says` is what the member adds.
pub async fn end(
    host: &mut Host,
    typed: &Typed,
    milestone: &str,
    words: Option<&str>,
    says: Option<&str>,
    key: Option<&Path>,
) -> Outcome {
    typed.is_a_persons(host)?;
    for (field, text) in [
        ("milestone", Some(milestone)),
        ("words", words),
        ("says", says),
    ] {
        text.map_or(Ok(()), |text| is_taken(field, text))?;
    }
    let host = &*host;
    let read = host.store.reading(|reading| reading.standing());
    let first = read.await.map_err(Refused::Words)?;
    let held = changing::named(&first, milestone)?;
    // The rules refuse a milestone that is not open before they look at the
    // target.
    let target = if held.is_open() {
        Some(changing::to_end(held, words).map_err(Refused::InvalidInput)?)
    } else {
        None
    };
    let ends = EndTarget {
        milestone: held.milestone.clone(),
        target: target
            .map(|target| target.id().to_owned())
            .unwrap_or_default(),
        milestones_hash: milestones_hash(&first),
    };
    let (ended, in_milestone) = (ends.target.clone(), ends.milestone.clone());
    judge(&mut first.clone(), &Act::EndTarget(ends)).map_err(|mut refusal: Refusal| {
        refusal.next = Some(SHOWS.to_owned());
        refusal
    })?;
    let sentence = match target {
        Some(Target::Words { words, .. }) => words.as_str(),
        _ => "",
    };

    let signer = signing::signer(host, key, END).await?;
    let member = member(host, signer.as_ref()).await?;
    let now = (host.clock)();
    let own = Own {
        act: "MilestoneTargetEnded",
        event: v1::MilestoneTargetEnded::NAME,
        fields: json!({
            "milestone": in_milestone,
            "target": ended,
            "words": says.unwrap_or_default(),
            "at": moment(now),
        }),
        named: END,
    };
    let by = told::By::of(&member, signer.public_key());
    let signed = signed(host, signer.as_ref(), &first, own, |args| {
        Ok(told::end(&first, args, &by))
    })
    .await?;
    let at = time_of_day(now, host.offset);
    let waits = format!("The end of the target \"{sentence}\", of {at},");
    let line = format!("Ended, signed at {at}: {sentence}");
    Ok(after::answered(host, signed, &waits, &line).await)
}

#[cfg(test)]
mod tests;
