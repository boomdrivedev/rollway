//! The host of the commands' unit tests: the drive `local`'s store in the
//! kit's data folder or state folder, standard input that a test gives, a
//! fixed clock, ids from a counter, keys made in software, a copy of the
//! ledger that holds the keys that a test gives for their members, and the
//! kit's scripted child call; and the events that set a test's plan up.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use rollway_rules::{signed, NewWork};
use serde_json::{json, Value};
use time::OffsetDateTime;
use weir_resident::kit::cloud::Cloud;
use weir_resident::kit::{Answer, Kit, Scripted};
use weir_terminal::{Look, Page};

use super::{plain_look, printed, Host, Refused, Vars};
use crate::drive::local;
use crate::events::Event;
use crate::ledger::given::{Given, ADA};
use crate::ledger::{AsLastRead, Ledger, Unread};
use crate::sign::soft::{Made, SoftKey};
use crate::sign::{Key, Keys, PublicKey, SignError, Signer, NAMESPACE};
use crate::store::drive_store::Reading;
use crate::store::open::{
    self,
    tests::{build, folders},
};
use crate::store::DriveStore;
use crate::timber::script::Script;

/// What flume says of a call that its host did not answer: that nothing answers
/// on the host's socket, and that the host broke off.
pub(super) const NO_ANSWERS: [&str; 2] = [
    "flume host answers on no socket at /tmp/flume-501/host-0123456789.sock (No such file or directory (os error 2)); the host's service manager runs flume host",
    "flume host was given the command and gave no answer, so whether it was done is not known: flume host closed the connection before its answer. Read flume status before you run it again",
];

pub(crate) use crate::ledger::given::a_key;
pub(crate) use crate::store::tables::tests::{
    as_made, client_is, client_of, id, AT, CLAIM, OTHER, PLACE, ROLLWAY, SIGNATURE,
};

/// The moment of the tests' clock, as `at` gives it.
pub(crate) const NOW: &str = "2026-12-11T09:00:00Z";

/// Since when the drive of a test that joins a cloud does so, on the day of [`NOW`]
/// and on the day before it.
pub(crate) const JOINED: &str = "2026-12-11T08:15:00Z";
pub(crate) const JOINED_BEFORE: &str = "2026-12-10T08:15:00Z";

/// Words that the store refuses at a commit though the rules take them: they
/// hold a secret, of a made-up value.
pub(crate) fn with_a_secret() -> String {
    format!("Use the token ghp_{}", "a1B2".repeat(9))
}

/// That `said` holds no eight letters in a row of the secret of
/// [`with_a_secret`].
pub(crate) fn repeats_no_secret(said: &str) {
    let words = with_a_secret();
    let secret = words.rsplit(' ').next().unwrap();
    for at in 0..=secret.len() - 8 {
        assert!(!said.contains(&secret[at..at + 8]), "{said}");
    }
}

/// Words that name a file and a folder of a computer by their whole paths.
pub(crate) const WITH_PATHS: &str = "Fix /Users/ada/notes.md, and read /home/ada/plans/ first.";

/// The keys of a test that asks for none.
pub(crate) struct NoKeys;

impl Keys for NoKeys {
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, SignError> {
        panic!("a key was asked: {}", key.path.display())
    }
}

/// The drive `local`'s store in the kit's data folder or state folder.
pub(crate) fn store(kit: &Kit) -> DriveStore {
    DriveStore::new(
        Some(kit.data().to_path_buf()),
        Some(kit.state().to_path_buf()),
        local(),
        None,
        build(),
    )
    .by_ledger(Arc::new(Given::members()))
}

/// Makes the store of `host` count by a ledger that holds each key of
/// `members` for its member, the key of the plan's approver, and no other.
pub(crate) fn by_ledger(host: &mut Host, members: &[(PublicKey, &str)]) {
    let mut members = members.to_vec();
    members.push((a_key().public_key(), ADA));
    let ledger = Arc::new(Given::standing(&members));
    host.store = host.store.clone().by_ledger(ledger);
}

