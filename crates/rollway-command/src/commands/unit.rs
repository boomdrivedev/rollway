//! `rollway show <unit>`: one unit of the plan whole, for the agent that
//! builds it and for a person: where it stands, with what it waits for and since
//! when, or that this is not known
//! (each-wait-names-whom-or-what-it-waits-on), the question of its
//! agent or the merge queue's words and the command that answers them, or the
//! hold on it with its whole reason and nothing to answer; its
//! outcome, the intents that it serves with how to read each whole, its
//! claims, its bolt with the goal, the policy, the approval and the owner,
//! the units beside it with their state and what each started one waits for,
//! what merged before it and what waits for it, then the acts on it or on its bolt that the store passed
//! over
//! (each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
//! A person can name it by its title, as the plan does.

use rollway_rules::long_waits::WaitsOn;
use rollway_rules::{Bolt, BoltState, Plan, Standing, Unit, UnitState};
use serde_json::{json, Value};
use weir_terminal::{Heading, Item, Page, State, Weight, Words};

use super::amendments::{Known, WAITS_FOR_BOOM, WAITS_FOR_PLANNING};
use super::bolts::Stands;
use super::follow::{Change, What, SLOW_WORK};
use super::for_what::{by_name, for_what, waits_for};
use super::plan::glance::{title, NOT_KNOWN};
use super::plan::{
    approved, asks_and_hold, name_in, owner_words, policy_words, state_words, wait_json,
};
use super::record::Asks;
use super::standing_now::{of_work, Read, StandingNow};
use super::{names, Answer, Host, Now, Refused, PLAN};
use crate::boom;
use crate::flume;
use crate::intents::{Intents, Purpose, Served};
use crate::ledger::Told;
use crate::pages;
use crate::passed;
use crate::sheet;
use crate::store::drive_store::{MergedUnit, NotYet, Reading};
use crate::store::tables::{ApprovalColumns, PassedOver};

/// A unit that a word names, with what the store holds about it.
pub(super) struct Found {
    unit: String,
    read: Read,
    approvals: Vec<ApprovalColumns>,
    client: String,
    /// What an act on it or on its bolt that counts, and not for good yet,
    /// waits for.
    not_yet: Option<NotYet>,
}

/// The unit that `given` names, where `refused` says that it names no
/// proposal; else `refused`.
pub(super) fn or_unit(
    reading: &Reading<'_>,
    standing: &Standing,
    given: Option<&str>,
    refused: Refused,
) -> Result<Result<Found, Refused>, String> {
    let (Some(given), Refused::NotFound { next, .. }) = (given, &refused) else {
        return Ok(Err(refused));
    };
    Ok(match named(&standing.plan, given) {
        Ok(Some(unit)) => Ok(Found {
            not_yet: {
                let ids = [Some(&unit.id), unit.bolt.as_ref()];
                let is_of = |act: &Value| ids.iter().flatten().any(|id| names(act, id));
                reading.acts_not_yet(is_of)?
            },
            unit: unit.id.clone(),
            read: Read::of(reading)?,
            approvals: reading.approvals()?,
            client: reading.client().to_owned(),
        }),
        Ok(None) => Err(Refused::NotFound {
            words: format!("{given:?} names no proposal and no unit of the drive"),
            next: next.clone(),
        }),
        Err(several) => Err(several),
    })
}

/// The answer of `found`, a unit of the plan `known`, with the intents of its
/// claims as the host's `boom` gives them.
pub(super) fn shown(host: &Host, known: &Known, found: &Found) -> Answer {
    let standing = &known.standing;
    let plan = &standing.plan;
    let mut units = plan.units.iter();
    let unit = units.find(|unit| unit.id == found.unit);
    let unit = unit.expect("the store found it in this plan");
    let drive = host.store.drive();
    let mut intents = Intents::default();
    intents.ask(&*host.run, &unit.claims, drive.as_str());
    let purpose = intents.of_unit(standing, &unit.id, &unit.claims);
    let serves = Serves {
        purpose: &purpose,
        drive: drive.as_str(),
    };
    let bolt = unit.bolt.as_deref().and_then(|id| plan.bolt(id));
    let now = standing_now(host, standing, unit, &found.read);
    let clock = host.now();
    let told = Told {
        not_for_good: host.store.told_not_for_good(found.not_yet),
        ..Told::default()
    };
    let drawn = drawn(
        standing,
        unit,
        &serves,
        &On {
            stands: bolt
                .and_then(|bolt| now.stands.get(&bolt.bolt))
                .or_else(|| now.stands.get(&unit.id)),
            waits: waits(&now, unit, bolt, clock),
            not_known: bolt
                .and_then(|bolt| now.not_known(&bolt.bolt))
                .or_else(|| now.not_known(&unit.id)),
            now: Some((&now, clock)),
            is_slow: now.is_slow,
            approvals: &found.approvals,
            why_waits: known.why_waits(host, unit),
            is_for_planning: standing.waits_for_planning(unit),
            is_for_join: known.waits_for_join(unit),
            rules_unread: known.rules_unread(unit),
        },
        &found.read.landed,
        &found.read.over,
        &found.client,
    );
    sheet::with_ledger(drawn, &told)
}

/// How `unit` of `standing` stands, and then each other unit that its page names, with the
/// merge of its bolt once the bolt's units have ended, of which the store holds `read`.
fn standing_now(host: &Host, standing: &Standing, unit: &Unit, read: &Read) -> StandingNow {
    let plan = &standing.plan;
    let others = plan.units.iter().filter(|other| {
        let is_near = unit.beside(other) || unit.waits_for(&other.id) || other.waits_for(&unit.id);
        other.id != unit.id && is_near
    });
    let units: Vec<&Unit> = std::iter::once(unit).chain(others).collect();
    let bolt = unit.bolt.as_deref().and_then(|id| plan.bolt(id));
    of_work(host, standing, read, &units, bolt.as_slice())
}

