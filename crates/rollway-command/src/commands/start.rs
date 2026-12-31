//! `rollway start`: one unit of any kind, from a person's words to
//! its landing, signed once by their key.
//!
//! A start is a draft of one unit and its yes
//! (every-change-comes-from-an-approved-plan). It reads the store and shuts
//! it, judges the proposal and the yes on a copy of the
//! standing, checks its events as the store does at the commit, has
//! the person's key sign, and writes them in one
//! write (a-tool-holds-no-store-or-connection-while-it-waits-on-a-person),
//! so a start that nobody signs leaves nothing. It then goes on as an
//! approval does ([`super::watch`]): the resident hears of the yes and starts
//! the drive's run, which launches the unit, and the command shows the run's
//! lines; on a drive with the cloud the broker launches it.
//!
//! flume alone knows the kinds, so the kind goes to it as it was typed. A
//! kind that flume says lands nothing is refused before anybody signs
//! ([`super::lands`]).
//!
//! While the drive joins a cloud, or where nobody can say whether it does, a person's
//! start is refused before anything is read or signed, since nothing new starts then.
//!
//! In a session with a place, an agent's, the same words are only proposed as
//! a draft of them is, so they join the proposal that waits for the repository
//! where one does, and wait for a person
//! (a-members-answer-in-rollway-is-signed-on-the-host-with-their-own-key).

use std::path::PathBuf;

use livestore_schema::Event as _;
use rollway_rules::{Bolt, Standing};
use serde_json::json;
use weir_terminal::{Page, Weight, Words};

use super::amendments;
use super::answer::{Answering, Judged};
use super::follow::Screen;
use super::propose::{self, Read};
use super::starts::Starts;
use super::watch::Written;
use super::{
    bolt_named, lands, last_digits, moment, next_command, no_secret, signing, waits_for_cloud,
    Answer, Host, Outcome, Refused, PLAN,
};
use crate::events::v1;
use crate::new_work;
use crate::pages;
use crate::sheet::{ledger_page, BY_ITSELF};
use crate::sign;
use crate::store::drive_store::Reached;

/// The variable that names the folder of the place that a session of
/// flume's works in. An agent's session has it with no id.
pub const FLUME_PLACE: &str = "FLUME_PLACE";

/// How much of a unit's name its words make, in characters.
const LONGEST: usize = 40;

/// What a start was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Starting {
    /// The kind, as it was typed.
    pub kind: String,
    /// The repository, `owner/name`.
    pub repository: String,
    /// What the unit does.
    pub words: String,
    /// An open bolt of the repository by its name or its id, or none.
    pub bolt: Option<String>,
    /// The key that signs, else the one that timber names.
    pub key: Option<PathBuf>,
}

/// Whose session a start runs in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Session {
    /// A person's, whose key signs.
    Person,
    /// A place's, by its id where one is given.
    Place(Option<String>),
}

impl Session {
    /// The session of a command that was given `place` by `--place`, `id`
    /// by `FLUME_PLACE_ID` and `folder` by `FLUME_PLACE`: a place's where
    /// any of them is, by the first of the two ids. A variable that is
    /// empty is not set.
    pub fn of(place: Option<String>, id: Option<String>, folder: Option<String>) -> Session {
        let set = |variable: &String| !variable.is_empty();
        let id = place.or(id.filter(set));
        if id.is_some() || folder.filter(set).is_some() {
            Session::Place(id)
        } else {
            Session::Person
        }
    }
}