/// Makes the store of `host` count by a ledger as last read, and gives from
/// when it is.
pub(crate) fn ledger_as_last_read(host: &mut Host) -> &'static str {
    let since = "2026-12-01T08:00:00Z";
    let mut ledger = Given::members();
    ledger.as_last_read = Some(AsLastRead {
        since: Some(since.to_owned()),
        has_no_key: false,
    });
    host.store = host.store.clone().by_ledger(Arc::new(ledger));
    since
}

/// The host of a test: standard input `stdin`, the clock at [`NOW`], each
/// id from a counter from `0xe0`, no key, and a child call with [`empty_flume`]. A test that scripts it
/// puts a clone of its own in `run`.
pub(crate) fn host(kit: &Kit, stdin: &str) -> Host {
    host_of(store(kit), stdin)
}

/// The same host over `store`, which a thread with no kit can make too.
pub(crate) fn host_of(store: DriveStore, stdin: &str) -> Host {
    let stdin = stdin.to_owned();
    let counter = Rc::new(Cell::new(0xe0u32));
    Host {
        store,
        stdin: Box::new(move || Ok(stdin.clone())),
        vars: Vars::default(),
        clock: Box::new(|| {
            OffsetDateTime::parse(NOW, &time::format_description::well_known::Rfc3339).unwrap()
        }),
        ids: Box::new(move || {
            let n = counter.get();
            counter.set(n + 1);
            Ok(format!("{n:032x}"))
        }),
        keys: Box::new(NoKeys),
        timber: Box::new(Script::default()),
        run: Box::new(empty_flume()),
        offset: None,
        new_work: Arc::new(|_| NewWork::Starts),
        wakes: Box::new(|| Box::pin(std::future::ready(true))),
        priority: None,
        warn: Box::new(|_| ()),
        look: plain_look(),
        tells: plain_look(),
    }
}

/// Has `host` find that a resident `answers`, or that none does, and gives how often it
/// looked.
pub(crate) fn wakes(host: &mut Host, answers: bool) -> Rc<Cell<usize>> {
    let looked = Rc::new(Cell::new(0));
    let looks = Rc::clone(&looked);
    host.wakes = Box::new(move || {
        looks.set(looks.get() + 1);
        Box::pin(std::future::ready(answers))
    });
    looked
}

/// Has `host` take whether new work may start from the value that this gives, which
/// begins as `first` and which a test can change while a command runs.
pub(crate) fn new_work(host: &mut Host, first: NewWork) -> Arc<Mutex<NewWork>> {
    let says = Arc::new(Mutex::new(first));
    let said = Arc::clone(&says);
    host.new_work = Arc::new(move |_| said.lock().unwrap().clone());
    says
}

/// The answer of a drive that is joining a cloud since the morning of [`NOW`].
pub(crate) fn joining() -> NewWork {
    joining_since(JOINED)
}

/// The same, since `since`.
pub(crate) fn joining_since(since: &str) -> NewWork {
    let since = OffsetDateTime::parse(since, &time::format_description::well_known::Rfc3339);
    NewWork::Joining {
        since: since.unwrap(),
    }
}

/// An answer that is not known.
pub(crate) fn not_known() -> NewWork {
    NewWork::Unknown {
        why: "host.toml does not read".to_owned(),
    }
}

/// `pages` in the plain look of 96 columns, as a file takes them.
pub(crate) fn plain(pages: &[Page]) -> String {
    pages
        .iter()
        .map(|page| page.render(&plain_look()))
        .collect()
}

/// The codes of the look, each with the tag that stands for it in a snapshot.
const TAGS: [(&str, &str); 7] = [
    ("\x1b[0m", "</>"),
    ("\x1b[1m", "<bold>"),
    ("\x1b[2m", "<dim>"),
    ("\x1b[31m", "<red>"),
    ("\x1b[32m", "<green>"),
    ("\x1b[33m", "<yellow>"),
    ("\x1b[36m", "<cyan>"),
];

/// `pages` in color in a terminal of `width` columns, each code as its tag.
/// It fails the test where a code is none of the look's.
pub(crate) fn tagged(pages: &[Page], width: usize) -> String {
    let look = Look::color(width);
    let mut text: String = pages.iter().map(|page| page.render(&look)).collect();
    for (code, tag) in TAGS {
        text = text.replace(code, tag);
    }
    assert!(!text.contains('\x1b'), "{text:?}");
    text
}

