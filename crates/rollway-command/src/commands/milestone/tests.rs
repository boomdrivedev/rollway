//! What each part of `rollway milestone` asks, signs and writes, on a store of
//! the kit, where a script stands for Boom, flume and timber, and keys made in
//! software sign for two members.

use std::cell::RefCell;
use std::path::PathBuf;
use std::time::Duration;

use proptest::prelude::*;
use rollway_rules::MilestoneState;
use weir_resident::kit::cloud::TOKEN;
use weir_resident::kit::{self, Answer as Said, Kit, Scripted, Setup};
use weir_terminal::Look;

use super::*;
use crate::commands::printed;
use crate::commands::support::{self, flat, id, AT, SIGNATURE};
use crate::ledger::given::a_key;
use crate::sign::soft::{Made, SoftKeys};
use crate::sign::{Key, Keys, PublicKey, SignError};
use crate::store::DriveStore;
use crate::timber::script::Script;
use crate::timber::{Answer as Gives, Ask as _, OnHost};

const ADA: &str = "mbr-ada";
const SAM: &str = "mbr-sam";

/// The claims that Boom holds here, each at its accepted version.
const SIGNS_IN: &str = "a-person-signs-in-with-a-code@1f0c2b3a4d5e";
const ONE_CODE: &str = "the-api-gives-one-code-per-sign-in@77ab01c2d3e4";
const BY_MESSAGE: &str = "a-code-comes-by-message@0a1b2c3d4e5f";

const FIRST: u8 = 0xd1;
const SECOND: u8 = 0xd2;
const THIRD: u8 = 0xd3;

/// Two milestones, each target with its place whole.
const TWO: &str = r#"
[[milestones]]
name = "sign-in-by-code"
says = "A person signs in with a code"
targets = [
  { claim = "a-person-signs-in-with-a-code@1f0c", repository = "acme/client", component = "client", channel = "stable" },
  { words = "The sender's address is confirmed", by = "me" },
]

[[milestones]]
name = "codes-by-message"
says = "A person gets the code as a message"
targets = [
  { claim = "a-code-comes-by-message@0a1b2c3d4e5f", repository = "acme/api", component = "api", installation = "production" },
]
"#;

/// A host with what stands for its programs and its members' keys.
struct World<'k> {
    kit: &'k Kit,
    host: Host,
    keys: SoftKeys,
    timber: Script,
    run: Scripted,
    /// The key files of the two members.
    ada: PathBuf,
    sam: PathBuf,
}

impl<'k> World<'k> {
    fn new(kit: &'k Kit) -> World<'k> {
        let (timber, run, keys) = (Script::default(), Scripted::default(), SoftKeys::default());
        support::holds_in_boom(&run, &[SIGNS_IN, ONE_CODE, BY_MESSAGE]);
        let mut host = support::host(kit, "");
        let (ada, sam) = (kit.state().join("ada_sk"), kit.state().join("sam_sk"));
        let members = [
            (keys.make(&ada, Made::Ed25519Sk), ADA),
            (keys.make(&sam, Made::Ed25519Sk), SAM),
        ];
        support::by_ledger(&mut host, &members);
        host.keys = Box::new(keys.clone());
        host.timber = Box::new(timber.clone());
        host.run = Box::new(run.clone());
        World {
            kit,
            host,
            keys,
            timber,
            run,
            ada,
            sam,
        }
    }

    /// The file `next.toml` of `text` in the kit's folder.
    fn file(&self, text: &str) -> PathBuf {
        std::fs::create_dir_all(self.kit.state()).unwrap();
        let file = self.kit.state().join("next.toml");
        std::fs::write(&file, text).unwrap();
        file
    }

    /// `rollway milestone make` of the file of `text`, by the first member.
    async fn makes(&mut self, text: &str) -> Outcome {
        let file = self.file(text);
        make(&mut self.host, &person(), &file, Some(&self.ada)).await
    }

    /// `rollway milestone end` of `milestone` with no words, by the member whose
    /// key is `key`.
    async fn ends(&mut self, milestone: &str, key: &Path) -> Outcome {
        end(&mut self.host, &person(), milestone, None, None, Some(key)).await
    }

    /// Changes the drive's milestones by `changes`, as another member does.
    async fn change(&self, changes: &[Value]) {
        changed_by_another(&self.host, changes).await;
    }

    /// Writes that the milestone `n` was reached with the targets that it has.
    async fn reach(&self, n: u8) {
        let standing = self.standing().await;
        let targets = &standing.milestone(&id(n)).unwrap().targets;
        let reached = json!({"milestone": id(n), "targets": targets, "at": AT});
        support::write(&self.host, "v1.MilestoneReached", reached).await;
    }

    async fn standing(&self) -> Standing {
        let read = self.host.store.reading(|reading| reading.standing());
        read.await.unwrap()
    }

    /// The names of the milestones that are not dropped, in the drive's order.
    async fn order(&self) -> Vec<String> {
        let standing = self.standing().await;
        let held = standing.milestones.iter().filter(|each| !each.is_dropped());
        held.map(|each| each.name.clone()).collect()
    }

    /// The name of each event of the store.
    async fn logged(&self) -> Vec<String> {
        support::logged(self.kit).await
    }

    /// That no key signed or was told anything, and that the store holds the
    /// events `before`.
    async fn is_untouched(&self, before: &[String]) {
        assert_eq!(self.keys.signatures(), 0);
        assert_eq!(self.keys.told(), "");
        assert_eq!(self.logged().await, before);
    }
}

/// Writes `changes` of the milestones to the store of `host`.
async fn changed_by_another(host: &Host, changes: &[Value]) {
    let read = host.store.reading(|reading| reading.standing());
    let standing = read.await.unwrap();
    let changed = json!({
        "milestones_hash": milestones_hash(&standing), "changes": changes,
        "signature": SIGNATURE, "at": AT,
    });
    support::write(host, "v1.MilestonesChanged", changed).await;
}

/// A person's session, in which some part of the command was typed.
fn person() -> Typed {
    Typed {
        session: Session::Person,
        command: "rollway milestone make next.toml".to_owned(),
    }
}

/// The target `n`: that the work of `claim` is on the channel `stable` of
/// `acme/client`.
fn on_stable(n: u8, claim: &str) -> Value {
    json!({
        "type": "channel", "id": id(n), "claim": claim, "repository": "acme/client",
        "component": "client", "channel": "stable",
    })
}

/// The target `n`, the sentence `words` that `by` ends.
fn in_words(n: u8, words: &str, by: &str) -> Value {
    json!({"type": "words", "id": id(n), "words": words, "by": by})
}

/// The change that makes the milestone `n` of `targets`, after `after`.
fn made_as(n: u8, name: &str, targets: &[Value], after: Option<u8>) -> Value {
    json!({
        "act": "make", "after": after.map(id),
        "milestone": {
            "milestone": id(n), "name": name, "says": format!("The sentence of {name}"),
            "targets": targets,
        },
    })
}

/// The `error` of `outcome`, which is refused, as `--json` prints it.
fn error(outcome: &Outcome) -> Value {
    let printed = printed(outcome, true);
    assert_eq!(printed.exit, 1, "{outcome:?}");
    let mut value: Value = serde_json::from_str(&printed.stdout()).unwrap();
    value["error"].take()
}

/// The words of `outcome`, which is refused.
fn refusal(outcome: &Outcome) -> String {
    error(outcome)["message"].as_str().unwrap().to_owned()
}

/// One file makes two milestones in its order, by one signature and one event.
#[test]
fn two_milestones_by_one_touch() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world.makes(TWO).await.unwrap();
        assert_eq!(world.keys.signatures(), 1);
        assert_eq!(world.logged().await, ["v1.MilestonesChanged"]);
        assert_eq!(world.order().await, ["sign-in-by-code", "codes-by-message"]);
    });
}