/// Starts the unit of `starting` and follows it on `screen`, or in the
/// `session` of a place only proposes it.
pub async fn start(
    host: &mut Host,
    session: &Session,
    starting: &Starting,
    screen: &mut Screen,
) -> Outcome {
    let Starting {
        kind,
        repository,
        words,
        ..
    } = starting;
    if words.trim().is_empty() {
        return Err(Refused::InvalidInput(
            "the words are empty: say what the unit does".to_owned(),
        ));
    }
    no_secret("/words", words)?;
    if *session == Session::Person {
        if let Some(why) = new_work::refusal(&host.new_work()) {
            return Err(Refused::Words(why));
        }
    }
    let (head, columns, of_ledger) = host
        .store
        .reading_to_sign(|reading| {
            Ok((
                reading.head()?,
                reading.proposals()?,
                reading.told_of_ledger(),
            ))
        })
        .await
        .map_err(Refused::Words)?;
    let standing = &head.standing;
    let bolt = starting.bolt.as_deref();
    let bolt = bolt
        .map(|given| open_bolt(standing, given, repository))
        .transpose()?;
    let bolt = bolt.map(|bolt| bolt.name);
    let id = (host.ids)().map_err(Refused::Words)?;
    let name = name_of(words, &id);
    let draft = json!({
        "reasons": [{"why": "asked", "link": null}],
        "bolts": [],
        "units": [{
            "repository": repository,
            "bolt": bolt,
            "name": name,
            "kind": kind,
            "words": words,
            // Nobody estimated it, so it has the least of the scale.
            "points": 1,
        }],
    })
    .to_string();
    if let Session::Place(place) = session {
        let read = Read {
            standing: head.standing,
            acts: head.acts,
            columns,
        };
        return proposed(host, &draft, place.as_deref(), &read).await;
    }

    let maker = head.acts.maker(None);
    let made = propose::made(host, &draft, standing, &maker)?;
    let unread = lands::check(host, &made)?;
    let after = made.after?;
    let mut events = made.events;
    let proposal = made.proposals[0].columns.proposal.clone();
    // The yes must have read the proposal's newest parts set, and none of this
    // write is in the store that it reads. The unit has no intent, so with no
    // set it is in the part of no owner all the same
    // (a-proposal-takes-a-yes-for-each-owners-part).
    events.retain(|event| event.name() != v1::ProposalPartsSet::NAME);
    let yes = Judged::of(&after, Answering::Approve, &proposal, None)?;
    let signer = signing::signer(host, starting.key.as_deref(), "the start").await?;
    let fingerprint = sign::fingerprint(signer.public_key());
    let of_bolt = bolt.as_deref().map_or_else(
        || "with no bolt".to_owned(),
        |bolt| format!("in the bolt {bolt}"),
    );
    let told = format!("your key starts {kind} in {repository}, {of_bolt}: {words}");
    // Read for the plan after the yes, which holds the unit that it starts.
    let known = amendments::known(host, &yes.after).await?;
    // The join can have begun since the start was asked for.
    if let Some(why) = new_work::refusal(&known.standing.new_work) {
        return Err(Refused::Words(why));
    }
    let (before, after) = (known.given_to(standing), &known.standing);
    let starts = Starts::of(host, (&before, after), Some(&proposal));
    let ledger_page = ledger_page(&of_ledger);
    let mut page = Page::new();
    starts.ask(&mut page);
    page.push(Words::new(Weight::Plain, one_line(&told)));
    if bolt.is_none() {
        page.push(Words::new(Weight::Plain, BY_ITSELF));
    }
    let at = moment((host.clock)());
    let told = ledger_page.clone().into_iter().chain([page]);
    let touch = signing::asks_touch(signer.public_key());
    let told: Vec<Page> = told.chain(touch).collect();
    let signed = yes.signed(host, &head, &events, signer.as_ref(), ("", &at), &told)?;
    events.push(signed);
    let reached = host.store.write_all(&events).await?;

    let unit = after
        .proposal(&proposal)
        .and_then(|made| made.units.first())
        .map(|unit| unit.id.clone());
    let words = one_line(&format!("signed {name} {kind} in {repository}, {of_bolt}"));
    let mut signed = Answer::new(
        pages::plain(&words),
        json!({
            "repository": repository,
            "name": name,
            "change": "signed",
            "kind": kind,
            "bolt": bolt,
            "unit": unit,
            "proposal": proposal,
            "key": fingerprint,
            "from_before": starts.json(),
        }),
    );
    unread.put(&mut signed.json);
    signed.pages.extend(ledger_page.clone());
    signing::put_touch(&mut signed.json, signer.public_key());
    drop(signer);
    of_ledger.put(&mut signed.json);
    if reached == Reached::Waits {
        signed.json["change"] = json!("waits");
        let act = one_line(&format!(
            "The start of {name} {kind} in {repository}, {of_bolt},"
        ));
        let next = next_command(host, PLAN);
        let mut answer = waits_for_cloud(&act, next, signed.json);
        answer.pages.extend(ledger_page);
        return Ok(answer);
    }
    if host.store.syncing().is_some() {
        let next = next_command(host, PLAN);
        let see = pages::command("The cloud starts it. See it with: ", &next);
        signed.then(pages::one(see));
        signed.json["starts"] = json!("cloud");
        signed.json["next"] = json!([next]);
        return Ok(signed);
    }
    Written::begun(host, signed)
        .await
        .watched(host, screen)
        .await
}

/// Proposes `draft`, a draft of one unit, against `read` as `rollway propose`
/// does, and answers with the command by which a person approves the proposal
/// that it made or joined.
async fn proposed(host: &mut Host, draft: &str, place: Option<&str>, read: &Read) -> Outcome {
    let mut answer = propose::drafted(host, draft, place, read).await?;
    let proposal = answer.json["proposal"].as_str().unwrap_or_default();
    let approve = next_command(host, &format!("rollway approve {proposal}"));
    let mut waits = Page::new();
    waits.blank();
    waits.push(pages::command(
        "It needs approval, which a person gives with: ",
        &approve,
    ));
    answer.then(waits);
    answer.json["next"] = json!([approve]);
    Ok(answer)
}

/// The open bolt of `repository` that `given` names by its name or its id.
fn open_bolt(standing: &Standing, given: &str, repository: &str) -> Result<Bolt, Refused> {
    let bolt = bolt_named(standing, given, Some(repository))?;
    if bolt.is_open() {
        return Ok(bolt);
    }
    // Another bolt can be open under the name of one that is not.
    Err(Refused::NotFound {
        words: format!(
            "bolt {given} ({}) of {repository} is not open, so nothing starts in it",
            bolt.name
        ),
        next: vec![PLAN.to_owned()],
    })
}

/// The name of a unit of the words `words`: their ASCII letters and
/// digits in lower case, joined by hyphens and cut at a word's end to
/// [`LONGEST`] characters, or `unit` where they have none, then the
/// [`last_digits`] of `id`, since flume keeps the places and branches of
/// ended work.
fn name_of(words: &str, id: &str) -> String {
    let mut name = String::new();
    let words = words.split(|c: char| !c.is_ascii_alphanumeric());
    for word in words.filter(|word| !word.is_empty()) {
        if name.is_empty() {
            // A first word that is too long has no end to cut at.
            name.push_str(&word[..word.len().min(LONGEST)]);
        } else if name.len() + 1 + word.len() <= LONGEST {
            name.push('-');
            name.push_str(word);
        } else {
            break;
        }
    }
    if name.is_empty() {
        name.push_str("unit");
    }
    let digits = last_digits(id);
    format!("{}-{digits}", name.to_ascii_lowercase())
}