/// The words of `text`, a page in the plain look, on one line: with no space
/// but one between two words, and no mark of a command that goes on.
pub(crate) fn flat(text: &str) -> String {
    let lines = text.lines().map(|line| line.trim_end_matches(" \\"));
    let words: Vec<&str> = lines.flat_map(str::split_whitespace).collect();
    words.join(" ")
}

/// The one record that `answer` prints, as it reads where no line breaks, or
/// nothing where it has no page, of which a screen prints nothing.
pub(crate) fn record(answer: &super::Answer) -> String {
    if answer.pages.is_empty() {
        return String::new();
    }
    let text = plain(&answer.pages);
    let lines = text.lines().map(|line| line.trim_end_matches(" \\").trim());
    let lines: Vec<&str> = lines.collect();
    format!("{}\n", lines.join(" "))
}

/// Each of `said` as [`record`] gives it, one below the other.
pub(crate) fn records(said: &[super::Answer]) -> String {
    said.iter().map(record).collect()
}

/// Two answers are one where they print the same words and the same JSON.
impl PartialEq for super::Answer {
    fn eq(&self, other: &super::Answer) -> bool {
        plain(&self.pages) == plain(&other.pages) && self.json == other.json
    }
}

impl super::Answer {
    /// Its pages in the plain look, as [`flat`] gives their words.
    pub(crate) fn text(&self) -> String {
        flat(&plain(&self.pages))
    }
}

impl super::Printed {
    /// What goes to standard output, its pages in the plain look.
    pub(crate) fn stdout(&self) -> String {
        match &self.stdout {
            super::Stdout::Json(text) => text.clone(),
            super::Stdout::Pages(pages) => plain(pages),
        }
    }
}

/// What `host` warns a person of from now on, each page as one line with its
/// end.
pub(crate) fn warned(host: &mut Host) -> Rc<RefCell<String>> {
    let warned = Rc::new(RefCell::new(String::new()));
    let kept = Rc::clone(&warned);
    host.warn = Box::new(move |page| {
        kept.borrow_mut()
            .push_str(&flat(&plain(std::slice::from_ref(page))));
        kept.borrow_mut().push('\n');
    });
    warned
}

/// The last run of the drive of `host` was last at work at `at`.
pub(crate) fn last_ran(host: &Host, at: &str) {
    let folder = host.store.run().unwrap();
    drop(folder.try_take().unwrap());
    let at = OffsetDateTime::parse(at, &time::format_description::well_known::Rfc3339).unwrap();
    let lock = std::fs::File::open(folder.path().join("lock")).unwrap();
    lock.set_modified(at.into()).unwrap();
}

/// Attaches the drive `local` of `host` to a cloud that does not answer.
pub(crate) fn with_a_silent_cloud(kit: &Kit, host: &mut Host) {
    let accounts = open::tests::accounts(&kit.state().join("accounts"));
    open::tests::attach(accounts.folder(), "a", &[("local", open::tests::ROLLWAYS)]);
    host.store = through(kit, accounts);
}

/// The drive `local`'s store on a computer that keeps no key for the cloud at
/// `origin`, which its account `a` names.
pub(crate) fn with_no_key(kit: &Kit, origin: &str) -> DriveStore {
    let folder = kit.state().join("accounts");
    let rollways = [("local", open::tests::ROLLWAYS)];
    open::tests::attach_at(origin, &folder, "a", &rollways);
    let keys = Arc::new(open::tests::NoKeys);
    through(kit, open::Accounts::with_keys(&folder, keys))
}

/// The drive `local`'s store of `kit`, attached through `accounts`.
fn through(kit: &Kit, accounts: open::Accounts) -> DriveStore {
    DriveStore::new(
        Some(kit.data().to_path_buf()),
        Some(kit.state().to_path_buf()),
        local(),
        Some(accounts),
        build(),
    )
    .by_ledger(Arc::new(Given::members()))
}

/// Attaches the drive `local` of `host` to a stand-in for the cloud that
/// answers, as [`synced`] does, and gives the stand-in.
pub(crate) async fn with_the_cloud(kit: &Kit, host: &mut Host) -> Cloud {
    let (store, cloud) = synced(kit).await;
    host.store = store;
    cloud
}