/// What is refused is refused before the key is told or asked anything: a claim
/// that is not accepted, a name that stands, other targets for a reached
/// milestone, and milestones that changed after the command read them.
#[test]
fn each_refusal_comes_before_the_touch() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[
                made_as(FIRST, "the-plan-is-kept", &[on_stable(1, SIGNS_IN)], None),
                made_as(
                    SECOND,
                    "the-plan-is-read",
                    &[on_stable(1, ONE_CODE)],
                    Some(FIRST),
                ),
            ])
            .await;
        world.reach(FIRST).await;
        let before = world.logged().await;

        let refused = world.makes(&TWO.replace("@1f0c", "@0000")).await;
        let words = refusal(&refused);
        let says = "a-person-signs-in-with-a-code@0000 is not accepted: 1f0c2b3a4d5e is";
        assert!(words.contains(says), "{words}");
        world.is_untouched(&before).await;

        let refused = world
            .makes(&TWO.replace("sign-in-by-code", "the-plan-is-read"))
            .await;
        let refused = error(&refused);
        assert_eq!(refused["rule"], "name-taken");
        assert_eq!(refused["next"], json!(["rollway milestones"]));
        world.is_untouched(&before).await;

        let refused = world
            .makes(
                r#"
[[changes]]
milestone = "the-plan-is-kept"
targets = [{ words = "The plan is read aloud", by = "me" }]
"#,
            )
            .await;
        assert_eq!(error(&refused)["rule"], "milestone-reached");
        world.is_untouched(&before).await;

        let asked = milestone_file::read("next.toml", TWO).unwrap();
        let prepared = prepared(&world.host, asked).await.unwrap();
        let drop = json!({"act": "drop", "milestone": id(SECOND)});
        world.change(&[drop]).await;
        let before = world.logged().await;
        let refused = signed_off(&mut world.host, prepared, Some(&world.ada)).await;
        let refused = error(&refused);
        assert_eq!(refused["rule"], "milestones-changed-since");
        assert_eq!(refused["next"], json!(["rollway milestones"]));
        let words = refused["message"].as_str().unwrap();
        assert!(words.ends_with("Run it again."), "{words}");
        world.is_untouched(&before).await;
    });
}

/// A target in words ends by the word of the member that it names, and by no
/// other member's.
#[test]
fn a_target_in_words_ends_by_its_member() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let words = in_words(1, "The sender's address is confirmed", ADA);
        world
            .change(&[made_as(FIRST, "sign-in-by-code", &[words], None)])
            .await;
        let before = world.logged().await;

        let sam = world.sam.clone();
        let refused = world.ends("sign-in-by-code", &sam).await;
        let words = refusal(&refused);
        assert!(words.contains(ADA), "{words}");
        world.is_untouched(&before).await;

        let ada = world.ada.clone();
        world.ends("sign-in-by-code", &ada).await.unwrap();
        assert_eq!(world.keys.signatures(), 1);
        let standing = world.standing().await;
        let held = standing.milestone(&id(FIRST)).unwrap();
        assert!(held.ended.contains(&id(1)), "{held:?}");
        assert_eq!(held.state, MilestoneState::Open);
        let last = world.logged().await.pop();
        assert_eq!(last.as_deref(), Some("v1.MilestoneTargetEnded"));
    });
}

/// Three open milestones, each with one target in words.
async fn three(world: &World<'_>) {
    world
        .change(&[
            made_as(FIRST, "a-first", &[in_words(1, "It is first", ADA)], None),
            made_as(
                SECOND,
                "b-second",
                &[in_words(2, "It is second", ADA)],
                Some(FIRST),
            ),
            made_as(
                THIRD,
                "c-third",
                &[in_words(3, "It is third", ADA)],
                Some(SECOND),
            ),
        ])
        .await;
}

/// A file of one milestone, `new`, whose one target is `target`.
fn of_one(target: &str) -> String {
    format!("[[milestones]]\nname = \"new\"\nsays = \"It is new\"\ntargets = [{target}]\n")
}

/// A file of one milestone with the further line `more`.
fn with_line(name: &str, more: &str) -> String {
    format!(
        "[[milestones]]\nname = \"{name}\"\nsays = \"It is new\"\n{more}\ntargets = [{{ words = \"It is done\", by = \"me\" }}]\n"
    )
}

/// What timber says of a repository that declares `channels` and
/// `installations`, each a component and a name.
fn declares(channels: &[(&str, &str)], installations: &[(&str, &str)]) -> Gives {
    let channels = channels.iter().map(
        |(component, name)| json!({"channel": {"component": component, "name": name}, "notes": []}),
    );
    let installations = installations.iter().map(|(component, name)| {
        json!({"installation": name, "component": component, "channel": "stable"})
    });
    let (channels, installations): (Vec<Value>, Vec<Value>) =
        (channels.collect(), installations.collect());
    Gives::Given(json!({
        "branch": "main",
        "channels": {"answer": "ok", "value": {"channels": channels}},
        "installations": {"answer": "ok", "value": {"installations": installations}},
    }))
}

impl World<'_> {
    /// Has Boom register `repositories`, and flume keep a clone of each.
    fn registers(&self, repositories: &[&str]) {
        let registered = repositories.iter().map(|repository| {
            let (_, name) = repository.split_once('/').unwrap();
            json!({"name": name, "remote": format!("https://github.com/{repository}.git")})
        });
        let registered = json!({"repositories": registered.collect::<Vec<_>>()});
        let said = Said::code(0).stdout(registered.to_string());
        self.run.script("boom", &["repo", "show", "--json"], said);
        for repository in repositories {
            self.keeps(repository);
        }
    }

    /// Has flume keep a clone of `repository`.
    fn keeps(&self, repository: &str) {
        let clone = json!({"clone": {"folder": clone_of(repository)}});
        let said = Said::code(0).stdout(clone.to_string());
        self.run
            .script("flume", &["clone", "--json", repository], said);
    }

    /// The folder of each clone that timber was asked about.
    fn asked_timber_in(&self) -> Vec<PathBuf> {
        let asked = self.timber.asked_declared().into_iter();
        asked.map(|(folder, _)| folder).collect()
    }

    /// The arguments of the last event of the store.
    async fn last(&self) -> Value {
        support::events(self.kit).await.pop().unwrap().1
    }
}