/// Since when `unit` waits and for what, or its `bolt` once that one waits, or none where
/// neither does. A hold says both itself.
fn waits(now: &StandingNow, unit: &Unit, bolt: Option<&Bolt>, clock: Now) -> Option<String> {
    let of = |id: &str| {
        let wait = now.waits.get(id)?;
        let is_held = matches!(wait.on, WaitsOn::Hold { .. });
        (!is_held).then(|| waits_for(wait, clock))
    };
    let own = of(&unit.id).map(|words| format!("it waits {words}"));
    own.or_else(|| {
        let words = of(&bolt?.bolt)?;
        Some(format!("its bolt waits {words}"))
    })
}

/// What the store and flume hold on a unit and its bolt, beside the plan.
#[derive(Default)]
struct On<'a> {
    stands: Option<&'a Stands>,
    /// Since when it waits and for what, in words.
    waits: Option<String>,
    /// Why it is not known where it stands, in flume's words.
    not_known: Option<&'a str>,
    /// How it and the units that its page names stand, and the moment that the person reads.
    now: Option<(&'a StandingNow, Now)>,
    /// Whether flume was slow, so that `stands` can lack what it did not say.
    is_slow: bool,
    approvals: &'a [ApprovalColumns],
    /// Why it waits for planning, for Boom or for the drive's join to a cloud before it
    /// starts, and what lets it go on.
    why_waits: Option<String>,
    /// Whether it waits for planning.
    is_for_planning: bool,
    /// Whether it waits for the join alone.
    is_for_join: bool,
    /// Why Boom did not say which version of a rule of it is in force.
    rules_unread: Option<String>,
}

impl On<'_> {
    /// Adds to `page` what waits for the person: the question of the unit's
    /// agent or of a fix's, or the merge queue's words, each whole with the
    /// command that answers it; since when it waits and for what; and that flume is slow,
    /// or that nobody knows where the work stands.
    fn add(&self, page: &mut Page) {
        if self.is_slow {
            page.push(Words::new(Weight::Plain, SLOW_WORK));
        }
        if let Some(waits) = &self.waits {
            page.push(Words::new(Weight::Plain, waits));
        }
        if let Some(why) = self.not_known {
            page.blank();
            page.push(Item::new(State::Next, "It is not known where it stands").bold());
            if !self.is_slow {
                pages::add(page, Weight::Plain, 2, &flume::plainly(why));
            }
        }
        if let Some(why) = &self.why_waits {
            let says = if self.is_for_join {
                why
            } else if self.is_for_planning {
                WAITS_FOR_PLANNING
            } else {
                WAITS_FOR_BOOM
            };
            page.blank();
            page.push(Item::new(State::Next, says.replacen('w', "W", 1)).bold());
            // Of a join these words are the whole.
            if !self.is_for_join {
                pages::add(page, Weight::Plain, 2, why);
            }
        }
        if let Some(stands) = self.stands {
            add_hold(page, "It", stands.hold.as_ref());
            add_hold(page, "A fix of it", stands.fix_hold.as_ref());
        }
        let stands = self.stands.into_iter();
        for change in stands.flat_map(|stands| &stands.said) {
            let is_sent_back = self.stands.is_some_and(|stands| stands.is_sent_back);
            let is_of_a_fix = change.unit.starts_with("fix/");
            let asks = change.shown.asks.is_some();
            if let (What::Waits, Some(Asks::Role(role))) = (change.change, &change.shown.asks) {
                let who = if is_of_a_fix {
                    "The agent of a fix"
                } else {
                    "Its agent"
                };
                page.blank();
                let known = change.known().map(|known| format!(", {known}"));
                let says = format!("{who} asks {role}{}", known.unwrap_or_default());
                page.push(Item::new(State::Next, says).bold());
                add_words(page, change);
                continue;
            }
            let (state, says) = match change.change {
                What::SentBack => (State::Failed, "The merge queue sent it back"),
                What::Waits if is_sent_back && !is_of_a_fix => (State::Waits, "It waits for you"),
                What::Waits if is_of_a_fix && asks => (State::Waits, "The agent of a fix asks"),
                What::Waits if is_of_a_fix => (State::Waits, "The agent of a fix does not go on"),
                What::Waits if asks => (State::Waits, "Its agent asks"),
                What::Waits => (State::Waits, "Its agent does not go on"),
                What::UnderTest => (State::AtWork, "The merge queue tests it"),
                _ => continue,
            };
            page.blank();
            let known = change.known().map(|known| format!(", {known}"));
            let says = format!("{says}{}", known.unwrap_or_default());
            page.push(Item::new(state, says).bold());
            if change.change != What::UnderTest {
                add_words(page, change);
            }
        }
    }
}

/// Adds to `page` that `what` is held by the record `held`, with the whole
/// reason, what it waited for before, whose command is not given since nobody
/// is to answer it now, and the command that lets the hold go.
fn add_hold(page: &mut Page, what: &str, held: Option<&Change>) {
    let Some((held, hold)) = held.and_then(|held| Some((held, held.hold.as_ref()?))) else {
        return;
    };
    page.blank();
    let known = held.known().map(|known| format!(", {known}"));
    let says = format!("{what} is {}{}", hold.line(), known.unwrap_or_default());
    page.push(Item::new(State::Next, says).bold());
    pages::add(
        page,
        Weight::Plain,
        2,
        held.words.as_deref().unwrap_or_default(),
    );
    if let Some(before) = &hold.before {
        let before = format!("before the hold: {before}");
        pages::add(page, Weight::Plain, 2, &before);
    }
    if !hold.let_go.is_empty() {
        let label = "let it go, which starts the work: ";
        page.push(pages::command(label, &hold.let_go).inset(2));
    }
}

/// Adds to `page` the words of `change`, whole, with the command that answers
/// them.
fn add_words(page: &mut Page, change: &Change) {
    let words = change.words.as_deref().unwrap_or_default();
    pages::add(page, Weight::Plain, 2, words);
    if let Some(command) = &change.command {
        let does = if command.starts_with("flume status ") {
            "Read it: "
        } else {
            "Answer it: "
        };
        page.push(pages::command(does, command).inset(2));
    }
}