/// The drive `local`'s store, attached to a stand-in for the cloud that
/// answers, and the stand-in, whose client is
/// [`TOKEN`](weir_resident::kit::cloud::TOKEN). The two meet on a socket, so
/// the test's clock runs from here on.
pub(crate) async fn synced(kit: &Kit) -> (DriveStore, Cloud) {
    tokio::time::resume();
    let cloud = Cloud::serve().await;
    let folder = kit.state().join("accounts");
    open::tests::attach_at(
        &cloud.origin,
        &folder,
        "a",
        &[("local", open::tests::ROLLWAYS)],
    );
    let given = kit.state().join("given");
    std::fs::create_dir_all(&given).unwrap();
    let accounts = open::tests::accounts(&folder).given(cloud.attached(&given, "a").tokens);
    let store = DriveStore::new(
        Some(kit.data().to_path_buf()),
        Some(kit.state().to_path_buf()),
        local(),
        Some(accounts),
        build(),
    )
    .by_ledger(Arc::new(Given::members()));
    (store, cloud)
}

/// What `boom show <name> --json` answers, by its exit code, where Boom holds the
/// versions `held`, each `<name>@<version>`: of each name the first is in force, and
/// it took the place of the others. Of any other name it answers that it has none.
pub(crate) fn boom_shows(held: &[&str], name: &str) -> (i32, Value) {
    let versions = held.iter().filter_map(|claim| claim.split_once('@'));
    let versions = versions.filter(|(of, _)| *of == name);
    let versions: Vec<&str> = versions.map(|(_, version)| version).collect();
    let Some(accepted) = versions.first() else {
        let reason = format!("no claim has the name {name}");
        let refused = json!({"format": "boom-refused/1", "refused": {"reason": reason}});
        return (2, refused);
    };
    let of_each = versions.iter().enumerate().map(|(at, version)| {
        let status = if at == 0 { "accepted" } else { "superseded" };
        json!({"version": version, "status": status, "base": versions.get(at + 1)})
    });
    let shown = json!({
        "format": "boom-show/4", "claim": name, "accepted": accepted,
        "versions": of_each.collect::<Vec<_>>(), "superseded_by": [],
    });
    (0, shown)
}

/// Scripts what [`boom_shows`] answers of each name of `held`.
pub(crate) fn holds_in_boom(run: &Scripted, held: &[&str]) {
    for claim in held {
        let name = claim.split_once('@').map_or(*claim, |(name, _)| name);
        let (code, shown) = boom_shows(held, name);
        let said = Answer::code(code).stdout(shown.to_string());
        run.script("boom", &["show", name, "--json"], said);
    }
}

/// A child call whose flume holds no launch and whose Boom holds [`CLAIM`] in
/// force, and nothing else scripted.
pub(crate) fn empty_flume() -> Scripted {
    let flume = Scripted::default();
    let read = ["launches", "--json", "--drive", "local", "--after", "0"];
    let none = json!({"launches": {"launches": [], "last": 0}});
    flume.script("flume", &read, Answer::code(0).stdout(none.to_string()));
    holds_in_boom(&flume, &[CLAIM]);
    flume
}

/// [`empty_flume`], which gives `held` as the kinds of [`ROLLWAY`].
pub(crate) fn flume_of_kinds(held: &Value) -> Scripted {
    const FOLDER: &str = "/clones/rollway";
    let flume = empty_flume();
    let gives = |answer: Value| Answer::code(0).stdout(answer.to_string());
    flume.script(
        "flume",
        &["clone", "--json", ROLLWAY],
        gives(json!({"clone": {"folder": FOLDER}})),
    );
    flume.script(
        "flume",
        &["status", "--binding", "--json", "--repository", FOLDER],
        gives(json!({"status": {"repositories": [{"kinds": held}]}})),
    );
    flume
}