/// The folder of the clone of `repository`.
fn clone_of(repository: &str) -> PathBuf {
    PathBuf::from("/clones").join(repository)
}

/// A milestone of a file with no place stands after the drive's last, and the
/// next one after it; one with `after` stands between two that stand.
#[test]
fn a_place_is_the_last_or_the_one_that_is_given() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        three(&world).await;
        let two = with_line("d-fourth", "") + &with_line("e-fifth", "");
        world.makes(&two).await.unwrap();
        let order = ["a-first", "b-second", "c-third", "d-fourth", "e-fifth"];
        assert_eq!(world.order().await, order);

        let between = with_line("between", "after = \"a-first\"");
        world.makes(&between).await.unwrap();
        let order = world.order().await;
        assert_eq!(order[..3], ["a-first", "between", "b-second"]);
    });
}

/// One file makes a milestone, gives another one another sentence, puts a third
/// first and drops a fourth, by one signature.
#[test]
fn a_file_makes_describes_moves_and_drops() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        three(&world).await;
        world.makes(&with_line("d-fourth", "")).await.unwrap();
        let before = world.logged().await.len();
        let file = with_line("new", "")
            + r#"
[[changes]]
milestone = "a-first"
says = "It is read"

[[changes]]
milestone = "c-third"
first = true

[[changes]]
milestone = "b-second"
drop = true
"#;
        world.makes(&file).await.unwrap();
        assert_eq!(world.keys.signatures(), 2);
        assert_eq!(world.logged().await.len(), before + 1);
        let args = world.last().await;
        let acts = args["changes"].as_array().unwrap().iter();
        let acts: Vec<&str> = acts.map(|change| change["act"].as_str().unwrap()).collect();
        assert_eq!(acts, ["make", "describe", "move", "drop"]);
        let order = ["c-third", "a-first", "d-fourth", "new"];
        assert_eq!(world.order().await, order);
        let standing = world.standing().await;
        assert_eq!(standing.milestone(&id(FIRST)).unwrap().says, "It is read");
    });
}

/// A list of targets with one new one signs that one alone, and the word that
/// ended another target still stands.
#[test]
fn a_list_with_one_new_target() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let targets = [
            in_words(1, "The address is confirmed", ADA),
            on_stable(2, SIGNS_IN),
        ];
        world
            .change(&[made_as(FIRST, "sign-in-by-code", &targets, None)])
            .await;
        let ended = json!({
            "milestone": id(FIRST), "target": id(1),
            "milestones_hash": milestones_hash(&world.standing().await),
            "words": "", "signature": SIGNATURE, "at": AT,
        });
        support::write(&world.host, "v1.MilestoneTargetEnded", ended).await;
        let file = r#"
[[changes]]
milestone = "sign-in-by-code"
targets = [
  { words = "The address is confirmed", by = "me" },
  { claim = "a-person-signs-in-with-a-code@1f0c", repository = "acme/client", component = "client", channel = "stable" },
  { claim = "a-code-comes-by-message@0a1b", repository = "acme/client", component = "client", channel = "stable" },
]
"#;
        world.makes(file).await.unwrap();
        let args = world.last().await;
        let changes = args["changes"].as_array().unwrap();
        assert_eq!(changes.len(), 1, "{changes:?}");
        assert_eq!(changes[0]["act"], "add-target");
        assert_eq!(changes[0]["target"]["claim"], BY_MESSAGE);
        let standing = world.standing().await;
        let held = standing.milestone(&id(FIRST)).unwrap();
        assert!(held.ended.contains(&id(1)), "{held:?}");
        assert_eq!(held.targets.len(), 3);
        // The claim of the target that stays is not asked about.
        let asked = world.run.calls().into_iter();
        let asked = asked.filter(|call| call.program == "boom");
        let asked: Vec<String> = asked.map(|call| call.arguments[1].clone()).collect();
        assert_eq!(asked, ["a-code-comes-by-message"]);
    });
}

/// A file whose each entry says what stands is refused, and no key signs.
#[test]
fn a_file_that_changes_nothing() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        three(&world).await;
        let before = world.logged().await;
        let file = "[[changes]]\nmilestone = \"a-first\"\nname = \"a-first\"\nfirst = true\n";
        let refused = world.makes(file).await;
        let words = "Nothing changes: the milestones stand as this asks.";
        assert_eq!(refusal(&refused), words);
        world.is_untouched(&before).await;
    });
}

/// A milestone moves by one signature, named by its name or by its id.
#[test]
fn a_move_by_arguments() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let typed = person();
        three(&world).await;
        let key = Some(&*world.ada);
        let moved = move_to(&mut world.host, &typed, "c-third", Place::First, key);
        moved.await.unwrap();
        assert_eq!(world.order().await, ["c-third", "a-first", "b-second"]);
        assert_eq!(world.keys.signatures(), 1);
        let after = Place::After("b-second".to_owned());
        let first = id(FIRST);
        let moved = move_to(&mut world.host, &typed, &first, after, key);
        moved.await.unwrap();
        assert_eq!(world.order().await, ["c-third", "b-second", "a-first"]);
    });
}

/// Another sentence and another list of targets are one act, and the name stays.
#[test]
fn another_sentence_and_other_targets() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let typed = person();
        three(&world).await;
        let file = world.file(
            r#"targets = [{ claim = "a-person-signs-in-with-a-code@1f0c", repository = "acme/client", component = "client", channel = "stable" }]"#,
        );
        let described = Described {
            says: Some("It is read"),
            targets: Some(&file),
            ..Described::default()
        };
        let key = Some(&*world.ada);
        let changed = describe(&mut world.host, &typed, "a-first", described, key);
        changed.await.unwrap();
        let args = world.last().await;
        assert_eq!(
            args["changes"],
            json!([
                {"act": "describe", "milestone": id(FIRST), "name": "a-first", "says": "It is read"},
                {"act": "remove-target", "milestone": id(FIRST), "target": id(1)},
                {"act": "add-target", "milestone": id(FIRST), "target": on_stable(0xe0, SIGNS_IN)},
            ])
        );
        assert_eq!(world.keys.signatures(), 1);
    });
}