/// A word by which `rollway show` finds `unit` of `standing` and nothing else:
/// its name, else the shortest start of its id, of 4 digits or more. `over`
/// holds the acts passed over, whose proposals `rollway show` gives too.
pub(super) fn word_for(standing: &Standing, over: &[PassedOver], unit: &Unit) -> String {
    let is_its_own = |word: &str| {
        let made = standing.proposals.iter().map(|each| &each.proposal);
        let never = over.iter().filter_map(|act| act.proposal.as_ref());
        !made.chain(never).any(|id| id.starts_with(word))
            && matches!(named(&standing.plan, word), Ok(Some(found)) if found.id == unit.id)
    };
    if is_its_own(&unit.name) {
        return unit.name.clone();
    }
    let mut starts = (4..unit.id.len()).filter_map(|end| unit.id.get(..end));
    starts
        .find(|start| is_its_own(start))
        .unwrap_or(&unit.id)
        .to_owned()
}

impl On<'_> {
    /// `unit` on a line of its own, by its title with the mark of its state, and its name.
    /// A started one that waits says for what, and one not known says so, and neither has
    /// the mark of work.
    fn item(&self, unit: &Unit) -> Item {
        let note = unit.name.clone();
        let Some((now, clock)) = self.now.filter(|_| unit.state == UnitState::Started) else {
            return item(unit, note);
        };
        let (state, stands) = if let Some(wait) = now.waits.get(&unit.id) {
            let state = match wait.on {
                WaitsOn::Person { .. } => State::Waits,
                _ => State::Next,
            };
            let what = for_what(&wait.on, clock, &by_name);
            (state, format!("waits for {what}"))
        } else if now.not_known(&unit.id).is_some() {
            (State::Next, NOT_KNOWN.to_owned())
        } else {
            return item(unit, note);
        };
        let item = Item::new(state, title(unit));
        item.note(format!("{note}, {stands}")).inset(2)
    }

    /// Adds to `page` the section `heading` with an item for each of `units`, where there
    /// are any.
    fn section(&self, page: &mut Page, heading: &str, units: &[&Unit]) {
        if units.is_empty() {
            return;
        }
        page.blank();
        page.push(Heading::new(heading));
        for unit in units {
            page.push(self.item(unit));
        }
    }

    /// `unit` of `plan` as JSON, with neither its words nor its claims, and with its wait
    /// or why it is not known where it stands.
    fn short_json(&self, plan: &Plan, unit: &Unit) -> Value {
        let waits = unit.waits.iter();
        let waits = waits.map(|wait| wait_json(wait, &name_in(plan, wait.unit())));
        let mut json = json!({
            "id": unit.id,
            "name": unit.name,
            "kind": unit.kind,
            "points": unit.points,
            "state": unit.state,
            "waits": waits.collect::<Vec<_>>(),
        });
        if let Some((now, _)) = self.now {
            now.tell(&unit.id, &mut json);
        }
        json
    }
}

/// What a unit is for, and the drive on which its intents are read.
struct Serves<'a> {
    purpose: &'a Purpose,
    drive: &'a str,
}

impl Serves<'_> {
    /// Adds to `page` each intent by its words, its version, its state and
    /// the command that gives it whole.
    fn add(&self, page: &mut Page) {
        if self.purpose.intents.is_empty() {
            return;
        }
        page.blank();
        page.push(Heading::new(if self.purpose.of_its_part {
            "for, as its part of the plan names it"
        } else {
            "for"
        }));
        for intent in &self.purpose.intents {
            let words = intent.words.as_deref().unwrap_or_default();
            pages::add(page, Weight::Plain, 2, words.trim());
            pages::add(page, Weight::Plain, 2, &intent.cited());
            let whole = boom::intent_command(&intent.intent, self.drive);
            page.push(pages::command("read it whole: ", &whole).inset(2));
        }
    }
}

/// The unit of `plan` that `given` names: by its id; else by its name, a
/// unit in work before one that ended, since a name is a unit's own only
/// while it is in work
/// (an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository);
/// else by a prefix of its id; else by its title, and then by the start of
/// one, whatever the letters' case, a unit in work first there too. Refused
/// naming each where several are.
pub(super) fn named<'a>(plan: &'a Plan, given: &str) -> Result<Option<&'a Unit>, Refused> {
    if let Some(unit) = plan.unit(given) {
        return Ok(Some(unit));
    }
    let of = |is: &dyn Fn(&Unit) -> bool| plan.units.iter().filter(|unit| is(unit)).collect();
    let ways: [Vec<&Unit>; 3] = [
        of(&|unit| unit.in_work() && unit.name == given),
        of(&|unit| unit.name == given),
        of(&|unit| !given.is_empty() && unit.id.starts_with(given)),
    ];
    if let Some(units) = ways.into_iter().find(|units| !units.is_empty()) {
        return one_of(given, "names", &units, |unit| &unit.id, "id");
    }
    let words = given.trim().to_lowercase();
    if words.is_empty() {
        return Ok(None);
    }
    let is = |unit: &Unit| title(unit).to_lowercase() == words;
    let starts = |unit: &Unit| title(unit).to_lowercase().starts_with(&words);
    let ways: [Vec<&Unit>; 4] = [
        of(&|unit| unit.in_work() && is(unit)),
        of(&is),
        of(&|unit| unit.in_work() && starts(unit)),
        of(&starts),
    ];
    let found = ways.into_iter().find(|units| !units.is_empty());
    let units = found.unwrap_or_default();
    one_of(
        given,
        "is in the titles of",
        &units,
        |unit| &unit.name,
        "name",
    )
}

/// The one unit of `units`, which `given` `finds`, or none of none; refused
/// where they are several, naming each by its `key`, whose word is `word`.
fn one_of<'a>(
    given: &str,
    finds: &str,
    units: &[&'a Unit],
    key: impl Fn(&'a Unit) -> &'a String,
    word: &str,
) -> Result<Option<&'a Unit>, Refused> {
    match units {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        several => {
            let each: Vec<String> = several
                .iter()
                .map(|unit| format!("{} of {}", key(unit), unit.repository))
                .collect();
            Err(Refused::Ambiguous {
                words: format!(
                    "{given:?} {finds} {} units, {}: give the {word}",
                    several.len(),
                    each.join(", ")
                ),
                next: vec![PLAN.to_owned()],
            })
        }
    }
}