/// The kind of the error that `outcome` is, and the commands that help with
/// it, as `--json` prints them with exit 1.
pub(crate) fn kind<T>(outcome: Result<T, Refused>) -> (String, Value) {
    let Err(refused) = outcome else {
        panic!("it is not refused");
    };
    let printed = printed(&Err(refused), true);
    assert_eq!(printed.exit, 1);
    let mut value: Value = serde_json::from_str(&printed.stdout()).unwrap();
    let error = &mut value["error"];
    (
        error["kind"].as_str().unwrap().to_owned(),
        error["next"].take(),
    )
}

/// A new bolt of `ROLLWAY`, as a proposal makes it.
pub(crate) fn made_bolt(bolt: &str, name: &str) -> Value {
    json!({
        "bolt": bolt,
        "repository": ROLLWAY,
        "name": name,
        "goal": format!("The goal of {name}."),
        "new": true,
    })
}

/// A unit of `ROLLWAY` that a proposal adds, in `bolt`, named `name`, that
/// waits for `waits`.
pub(crate) fn unit(id: &str, bolt: Option<&str>, name: &str, waits: &[&str]) -> Value {
    json!({
        "does": "add",
        "id": id,
        "repository": ROLLWAY,
        "bolt": bolt,
        "name": name,
        "kind": "change",
        "words": format!("The words of {name}."),
        "points": 3,
        "claims": [CLAIM],
        "waits": waits.iter().map(|unit| json!({"type": "merged", "unit": unit})).collect::<Vec<_>>(),
    })
}

/// A unit of `ROLLWAY` with no bolt, of the kind `chore`, that a proposal
/// adds.
pub(crate) fn no_bolt(id: &str, name: &str) -> Value {
    json!({
        "does": "add",
        "id": id,
        "repository": ROLLWAY,
        "bolt": null,
        "name": name,
        "kind": "chore",
        "words": format!("The words of {name}."),
        "points": 1,
        "claims": [],
        "waits": [],
    })
}

/// The names of the bolts of [`four_bolts`], in the order of the proposal: of three
/// units; of two, of which one waits for a unit of the first; of four; and of two.
pub(crate) const FOUR: [&str; 4] = [
    "checkout-takes-gift-cards",
    "orders-can-be-split",
    "a-cart-lasts-a-week",
    "prices-show-their-tax",
];

/// Makes the waiting proposal `0xa1` of the bolts [`FOUR`], `0xb1` to `0xb4`, with the
/// units `0xc1` to `0xcb` in their order. With `owners` the third bolt is in the part of
/// the first, the last has a unit of each, and the rest is of no owner; with none no
/// parts are set.
pub(crate) async fn four_bolts(host: &Host, owners: Option<[&str; 2]>) -> String {
    let proposal = id(0xa1);
    let bolts: Vec<Value> = (0xb1..)
        .zip(FOUR)
        .map(|(bolt, name)| made_bolt(&id(bolt), name))
        .collect();
    let in_bolts = [(0xb1, 3), (0xb2, 2), (0xb3, 4), (0xb4, 2)];
    let in_bolts = in_bolts
        .into_iter()
        .flat_map(|(bolt, count)| vec![id(bolt); count]);
    let mut units: Vec<Value> = (0xc1..)
        .zip(in_bolts)
        .map(|(n, bolt)| unit(&id(n), Some(&bolt), &format!("unit-{n:x}"), &[]))
        .collect();
    // A unit waits for one of another bolt by where its work runs.
    units[3]["waits"] = json!([{
        "type": "channel", "unit": id(0xc1), "repository": ROLLWAY, "component": "rollway",
        "channel": "beta",
    }]);
    made(host, &proposal, &bolts, &units).await;
    if let Some([ada, sam]) = owners {
        let part = |owner: Option<&str>, bolts: &[u8], units: std::ops::RangeInclusive<u8>| {
            let ids = |all: Vec<u8>| all.into_iter().map(id).collect::<Vec<String>>();
            json!({"owner": owner, "intents": [], "bolts": ids(bolts.to_vec()), "units": ids(units.collect())})
        };
        let parts = [
            part(Some(ada), &[0xb3, 0xb4], 0xc6..=0xca),
            part(Some(sam), &[0xb4], 0xcb..=0xcb),
            part(None, &[0xb1, 0xb2], 0xc1..=0xc5),
        ];
        let set = json!({"proposal": proposal, "change": 0, "parts": parts, "at": AT});
        write(host, "v1.ProposalPartsSet", set).await;
    }
    proposal
}