/// A drop takes the milestone off, and one that the drive does not have is
/// refused with its name and the command that shows them.
#[test]
fn a_drop_and_a_milestone_that_nobody_has() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let typed = person();
        three(&world).await;
        let before = world.logged().await;
        let key = Some(&*world.ada);
        let refused = drop_one(&mut world.host, &typed, "d-fourth", key).await;
        let refused = error(&refused);
        assert_eq!(refused["rule"], "milestone-unknown");
        assert!(refused["message"].as_str().unwrap().contains("d-fourth"));
        assert_eq!(refused["next"], json!(["rollway milestones"]));
        world.is_untouched(&before).await;
        let dropped = drop_one(&mut world.host, &typed, "b-second", key);
        dropped.await.unwrap();
        assert_eq!(world.order().await, ["a-first", "c-third"]);
    });
}

/// The start of a version is signed, and told before the touch, as the whole of
/// the accepted one.
#[test]
fn the_start_of_a_version_is_signed_whole() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world.makes(TWO).await.unwrap();
        let args = world.last().await;
        let target = &args["changes"][0]["milestone"]["targets"][0];
        assert_eq!(target["claim"], SIGNS_IN);
        let told = flat(&world.keys.told());
        assert!(told.contains(SIGNS_IN), "{told}");
    });
}

/// A claim with no accepted version, and one of which Boom gives no answer, are
/// each refused before the key is asked.
#[test]
fn a_claim_that_nobody_accepted_or_that_boom_does_not_answer() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let proposed = json!({"format": "boom-show/4", "claim": "a-draft", "accepted": null,
            "versions": [{"version": "1f0c2b3a4d5e", "status": "proposed"}], "superseded_by": []});
        let said = Said::code(0).stdout(proposed.to_string());
        world
            .run
            .script("boom", &["show", "a-draft", "--json"], said);
        let of = |claim: &str| {
            of_one(&format!(
                "{{ claim = \"{claim}\", repository = \"acme/client\", component = \"client\", channel = \"stable\" }}"
            ))
        };
        let refused = world.makes(&of("a-draft@1f0c")).await;
        let words = refusal(&refused);
        assert!(words.contains("a-draft has no accepted version"), "{words}");
        // Nothing stands for this call, so Boom does not run.
        let refused = world.makes(&of("unheard-of@1f0c")).await;
        let words = refusal(&refused);
        let says = "nothing says whether unheard-of@1f0c is accepted: ";
        assert!(
            words.starts_with(says) && words.len() > says.len(),
            "{words}"
        );
        world.is_untouched(&[]).await;
    });
}

/// A place by its name is the channel or the installation that timber says one
/// of the registered repositories declares. Each is looked in once for each
/// component, and a line says at once that several are.
#[test]
fn a_channel_and_an_installation_by_their_names() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let warned = support::warned(&mut world.host);
        world.registers(&["acme/client", "acme/api"]);
        let (client, api) = (clone_of("acme/client"), clone_of("acme/api"));
        world
            .timber
            .declares(&client, declares(&[("client", "stable")], &[]));
        world
            .timber
            .declares(&api, declares(&[("api", "beta")], &[("api", "production")]));
        let targets = r#"
  { claim = "a-person-signs-in-with-a-code@1f0c", on = "client/stable" },
  { claim = "a-code-comes-by-message@0a1b", on = "client/stable" },
  { claim = "the-api-gives-one-code-per-sign-in@77ab", on = "api/production" },
"#;
        world.makes(&of_one(targets)).await.unwrap();
        let args = world.last().await;
        let targets = &args["changes"][0]["milestone"]["targets"];
        assert_eq!(targets[0], on_stable(0xe1, SIGNS_IN));
        assert_eq!(
            targets[2],
            json!({
                "type": "installation", "id": id(0xe3), "claim": ONE_CODE,
                "repository": "acme/api", "component": "api", "installation": "production",
            })
        );
        let (client, api) = (&client, &api);
        assert_eq!(
            world.asked_timber_in().iter().collect::<Vec<_>>(),
            [api, client, api, client]
        );
        let warned = warned.take();
        assert_eq!(
            warned.matches("Looking in 2 repositories").count(),
            1,
            "{warned}"
        );
    });
}

/// A target with its repository is looked for there alone, and Boom is not asked
/// for the others.
#[test]
fn a_place_in_the_repository_that_the_target_names() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world.keeps("acme/client");
        let client = clone_of("acme/client");
        world
            .timber
            .declares(&client, declares(&[("client", "stable")], &[]));
        let target = r#"{ claim = "a-person-signs-in-with-a-code@1f0c", on = "client/stable", repository = "acme/client" }"#;
        world.makes(&of_one(target)).await.unwrap();
        assert_eq!(world.asked_timber_in(), [client]);
    });
}

/// A place that two repositories have, and one that none has, where one gave no
/// answer, are refused with the repositories and how the file names it whole.
#[test]
fn a_place_that_several_have_or_none() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world.registers(&["acme/client", "acme/other", "acme/silent"]);
        for repository in ["acme/client", "acme/other"] {
            let stable = declares(&[("client", "stable")], &[]);
            world.timber.declares(&clone_of(repository), stable);
        }
        let broken = json!({
            "channels": {"answer": "ok", "value": {"channels": []}},
            "installations": {"error": {"kind": "unreadable", "message": "the policy is torn"}},
        });
        let silent = clone_of("acme/silent");
        world.timber.declares(&silent, Gives::Given(broken));
        let of = |on: &str| {
            of_one(&format!(
                "{{ claim = \"a-person-signs-in-with-a-code@1f0c\", on = \"{on}\" }}"
            ))
        };

        let refused = world.makes(&of("client/stable")).await;
        assert_eq!(error(&refused)["kind"], "ambiguous");
        let words = refusal(&refused);
        for says in [
            "the channel stable of client, in acme/client",
            "the channel stable of client, in acme/other",
            "`repository`",
        ] {
            assert!(words.contains(says), "{says}: {words}");
        }

        let refused = world.makes(&of("client/stabel")).await;
        assert_eq!(error(&refused)["kind"], "not_found");
        let words = refusal(&refused);
        for says in [
            "client/stabel",
            "acme/silent gave no answer: the policy is torn",
            "`component`",
        ] {
            assert!(words.contains(says), "{says}: {words}");
        }
        world.is_untouched(&[]).await;
    });
}