/// The units beside `unit`: each other one of its bolt, or for a unit with
/// no bolt, each other such unit of its repository in work.
fn beside<'a>(plan: &'a Plan, unit: &Unit) -> Vec<&'a Unit> {
    let units = plan.units.iter();
    units
        .filter(|other| other.id != unit.id && unit.beside(other))
        .filter(|other| unit.bolt.is_some() || other.in_work())
        .collect()
}

/// Each unit of `merges`, the plan's merges in their order, that `unit`
/// builds on: one of its bolt, or one that it waited for, that merged before
/// `unit` did.
fn merged_before<'a>(
    plan: &'a Plan,
    unit: &Unit,
    merges: &'a [MergedUnit],
) -> Vec<(&'a Unit, &'a str)> {
    let earlier = merges.iter().take_while(|merge| merge.unit != unit.id);
    let named = earlier.filter_map(|merge| Some((plan.unit(&merge.unit)?, &*merge.revision)));
    named
        .filter(|(other, _)| {
            (unit.bolt.is_some() && unit.beside(other)) || unit.waits_for(&other.id)
        })
        .collect()
}

/// The kind of `unit` and its points, in words.
fn kind_words(unit: &Unit) -> String {
    match unit.points {
        1 => format!("{}, 1 point", unit.kind),
        points => format!("{}, {points} points", unit.kind),
    }
}

/// `unit` on a line of its own, by its title with the mark of its state, and
/// `note`.
fn item(unit: &Unit, note: String) -> Item {
    let state = match unit.state {
        UnitState::Queued => State::Next,
        UnitState::Started => State::AtWork,
        UnitState::CameBack => State::Failed,
        UnitState::Merged | UnitState::Dropped => State::Done,
    };
    Item::new(state, title(unit)).note(note).inset(2)
}

/// Adds to `page` the bolt `bolt` of `standing` whole: its goal, its name,
/// its policy, its newest approval of `approvals` with
/// each approver, and its owner.
fn add_bolt(page: &mut Page, standing: &Standing, bolt: &Bolt, approvals: &[ApprovalColumns]) {
    let state = match bolt.state {
        BoltState::Open => "open",
        BoltState::Closed => "closed",
        BoltState::Dropped => "dropped",
    };
    let approval = approved(approvals, &bolt.bolt).map(|(artifact, of)| {
        let approvers: Vec<&str> = of.iter().map(|each| each.approver.as_str()).collect();
        let short = artifact.get(..7).unwrap_or(&artifact).to_owned();
        format!("approved at {short} by {}", approvers.join(", "))
    });
    page.push(Heading::new("its bolt"));
    for line in [
        format!("goal: {}", bolt.goal),
        format!("name: {}, {state}", bolt.name),
        format!("policy: {}", policy_words(bolt)),
        approval.unwrap_or_else(|| "approved by nobody".to_owned()),
        owner_words(standing, &bolt.bolt, &bolt.repository),
    ] {
        pages::add(page, Weight::Plain, 2, &line);
    }
}

/// The answer of `unit` of `standing`, which `serves` its intents, with what
/// is held `on` it, where units merged as `merges`, the newest last, and with
/// the acts of `over` on the unit or on its bolt, as read by the copy whose
/// client id is `client`. Its page leaves out its id, which the JSON gives.
fn drawn(
    standing: &Standing,
    unit: &Unit,
    serves: &Serves<'_>,
    on: &On<'_>,
    merges: &[MergedUnit],
    over: &[PassedOver],
    client: &str,
) -> Answer {
    let plan = &standing.plan;
    let bolt = unit.bolt.as_deref().and_then(|id| plan.bolt(id));
    let beside = beside(plan, unit);
    let merged = merged_before(plan, unit, merges);
    let waiting: Vec<&Unit> = plan
        .units
        .iter()
        .filter(|other| other.waits_for(&unit.id))
        .collect();

    let mut page = Page::new();
    page.push(Heading::new(title(unit)).note(kind_words(unit)));
    let words = format!(
        "{}, {}, in {}",
        unit.name,
        state_words(unit.state),
        unit.repository
    );
    page.push(Words::new(Weight::Plain, words));
    on.add(&mut page);
    if !unit.words.trim().is_empty() {
        page.blank();
        page.push(Heading::new("outcome"));
        pages::add(&mut page, Weight::Plain, 2, unit.words.trim_end());
    }
    serves.add(&mut page);
    if !unit.claims.is_empty() {
        page.blank();
        page.push(Heading::new("claims"));
        pages::add(&mut page, Weight::Plain, 2, &unit.claims.join("\n"));
    }
    page.blank();
    match bolt {
        Some(bolt) => {
            add_bolt(&mut page, standing, bolt, on.approvals);
            on.section(&mut page, "beside it in the bolt", &beside);
        }
        None => {
            page.push(Heading::new("no bolt"));
            let words = "it lands on its own\nRollway records no owner of it";
            pages::add(&mut page, Weight::Plain, 2, words);
            on.section(&mut page, "beside it with no bolt", &beside);
        }
    }
    let waits: Vec<&Unit> = (unit.waits.iter())
        .filter_map(|wait| plan.unit(wait.unit()))
        .collect();
    on.section(&mut page, "it waits for", &waits);
    if !merged.is_empty() {
        page.blank();
        page.push(Heading::new("merged before it"));
        for (unit, revision) in &merged {
            let short = revision.get(..7).unwrap_or(revision);
            page.push(item(unit, format!("{}, {short}", unit.name)));
        }
    }
    on.section(&mut page, "waits for it", &waiting);
    let on_it = |act: &&PassedOver| {
        act.unit.as_deref() == Some(&unit.id)
            || (act.bolt.is_some() && act.bolt == unit.bolt && act.unit.is_none())
    };
    let passed = passed::section(over.iter().filter(on_it), Some(plan), client);

    let listed = |units: &[&Unit]| -> Vec<Value> {
        let each = units.iter();
        each.map(|unit| on.short_json(plan, unit)).collect()
    };
    let mut shown = on.short_json(plan, unit);
    shown["repository"] = json!(unit.repository);
    shown["words"] = json!(unit.words);
    shown["claims"] = json!(unit.claims);
    shown["waits_for_planning"] = json!(on.is_for_planning);
    shown["waits_for_join"] = json!(on.is_for_join);
    shown["rules_unread"] = json!(on.rules_unread);
    // What is said of the merge of its bolt is none of the unit's own.
    let own = on.stands.filter(|_| unit.state == UnitState::Started);
    let said = own.into_iter().flat_map(|stands| &stands.said);
    (shown["asks"], shown["hold"]) = asks_and_hold(said);
    let intents = serves.purpose.intents.iter();
    shown["intents"] = intents.map(Served::json).collect();
    let mut answer = Answer::new(
        page,
        json!({
            "unit": shown,
            "bolt": bolt.map(|bolt| json!({
                "bolt": bolt.bolt,
                "name": bolt.name,
                "goal": bolt.goal,
                "state": bolt.state,
            })),
            "beside": listed(&beside),
            "merged_before": merged
                .iter()
                .map(|(unit, revision)| json!({
                    "id": unit.id,
                    "name": unit.name,
                    "commit": revision,
                }))
                .collect::<Vec<_>>(),
            "waits_for_it": listed(&waiting),
            "passed_over": passed.json,
        }),
    );
    answer.then(passed.page);
    answer
}