/// The arguments of `v1.ProposalMade` of `proposal` for each repository of
/// `bolts` and `units`, made by `PLACE` after 7 events, because a member
/// asked.
pub(crate) fn proposal_made(proposal: &str, bolts: &[Value], units: &[Value]) -> Value {
    let mut repositories: Vec<&str> = bolts
        .iter()
        .chain(units)
        .filter_map(|object| object["repository"].as_str())
        .collect();
    repositories.sort_unstable();
    repositories.dedup();
    json!({
        "proposal": proposal,
        "repositories": repositories,
        "place": PLACE,
        "point": 7,
        "no_work": [],
        "milestones": {"new": [], "places": []},
        "reasons": [{"why": "asked", "link": "the move of the drive from crew"}],
        "bolts": bolts,
        "units": units,
        "at": AT,
    })
}

/// Writes the event `name` with `args`, filled by [`as_made`] and judged at the
/// head, and fails the test where it is refused.
pub(crate) async fn write(host: &Host, name: &str, args: Value) {
    let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.count()?));
    let (standing, count) = host.store.reading(read).await.unwrap();
    let args = as_made(&standing, count, name, args);
    let event =
        Event::read(name, args).unwrap_or_else(|refused| panic!("{name} is refused: {refused}"));
    host.store
        .write(&event)
        .await
        .unwrap_or_else(|error| panic!("{name} was not written: {error:?}"));
}

/// Commits the event `name` with `args`, filled by [`as_made`], to the drive
/// `local`'s store with no judge, as another host's event reaches the host's
/// copy.
pub(crate) async fn commit(kit: &Kit, name: &str, args: Value) {
    let store = open::open(
        &folders(kit),
        build(),
        &local(),
        Arc::new(Given::members()),
        None,
        kit.tasks().tracker(),
        kit.tasks().token().child_token(),
    )
    .await
    .unwrap_or_else(|error| panic!("the store did not open: {error}"));
    crate::store::tables::tests::committed(&store, name, args).await;
    store.shut().await.unwrap();
}

/// Commits the event `name` with `args` with no judge from the copy whose
/// client id is `client`, as a sync leaves another host's act in the
/// store's order; and gives the client id of the host's own copy, which
/// is the drive `local`'s copy again after.
pub(crate) async fn commit_on(kit: &Kit, client: &str, name: &str, args: Value) -> String {
    let folder = kit.data().join("stores/rollway_local");
    if !folder.join(weir_resident::store::CLIENT_ID).is_file() {
        logged(kit).await;
    }
    let this = client_of(kit.data());
    client_is(kit.data(), client);
    commit(kit, name, args).await;
    client_is(kit.data(), &this);
    this
}

/// The name of each event of the drive `local`'s log, in its order.
pub(crate) async fn logged(kit: &Kit) -> Vec<String> {
    let events = events(kit).await.into_iter();
    events.map(|(name, _)| name).collect()
}

/// Each event of the drive `local`'s log by its name and its arguments, in
/// its order.
pub(crate) async fn events(kit: &Kit) -> Vec<(String, Value)> {
    let store = open::open(
        &folders(kit),
        build(),
        &local(),
        Arc::new(Given::members()),
        None,
        kit.tasks().tracker(),
        kit.tasks().token().child_token(),
    )
    .await
    .unwrap_or_else(|error| panic!("the store did not open: {error}"));
    let events = crate::store::tables::tests::events(&store);
    store.shut().await.unwrap();
    events
}

/// Makes the proposal `proposal` with `bolts` and `units`.
pub(crate) async fn made(host: &Host, proposal: &str, bolts: &[Value], units: &[Value]) {
    write(
        host,
        "v1.ProposalMade",
        proposal_made(proposal, bolts, units),
    )
    .await;
}