/// `text` on one line.
fn one_line(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::future::{pending, Future};
    use std::rc::Rc;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use rollway_rules::{NewWork, Rule, Unit, UnitState};
    use serde_json::Value;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::store::DriveId;

    use super::super::follow::follow_for_host;
    use super::super::follow::world::{screen, works, Step, World};
    use super::*;
    use crate::commands::printed;
    use crate::commands::support::{
        self, approved, flat, id, made_bolt, no_bolt, records, unit, PLACE, ROLLWAY,
    };
    use crate::sign::soft::{Made as Key, SoftKeys};
    use crate::sign::{Keys, PublicKey, SignError, Signer};
    use crate::store::open::tests::{accounts, attach, build, ROLLWAYS};
    use crate::store::DriveStore;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const WORDS: &str = "Fix the typo in the README";
    /// The name of the first unit of [`WORDS`].
    const TYPO: &str = "fix-the-typo-in-the-readme-000000e0";
    /// Its title, by which a run's records name it.
    const TITLE: &str = "fix the typo in the readme 000000e0";
    const EVENTS: [&str; 2] = ["v1.ProposalMade", "v1.ProposalPartAnswered"];
    /// The events of a unit that is proposed alone.
    const PROPOSED: [&str; 2] = ["v1.ProposalMade", "v1.ProposalPartsSet"];

    /// A host with a flume of its own, a key made in software that its
    /// caller names, and ids whose last 8 digits differ.
    fn host(kit: &Kit) -> (Host, World, SoftKeys) {
        let mut host = support::host(kit, "");
        let world = World::default();
        host.run = Box::new(world.clone());
        let keys = SoftKeys::default();
        keys.make(&key(kit), Key::Ed25519Sk);
        host.keys = Box::new(keys.clone());
        let next = Cell::new(0xe0u32);
        host.ids = Box::new(move || {
            let n = next.replace(next.get() + 1);
            Ok(format!("{n:08x}{n:024x}"))
        });
        (host, world, keys)
    }

    fn key(kit: &Kit) -> PathBuf {
        kit.state().join("id_ed25519_sk")
    }

    /// A start of `kind` in `ROLLWAY` with `words`, by the key of `kit`.
    fn starting(kit: &Kit, kind: &str, words: &str) -> Starting {
        Starting {
            kind: kind.to_owned(),
            repository: ROLLWAY.to_owned(),
            words: words.to_owned(),
            bolt: None,
            key: Some(key(kit)),
        }
    }

    /// The run that the resident starts, over the store of `kit` and the flume `world`,
    /// until `stop` ends.
    async fn runs(kit: &Kit, world: &World, stop: impl Future<Output = ()> + 'static) {
        let mut host = support::host(kit, "");
        host.run = Box::new(world.clone());
        let (mut quiet, _) = screen(stop);
        // Its window says how it ended.
        let _ = follow_for_host(&mut host, None, &mut quiet).await;
    }

    /// Starts `starting` as a person, who stops the watching at its first
    /// look, and gives the outcome. The resident's run makes its first pass over
    /// the flume `world` once the command looked for the resident.
    async fn started(kit: &Kit, world: &World, host: &mut Host, starting: &Starting) -> Outcome {
        let looks = support::wakes(host, true);
        let (mut screen, _) = screen(async {});
        let outcome = start(host, &Session::Person, starting, &mut screen).await;
        if looks.get() > 0 {
            runs(kit, world, async {}).await;
        }
        outcome
    }

    /// Starts `starting` as a person who follows it to its end, beside the
    /// resident's run, and gives each answer that was said, with the
    /// outcome.
    async fn followed(
        kit: &Kit,
        world: &World,
        host: &mut Host,
        starting: &Starting,
    ) -> (Vec<Answer>, Outcome) {
        let looks = support::wakes(host, true);
        let (mut screen, told) = screen(pending());
        let run = async {
            loop {
                if looks.get() > 0 {
                    runs(kit, world, pending()).await;
                    return pending::<()>().await;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        };
        let day = Duration::from_secs(86_400);
        let start = start(host, &Session::Person, starting, &mut screen);
        let outcome = tokio::select! {
            outcome = tokio::time::timeout(day, start) => outcome.unwrap(),
            () = run => unreachable!("the run's end ends no start"),
        };
        let told = told.lock().unwrap().clone();
        (told, outcome)
    }

    fn text(said: &[Answer]) -> String {
        records(said)
    }

    async fn units(host: &Host) -> Vec<Unit> {
        host.store.read().await.unwrap().0.plan.units
    }

    /// The value of `option` in the last launch that `world` was asked for.
    fn launch_option(world: &World, option: &str) -> Option<String> {
        let launch = world.calls("launch").pop().unwrap();
        let at = launch.iter().position(|each| each == option)?;
        Some(launch[at + 1].clone())
    }

    /// A person's start on a drive that joins a cloud is refused before the store is read,
    /// which makes none, and before a key is asked, which the host of a test fails at.
    #[test]
    fn joining_refuses_a_persons_start() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            for (new_work, words) in [
                (
                    support::joining(),
                    "This drive is joining a cloud. New work starts there.",
                ),
                (
                    support::not_known(),
                    "It is not known whether this drive is joining a cloud, so nothing new \
                     starts: host.toml does not read.",
                ),
            ] {
                support::new_work(&mut host, new_work);
                let (mut screen, told) = screen(pending());
                let starting = starting(&kit, "flume/chore", WORDS);
                let outcome = start(&mut host, &Session::Person, &starting, &mut screen).await;
                let text = printed(&outcome, false);
                assert_eq!(text.exit, 1);
                assert_eq!(flat(&text.stderr), format!("rollway: refused: {words}"));
                let as_json = printed(&outcome, true);
                assert_eq!(as_json.exit, 1);
                let json: Value = serde_json::from_str(&as_json.stdout()).unwrap();
                let error = json!({"kind": "failed", "message": words, "next": []});
                assert_eq!(json, json!({ "error": error }));
                assert!(told.lock().unwrap().is_empty());
                assert!(!host.store.is_there());
            }
        });
    }

    /// A join that begins once the start is asked for refuses it too, before the key signs.
    #[test]
    fn joining_that_begins_during_a_start() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, keys) = host(&kit);
            let asked = Mutex::new(false);
            host.new_work =
                Arc::new(
                    move |_| match std::mem::replace(&mut *asked.lock().unwrap(), true) {
                        false => NewWork::Starts,
                        true => support::joining(),
                    },
                );
            let (mut screen, _) = screen(pending());
            let starting = starting(&kit, "flume/chore", WORDS);
            let outcome = start(&mut host, &Session::Person, &starting, &mut screen).await;
            let Err(Refused::Words(why)) = outcome else {
                panic!("{outcome:?}");
            };
            assert!(why.starts_with("This drive is joining a cloud."), "{why}");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, Vec::<String>::new());
        });
    }

    /// A proposal starts nothing, so an agent's start is taken during a join.
    #[test]
    fn joining_lets_a_session_with_a_place_propose() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            support::new_work(&mut host, support::joining());
            let session = Session::Place(Some(PLACE.to_owned()));
            let (mut screen, _) = screen(pending());
            let starting = starting(&kit, "flume/chore", WORDS);
            let outcome = start(&mut host, &session, &starting, &mut screen).await;
            assert!(outcome.unwrap().text().contains("It needs approval"));
            assert_eq!(support::logged(&kit).await, PROPOSED);
            assert!(world.calls("launch").is_empty());
        });
    }

    #[test]
    fn a_unit_with_no_bolt() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            let starting = starting(&kit, "flume/chore", WORDS);
            started(&kit, &world, &mut host, &starting).await.unwrap();
            let units = units(&host).await;
            let [unit] = units.as_slice() else {
                panic!("{units:?}");
            };
            assert_eq!(unit.name, TYPO);
            assert_eq!(unit.kind, "flume/chore");
            assert_eq!(unit.words, WORDS);
            assert_eq!((unit.points, &unit.bolt), (1, &None));
            assert_eq!(launch_option(&world, "--base").as_deref(), Some("main"));
        });
    }

    #[test]
    fn a_unit_in_a_bolt_by_name_and_by_id() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, keys) = host(&kit);
            let bolt = id(0xb1);
            let first = [unit(&id(0xc1), Some(&bolt), "first", &[])];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &first).await;
            for (at, given) in ["the-bolt", &bolt].into_iter().enumerate() {
                let starting = Starting {
                    bolt: Some(given.to_owned()),
                    ..starting(&kit, "flume/fix", WORDS)
                };
                started(&kit, &world, &mut host, &starting).await.unwrap();
                let units = units(&host).await;
                assert_eq!(units.len(), at + 2, "{given}");
                let unit = units.last().unwrap();
                assert_eq!(unit.bolt.as_deref(), Some(&*bolt), "{given}");
                assert_eq!(launch_option(&world, "--name").unwrap(), unit.name);
                let base = launch_option(&world, "--base");
                assert_eq!(base.as_deref(), Some("bolt/the-bolt"), "{given}");
            }
            assert!(
                !flat(&keys.told()).contains(BY_ITSELF),
                "{}",
                flat(&keys.told())
            );
        });
    }

    #[test]
    fn the_same_words_twice() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            let starting = starting(&kit, "chore", WORDS);
            for _ in 0..2 {
                started(&kit, &world, &mut host, &starting).await.unwrap();
            }
            let units = units(&host).await;
            assert_eq!(units.len(), 2);
            assert_ne!(units[0].name, units[1].name);
            assert_eq!(world.launched().len(), 2);
        });
    }

    /// Keys that count the events of the drive's store as they sign, which
    /// they can while the store is shut, and that sign only where `signs`.
    struct Looking {
        keys: SoftKeys,
        store: Arc<Mutex<DriveStore>>,
        counted: Rc<Cell<Option<u64>>>,
        signs: bool,
    }

    struct Look<'a>(Box<dyn Signer + 'a>, &'a Looking);

    impl Keys for Looking {
        fn signer(&self, key: &sign::Key) -> Result<Box<dyn Signer + '_>, SignError> {
            Ok(Box::new(Look(self.keys.signer(key)?, self)))
        }
    }

    impl Signer for Look<'_> {
        fn public_key(&self) -> &PublicKey {
            self.0.public_key()
        }

        fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
            let store = Arc::clone(&self.1.store);
            let counted = std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                let store = store.lock().unwrap();
                runtime.block_on(store.reading(|reading| reading.count()))
            });
            let counted = counted.join().unwrap().expect("the store is shut");
            self.1.counted.set(Some(counted));
            if !self.1.signs {
                return Err(SignError::NotSigned {
                    program: PathBuf::from("ssh-keygen"),
                    why: "nobody touched the key".to_owned(),
                });
            }
            self.0.sign(namespace, act)
        }

        fn tell(&self, words: &str) {
            self.0.tell(words);
        }
    }

    /// Puts keys that look at the store in `host`, and gives what they
    /// count.
    fn look(kit: &Kit, host: &mut Host, keys: &SoftKeys, signs: bool) -> Rc<Cell<Option<u64>>> {
        let counted = Rc::new(Cell::new(None));
        let store = support::store(kit).waiting(Duration::ZERO, Duration::ZERO);
        host.keys = Box::new(Looking {
            keys: keys.clone(),
            store: Arc::new(Mutex::new(store)),
            counted: Rc::clone(&counted),
            signs,
        });
        counted
    }

    /// One signature, what it starts and where it goes told, and the two events in one write
    /// after it, before the unit's start. What a terminal obeys is not
    /// told.
    #[test]
    fn one_touch_and_no_sheet() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, keys) = host(&kit);
            let counted = look(&kit, &mut host, &keys, true);
            let words = "Fix the\ntypo\u{1b}[2K in\r the README\u{202e}";
            let starting = starting(&kit, "flume/chore", words);
            started(&kit, &world, &mut host, &starting).await.unwrap();
            assert_eq!(keys.signatures(), 1);
            assert_eq!(counted.get(), Some(0), "nothing is written before");
            assert_eq!(
                flat(&keys.told()),
                format!(
                    "your key starts flume/chore in {ROLLWAY}, with no bolt: Fix the typo in the README \
                     Goes to main by itself once its checks pass. \
                     waits for you Touch your key to sign it."
                )
            );
            let logged = support::logged(&kit).await;
            assert_eq!(logged[..2], EVENTS);
            assert_eq!(logged[2..], ["v1.WorkAttemptStarted"]);
        });
    }

    #[test]
    fn a_key_that_does_not_sign() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, keys) = host(&kit);
            let counted = look(&kit, &mut host, &keys, false);
            let starting = starting(&kit, "chore", WORDS);
            let refused = started(&kit, &world, &mut host, &starting).await;
            assert_eq!(support::kind(refused).0, "failed");
            assert_eq!(counted.get(), Some(0), "the key was asked");
            assert_eq!(support::logged(&kit).await, Vec::<String>::new());
            assert_eq!(world.calls("launch"), Vec::<Vec<String>>::new());
        });
    }

    /// Each is refused with words that say why, with no key asked and
    /// nothing written.
    #[test]
    fn a_start_that_cannot_stand() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, keys) = host(&kit);
            let given = starting(&kit, "chore", WORDS);
            let empty = Starting {
                words: " \n ".to_owned(),
                ..given.clone()
            };
            let refused = started(&kit, &world, &mut host, &empty).await;
            assert_eq!(support::kind(refused).0, "invalid_input");

            let bolt = id(0xb1);
            let first = [unit(&id(0xc1), Some(&bolt), "first", &[])];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &first).await;
            for (repository, named) in [(ROLLWAY, "no-bolt"), ("boomdrivedev/flume", "the-bolt")] {
                let starting = Starting {
                    repository: repository.to_owned(),
                    bolt: Some(named.to_owned()),
                    ..given.clone()
                };
                let refused = started(&kit, &world, &mut host, &starting).await;
                let words = flat(&printed(&refused, false).stderr);
                assert!(
                    words.contains(named) && words.contains(repository),
                    "{words}"
                );
                let kind = support::kind(refused);
                assert_eq!(kind, ("not_found".to_owned(), json!(["rollway plan"])));
            }

            let waiting = id(0xa2);
            support::made(&host, &waiting, &[], &[no_bolt(&id(0xc2), "tidy")]).await;
            let held = support::logged(&kit).await;
            let refused = started(&kit, &world, &mut host, &given).await;
            assert!(
                matches!(&refused, Err(Refused::Rules(refusal))
                    if refusal.rule == Rule::RepositoryWaits && refusal.words.contains(&waiting)),
                "{refused:?}"
            );
            assert_eq!(support::kind(refused).1, json!(["rollway proposals"]));

            assert_eq!(keys.asked(), []);
            assert_eq!(support::logged(&kit).await, held);
            assert_eq!(world.calls("launch"), Vec::<Vec<String>>::new());
        });
    }

    /// Words that hold a secret are refused by their place before the key is
    /// told anything or signs, and before an agent's place proposes them.
    #[test]
    fn words_that_the_store_refuses() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, keys) = host(&kit);
            let words = support::with_a_secret();
            let starting = starting(&kit, "chore", &words);
            let agent = Session::Place(Some(PLACE.to_owned()));
            let (mut screen, _) = screen(async {});
            let proposed = start(&mut host, &agent, &starting, &mut screen).await;
            let started = started(&kit, &world, &mut host, &starting).await;
            for refused in [proposed, started] {
                let said = flat(&printed(&refused, false).stderr);
                assert!(said.contains("`/words`, on line 1: a token"), "{said}");
                support::repeats_no_secret(&said);
            }
            assert_eq!((keys.signatures(), &*keys.told()), (0, ""));
            assert_eq!(support::logged(&kit).await, Vec::<String>::new());
            assert_eq!(world.calls("launch"), Vec::<Vec<String>>::new());
        });
    }

    /// Words that name a file and a folder of a computer are kept as they
    /// were written.
    #[test]
    fn words_that_name_a_path() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            let starting = starting(&kit, "chore", support::WITH_PATHS);
            started(&kit, &world, &mut host, &starting).await.unwrap();
            let units = units(&host).await;
            let words: Vec<&str> = units.iter().map(|unit| &*unit.words).collect();
            assert_eq!(words, [support::WITH_PATHS]);
        });
    }

    /// A bolt that was closed is not open by its id, though another is open
    /// under its name.
    #[test]
    fn a_closed_bolt_by_its_id() {
        let bolt = |id: &str, state: &str| {
            json!({
                "bolt": id, "repository": ROLLWAY, "name": "the-bolt", "goal": "It holds.",
                "state": state,
            })
        };
        let mut standing = Standing::default();
        for (at, state) in [("0a", "closed"), ("0b", "open")] {
            let read = serde_json::from_value(bolt(at, state));
            standing.plan.bolts.push(read.unwrap());
        }
        let refused = open_bolt(&standing, "0a", ROLLWAY).unwrap_err();
        assert!(matches!(refused, Refused::NotFound { .. }), "{refused:?}");
        assert_eq!(open_bolt(&standing, "0b", ROLLWAY).unwrap().bolt, "0b");
        let named = open_bolt(&standing, "the-bolt", ROLLWAY).unwrap();
        assert_eq!(named.bolt, "0b");
    }

    #[test]
    fn a_name_from_words() {
        let id = "019b5d2ea4f07c1e09b47c1e09b47c1e";
        for (words, name) in [
            (WORDS, "fix-the-typo-in-the-readme"),
            ("  Bump `serde` to 1.0.2!  ", "bump-serde-to-1-0-2"),
            ("Größe ändern", "gr-e-ndern"),
            ("直す", "unit"),
            ("?!", "unit"),
            // 38 characters, with no room for another word.
            (
                "one two three four five six seven there go",
                "one-two-three-four-five-six-seven-there",
            ),
            (
                "Say which of the commands a person runs once the unit has landed",
                "say-which-of-the-commands-a-person-runs",
            ),
            (&"a".repeat(60), &"a".repeat(40)),
        ] {
            assert_eq!(name_of(words, id), format!("{name}-09b47c1e"), "{words}");
        }
    }

    #[test]
    fn from_words_to_the_landing() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            let place = format!("chore--{TYPO}");
            world.goes(&place, &[works(1), Step::Lands(A)]);
            let starting = starting(&kit, "flume/chore", WORDS);
            let (said, outcome) = followed(&kit, &world, &mut host, &starting).await;
            assert_eq!(
                text(&said),
                format!(
                    "signed {TYPO} flume/chore in {ROLLWAY}, with no bolt\n\
                     started   {TITLE}  from main\n\
                     code      {TITLE}  a Claude writes, with your words\n\
                     landed    {TITLE}  on main, aaaaaaa\n"
                )
            );
            assert_eq!(
                outcome.unwrap().text(),
                flat("done: nothing of the plan is left to run\n")
            );
            for (answer, change) in said.iter().zip(["signed", "started", "stage", "landed"]) {
                // The start's own answer names its unit by its id.
                let named = if change == "signed" { "name" } else { "unit" };
                assert_eq!(answer.json[named], TYPO);
                assert_eq!(answer.json["change"], change);
            }
            assert_eq!(world.launched(), [place]);
        });
    }

    #[test]
    fn a_kind_goes_to_flume_as_typed() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            let starting = starting(&kit, "acme/polish", WORDS);
            started(&kit, &world, &mut host, &starting).await.unwrap();
            let kind = launch_option(&world, "--kind");
            assert_eq!(kind.as_deref(), Some("acme/polish"));
        });
    }

    #[test]
    fn a_kind_that_flume_refuses() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            world.0.lock().unwrap().unknown = Some("acme/polsh");
            let starting = starting(&kit, "acme/polsh", WORDS);
            let (said, outcome) = followed(&kit, &world, &mut host, &starting).await;
            assert!(said[0].text().contains(&flat(TYPO)), "{said:?}");
            let shown = printed(&outcome, false);
            assert_eq!(shown.exit, 1);
            let words = "flume knows no kind acme/polsh";
            assert!(shown.stderr.contains(words), "{}", shown.stderr);
            let units = units(&host).await;
            assert_eq!(units[0].state, UnitState::CameBack);
        });
    }

    /// Refused for a person and in a place's session, with no key asked and
    /// nothing written.
    #[test]
    fn a_kind_that_lands_nothing() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, keys) = host(&kit);
            let starting = starting(&kit, "flume/research", WORDS);
            for session in [Session::Person, Session::Place(None)] {
                let (mut screen, _) = screen(pending());
                let refused = start(&mut host, &session, &starting, &mut screen).await;
                let words = flat(&printed(&refused, false).stderr);
                assert!(words.contains("which lands nothing there"), "{words}");
                assert_eq!(support::kind(refused).0, "invalid_input");
            }
            assert_eq!((keys.signatures(), &*keys.told()), (0, ""));
            assert_eq!(support::logged(&kit).await, Vec::<String>::new());
            assert_eq!(world.calls("launch"), Vec::<Vec<String>>::new());
        });
    }

    #[test]
    fn a_follow_that_the_person_stops() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            let starting = starting(&kit, "chore", WORDS);
            let answer = started(&kit, &world, &mut host, &starting).await.unwrap();
            assert_eq!(answer.json["next"], json!(["rollway run --follow"]));
            assert!(
                answer.text().contains(&flat("the work goes on")),
                "{}",
                answer.text()
            );
            assert_eq!(world.launched().len(), 1);
            assert_eq!(units(&host).await[0].state, UnitState::Started);
        });
    }

    /// A unit that was approved before and never started stands by its
    /// title over the line of the unit that the key starts.
    #[test]
    fn a_start_names_the_earlier_unit_that_it_starts() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, keys) = host(&kit);
            support::wakes(&mut host, false);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "sweep-up")]).await;
            let starting = starting(&kit, "chore", WORDS);
            let (mut screen, _) = screen(pending());
            let answer = start(&mut host, &Session::Person, &starting, &mut screen).await;
            let told = flat(&keys.told());
            let also = "This also starts 1 unit that you approved before: sweep up.\n";
            assert!(
                told.starts_with(&flat(&format!("{also}your key starts chore"))),
                "{told}"
            );
            assert_eq!(answer.unwrap().json["from_before"], json!([]));
        });
    }

    /// No resident answers, or one does whose run does not begin: the yes stands, and the
    /// command exits 0, says so and gives the command that starts the resident or that
    /// shows its run.
    #[test]
    fn a_run_that_does_not_start() {
        for (answers, why, end, next) in [
            (
                false,
                "no rollway host runs",
                "Nothing started: no rollway host runs. Start it: rollway host",
                "rollway host",
            ),
            (
                true,
                "no run has said yet that it read the approval",
                "No run has said yet that it read it. See it: rollway run --follow",
                "rollway run --follow",
            ),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world, _) = host(&kit);
                support::wakes(&mut host, answers);
                let _resident = match answers {
                    true => Some(support::resident(&host).await),
                    false => None,
                };
                let starting = starting(&kit, "chore", WORDS);
                let (mut screen, told) = screen(pending());
                let answer = start(&mut host, &Session::Person, &starting, &mut screen).await;
                assert_eq!(printed(&answer, false).exit, 0);
                let answer = answer.unwrap();
                assert!(answer.text().contains(&flat(TYPO)), "{}", answer.text());
                assert!(answer.text().ends_with(end), "{}", answer.text());
                assert_eq!(answer.json["not_begun"], why);
                assert_eq!(answer.json["next"], json!([next]));
                // The window says the signed start before it waits for the run.
                assert_eq!(told.lock().unwrap().len(), usize::from(answers));
                assert_eq!(world.calls("launch"), Vec::<Vec<String>>::new());
                let units = units(&host).await;
                assert_eq!(units[0].state, UnitState::Queued);
            });
        }
    }

    /// A cloud that takes the start: the command says that the cloud starts it,
    /// and starts nothing here.
    #[test]
    fn a_drive_with_the_cloud() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            let (store, _cloud) = support::synced(&kit).await;
            host.store = store;
            let starting = starting(&kit, "chore", WORDS);
            let (said, outcome) = followed(&kit, &world, &mut host, &starting).await;
            assert_eq!(said, []);
            let answer = outcome.unwrap();
            assert!(answer.text().contains("The cloud starts it"), "{answer:?}");
            assert_eq!(answer.json["change"], "signed");
            assert_eq!(answer.json["starts"], "cloud");
            assert_eq!(answer.json["next"], json!(["rollway plan"]));
            assert_eq!(world.calls("launch"), Vec::<Vec<String>>::new());
            assert_eq!(units(&host).await[0].state, UnitState::Queued);
        });
    }

    /// A cloud that takes no push within the wait: the command says that the
    /// start waits, and nowhere that it is signed or that anything starts.
    #[test]
    fn a_drive_whose_cloud_does_not_answer() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            let store = |attached| {
                let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
                let d1 = DriveId::new("d1").unwrap();
                DriveStore::new(Some(data), Some(state), d1.clone(), attached, build())
                    .naming(Some(d1))
                    .by_ledger(std::sync::Arc::new(crate::ledger::given::Given::members()))
            };
            let accounts = accounts(&kit.state().join("accounts"));
            attach(accounts.folder(), "a", &[("d1", ROLLWAYS)]);
            host.store = store(Some(accounts));
            let starting = starting(&kit, "chore", WORDS);
            let (said, outcome) = followed(&kit, &world, &mut host, &starting).await;
            assert!(said.is_empty(), "{said:?}");
            let answer = outcome.unwrap();
            let waits = "waits to reach the cloud, which can still pass it over";
            assert!(answer.text().contains(&flat(waits)), "{answer:?}");
            let words = answer.text().to_lowercase();
            for not in ["signed", "the cloud starts"] {
                assert!(!words.contains(not), "{words}");
            }
            assert_eq!(answer.json["change"], "waits");
            assert_eq!(answer.json["waits_for_cloud"], true);
            assert_eq!(answer.json["starts"], Value::Null);
            assert_eq!(answer.json["next"], json!(["rollway plan --drive d1"]));
            assert_eq!(world.calls("launch"), Vec::<Vec<String>>::new());

            host.store = store(None);
            let units = units(&host).await;
            assert_eq!(units[0].state, UnitState::Queued);
        });
    }

    /// Once with no id, and once in another repository with one: each only
    /// proposes, with no key at hand and flume asked to launch nothing.
    #[test]
    fn a_session_with_a_place_only_proposes() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            host.keys = Box::new(support::NoKeys);
            let given = Starting {
                key: None,
                ..starting(&kit, "flume/chore", WORDS)
            };
            let other = Starting {
                repository: "boomdrivedev/flume".to_owned(),
                ..given.clone()
            };
            for (starting, place) in [(&given, None), (&other, Some(PLACE))] {
                let session = Session::Place(place.map(str::to_owned));
                let (mut screen, told) = screen(pending());
                let answer = start(&mut host, &session, starting, &mut screen).await;
                let answer = answer.unwrap();
                assert_eq!(told.lock().unwrap().len(), 0);
                let proposal = answer.json["proposal"].as_str().unwrap();
                let approve = format!("rollway approve {proposal}");
                assert_eq!(answer.json["next"], json!([approve]));
                assert!(answer.text().contains(&flat(&approve)), "{}", answer.text());
                assert!(answer.text().contains(&flat(WORDS)), "{}", answer.text());
                assert_eq!(answer.json["sheet"]["place"], json!(place));

                let read = host.store.reading(|reading| reading.proposals()).await;
                let read = read.unwrap();
                let columns = read.iter().find(|row| row.proposal == proposal).unwrap();
                assert_eq!(columns.place.as_deref(), place);
                let (standing, _) = host.store.read().await.unwrap();
                assert!(standing.proposal(proposal).unwrap().waits());
                assert!(standing.plan.units.is_empty());
            }
            assert_eq!(support::logged(&kit).await, [PROPOSED, PROPOSED].concat());
            assert_eq!(world.calls("launch"), Vec::<Vec<String>>::new());
        });
    }

    /// In a repository that a waiting proposal covers, the unit is a change of
    /// that proposal by the place, no second proposal is made, and the answer
    /// gives its approval, with no key at hand and flume asked to launch
    /// nothing. A kind that lands nothing is refused there, and one that flume
    /// does not know is named.
    #[test]
    fn an_agents_start_joins_the_plan_that_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = host(&kit);
            host.keys = Box::new(support::NoKeys);
            let waiting = id(0xa1);
            support::made(&host, &waiting, &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let given = Starting {
                key: None,
                ..starting(&kit, "flume/chore", WORDS)
            };
            let session = Session::Place(Some(PLACE.to_owned()));
            let (mut screen, _) = screen(pending());
            let nothing = Starting {
                kind: "flume/research".to_owned(),
                ..given.clone()
            };
            let refused = start(&mut host, &session, &nothing, &mut screen).await;
            assert_eq!(support::kind(refused).0, "invalid_input");
            assert_eq!(support::logged(&kit).await, ["v1.ProposalMade"]);

            let given = Starting {
                kind: "acme/polsh".to_owned(),
                ..given
            };
            let answer = start(&mut host, &session, &given, &mut screen).await;
            let answer = answer.unwrap();
            assert_eq!(answer.json["proposal"], json!(waiting));
            let unread = answer.json["kinds_not_read"][0].as_str().unwrap();
            assert!(unread.contains("acme/polsh"), "{unread}");
            let approve = format!("rollway approve {waiting}");
            assert_eq!(answer.json["next"], json!([approve]));
            assert!(answer.text().contains(&flat(WORDS)), "{}", answer.text());

            let joined = [
                "v1.ProposalMade",
                "v1.ProposalChanged",
                "v1.ProposalPartsSet",
            ];
            assert_eq!(support::logged(&kit).await, joined);
            let read = host.store.reading(|reading| reading.proposals()).await;
            let [maker] = &read.unwrap()[0].makers[..] else {
                panic!("the proposal holds one change");
            };
            assert_eq!((maker.place.as_deref(), maker.signed), (Some(PLACE), false));
            let (standing, _) = host.store.read().await.unwrap();
            let units = standing.proposed(&waiting, 1).unwrap().units;
            assert!(units.iter().any(|unit| unit.words == WORDS));
            assert!(standing.plan.units.is_empty());
            assert_eq!(world.calls("launch"), Vec::<Vec<String>>::new());
        });
    }

    #[test]
    fn whose_session_it_is() {
        let given = |text: &str| Some(text.to_owned());
        let place = |id: Option<&str>| Session::Place(id.map(str::to_owned));
        for (flag, id, folder, session) in [
            (None, None, None, Session::Person),
            (None, given(""), given(""), Session::Person),
            (None, None, given("/places/a"), place(None)),
            (None, given(PLACE), None, place(Some(PLACE))),
            (given(PLACE), given("b"), given("/p"), place(Some(PLACE))),
        ] {
            assert_eq!(Session::of(flag, id, folder), session);
        }
    }
}
