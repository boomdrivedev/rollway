//! What each part of `rollway milestone` asks, signs and writes, on a store of
//! the kit, where a script stands for Boom, flume and timber, and keys made in
//! software sign for two members.

use std::path::PathBuf;

use rollway_rules::signed::milestones_hash;
use rollway_rules::{MilestoneState, Target};
use serde_json::{json, Value};
use weir_resident::kit::{self, Kit, Scripted, Setup};

use super::*;
use crate::commands::printed;
use crate::commands::support::{self, flat, id, AT, SIGNATURE};
use crate::sign::soft::{Made, SoftKeys};
use crate::timber::script::Script;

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
        changed(&self.host, changes).await;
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
async fn changed(host: &Host, changes: &[Value]) {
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