/// The plan of `first`, and of each of `more`, once a member dropped `first`,
/// whose launch flume never confirmed. Gives that launch.
pub(crate) async fn taken_back(host: &Host, more: &[Value]) -> String {
    let (bolt, first) = (id(0xb1), id(0xc1));
    let mut units = vec![unit(&first, Some(&bolt), "first", &[])];
    units.extend_from_slice(more);
    approved(host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
    super::run::scripts::starts(host, 1, "bolt/the-bolt").await;
    let launch = rollway_rules::launch_id("local", rollway_rules::act::WorkType::Unit, &first, 1);
    let work = json!({"type": "unit", "id": first});
    let end = json!({
        "work": work, "launch": launch, "outcome": "canceled",
        "words": "Flume never confirmed the launch: it did not run",
        "branch": null, "revision": null, "head": null, "seq": null, "at": NOW,
    });
    write(host, "v1.WorkAttemptFinished", end).await;
    let removal = removal(host, work, json!(launch)).await;
    host.store.write(&removal).await.unwrap();
    launch
}

/// The resident of the computer of `host`, which runs until this is dropped.
pub(crate) async fn resident(host: &Host) -> crate::resident::lock::Lock {
    let state = host.store.state().unwrap();
    std::fs::create_dir_all(state).unwrap();
    crate::resident::lock::take(state, "", rollway_rules::reach::Keeper::Nobody)
        .await
        .unwrap()
}

/// Makes the proposal `proposal` with `bolts` and `units`, and approves it
/// at its making, signed by a member's key made in software.
pub(crate) async fn approved(host: &Host, proposal: String, bolts: &[Value], units: &[Value]) {
    made(host, &proposal, bolts, units).await;
    let yes = yes_of(host, &proposal, &a_key()).await;
    write(host, "v1.ProposalAnswered", yes).await;
}

/// The arguments of the `v1.ProposalAnswered` that approves the whole
/// proposal `proposal` as the host's store holds it, signed by `key`.
pub(crate) async fn yes_of(host: &Host, proposal: &str, key: &SoftKey) -> Value {
    let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.acts()?));
    let (standing, acts) = host.store.reading(read).await.unwrap();
    let changes = standing.proposal(proposal).unwrap().last_change();
    let own = json!({
        "proposal": proposal,
        "answer": "approved",
        "changes": changes,
        "units": standing.yes_units(proposal, changes).unwrap(),
        "notes": "",
        "at": AT,
    });
    let maker = acts.maker(Some(&key.public_key()));
    let yes = signed::made(&standing, "ProposalAnswered", own, &maker).unwrap();
    signed_by(key, yes)
}

/// Approves `bolts` alone of the part of `owner` of the proposal `proposal`, as the
/// member of [`a_key`].
pub(crate) async fn approved_only(
    host: &Host,
    proposal: &str,
    owner: Option<&str>,
    bolts: &[&str],
) {
    let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.acts()?));
    let (standing, acts) = host.store.reading(read).await.unwrap();
    let last = standing.proposal(proposal).unwrap().last_change();
    let waiting = standing.waiting_bolts(proposal).unwrap().bolts.into_iter();
    let named = waiting.filter(|bolt| bolts.contains(&bolt.bolt.as_str()));
    let named: Vec<String> = named.flat_map(|bolt| bolt.units).collect();
    let mut units = standing.part_yes_units(proposal, owner, last).unwrap();
    units.retain(|unit| named.contains(&unit.unit));
    let own = json!({
        "proposal": proposal, "owner": owner, "answer": "approved", "changes": last,
        "units": units, "notes": "", "at": AT,
    });
    let maker = acts.maker(Some(&a_key().public_key()));
    let yes = signed::made(&standing, "ProposalPartAnswered", own, &maker).unwrap();
    write(host, "v1.ProposalPartAnswered", signed_by(&a_key(), yes)).await;
}

/// Changes the proposal `proposal` by `change`, as the member of [`a_key`],
/// who signs it.
pub(crate) async fn a_member_changes(host: &Host, proposal: &str, change: Value) {
    let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.acts()?));
    let (standing, acts) = host.store.reading(read).await.unwrap();
    let last = standing.proposal(proposal).unwrap().last_change();
    let own = json!({
        "proposal": proposal,
        "number": last + 1,
        "change": change,
        "place": null,
        "at": AT,
    });
    let maker = acts.maker(Some(&a_key().public_key()));
    let change = signed::made(&standing, "ProposalChanged", own, &maker).unwrap();
    write(host, "v1.ProposalChanged", signed_by(&a_key(), change)).await;
}