/// What Rollway reads in each answer of timber's command on the places that a
/// component has: a line for each place, `no place`, or `refused` and why
/// (wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn declared_answers_as_its_snapshot() {
    let ok = |value: &Value| {
        let document = json!({"answer": "ok", "value": value, "drive": "local"});
        Some(Said::code(0).stdout(document.to_string()))
    };
    let none_of = |list: &str| json!({"answer": "ok", "value": {list: []}});
    let cases = [
        (
            "declared-two-places",
            ok(&json!({
                "channels": {"answer": "ok", "value": {"channels": [
                    {"channel": {"component": "client", "name": "stable"}, "notes": []},
                    {"channel": {"component": "api", "name": "beta"}, "notes": []},
                ]}},
                "installations": {"answer": "ok", "value": {"installations": [
                    {"installation": "production", "component": "client", "channel": "stable"},
                ]}},
            })),
        ),
        (
            "declared-nothing",
            ok(&json!({
                "channels": none_of("channels"), "installations": none_of("installations"),
            })),
        ),
        (
            "declared-an-error",
            Some(Said::code(4).stdout(
                r#"{"error":{"kind":"unreadable","message":"the policy\ndoes not read"}}"#,
            )),
        ),
        (
            "declared-a-list-that-is-an-error",
            ok(&json!({
                "channels": none_of("channels"),
                "installations": {"error": {"kind": "unreadable", "message": "the policy is torn"}},
            })),
        ),
        (
            "declared-a-list-with-the-words-of-a-program",
            ok(&json!({
                "channels": {"error": {"kind": "unreadable", "said": "fatal: not a git repository"}},
                "installations": none_of("installations"),
            })),
        ),
        (
            "declared-a-list-that-is-not-there",
            ok(&json!({"channels": none_of("channels")})),
        ),
        (
            "declared-no-answer",
            Some(Said::code(1).stderr("it broke\n")),
        ),
        (
            "declared-a-timber-that-is-too-old",
            Some(Said::code(2).stderr("error: unexpected argument '--component' found\n")),
        ),
        ("declared-no-timber", None),
    ];
    for (name, said) in cases {
        let run = Scripted::default();
        if let Some(said) = said {
            let asked = [
                "status",
                "--json",
                "--component",
                "client",
                "--drive",
                "local",
            ];
            run.script("timber", &asked, said);
        }
        let timber = OnHost::at(None, Box::new(run));
        let given = timber.declared("local", &clone_of("acme/client"), "client");
        let answer = match places(given, "acme/client", "client") {
            Ok(spots) if spots.is_empty() => "no place".to_owned(),
            Ok(spots) => spots.iter().map(at).collect::<Vec<_>>().join("\n"),
            Err(why) => format!("refused: {why}"),
        };
        insta::assert_snapshot!(name, answer);
    }
}

/// A place that is found is taken, though another repository gave no answer.
#[test]
fn a_place_that_is_found_beside_a_silent_repository() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world.registers(&["acme/client", "acme/silent"]);
        let client = clone_of("acme/client");
        world
            .timber
            .declares(&client, declares(&[("client", "stable")], &[]));
        let target = r#"{ claim = "a-person-signs-in-with-a-code@1f0c", on = "client/stable" }"#;
        world.makes(&of_one(target)).await.unwrap();
        let args = world.last().await;
        let target = &args["changes"][0]["milestone"]["targets"][0];
        assert_eq!(target["repository"], "acme/client");
    });
}

/// A place that the file names whole is taken as it is written, and timber is
/// asked nothing.
#[test]
fn a_place_written_whole_asks_timber_nothing() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world.makes(TWO).await.unwrap();
        assert!(world.asked_timber_in().is_empty());
        let args = world.last().await;
        let target = &args["changes"][0]["milestone"]["targets"][0];
        assert_eq!(*target, on_stable(0xe1, SIGNS_IN));
    });
}

/// `me` is the member whose key signs, in the act and on the page.
#[test]
fn a_word_of_ones_own() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world.makes(&with_line("new", "")).await.unwrap();
        let args = world.last().await;
        assert_eq!(args["changes"][0]["milestone"]["targets"][0]["by"], ADA);
        let told = flat(&world.keys.told());
        assert!(told.contains("Ends by the word of mbr-ada."), "{told}");
    });
}

/// A file that does not read whole is refused before Boom, timber or a key is
/// asked anything, and an escape character is not repeated.
#[test]
fn a_file_that_does_not_read() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let typed = person();
        let refused = world.makes(&TWO.replacen("targets", "tragets", 1)).await;
        let words = refusal(&refused);
        for says in ["next.toml", "milestones", "tragets", "targets"] {
            assert!(words.contains(says), "{says}: {words}");
        }
        let steers = TWO.replacen("A person signs", r"A person \u001b[31msigns", 1);
        let words = refusal(&world.makes(&steers).await);
        assert!(words.contains("`says`"), "{words}");
        assert!(!words.contains('\u{1b}'), "{words}");
        let missing = world.kit.state().join("missing.toml");
        let key = Some(&*world.ada);
        let refused = make(&mut world.host, &typed, &missing, key).await;
        assert!(refusal(&refused).contains("missing.toml is not read"));
        assert!(world.run.calls().is_empty());
        assert!(world.asked_timber_in().is_empty());
        assert!(world.keys.asked().is_empty());
        world.is_untouched(&[]).await;
    });
}

/// The words of a command's arguments go through the checks of a file's text,
/// and a secret among them is refused by its field and not repeated.
#[test]
fn arguments_that_are_not_taken() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let typed = person();
        three(&world).await;
        let before = world.logged().await;
        let secret = support::with_a_secret();
        for (says, field) in [(&*secret, None), ("Twice  spaced", Some("`says`"))] {
            let described = Described {
                says: Some(says),
                ..Described::default()
            };
            let key = Some(&*world.ada);
            let refused = describe(&mut world.host, &typed, "a-first", described, key).await;
            support::repeats_no_secret(&format!("{refused:?}"));
            let refused = error(&refused);
            match field {
                Some(field) => assert!(refused["message"].as_str().unwrap().contains(field)),
                None => assert_eq!(refused["secret"]["field"], "/says"),
            }
        }
        world.is_untouched(&before).await;
    });
}

/// A name that the same file sets free is taken, and a reached milestone takes
/// another sentence.
#[test]
fn a_name_set_free_and_a_sentence_of_a_reached_milestone() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let typed = person();
        three(&world).await;
        world.reach_by_words(FIRST, 1).await;
        let freed =
            with_line("b-second", "") + "\n[[changes]]\nmilestone = \"b-second\"\ndrop = true\n";
        world.makes(&freed).await.unwrap();
        assert_eq!(world.order().await, ["a-first", "c-third", "b-second"]);

        let described = Described {
            says: Some("It is read"),
            ..Described::default()
        };
        let key = Some(&*world.ada);
        let changed = describe(&mut world.host, &typed, "a-first", described, key);
        changed.await.unwrap();
        let standing = world.standing().await;
        let held = standing.milestone(&id(FIRST)).unwrap();
        assert_eq!(
            (held.state, &*held.says),
            (MilestoneState::Reached, "It is read")
        );
    });
}

impl World<'_> {
    /// Ends the target `target` in words, the only one of the milestone `n`, and
    /// writes that the milestone was reached.
    async fn reach_by_words(&self, n: u8, target: u8) {
        let ended = json!({
            "milestone": id(n), "target": id(target),
            "milestones_hash": milestones_hash(&self.standing().await),
            "words": "", "signature": SIGNATURE, "at": AT,
        });
        support::write(&self.host, "v1.MilestoneTargetEnded", ended).await;
        self.reach(n).await;
    }
}