#[cfg(test)]
mod tests {
    use weir_resident::kit::{self, Setup};

    use super::super::follow::world::{in_line, Step, World, FIX};
    use super::super::follow::Change;
    use super::super::run::tests::{bolt, plan, unit};
    use super::super::standing_now::tests::started;
    use super::*;
    use crate::commands::show::show;
    use crate::commands::support::{
        self, approved, id, made_bolt, no_bolt, write, AT, CLAIM, PLACE, ROLLWAY,
    };

    /// The bolt `the-bolt` of `first`, merged, `second`, started, which
    /// waited for it, and `third`, which waits for `second`; the bolt
    /// `other`; and the units `tidy`, queued, and `swept`, merged.
    fn a_plan() -> Standing {
        let mut units = vec![
            unit(1, Some(1), "first", &[]),
            unit(2, Some(1), "second", &[1]),
            unit(3, Some(1), "third", &[2]),
            unit(4, Some(2), "elsewhere", &[]),
            unit(5, None, "tidy", &[]),
            unit(6, None, "swept", &[]),
        ];
        units[0].state = UnitState::Merged;
        units[1].state = UnitState::Started;
        units[5].state = UnitState::Merged;
        let bolts = vec![bolt(1, "the-bolt"), bolt(2, "other")];
        plan(bolts, units).standing
    }