/// The arguments of the `v1.BoltApproved` with its own fields `own` where the
/// host's store stands, signed by `key`.
pub(crate) async fn approval_of(host: &Host, own: Value, key: &SoftKey) -> Value {
    let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.acts()?));
    let (standing, acts) = host.store.reading(read).await.unwrap();
    let maker = acts.maker(Some(&key.public_key()));
    let yes = signed::made(&standing, "BoltApproved", own, &maker).unwrap();
    signed_by(key, yes)
}

/// The removal of `work`, whose launch is `launch` or null, as the member of
/// [`a_key`] signs it where the host's store stands.
pub(crate) async fn removal(host: &Host, work: Value, launch: Value) -> Event {
    let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.acts()?));
    let (standing, acts) = host.store.reading(read).await.unwrap();
    let own = json!({"work": work, "launch": launch, "at": AT});
    let maker = acts.maker(Some(&a_key().public_key()));
    let args = signed::made(&standing, "WorkRemoved", own, &maker).unwrap();
    Event::read("v1.WorkRemoved", signed_by(&a_key(), args)).unwrap()
}

/// Starts the unit `only` of the bolt `the-bolt`, and merges it.
pub(crate) async fn merges(host: &Host, only: &str) {
    let (branch, revision) = ("bolt/the-bolt", "b".repeat(40));
    let started = json!({"unit": only, "place": PLACE, "branch": branch, "at": AT, "seq": 20});
    write(host, "v1.UnitStarted", started).await;
    let merged = json!({
        "unit": only, "revision": revision, "branch": branch, "at": AT, "seq": 21,
    });
    write(host, "v1.UnitMerged", merged).await;
}

/// Makes the proposal `0xa1` of the bolt `0xb1` with the unit `0xc1`, in the
/// part of [`ADA`], who approves that part with her key; then the unit starts
/// and merges, and the bolt closes.
pub(crate) async fn built(host: &Host) {
    let (proposal, bolt, only) = (id(0xa1), id(0xb1), id(0xc1));
    let units = [unit(&only, Some(&bolt), "first", &[])];
    made(host, &proposal, &[made_bolt(&bolt, "the-bolt")], &units).await;
    let part = json!({"owner": ADA, "intents": [], "bolts": [bolt], "units": [only]});
    let parts = json!({"proposal": proposal, "change": 0, "parts": [part], "at": AT});
    write(host, "v1.ProposalPartsSet", parts).await;

    let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.acts()?));
    let (standing, acts) = host.store.reading(read).await.unwrap();
    let own = json!({
        "proposal": proposal, "owner": ADA, "answer": "approved", "changes": 0,
        "units": standing.part_yes_units(&proposal, Some(ADA), 0).unwrap(),
        "notes": "", "at": AT,
    });
    let maker = acts.maker(Some(&a_key().public_key()));
    let yes = signed::made(&standing, "ProposalPartAnswered", own, &maker).unwrap();
    write(host, "v1.ProposalPartAnswered", signed_by(&a_key(), yes)).await;

    merges(host, &only).await;
    let revision = "b".repeat(40);
    let closed = json!({"bolt": bolt, "branch": "main", "revision": revision, "at": AT});
    write(host, "v1.BoltClosed", closed).await;
}

/// Why the ledger of [`of_built`] does not read.
pub(crate) const NOT_READ: &str = "its head was refused";

/// The three ledgers that a store of [`built`] is read by: one that holds the
/// key of its yes, one that does not read, and one that reads and holds
/// another key alone.
pub(crate) fn of_built() -> [Arc<dyn Ledger>; 3] {
    let another = SoftKey::new(Made::Ed25519Sk, 1).public_key();
    [
        Arc::new(Given::members()),
        Arc::new(Unread(NOT_READ.to_owned())),
        Arc::new(Given::standing(&[(another, ADA)])),
    ]
}

/// The event's arguments `args`, signed by `key`.
pub(crate) fn signed_by(key: &SoftKey, mut args: Value) -> Value {
    let bytes = signed::signed_bytes(&args);
    args["signature"] = json!(key.sign(NAMESPACE, &bytes));
    args
}