/// Keys whose holder takes their time: before the first signature another member
/// changes the milestones, or the holder ends the command.
struct Slow {
    keys: SoftKeys,
    meanwhile: RefCell<Option<(DriveStore, Vec<Value>)>>,
    ends: bool,
}

struct SlowSigner<'a>(Box<dyn Signer + 'a>, &'a Slow);

impl Keys for Slow {
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, SignError> {
        Ok(Box::new(SlowSigner(self.keys.signer(key)?, self)))
    }
}

impl Signer for SlowSigner<'_> {
    fn public_key(&self) -> &PublicKey {
        self.0.public_key()
    }

    fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
        if self.1.ends {
            return Err(SignError::NotSigned {
                program: "ssh-keygen".into(),
                why: "it was ended".to_owned(),
            });
        }
        if let Some((store, changes)) = self.1.meanwhile.take() {
            let other = std::thread::spawn(move || {
                let host = support::host_of(store, "");
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                runtime.block_on(changed_by_another(&host, &changes));
            });
            other.join().unwrap();
        }
        self.0.sign(namespace, act)
    }

    fn tell(&self, words: &str) {
        self.0.tell(words);
    }
}

/// Another member moves a milestone while the key waits: the store takes nothing
/// of the command, which says so.
#[test]
fn a_change_while_the_key_waits() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        three(&world).await;
        let moves = json!({"act": "move", "milestone": id(SECOND), "after": null});
        world.host.keys = Box::new(Slow {
            keys: world.keys.clone(),
            meanwhile: RefCell::new(Some((support::store(&kit), vec![moves]))),
            ends: false,
        });
        let refused = world.makes(TWO).await;
        assert_eq!(world.keys.signatures(), 1);
        let refused = error(&refused);
        assert_eq!(refused["rule"], "milestones-changed-since");
        assert_eq!(refused["next"], json!(["rollway milestones"]));
        let words = refused["message"].as_str().unwrap();
        assert!(words.contains("nothing of it is written"), "{words}");
        assert_eq!(world.order().await, ["b-second", "a-first", "c-third"]);
        assert_eq!(world.logged().await.len(), 2);
    });
}

/// A member who ends the command while the key waits leaves the store as it was.
#[test]
fn a_command_that_ends_before_the_touch() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world.host.keys = Box::new(Slow {
            keys: world.keys.clone(),
            meanwhile: RefCell::new(None),
            ends: true,
        });
        world.makes(TWO).await.unwrap_err();
        assert!(!world.keys.told().is_empty());
        assert!(world.logged().await.is_empty());
    });
}

/// Each part of the command in an agent's session is refused before it reads its
/// file or asks a key, with the command for a person to run.
#[test]
fn an_agents_session_signs_nothing() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        // A store that is read would refuse for this, since none opens here.
        std::fs::write(kit.data().join("stores"), "").unwrap();
        let session = Session::of(None, None, Some("/places/one".to_owned()));
        let arguments = ["milestone", "make", "next.toml"].map(str::to_owned);
        let typed = Typed::of(session, arguments.into_iter());
        let missing = Path::new("next.toml");
        let key = Some(&*world.ada);
        let host = &mut world.host;
        let refused = [
            make(host, &typed, missing, key).await,
            describe(host, &typed, "a-first", Described::default(), key).await,
            move_to(host, &typed, "a-first", Place::First, key).await,
            drop_one(host, &typed, "a-first", key).await,
            end(host, &typed, "a-first", None, None, key).await,
        ];
        for refused in &refused {
            let refused = error(refused);
            let words = refused["message"].as_str().unwrap();
            assert!(
                words.starts_with("A person changes the milestones"),
                "{words}"
            );
            assert!(
                words.ends_with("run: rollway milestone make next.toml"),
                "{words}"
            );
            assert_eq!(refused["next"], json!([]));
        }
        assert!(world.keys.asked().is_empty());
        let secret = Typed {
            command: format!(
                "rollway milestone describe a --says '{}'",
                support::with_a_secret()
            ),
            ..typed
        };
        let refused = drop_one(&mut world.host, &secret, "a", key).await;
        support::repeats_no_secret(&format!("{refused:?}"));
        assert_eq!(world.keys.told(), "");
    });
}

/// The six acts of a made-up list of changes, each with the milestone that it
/// picks, its texts and where the milestone stands.
type Picked = (u8, prop::sample::Index, [String; 4], bool);

fn picked() -> impl Strategy<Value = Picked> {
    let name = "[a-z]{1,9}(-[a-z0-9]{1,9}){0,5}";
    let words = "[A-Za-z0-9',.:é]{1,20}( [A-Za-z0-9',.:é]{1,20}){0,12}";
    let texts = [name, words, name, words]
        .map(|form| proptest::string::string_regex(form).expect("a form of text"));
    (0..6u8, any::<prop::sample::Index>(), texts, any::<bool>())
}

/// The changes that `picked` make, each of a milestone that stands then, from one
/// milestone, `FIRST`, whose one target is `1`.
fn made_up(picked: &[Picked]) -> Vec<Value> {
    // Each milestone with the ids of its targets.
    let mut held: Vec<(String, Vec<String>)> = vec![(id(FIRST), vec![id(1)])];
    let mut changes = Vec::new();
    for (number, (act, at, [name, says, place, words], is_first)) in (1u32..).zip(picked) {
        let target = format!("e{number:031x}");
        let asks = match (act % 2, is_first) {
            (0, _) => json!({"type": "words", "id": target, "words": words, "by": place}),
            (_, true) => json!({
                "type": "channel", "id": target, "claim": format!("{name}@0a1b2c3d4e5f"),
                "repository": format!("acme/{place}"), "component": place, "channel": name,
            }),
            (_, false) => json!({
                "type": "installation", "id": target, "claim": format!("{place}@0a1b2c3d4e5f"),
                "repository": format!("{name}/api"), "component": name, "installation": place,
            }),
        };
        let other = at.get(&held).0.clone();
        let after = (!is_first).then_some(&other);
        if *act == 0 || held.len() == 1 {
            let made = format!("d{number:031x}");
            let milestone =
                json!({"milestone": made, "name": name, "says": says, "targets": [asks]});
            changes.push(json!({"act": "make", "milestone": milestone, "after": after}));
            held.push((made, vec![target]));
            continue;
        }
        let at = at.index(held.len());
        let milestone = held[at].0.clone();
        changes.push(match act {
            1 => json!({"act": "describe", "milestone": milestone, "name": name, "says": says}),
            2 => match held[at].1.pop() {
                Some(target) => {
                    json!({"act": "remove-target", "milestone": milestone, "target": target})
                }
                None => continue,
            },
            3 => {
                let before = &held[(at + 1) % held.len()].0;
                json!({"act": "move", "milestone": milestone, "after": before})
            }
            4 => {
                held.remove(at);
                json!({"act": "drop", "milestone": milestone})
            }
            _ => {
                held[at].1.push(target);
                json!({"act": "add-target", "milestone": milestone, "target": asks})
            }
        });
    }
    changes
}