    /// What a unit of no intent is for.
    fn nothing() -> Serves<'static> {
        static NOTHING: Purpose = Purpose {
            intents: Vec::new(),
            of_its_part: false,
        };
        Serves {
            purpose: &NOTHING,
            drive: "local",
        }
    }

    fn merges(units: &[u8]) -> Vec<MergedUnit> {
        let merge = |n: &u8| MergedUnit {
            unit: id(0xc0 + n),
            revision: "a".repeat(40),
        };
        units.iter().map(merge).collect()
    }

    /// A started unit: its words, claims, bolt and goal, both units beside
    /// it, the one that merged and the one that waits, and nothing of
    /// another bolt.
    #[test]
    fn a_unit_of_a_bolt() {
        let standing = a_plan();
        let plan = &standing.plan;
        let answer = drawn(
            &standing,
            &plan.units[1],
            &nothing(),
            &On::default(),
            &merges(&[6, 1]),
            &[],
            "",
        );
        assert_eq!(
            answer.text(),
            format!(
                "second change, 3 points second, started, in {ROLLWAY} \
                 outcome The words of second. claims {CLAIM} \
                 its bolt goal: The goal of the-bolt. name: the-bolt, open \
                 policy: the branch's policy approved by nobody owner: Rollway recorded none \
                 beside it in the bolt done first first next third third \
                 it waits for done first first merged before it done first first, aaaaaaa \
                 waits for it next third third"
            )
        );
        let json = answer.json;
        assert_eq!(json["unit"]["words"], "The words of second.");
        assert_eq!(json["unit"]["claims"], json!([CLAIM]));
        assert_eq!(json["bolt"]["goal"], "The goal of the-bolt.");
        assert_eq!(json["beside"][0]["state"], "merged");
        assert_eq!(json["beside"][1]["name"], "third");
        assert_eq!(json["merged_before"][0]["commit"], "a".repeat(40));
        assert_eq!(json["waits_for_it"][0]["id"], json!(id(0xc3)));
    }

    /// A queued unit that would have its turn says what it waits for, and one that waits
    /// for another unit says nothing of the join.
    #[test]
    fn a_unit_that_waits_for_a_join() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let units = [
                no_bolt(&id(0xc1), "tidy"),
                support::unit(&id(0xc2), None, "next", &[&id(0xc1)]),
            ];
            approved(&host, id(0xa1), &[], &units).await;
            for (new_work, says) in [
                (support::joining(), "Waits for this drive to join a cloud"),
                (
                    support::not_known(),
                    "Waits until it is known whether this drive is joining a cloud: \
                     host.toml does not read",
                ),
            ] {
                support::new_work(&mut host, new_work);
                let shown = show(&mut host, Some("tidy"), false).await.unwrap();
                assert_eq!(shown.text().matches(says).count(), 1, "{}", shown.text());
                assert_eq!(shown.json["unit"]["waits_for_join"], true);
                let shown = show(&mut host, Some("next"), false).await.unwrap();
                assert!(!shown.text().contains("a cloud"), "{}", shown.text());
                assert_eq!(shown.json["unit"]["waits_for_join"], false);
            }
        });
    }

    /// A unit that merged names none that merged after it, and a unit with
    /// no bolt names no unit that ended.
    #[test]
    fn a_merged_unit_and_a_unit_with_no_bolt() {
        let mut standing = a_plan();
        standing.plan.units[1].state = UnitState::Merged;
        let plan = &standing.plan;
        let answer = drawn(
            &standing,
            &plan.units[0],
            &nothing(),
            &On::default(),
            &merges(&[1, 2]),
            &[],
            "",
        );
        assert_eq!(answer.json["merged_before"], json!([]));
        assert!(
            !answer.text().contains("merged before it"),
            "{}",
            answer.text()
        );

        let answer = drawn(
            &standing,
            &plan.units[4],
            &nothing(),
            &On::default(),
            &merges(&[6, 1]),
            &[],
            "",
        );
        let words = "no bolt it lands on its own Rollway records no owner of it";
        assert!(answer.text().contains(words), "{}", answer.text());
        assert_eq!(answer.json["bolt"], Value::Null);
        assert_eq!(answer.json["beside"], json!([]));
        assert_eq!(answer.json["merged_before"], json!([]));
    }

    /// The acts passed over on the unit, and on its bolt alone, and on no
    /// other unit of the bolt.
    #[test]
    fn the_acts_passed_over_on_the_unit_and_its_bolt() {
        let standing = a_plan();
        let plan = &standing.plan;
        let act = |number, bolt: Option<u8>, unit: Option<u8>| PassedOver {
            number,
            bolt: bolt.map(|n| id(0xb0 + n)),
            unit: unit.map(|n| id(0xc0 + n)),
            ..PassedOver::default()
        };
        let over = [
            act(1, None, Some(2)),
            act(2, Some(1), None),
            act(3, Some(1), Some(3)),
            act(4, Some(2), None),
            act(5, None, None),
        ];
        let numbers = |unit: &Unit| -> Vec<i64> {
            let json = drawn(&standing, unit, &nothing(), &On::default(), &[], &over, "").json;
            let acts = json["passed_over"].as_array().unwrap().iter();
            acts.map(|act| act["number"].as_i64().unwrap()).collect()
        };
        assert_eq!(numbers(&plan.units[1]), [1, 2]);
        assert_eq!(numbers(&plan.units[4]), [0i64; 0]);
    }

    /// A unit by its id, by its name, the one in work first, and by a prefix
    /// of its id; none; and a name or a prefix that several share.
    #[test]
    fn the_unit_that_a_word_names() {
        let mut plan = a_plan().plan;
        plan.units[0].name = "tidy".into();
        let given = |word: &str| named(&plan, word).map(|unit| unit.map(|unit| unit.id.clone()));
        assert_eq!(given(&id(0xc3)), Ok(Some(id(0xc3))));
        assert_eq!(given("tidy"), Ok(Some(id(0xc5))));
        assert_eq!(given("swept"), Ok(Some(id(0xc6))));
        assert_eq!(given("nothing"), Ok(None));
        assert_eq!(given(""), Ok(None));
        let shared = given(&id(0xc1)[..31]).unwrap_err();
        assert!(
            matches!(&shared, Refused::Ambiguous { words, .. } if words.contains(&id(0xc2))),
            "{shared:?}"
        );
    }

    /// `rollway show` over the store: a unit's name gives the unit, with the
    /// commit of the one that merged before it; the proposal's id still gives
    /// its sheet; and a word that names neither is refused saying so.
    #[test]
    fn show_gives_a_unit_or_a_proposal() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
            let units = [
                support::unit(&first, Some(&bolt), "first", &[]),
                support::unit(&second, Some(&bolt), "second", &[&first]),
                no_bolt(&id(0xc3), "tidy"),
            ];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let start = json!({
                "unit": first, "place": PLACE, "branch": "bolt/the-bolt", "at": AT, "seq": 20,
            });
            write(&host, "v1.UnitStarted", start).await;
            let merge = json!({
                "unit": first, "revision": "b".repeat(40), "branch": "bolt/the-bolt",
                "at": AT, "seq": 21,
            });
            write(&host, "v1.UnitMerged", merge).await;

            let unit = show(&mut host, Some("second"), false).await.unwrap();
            assert_eq!(unit.json["unit"]["id"], json!(second));
            assert_eq!(unit.json["merged_before"][0]["commit"], "b".repeat(40));
            let sheet = show(&mut host, Some(&id(0xa1)), false).await.unwrap();
            assert_eq!(sheet.json["proposal"], json!(id(0xa1)));
            let none = show(&mut host, Some("ffff"), false).await.unwrap_err();
            assert!(
                matches!(&none, Refused::NotFound { words, .. }
                    if words.contains("no proposal and no unit")),
                "{none:?}"
            );
        });
    }

    /// A unit by its whole title in small letters and by its first two words;
    /// the one in work before one that ended; and a name before a title.
    #[test]
    fn a_unit_by_its_title() {
        let mut plan = a_plan().plan;
        plan.units[2].words = "A greeting says your name\n\nIt reads it.".into();
        plan.units[0].words = "The lamp is lit\n\nAt dusk.".into();
        plan.units[4].words = "The lamp is lit\n\nAgain.".into();
        plan.units[3].words = "tidy\n\nA title that is a name.".into();
        let given = |word: &str| named(&plan, word).map(|unit| unit.map(|unit| unit.id.clone()));
        for word in [
            "a greeting says your name",
            " A GREETING says",
            "a greeting",
        ] {
            assert_eq!(given(word), Ok(Some(id(0xc3))), "{word}");
        }
        assert_eq!(given("the lamp is lit"), Ok(Some(id(0xc5))));
        assert_eq!(given("tidy"), Ok(Some(id(0xc5))));
        assert_eq!(given("greeting says"), Ok(None));
        assert_eq!(given("  "), Ok(None));
    }

    /// The start of the titles of two units in work: refused, with each by its
    /// name and its repository.
    #[test]
    fn a_start_of_two_titles() {
        let mut plan = a_plan().plan;
        plan.units[1].words = "A greeting says your name\n\nOne.".into();
        plan.units[4].words = "A greeting is short\n\nTwo.".into();
        plan.units[4].repository = "example/anchor".into();
        let refused = named(&plan, "a greeting").unwrap_err();
        let Refused::Ambiguous { words, next } = refused else {
            panic!("{refused:?}");
        };
        assert_eq!(
            words,
            format!(
                "\"a greeting\" is in the titles of 2 units, second of {ROLLWAY}, \
                 tidy of example/anchor: give the name"
            )
        );
        assert_eq!(next, [PLAN]);
        let one = named(&plan, "a greeting is").unwrap().unwrap();
        assert_eq!(one.id, id(0xc5));
    }

    /// A unit of a manual bolt that two members approved at one head and that a member owns by an intent: its text gives all of it, and its
    /// title in place of its id.
    #[test]
    fn a_unit_gives_its_bolt_whole() {
        const ADA: &str = "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40";
        const INTENT: &str = "rollways-work-has-one-owner@3c1d9e0a7b52";
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let bolt = id(0xb1);
            let units = [support::unit(&id(0xc1), Some(&bolt), "first", &[])];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let by = "member-7f3a";
            let policy = json!({"bolt": bolt, "policy": "manual", "by": by, "at": AT});
            write(&host, "v1.BoltPolicySet", policy).await;
            for approver in [by, "member-91c2"] {
                let yes = json!({
                    "bolt": bolt, "artifact": "4e1f0a29c0".repeat(4), "approver": approver,
                    "at": AT, "signature": support::SIGNATURE,
                });
                write(&host, "v1.BoltApproved", yes).await;
            }
            let owned = json!({
                "bolt": bolt, "repository": ROLLWAY, "branch": "bolt/the-bolt",
                "owner": ADA, "from": "intent", "intent": INTENT, "at": AT,
            });
            write(&host, "v1.BoltOwnerSet", owned).await;
            let answer = show(&mut host, Some("first"), false).await.unwrap();
            let whole = format!(
                "its bolt goal: The goal of the-bolt. name: the-bolt, open \
                 policy: manual approved at 4e1f0a2 by member-7f3a, member-91c2 \
                 owner: {ADA}, the owner of {INTENT}"
            );
            assert!(answer.text().contains(&whole), "{}", answer.text());
            assert!(!answer.text().contains(&id(0xc1)), "{}", answer.text());
            assert_eq!(answer.json["unit"]["id"], json!(id(0xc1)));
        });
    }

    /// The unit `first` of the bolt `the-bolt`, started, and merged where
    /// `is_merged`, on a host whose flume is a [`World`].
    async fn begun(kit: &kit::Kit, is_merged: bool) -> (crate::commands::Host, World) {
        let mut host = support::host(kit, "");
        let world = World::default();
        host.run = Box::new(world.clone());
        let (bolt, first) = (id(0xb1), id(0xc1));
        let units = [support::unit(&first, Some(&bolt), "first", &[])];
        approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
        let start = json!({
            "unit": first, "place": PLACE, "branch": "bolt/the-bolt", "at": AT, "seq": 20,
        });
        write(&host, "v1.UnitStarted", start).await;
        if is_merged {
            let merge = json!({
                "unit": first, "branch": "bolt/the-bolt", "revision": "b".repeat(40), "at": AT, "seq": 21,
            });
            write(&host, "v1.UnitMerged", merge).await;
        }
        (host, world)
    }

    /// The question of a started unit's agent, whole with the command that
    /// answers it; and once that flume is slow, where it is, with nothing said
    /// as lost.
    #[test]
    fn a_unit_gives_the_question_and_its_answer() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = begun(&kit, false).await;
            let question = "Which color does the greeting take? Blue is calm, and red is loud. \
                            The page holds both today.";
            let asks = json!({"waiting_on": {
                "act": "retry", "stage": "code", "why": "answer", "words": question,
            }});
            world.goes("change--first", &[Step::Is(asks)]);
            let answer = show(&mut host, Some("first"), false).await.unwrap();
            let whole = format!(
                "waits for you Its agent asks {question} Answer it: flume retry change--first \
                 --stage code --words \"<your answer>\" --repository /clones/rollway outcome"
            );
            assert!(answer.text().contains(&whole), "{}", answer.text());

            world.goes("change--first", &[Step::Slow]);
            let answer = show(&mut host, Some("first"), false).await.unwrap();
            let text = answer.text();
            assert_eq!(text.matches(SLOW_WORK).count(), 1, "{text}");
            assert!(!text.contains("does not say"), "{text}");
        });
    }

    /// A unit at work beside one that waits for a seat for two minutes: shown, the first
    /// says what the second waits for, and the second since when too.
    #[test]
    fn a_unit_beside_one_that_waits_for_a_seat() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = started(&kit, &["lens", "bell"]).await;
            let since = host.now().at.unix_timestamp() - 120;
            {
                let mut state = world.0.lock().unwrap();
                state.for_room = vec!["chore--bell"];
                state.line = vec![in_line("chore--bell", since, "host")];
            }
            let seat = "a free seat, 1 of 1 in line";
            let lens = show(&mut host, Some("lens"), false).await.unwrap();
            let text = lens.text();
            let beside = format!("beside it with no bolt next bell bell, waits for {seat}");
            assert!(text.contains(&beside), "{text}");
            assert!(!text.contains("it waits"), "{text}");
            assert_eq!(lens.json["unit"]["wait"], Value::Null);
            assert_eq!(lens.json["unit"]["not_known"], Value::Null);
            let wait = &lens.json["beside"][0]["wait"];
            assert_eq!(wait["waits_on"]["kind"], "room");

            let bell = show(&mut host, Some("bell"), false).await.unwrap();
            let text = bell.text();
            let own = format!("it waits since 8:58 AM UTC, for {seat}");
            assert!(text.contains(&own), "{text}");
            assert!(text.contains("at work lens lens"), "{text}");
            assert_eq!(&bell.json["unit"]["wait"], wait);
            assert_eq!(bell.json["beside"][0]["wait"], Value::Null);
        });
    }

    /// Of three started units flume gives no answer in time for the line of the one shown:
    /// none of them reads as at work, and flume is asked for no other.
    #[test]
    fn a_slow_flume_is_asked_for_one_unit() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = started(&kit, &["lens", "bell", "oil"]).await;
            world.goes("chore--lens", &[Step::Slow]);
            let before = world.calls("status").len();
            let answer = show(&mut host, Some("lens"), false).await.unwrap();
            assert_eq!(world.calls("status").len(), before + 1);
            let text = answer.text();
            assert_eq!(text.matches(SLOW_WORK).count(), 1, "{text}");
            for part in [
                "next It is not known where it stands",
                "next bell bell, not known next oil oil, not known",
            ] {
                assert!(text.contains(part), "{part}: {text}");
            }
            assert!(!text.contains("at work"), "{text}");
            let beside = answer.json["beside"].as_array().unwrap();
            for unit in beside.iter().chain([&answer.json["unit"]]) {
                assert!(unit["not_known"].is_string(), "{unit}");
                assert_eq!(unit["wait"], Value::Null);
            }
        });
    }

    /// A unit that a role holds back: who put it and until when, its whole
    /// reason, the question that it keeps back with no command that answers it,
    /// the command that lets the hold go, and nothing that waits for the
    /// person.
    #[test]
    fn a_unit_on_hold_gives_its_reason_whole() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = begun(&kit, false).await;
            let reason = "One.\nTwo.\nThree.\nFour.\nFive.";
            let held = json!({
                "current": "code",
                "stages": [{"name": "code", "state": "stopped", "starts": 1}],
                "holds": [{
                    "on": "waiting", "by": "example/planner", "words": reason,
                }],
                "waiting_on": {
                    "act": "retry", "stage": "code", "why": "answer", "words": "Which color?",
                },
            });
            world.goes("change--first", &[Step::Is(held)]);
            let text = show(&mut host, Some("first"), false).await.unwrap().text();
            let whole = "next It is held, by example/planner, until its question is answered \
                         One. Two. Three. Four. Five. before the hold: Which color? let it go, which starts the work: \
                         flume retry change--first --stage code";
            assert!(text.contains(whole), "{text}");
            for no in ["waits for you", "Answer it"] {
                assert!(!text.contains(no), "{no}: {text}");
            }
        });
    }

    /// The question that a unit's agent asks a role: whom it asks, its words
    /// and the command, and nothing that waits for the person.
    #[test]
    fn a_unit_that_asks_a_role() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = begun(&kit, false).await;
            let asks = json!({
                "current": "code",
                "stages": [{
                    "name": "code", "state": "stopped", "starts": 1,
                    "end": {"addressee": "example/design"},
                }],
                "waiting_on": {
                    "act": "retry", "stage": "code", "why": "answer", "words": "Which color?",
                },
            });
            world.goes("change--first", &[Step::Is(asks)]);
            let text = show(&mut host, Some("first"), false).await.unwrap().text();
            let whole = "next Its agent asks design Which color? Answer it: flume retry";
            assert!(text.contains(whole), "{text}");
            assert!(!text.contains("waits for you"), "{text}");
        });
    }

    /// The merge queue's words of a bolt whose merge it sent back, and the
    /// command that asks again; and a fix's agent that asks.
    #[test]
    fn a_unit_gives_a_merge_that_came_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = begun(&kit, true).await;
            crate::flume::submit(&world, "/clones/rollway".as_ref(), "bolt--the-bolt").unwrap();
            let words = "#3 failed on main: sh check.sh.";
            let failed = json!({"read": {"found": {"submission": {
                "id": "3", "state": {"failed": {"words": words}},
            }}}});
            let back = json!({
                "submission": failed,
                "waiting_on": {"act": "retry", "why": "refused", "words": "past its fixes"},
            });
            world.goes("bolt--the-bolt", &[Step::Is(back)]);
            let answer = show(&mut host, Some("first"), false).await.unwrap();
            for says in [
                &format!("failed The merge queue sent it back {words}"),
                "waits for you It waits for you past its fixes Answer it: \
                 flume retry bolt--the-bolt --submission --repository /clones/rollway",
            ] {
                assert!(answer.text().contains(says), "{says}: {}", answer.text());
            }

            let mended = json!({
                "submission": failed,
                "fixes": [{"name": "the-bolt-1", "place": FIX, "ended": "live"}],
            });
            world.goes("bolt--the-bolt", &[Step::Is(mended)]);
            let asks = json!({"waiting_on": {
                "act": "retry", "stage": "code", "why": "answer", "words": "Which color?",
            }});
            world.goes(FIX, &[Step::Is(asks)]);
            let answer = show(&mut host, Some("first"), false).await.unwrap();
            let asked = format!(
                "waits for you The agent of a fix asks Which color? Answer it: \
                 flume retry {FIX} --stage code"
            );
            assert!(answer.text().contains(&asked), "{}", answer.text());
        });
    }

    /// A command longer than a line breaks outside its quotes, each line but
    /// the last with a backslash, and its lines joined are the command.
    #[test]
    fn a_command_breaks_outside_its_quotes() {
        let command = "flume retry change--first --stage code --words \"<your answer>\" \
                       --repository '/clones/a long folder of this host/rollway'";
        let change = Change {
            command: Some(command.into()),
            ..Change::of(ROLLWAY, "first", What::Waits).with_words("Which color?")
        };
        let stands = Stands {
            said: vec![change],
            is_for_a_person: true,
            ..Stands::default()
        };
        let mut page = Page::new();
        let on = On {
            stands: Some(&stands),
            ..On::default()
        };
        on.add(&mut page);
        let text = page.render(&weir_terminal::Look::plain(60));
        let (_, shown) = text.split_once("Answer it: ").unwrap();
        let lines: Vec<&str> = shown.lines().map(str::trim).collect();
        assert!(lines.len() > 1, "{text}");
        let (last, broken) = lines.split_last().unwrap();
        assert!(broken.iter().all(|line| line.ends_with(" \\")), "{text}");
        assert!(!last.ends_with('\\'), "{text}");
        let joined: Vec<&str> = lines
            .iter()
            .map(|line| line.trim_end_matches(" \\"))
            .collect();
        assert_eq!(joined.join(" "), command);
    }
}