/// Each text of `value`, a part of the signed changes, but the ids of milestones
/// and of targets and the tags of an act and a target.
fn texts(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| texts(item, into)),
        Value::Object(members) => {
            for (key, member) in members {
                let is_left_out = ["id", "act", "type", "milestone", "target", "after"];
                match member {
                    Value::String(_) if is_left_out.contains(&key.as_str()) => {}
                    Value::String(text) => into.push(text.clone()),
                    member => texts(member, into),
                }
            }
        }
        _ => {}
    }
}

fn by_ada() -> told::By {
    told::By {
        member: ADA.to_owned(),
        key: "SHA256:3q2+7w".to_owned(),
    }
}

/// The standing whose milestones are `held`, each its number, its name and its
/// targets.
fn standing_of(held: &[(u8, &str, Vec<Value>)]) -> Standing {
    let milestones = held.iter().map(|(n, name, targets)| {
        json!({
            "milestone": id(*n), "name": name, "says": "It stands", "targets": targets,
            "state": "open",
        })
    });
    let milestones = milestones.map(|held| serde_json::from_value(held).unwrap());
    Standing {
        milestones: milestones.collect(),
        ..Standing::default()
    }
}

proptest! {
    /// Each text that the key signs stands to the letter in what its holder was
    /// told, whatever changes are put before it, and so does who signs.
    #[test]
    fn what_is_signed_was_shown(picked in prop::collection::vec(picked(), 1..12)) {
        let first = standing_of(&[(FIRST, "stands", vec![in_words(1, "It is kept", ADA)])]);
        let signed = json!(made_up(&picked));
        let changes: Vec<MilestoneChange> = serde_json::from_value(signed.clone()).unwrap();
        let page = told::changes(&first, &changes, &by_ada());
        let shown = flat(&page.render(&Look::plain(80)));
        let mut wanted = Vec::new();
        texts(&signed, &mut wanted);
        for text in wanted {
            prop_assert!(shown.contains(&text), "{text:?} is not in {shown}");
        }
        prop_assert!(shown.contains("mbr-ada signs this with the key SHA256:3q2+7w."));
    }
}

/// The page of a file that makes a milestone, moves one and drops one, as a
/// terminal of 80 columns shows it, with the line that asks for the touch.
#[test]
fn what_is_signed_as_a_page() {
    let word = || vec![in_words(1, "It is kept", ADA)];
    let first = standing_of(&[
        (FIRST, "titles-on-each-screen", word()),
        (SECOND, "codes-by-message", word()),
    ]);
    let targets = [
        on_stable(2, SIGNS_IN),
        json!({
            "type": "installation", "id": id(3), "claim": ONE_CODE, "repository": "acme/api",
            "component": "api", "installation": "production",
        }),
        in_words(4, "The sender's address is confirmed", ADA),
    ];
    let mut makes = made_as(THIRD, "sign-in-by-code", &targets, None);
    makes["milestone"]["says"] = json!("A person signs in with a code");
    let changes = json!([
        makes,
        {"act": "move", "milestone": id(SECOND), "after": id(THIRD)},
        {"act": "drop", "milestone": id(FIRST)},
    ]);
    let changes: Vec<MilestoneChange> = serde_json::from_value(changes).unwrap();
    let page = told::changes(&first, &changes, &by_ada());
    let touch = signing::asks_touch(&a_key().public_key());
    let look = Look::plain(80);
    let told: String = [page]
        .iter()
        .chain(&touch)
        .map(|page| page.render(&look))
        .collect();
    insta::assert_snapshot!("what-is-signed-plain-at-80", told);
}

/// The lines of the other changes: a name and a sentence, and a target added and
/// taken off, each under the name that the milestone has by then.
#[test]
fn what_is_signed_of_one_milestone() {
    let first = standing_of(&[(
        FIRST,
        "codes-by-message",
        vec![in_words(1, "It is kept", ADA)],
    )]);
    let changes = json!([
        {
            "act": "describe", "milestone": id(FIRST), "name": "codes-by-mail",
            "says": "A person gets the code by mail",
        },
        {"act": "remove-target", "milestone": id(FIRST), "target": id(1)},
        {"act": "add-target", "milestone": id(FIRST), "target": on_stable(2, SIGNS_IN)},
        {"act": "move", "milestone": id(FIRST), "after": null},
    ]);
    let changes: Vec<MilestoneChange> = serde_json::from_value(changes).unwrap();
    let page = told::changes(&first, &changes, &by_ada());
    let shown = flat(&support::plain(&[page]));
    for says in [
        "Names codes-by-message codes-by-mail from now on",
        "Says of codes-by-mail from now on A person gets the code by mail",
        "Takes off codes-by-mail It is kept Ends by the word of mbr-ada.",
        "Adds to codes-by-mail a-person-signs-in-with-a-code@1f0c2b3a4d5e Runs on the channel stable of client, in acme/client.",
        "Moves codes-by-mail to first in the order",
    ] {
        assert!(shown.contains(says), "{says}: {shown}");
    }
}

/// The page after the touch as a terminal of 80 columns shows it: the open
/// milestones in their order and then the reached one, each with how many targets
/// it has.
#[test]
fn after_it_the_milestones_as_they_stand() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        world
            .change(&[
                made_as(
                    FIRST,
                    "the-plan-is-kept",
                    &[in_words(1, "It is kept", ADA)],
                    None,
                ),
                made_as(
                    SECOND,
                    "codes-by-message",
                    &[on_stable(2, BY_MESSAGE)],
                    Some(FIRST),
                ),
            ])
            .await;
        world.reach_by_words(FIRST, 1).await;
        let file = r#"
[[milestones]]
name = "sign-in-by-code"
says = "A person signs in with a code"
first = true
targets = [
  { claim = "a-person-signs-in-with-a-code@1f0c", repository = "acme/client", component = "client", channel = "stable" },
  { claim = "the-api-gives-one-code-per-sign-in@77ab", repository = "acme/api", component = "api", installation = "production" },
  { words = "The sender's address is confirmed", by = "me" },
]
"#;
        let answer = world.makes(file).await.unwrap();
        let look = Look::plain(80);
        let pages = answer.pages.iter().map(|page| page.render(&look));
        insta::assert_snapshot!("after-it-plain-at-80", pages.collect::<String>());
    });
}

/// The JSON after a move: the event's arguments, the key and the milestones in
/// the order of the page.
#[test]
fn after_it_as_json() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let typed = person();
        three(&world).await;
        let key = Some(&*world.ada);
        let moved = move_to(&mut world.host, &typed, "c-third", Place::First, key);
        let answer = moved.await.unwrap();
        let first = answer.text();
        assert!(first.starts_with("Signed at 9:00 AM UTC."), "{first}");
        let mut written = world.last().await;
        let own = ["key", "milestones", "next"].map(|name| (name, answer.json[name].clone()));
        for (name, value) in &own {
            written[*name] = value.clone();
        }
        assert_eq!(answer.json, written);
        let listed = |n: u8, name: &str| json!({"milestone": id(n), "name": name, "state": "open", "targets": 1});
        let [(_, key), (_, milestones), (_, next)] = own;
        assert!(key.as_str().unwrap().starts_with("SHA256:"), "{key}");
        assert_eq!(
            milestones,
            json!([
                listed(THIRD, "c-third"),
                listed(FIRST, "a-first"),
                listed(SECOND, "b-second"),
            ])
        );
        assert_eq!(next, json!(["rollway milestones"]));
        assert_eq!(answer.json["changes"][0]["act"], "move");
    });
}

/// An act that waits to reach the cloud says so, and lists no milestone as if it
/// stood.
#[test]
fn after_it_an_act_waits_for_the_cloud() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let typed = person();
        let (store, cloud) = support::synced(&kit).await;
        world.host.store = store;
        let ada = PublicKey::clone(
            world
                .keys
                .signer(&Key::at(&world.ada))
                .unwrap()
                .public_key(),
        );
        support::by_ledger(&mut world.host, &[(ada, ADA)]);
        three(&world).await;
        let push_for = Duration::from_millis(200);
        world.host.store = world
            .host
            .store
            .clone()
            .waiting(Duration::from_secs(5), push_for);
        cloud.hold_pushes_of(TOKEN);
        let key = Some(&*world.ada);
        let moved = move_to(&mut world.host, &typed, "c-third", Place::First, key);
        let answer = moved.await.unwrap();
        let text = answer.text();
        let says = "The change of the milestones, of 9:00 AM UTC, waits to reach the cloud";
        assert!(text.contains(says), "{text}");
        for not in ["Signed", "Your milestones"] {
            assert!(!text.contains(not), "{text}");
        }
        assert_eq!(answer.json["waits_for_cloud"], true);
        assert_eq!(answer.json["milestones"], Value::Null);
        assert_eq!(answer.json["next"], json!(["rollway milestones"]));
        cloud.let_pushes_go(TOKEN);
    });
}

/// A milestone with two open targets in words, one that has ended and one of a
/// claim.
async fn with_words(world: &World<'_>) {
    let targets = [
        in_words(1, "The sender's address is confirmed", ADA),
        in_words(2, "The mail is read", ADA),
        in_words(3, "The plan is read", ADA),
        on_stable(4, SIGNS_IN),
    ];
    world
        .change(&[made_as(FIRST, "sign-in-by-code", &targets, None)])
        .await;
    let ended = json!({
        "milestone": id(FIRST), "target": id(3),
        "milestones_hash": milestones_hash(&world.standing().await),
        "words": "", "signature": SIGNATURE, "at": AT,
    });
    support::write(&world.host, "v1.MilestoneTargetEnded", ended).await;
}

/// The start of a sentence names the target, and the member reads the whole of
/// it, and what they add, before their key signs.
#[test]
fn end_by_the_start_of_the_sentence() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let typed = person();
        with_words(&world).await;
        let (words, says) = (Some("The sender"), Some("I sent one mail"));
        let key = Some(&*world.ada);
        let ends = end(&mut world.host, &typed, "sign-in-by-code", words, says, key);
        let answer = ends.await.unwrap();
        let told = flat(&world.keys.told());
        for says in [
            "This ends a target of sign-in-by-code, by the word of mbr-ada",
            "The sender's address is confirmed",
            "mbr-ada adds: I sent one mail",
            "mbr-ada signs this with the key SHA256:",
        ] {
            assert!(told.contains(says), "{says}: {told}");
        }
        let text = answer.text();
        let says = "Ended, signed at 9:00 AM UTC: The sender's address is confirmed";
        assert!(text.starts_with(says), "{text}");
        assert!(text.contains("sign-in-by-code 4 targets"), "{text}");
        let args = world.last().await;
        assert_eq!(args["words"], "I sent one mail");
        assert_eq!(args["target"], json!(id(1)));
        assert_eq!(args["milestone"], json!(id(FIRST)));
        assert_eq!(world.keys.signatures(), 1);
    });
}

/// With no words the one open target in words is meant, and nothing is added.
#[test]
fn end_with_no_words_where_one_is_open() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        three(&world).await;
        let ada = world.ada.clone();
        world.ends("b-second", &ada).await.unwrap();
        let told = flat(&world.keys.told());
        assert!(told.contains("It is second"), "{told}");
        assert!(!told.contains("adds"), "{told}");
        let args = world.last().await;
        assert_eq!(args["words"], "");
        assert_eq!(args["target"], json!(id(2)));
    });
}

/// What no word ends is refused before the touch: several that are meant, one
/// that has ended, a claim's target, which what runs meets, a sentence that no
/// target has, and a target of a reached milestone.
#[test]
fn end_of_a_target_that_is_refused() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let typed = person();
        with_words(&world).await;
        world
            .change(&[made_as(
                SECOND,
                "the-plan-is-kept",
                &[in_words(5, "It is kept", ADA)],
                Some(FIRST),
            )])
            .await;
        world.reach_by_words(SECOND, 5).await;
        let before = world.logged().await;
        let table: [(&str, Option<&str>, &[&str]); 5] = [
            (
                "sign-in-by-code",
                None,
                &["The sender's address is confirmed", "The mail is read"],
            ),
            ("sign-in-by-code", Some("The plan"), &["has ended"]),
            (
                "sign-in-by-code",
                Some("a-person-signs-in"),
                &["met by where its work runs"],
            ),
            ("sign-in-by-code", Some("Nobody said"), &["Nobody said"]),
            ("the-plan-is-kept", None, &["was reached"]),
        ];
        for (milestone, words, says) in table {
            let key = Some(&*world.ada);
            let ends = end(&mut world.host, &typed, milestone, words, None, key);
            let refused = refusal(&ends.await);
            for says in says {
                assert!(refused.contains(says), "{words:?}: {refused}");
            }
        }
        assert!(world.keys.asked().is_empty());
        world.is_untouched(&before).await;
    });
}

/// A secret in what the member adds is refused by its field and not repeated.
#[test]
fn end_with_a_secret() {
    kit::run(Setup::default(), |kit| async move {
        let mut world = World::new(&kit);
        let typed = person();
        three(&world).await;
        let before = world.logged().await;
        let secret = support::with_a_secret();
        let key = Some(&*world.ada);
        let ends = end(&mut world.host, &typed, "a-first", None, Some(&secret), key);
        let refused = ends.await;
        support::repeats_no_secret(&format!("{refused:?}"));
        assert_eq!(error(&refused)["secret"]["field"], "/says");
        world.is_untouched(&before).await;
    });
}
