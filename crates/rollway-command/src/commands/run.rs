//! `rollway run`: one pass over a drive with no cloud, where Rollway puts
//! the start of each bolt and of each unit whose turn has come into the plan,
//! asks flume for its launch, and writes the end of each launch
//! (rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci). On a drive
//! with the cloud the broker does both, so the pass is refused there
//! (each-drive-has-one-broker-that-hands-its-work-to-its-machines).
//!
//! A pass reads the launches and ends of flume's store past Rollway's
//! position and writes the ends of the plan's units, in one commit for each
//! read (a-reader-keeps-its-own-position). It then asks flume again for each
//! launch that the plan names and flume does not hold. Last it writes the
//! start of each unit that is due, with the id of its launch, and only then
//! asks flume for that launch
//! (a-unit-starts-in-the-plan-before-its-launch-is-asked-for). A launch is a
//! unit's by that id alone
//! (a-launch-belongs-to-the-unit-whose-start-names-its-id), and flume makes
//! one place of it however often it is asked. So a pass that stops at any
//! point loses nothing and starts no unit twice. The store is shut while
//! flume works (a-rollway-command-opens-its-store-only-to-read-or-write-it).
//!
//! A bolt starts in the same way, before its units: its start is in the plan
//! first, and flume is then asked for its place by the start's id, and asked
//! again by the same id where it does not hold that launch. Once flume's store
//! shows the place, the pass records that the bolt's branch was made, once for
//! each launch and before that launch's end
//! (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended). Where the place
//! was dropped or the launch refused, the pass writes that end, and the bolt
//! came back: nothing of it starts until a member's retry ([`super::back`]).
//! The pass asks for a bolt's merge once its units have ended, and closes it in
//! the plan once it has merged. What is due of a bolt is
//! [`rollway_rules::due`]'s to say ([`super::bolts`]). Last the pass hands to flume each
//! amendment of the work in flight that the rules let through
//! ([`super::amendments`]).
//!
//! A member can have taken back a launch that flume never answered for
//! ([`super::back::drop`]), and flume can make its place all the same. So each
//! pass looks for each such launch by its id, right after its first read, and
//! has flume drop the place before it asks flume for anything else. Work that
//! landed first stands
//! (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged).
//!
//! Rollway names the branch that a unit starts from, and no field of
//! flume's names the bolt (flume-never-names-a-bolt).
//!
//! The drive's one run, in [`super::follow`], which the resident alone starts,
//! makes this same pass again and again; a person's `rollway run --follow` only
//! shows it ([`super::watch`]). Whichever makes passes holds the drive's lock
//! ([`crate::background`]), so a `rollway run` beside one says that a run is
//! at work, and makes none.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use livestore_schema::Event as _;
use rollway_rules::act::WorkType;
use rollway_rules::records::{
    base, branch, canceled_launches, ended_unit, unread_unit, End, Fact, OfLaunch, Places, Record,
    Started, UnitEnd,
};
use rollway_rules::{
    due, held_back, judge, launch_id, unit_brief, waits_for_approval, Act, Bolt, BoltPlace,
    BoltStage, Due, NewWork, Serves, Standing, TryEnd, Unit, UnitState,
};
use serde_json::{json, Value};
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::Run;

use super::amendments::{self, Judged};
use super::back;
use super::bolts::{
    approval_awaited, cancel_of, change_of, drops, drops_place, next_ask, started_from, taken_back,
    Bolts, Numbered, OfMerge, LEFT_HEAD, NO_HEAD,
};
use super::follow::{not_given, Change, What, SLOW_WORK};
use super::plan::state_words;
use super::{moment, next_command, planned, Answer, Host, Outcome, Refused, FOLLOW};
use crate::boom::{self, InForce};
use crate::commits;
use crate::events::{v1, Event};
use crate::flume::{self, Launch};
use crate::intents::Intents;
use crate::new_work;
use crate::pages;
use crate::sheet::{lands_under, title_of};
use crate::store::drive_store::{MergeAsk, Runs, WriteError};

/// Why nothing starts a queued unit whose bolt has landed, and what a person
/// does about it.
pub(super) const LANDED: &str =
    "its bolt has landed without it, so a new plan moves it to another bolt or drops it";

/// Why nothing is asked of flume for work that a pass found due, and that a
/// member dropped before its start.
const DROPPED: &str =
    "it was dropped from the plan before flume was asked for it, so nothing starts it";

/// The same of work that another change of the plan has wait again.
const NOT_DUE: &str =
    "the plan changed before flume was asked for it, and it is not its turn any more";

/// The same of work whose plan does not read because of `why`.
fn unread_plan(why: &str) -> String {
    format!(
        "the plan does not read, so flume is not asked for it: {why}; the next pass tries again"
    )
}

/// The same of a unit or a bolt whose start Rollway's store did not take because of
/// `why`.
fn unwritten(why: &str) -> String {
    format!("its start is not in the plan, so flume is not asked for it: {why}; the next pass tries again")
}

/// What Rollway does about an end that flume's store holds and its own does not
/// yet.
const NEXT: &str = "; the next pass reads it again and records it";

/// The same of a refusal, of which flume's store need hold no record.
const ASKS_AGAIN: &str = "; the next pass asks flume for the launch again";

/// How long the agent of a place that is to be dropped has to end by itself.
const QUIET_WITHIN: Duration = Duration::from_secs(60);

/// Makes one pass over the host's drive, whose places' ends go to
/// `recipient`, or to the one that flume finds, or to Rollway itself.
///
/// The drive's lock is held meanwhile. Where another holds it, a run does
/// what was asked, so this asks flume nothing and writes nothing.
pub async fn run(host: &mut Host, recipient: Option<&str>) -> Outcome {
    has_no_cloud(host)?;
    let folder = host.store.run().map_err(Refused::Words)?;
    let Some(_held) = folder.take().await.map_err(Refused::Words)? else {
        let next = next_command(host, FOLLOW);
        let mut json = Pass::default().answer(host, &Standing::default()).json;
        json["at_work"] = json!(true);
        json["next"] = json!([next]);
        let mut page = pages::plain("a run is at work on the plan, so this made no pass");
        page.push(pages::command("See it: ", &next));
        let mut answer = Answer::new(page, json);
        if let Some(priority) = host.priority {
            let change = not_given(&format!("priority {priority}"), AT_WORK).answer();
            answer.pages.extend(change.pages);
            answer.json["bolts"] = json!([change.json]);
        }
        return Ok(answer);
    };
    let made = pass(
        host,
        recipient,
        &mut Clones::default(),
        &mut Bolts::default(),
    )
    .await
    .map_err(Unmade::refused)?;
    Ok(made.pass.answer(host, &made.plan.standing))
}

/// Why a priority changes nothing beside a run that is at work.
pub(super) const AT_WORK: &str =
    "a run is at work already, and goes on with the priority that it was started with, or none";

/// A pass that was made: what it did, the plan as it leaves it, and the
/// number of the last record of flume's that it read.
pub(super) struct Made {
    pub(super) pass: Pass,
    pub(super) plan: Plan,
    /// What is known of the bolts' places after it.
    pub(super) places: Vec<BoltPlace>,
    pub(super) last: i64,
    /// Each launch that a member took back whose live place the pass did not
    /// have dropped, with why and the command that drops it.
    pub(super) not_dropped: Vec<(String, Change)>,
}

impl Made {
    /// Each launch that a member took back and that is not settled by what
    /// `bolts` knows, with whether its place is live: flume does not hold it, or
    /// has not dropped its place.
    pub(super) fn unsettled<'a>(
        &'a self,
        bolts: &'a Bolts,
    ) -> impl Iterator<Item = (&'a str, bool)> {
        let canceled = canceled_launches(&self.plan.standing, &bolts.places).into_iter();
        canceled.filter_map(|(_, launch, stands)| match stands {
            OfLaunch::NotHeld => Some((launch, false)),
            OfLaunch::Live(_) if !bolts.settled.contains(launch) => Some((launch, true)),
            _ => None,
        })
    }
}

/// Why a pass did nothing.
pub(super) enum Unmade {
    /// flume did not answer the pass's first read, for these words.
    Unread(String),
    Refused(Refused),
}

impl Unmade {
    pub(super) fn refused(self) -> Refused {
        match self {
            Unmade::Unread(why) => Refused::Words(why),
            Unmade::Refused(refused) => refused,
        }
    }
}

impl From<Refused> for Unmade {
    fn from(refused: Refused) -> Unmade {
        Unmade::Refused(refused)
    }
}

/// Refuses a drive with the cloud, whose broker runs its units
/// (each-drive-has-one-broker-that-hands-its-work-to-its-machines).
pub(super) fn has_no_cloud(host: &Host) -> Result<(), Refused> {
    host.store.syncing().map_or(Ok(()), |host_toml| {
        Err(Refused::Words(format!(
            "{} attaches the drive {} to the cloud, whose broker runs the drive's units",
            host_toml.display(),
            host.store.drive().as_str()
        )))
    })
}

/// Makes one pass, over what is known of the plan's `bolts`.
///
/// It is refused until its first read is written. From the first launch
/// on, the plan and flume hold what the pass did, so it answers whatever
/// fails, and names each unit whose launch flume did not take, which the next
/// pass asks for again.
pub(super) async fn pass(
    host: &mut Host,
    recipient: Option<&str>,
    clones: &mut Clones,
    bolts: &mut Bolts,
) -> Result<Made, Unmade> {
    let drive = host.store.drive().as_str().to_owned();
    has_no_cloud(host)?;
    let ((standing, runs), position) = host
        .store
        .reading(|reading| Ok((reading.plan()?, reading.position()?)))
        .await
        .map_err(Refused::Words)?;
    let mut plan = Plan {
        drive: drive.clone(),
        standing,
        runs,
        new_work: host.new_work(),
        refused: BTreeSet::new(),
        in_force: None,
        stands_for: BTreeMap::new(),
    };

    // The launch of a bolt's place is no unit's run, and no run holds each
    // end of a started unit's place, so the position can be past them; and
    // the launch of a planning run whose proposal is answered is neither.
    // An end is matched through its launch's record, which can be older than
    // the position, and so is the branch that a unit's last try left. So can the
    // launch be that a member took back, since no read gave it then.
    let units = &plan.standing.plan.units;
    let was_tried = |unit: &Unit| unit.in_work() && !plan.standing.tries(&unit.id).is_empty();
    let mut proposals = plan.standing.proposals.iter();
    let has_places = plan.standing.plan.bolts.iter().any(|bolt| bolt.is_open())
        || !plan.runs.started.is_empty()
        || units.iter().any(was_tried)
        || has_canceled(&plan.standing)
        || proposals.any(|each| planned::is_answered(&plan.standing, &each.proposal));
    let after = if has_places && !bolts.read {
        0
    } else {
        position
    };
    let mut first = flume::launches(&*host.run, &drive, after).map_err(Unmade::Unread)?;
    let mut last = first.last;
    bolts.places.take(&first.records);
    bolts.read |= after == 0;
    bolts.begin();
    first.records.retain(|record| record.number > position);
    let mut records = bolts.places.unheld(&plan.runs.started, position);
    records.append(&mut first.records);
    let mut pass = Pass::default();
    let taken = plan.take(&bolts.places, &records);
    host.store
        .write_all(&taken.events)
        .await
        .map_err(|error| match error {
            WriteError::Refused { refusal, .. } => Refused::Rules(refusal),
            WriteError::Failed(words) => Refused::Words(words),
        })?;
    pass.wrote(taken);
    // Before any launch, since a new one can have the name of the place.
    let not_dropped = end_canceled(host, &plan, clones, bolts, &mut pass).await;
    say_landed(&plan, bolts, &records, &mut pass);
    // Also of each unit that came back, which a member can have tried again
    // before this pass starts anything.
    let refused = amendments::refused_before((&host.store, &*host.run), clones, bolts).await;
    plan.refused = refused.map_err(Refused::Words)?;
    plan.amended();
    let named = amendments::named_by_queued(&plan.standing);
    plan.ask_boom(&*host.run, named);

    plan.end_bolts(host, bolts, &mut pass).await;
    let closes = bolts.closes(&plan.standing, &plan.runs);
    let closes: Vec<_> = closes
        .into_iter()
        // One that landed was refused by now only where the record of its branch
        // was not written, which comes before its close.
        .filter(|(bolt, _)| !bolts.refused.contains_key(&bolt.bolt))
        .map(|(bolt, close)| (bolt.clone(), close))
        .collect();
    for (bolt, close) in closes {
        let close = UnitRun {
            name: v1::BoltClosed::NAME,
            args: close,
        };
        let closed = match plan.moves_bolt(&bolt.bolt, close) {
            Ok(event) => host
                .store
                .write(&event)
                .await
                .map(|_| event)
                .map_err(words_of),
            Err(why) => Err(why),
        };
        match closed {
            Ok(Event::BoltClosed(closed)) => {
                pass.events += 1;
                let change = Change {
                    branch: Some(closed.branch.0),
                    commit: Some(closed.revision.0),
                    ..change_of(&bolt, What::Landed)
                };
                pass.of_bolt(&bolt.bolt, change);
            }
            Ok(_) => {}
            Err(why) => {
                let why = format!(
                    "it has merged, and stays open in the plan: {why}; the next pass tries again"
                );
                let change = change_of(&bolt, What::NotRecorded).with_words(why);
                bolts.refused.insert(bolt.bolt.clone(), change);
            }
        }
    }

    // Read after the pass wrote the merges that it took.
    let standing = &plan.standing.plan;
    let mut open = standing.bolts.iter().filter(|bolt| bolt.is_open());
    bolts.merged = if open.any(|bolt| standing.has_ended_units(&bolt.bolt)) {
        Some(host.store.reading(|reading| reading.merged_units()).await)
    } else {
        None
    };
    let mut places = bolts.known(host, &plan.standing, &plan.runs, clones);
    let to = (&*host, recipient);
    let any = start_bolts(to, &mut plan, clones, bolts, &mut places, &mut pass).await;
    for next in plan.due(&places) {
        let Due::CancelMerge(id) = next else { continue };
        take_back(host, &id, &mut plan, clones, bolts, &mut places, &mut pass).await;
    }
    let next = plan.due(&places);
    pass.not_started.extend(plan.landed());
    pass.not_started.extend(plan.wait_before_they_start(host));
    let asking = Asking {
        host,
        recipient,
        clones: &mut *clones,
        known: &bolts.places,
        intents: Intents::default(),
    };
    let mut asked = plan.launch(asking, (&next, &places), &mut pass).await;
    asked.any |= any;
    let at = moment((host.clock)());
    for (unit, words) in asked.refused {
        plan.refused(host, unit, words, &at, &mut pass).await;
    }
    let refused = bolts.no_priority.take().or(asked.no_priority.take());
    if let Some((priority, why)) = host.priority.zip(refused) {
        let words = format!("flume refuses it, so each launch goes without one: {why}");
        pass.of_bolt(
            "priority",
            not_given(&format!("priority {priority}"), &words),
        );
    }
    // The launches read the plan again, so a merge that was due before them
    // is asked for only where it still is.
    let still_due = plan.due(&places);
    for next in next.into_iter().filter(|next| still_due.contains(next)) {
        let Due::RequestMerge(id) = next else {
            continue;
        };
        let Some(bolt) = plan.standing.plan.bolt(&id) else {
            continue;
        };
        let head = places.iter().find(|place| place.bolt == id);
        let head = head.and_then(|place| place.head_commit.as_deref());
        let Some(head) = head else {
            // The pass knew why already, or its place was made in it.
            if !bolts.refused.contains_key(&id) {
                bolts.waits_for_head(bolt, NO_HEAD);
            }
            continue;
        };
        // A drop or a policy since this pass read the plan has the bolt land
        // no more, or not yet, so the next pass reads it again.
        match host.store.reading(|reading| reading.standing()).await {
            Ok(now) => {
                let now = now.plan.bolt(&id);
                if !now.is_some_and(|now| now.is_open() && now.policy == bolt.policy) {
                    continue;
                }
            }
            Err(why) => {
                bolts.not_recorded(bolt, &why);
                continue;
            }
        }
        let of = OfMerge::of(&plan.runs, &id);
        let Some(launch) = of.launch else { continue };
        let numbered = match Numbered::of(&*host.run, &drive, launch) {
            Ok(numbered) => numbered,
            Err(why) => {
                bolts.not_known(bolt, &why);
                continue;
            }
        };
        let numbered = numbered.as_ref();
        if numbered.is_some_and(|numbered| numbered.has_left(of.ask, head)) {
            bolts.waits_for_head(bolt, LEFT_HEAD);
            continue;
        }
        let at = moment((host.clock)());
        let ask = next_ask((bolt, launch), of.ask, numbered, head, &at);
        if let Err(why) = put(host, &id, ask, &mut plan.runs, &mut pass).await {
            bolts.not_recorded(bolt, &why);
            continue;
        }
        let Some(ask) = plan.runs.merge_asks.get(&id) else {
            continue;
        };
        let of = (drive.as_str(), bolt);
        if let Some(change) = bolts.request_merge(&*host.run, of, ask, numbered, clones) {
            pass.of_bolt(&id, change);
            let place = places.iter_mut().find(|place| place.bolt == id);
            place
                .into_iter()
                .for_each(|place| place.stage = BoltStage::MergeRequested);
        }
    }
    bolts.end();
    // A follow looks at each again, and the next pass goes on by what it finds.
    for place in &mut places {
        if bolts.headless.contains(&place.bolt) {
            place.stage = BoltStage::MergeRequested;
        }
    }
    if asked.any {
        match flume::launches(&*host.run, &drive, first.last) {
            Ok(second) => {
                last = second.last;
                bolts.places.take(&second.records);
                pass.numbered(&plan, &second.records);
                pass.found(bolts, &plan);
                say_landed(&plan, bolts, &second.records, &mut pass);
                let taken = plan.take(&bolts.places, &second.records);
                match host.store.write_all(&taken.events).await {
                    Ok(_) => pass.wrote(taken),
                    Err(error) => pass.lost(taken, &words_of(error)),
                }
                plan.end_bolts(host, bolts, &mut pass).await;
            }
            // Each start is in the plan already, so this is of no unit.
            Err(why) => {
                let change = Change::of("", "flume's store", What::NotRead);
                let change = change.with_words(why);
                pass.of_bolt("", change);
            }
        }
    }
    // The join can have begun since the pass said what waits, or the last read have
    // brought a unit its turn.
    for unit in held_back(&plan.standing) {
        if !pass
            .not_started
            .iter()
            .any(|(each, _)| each.unit == unit.id)
        {
            let why = plan.why_waits(host, unit);
            pass.not_started
                .extend(why.map(|why| (Named::of(unit), why)));
        }
    }
    pass.end(host, bolts, &plan, &places);
    let left = match &mut bolts.endings {
        None => planned::end(host, &bolts.places).await,
        Some(endings) => match planned::answered(host, &bolts.places).await {
            Ok(answered) => Ok(endings.ask(answered).await),
            Err(why) => Err(why),
        },
    };
    // Last, so that a slow read of what the amendments need from Boom holds back no
    // launch, and so that a unit that this pass started gets its amendments in it.
    // The versions in force are read before, since each start rests on them.
    match amendments::looked((&host.store, &*host.run), clones, bolts).await {
        Ok(look) => pass.amendments = look.handed_over(&*host.run),
        Err(why) => {
            let change = Change::of("", "the amendments", What::NotRead).with_words(why);
            pass.of_bolt("amendments", change);
        }
    }
    let left = left.unwrap_or_else(|why| {
        let unit = "the planning runs' places";
        let change = Change::of("", unit, What::NotEnded).with_words(why);
        vec![(String::new(), change)]
    });
    for (place, change) in left {
        pass.of_bolt(&place, change);
    }
    Ok(Made {
        pass,
        plan,
        places,
        last,
        not_dropped,
    })
}

/// Puts `ask`, the newest ask for the merge of the bolt `bolt` or its cancel,
/// into Rollway's store, and into `runs` as the store then holds it; nothing
/// where the store holds it already.
async fn put(
    host: &Host,
    bolt: &str,
    ask: Result<Option<(MergeAsk, Event)>, String>,
    runs: &mut Runs,
    pass: &mut Pass,
) -> Result<bool, String> {
    let Some((ask, event)) = ask? else {
        return Ok(false);
    };
    host.store.write_all(&[event]).await.map_err(words_of)?;
    pass.events += 1;
    runs.merge_asks.insert(bolt.to_owned(), ask);
    Ok(true)
}

/// Has flume make the place of each bolt that is due, whose ends go to the
/// recipient of `to`, by the start that the plan then holds
/// (a-unit-starts-in-the-plan-before-its-launch-is-asked-for), and gives whether
/// flume was asked for any. `places` is what is known of the bolts, and takes
/// each that has its place now.
async fn start_bolts(
    (host, recipient): (&Host, Option<&str>),
    plan: &mut Plan,
    clones: &mut Clones,
    bolts: &mut Bolts,
    places: &mut Vec<BoltPlace>,
    pass: &mut Pass,
) -> bool {
    let mut any = false;
    for next in plan.due(places) {
        let Due::StartBolt(id) = next else { continue };
        let Some(bolt) = plan.standing.plan.bolt(&id).cloned() else {
            continue;
        };
        let known = (&bolts.places, &**places);
        let given = match plan.start_bolt(host, &bolt, clones, known, pass).await {
            Ok(given) => given,
            Err(Unasked::Over(why)) => {
                pass.of_bolt(&id, change_of(&bolt, What::NotStarted).with_words(why));
                continue;
            }
            Err(Unasked::Fails(why)) => {
                bolts.not_started(&bolt, &why);
                continue;
            }
        };
        let held = plan.standing.plan.bolt(&id);
        let Some((bolt, started)) = held.zip(plan.runs.bolts.get(&id)) else {
            continue;
        };
        // A pass that stopped, or a Rollway that wrote no start, asked for it.
        let launch = started.launch.as_deref();
        if launch.is_some_and(|launch| bolts.places.holds(launch)) {
            let bolt = bolt.clone();
            plan.record_branch(host, bolts, &bolt, pass).await;
            places.extend(bolts.place(host, &plan.standing, &plan.runs, &bolt, clones));
            continue;
        }
        any = true;
        match bolts.start(host, (bolt, started), given, recipient) {
            Ok(change) => {
                pass.of_bolt(&id, change);
                places.push(BoltPlace {
                    bolt: id,
                    stage: BoltStage::BranchCreated,
                    head_commit: None,
                });
            }
            Err(why) if why.is_refusal => {
                let (bolt, started) = (bolt.clone(), started.clone());
                let end = refusal(why.words, moment((host.clock)()));
                let ended = plan.end_bolt(host, &bolt, &started, TryEnd::Refused, None, &end);
                match ended.await {
                    Ok(()) => pass.events += 1,
                    Err(why) => bolts.not_ended(&bolt, format!("{why}{ASKS_AGAIN}"), None),
                }
            }
            Err(why) => bolts.not_started(bolt, &why.words),
        }
    }
    any
}

/// Takes back the ask for the merge of the bolt `id`, which a unit joined
/// after it: first in Rollway's store, then in flume by the ask's number, or
/// at the merge queue where flume holds it by none and names the submission.
/// Once flume's store shows that it is out, the bolt's
/// units have their turn again. A merge that comes first lands the bolt, and
/// its end is the next record of flume's store
/// (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended).
async fn take_back(
    host: &Host,
    id: &str,
    plan: &mut Plan,
    clones: &mut Clones,
    bolts: &mut Bolts,
    places: &mut [BoltPlace],
    pass: &mut Pass,
) {
    let Some(bolt) = plan.standing.plan.bolt(id) else {
        return;
    };
    let drive = host.store.drive().as_str();
    let of = OfMerge::of(&plan.runs, id);
    let Some(launch) = of.launch else { return };
    let numbered = match Numbered::of(&*host.run, drive, launch) {
        Ok(numbered) => numbered,
        Err(why) => return bolts.not_known(bolt, &why),
    };
    let numbered = numbered.as_ref();
    let has_request = numbered.is_some_and(|numbered| numbered.standing().is_some());
    if !has_request && !bolts.is_submitted(bolt) {
        return;
    }
    let at = moment((host.clock)());
    let cancel = cancel_of((bolt, launch), of.ask, numbered, &at);
    match put(host, id, cancel, &mut plan.runs, pass).await {
        Ok(true) => pass.of_bolt(id, taken_back(bolt)),
        Ok(false) => {}
        Err(why) => return bolts.not_recorded(bolt, &why),
    }
    let ask = plan.runs.merge_asks.get(id);
    match bolts.take_back(&*host.run, (drive, bolt), ask, numbered, clones) {
        Ok(true) => {
            let place = places.iter_mut().find(|place| place.bolt == id);
            place
                .into_iter()
                .for_each(|place| place.stage = BoltStage::BranchCreated);
        }
        Ok(false) => {}
        Err(why) => {
            let why = format!("the ask for its merge is not taken back yet: {why}");
            let change = change_of(bolt, What::Waits).with_words(why);
            bolts.refused.insert(id.to_owned(), change);
        }
    }
}

/// Whether a member took back a launch of a unit of `standing`.
pub(super) fn has_canceled(standing: &Standing) -> bool {
    !canceled_launches(standing, &Places::default()).is_empty()
}

/// Has flume drop each live place of a launch of `plan` that a member took
/// back, by the launch's id alone, and says each that it dropped. One that it
/// did not drop is named with why and the command that drops it, and given by
/// its launch, and the next pass reads flume's store before it asks again
/// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated). The plan
/// holds the end of each such launch already, so no event is written.
async fn end_canceled(
    host: &Host,
    plan: &Plan,
    clones: &mut Clones,
    bolts: &mut Bolts,
    pass: &mut Pass,
) -> Vec<(String, Change)> {
    const MADE: &str = "Flume made a place for its launch, which you took back";
    let Bolts {
        places, settled, ..
    } = bolts;
    let mut left = Vec::new();
    for (unit, launch, stands) in canceled_launches(&plan.standing, places) {
        let OfLaunch::Live(place) = stands else {
            continue;
        };
        if settled.contains(launch) {
            continue;
        }
        let name = places.launch(place).map_or_else(
            || flume::place_name(&unit.kind, &unit.name),
            |made| flume::place_name(&made.kind, &made.name),
        );
        let change = match drop_place(&*host.run, &name, place).await {
            Ok(()) => {
                settled.insert(launch.to_owned());
                let words = format!("{MADE}, so the place is dropped");
                of_canceled(unit, What::Dropped, words)
            }
            Err(why) => {
                let words = format!("{MADE}, and the place is not dropped: {why}");
                let change = Change {
                    command: Some(drops_place(&*host.run, clones, &unit.repository, &name)),
                    ..of_canceled(unit, What::NotEnded, words)
                };
                left.push((launch.to_owned(), change.clone()));
                change
            }
        };
        pass.of_bolt(&unit.id, change);
    }
    left
}

/// Says each dropped unit of `plan` whose work landed all the same, by the
/// launch that a member took back and an end that a read gives in `records`.
/// Nothing is undone and no event is written: the landing of any other unit
/// merges it
/// (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged).
fn say_landed(plan: &Plan, bolts: &mut Bolts, records: &[Record], pass: &mut Pass) {
    let Bolts {
        places, settled, ..
    } = bolts;
    for (unit, launch, _) in canceled_launches(&plan.standing, places) {
        if unit.state != UnitState::Dropped || settled.contains(launch) {
            continue;
        }
        let landed = records.iter().find_map(|record| match &record.fact {
            Fact::End(end) if places.made_by(launch) == Some(&record.place) => {
                (end.outcome == "landed").then_some(end)
            }
            _ => None,
        });
        let Some(end) = landed else { continue };
        let mut earlier = plan.runs.earlier.iter();
        let ran = earlier.find(|(_, ran)| ran.launch.as_deref() == Some(launch));
        let on = ran.map_or_else(String::new, |(_, ran)| format!(" on {}", ran.branch));
        let at = end.commit.as_ref();
        let at = at.map_or_else(String::new, |commit| format!(" at {commit}"));
        let words = format!("its work landed{on}{at} after it was dropped, and nothing is undone");
        settled.insert(launch.to_owned());
        pass.of_bolt(&unit.id, of_canceled(unit, What::Landed, words));
    }
}

/// The record of `unit`, a launch of which a member took back.
fn of_canceled(unit: &Unit, change: What, words: String) -> Change {
    let title = title_of(&unit.words, &unit.name);
    let change = Change::of(&unit.repository, &unit.name, change);
    change.titled(title).with_words(words)
}

/// Has flume drop the place on the host named `name` whose id in flume's store
/// is `id`, or says why it is not dropped. An agent at work there gets
/// [`QUIET_WITHIN`] to end by itself, and is then dropped by force, as the
/// family's runner does it
/// (a-drop-refused-as-not-quiet-is-asked-again-forced-after-a-wait). flume keeps
/// the branch. No other refusal is forced.
async fn drop_place(run: &dyn Run, name: &str, id: &str) -> Result<(), String> {
    let found = flume::find(run, &Halt::default(), TRY_FOR, name, id)?;
    let found = found.ok_or("flume lists no such place on this host")?;
    let drops = |force| flume::drop(run, &found.repository, &found.place, force);
    match drops(false) {
        Err(why) if why.contains("not quiet") => {
            tokio::time::sleep(QUIET_WITHIN).await;
            drops(true)
        }
        dropped => dropped,
    }
}

/// The folder of the host's clone of each repository, asked of flume once,
/// and again where flume gave no answer in time.
#[derive(Default)]
pub(super) struct Clones(BTreeMap<String, Result<PathBuf, String>>);

impl Clones {
    pub(super) fn folder(&mut self, run: &dyn Run, repository: &str) -> Result<PathBuf, String> {
        if let Some(folder) = self.0.get(repository) {
            return folder.clone();
        }
        let folder = flume::clone(run, repository).and_then(|folder| {
            folder.ok_or_else(|| format!("the host keeps no clone of {repository}"))
        });
        if !matches!(&folder, Err(why) if flume::is_slow(why)) {
            self.0.insert(repository.to_owned(), folder.clone());
        }
        folder
    }
}

/// Why a write took nothing, in words.
pub(super) fn words_of(error: WriteError) -> String {
    match error {
        WriteError::Refused { refusal, .. } => refusal.words,
        WriteError::Failed(words) => words,
    }
}

/// The plan as a pass holds it in memory, which each record that it takes
/// moves as the store's write of the run moves the store.
pub(super) struct Plan {
    /// Its drive.
    pub(super) drive: String,
    pub(super) standing: Standing,
    pub(super) runs: Runs,
    /// Whether new work may start, as the host said it at the last read of the plan.
    pub(super) new_work: NewWork,
    /// The ids of the amendments of ended tries that were refused for what they
    /// are, as the pass read them once. Each other one has its unit wait for
    /// planning, also one that was written since.
    pub(super) refused: BTreeSet<String>,
    /// Which versions are in force, as Boom said it to the pass, or none before it
    /// was asked.
    pub(super) in_force: Option<InForce>,
    /// The rules that stand for each repository with a unit that waits for planning,
    /// by the repository, or none where Boom was asked and did not say it.
    pub(super) stands_for: BTreeMap<String, Option<BTreeSet<String>>>,
}

/// Why flume is not asked for a bolt that was due.
enum Unasked {
    /// The bolt is due no more.
    Over(String),
    /// Something that the ask needs did not answer, for these words.
    Fails(String),
}

/// What a pass asks flume for the launches of units with.
struct Asking<'a> {
    host: &'a Host,
    /// Who the places' ends go to, or none where flume finds it.
    recipient: Option<&'a str>,
    clones: &'a mut Clones,
    /// The places that flume's records give.
    known: &'a Places,
    /// What Boom gave of the units' claims so far.
    intents: Intents,
}

impl Asking<'_> {
    /// The branch that `unit` starts from: its bolt's, or for a unit with no
    /// bolt its repository's default one, which flume names.
    fn branch(&mut self, standing: &Standing, unit: &Unit) -> Result<String, String> {
        match base(standing, unit) {
            Some(branch) => Ok(branch),
            None => {
                let run = &*self.host.run;
                let folder = self.clones.folder(run, &unit.repository)?;
                flume::default_branch(run, &folder)
            }
        }
    }

    /// What the launch of `unit` of `plan` needs of other programs: the
    /// folder of its repository's clone, and the head that it takes up, where
    /// a try before it left one. Boom gives the intents of its claims.
    fn gathers(&mut self, plan: &Plan, unit: &Unit) -> Result<(PathBuf, Option<String>), String> {
        let run = &*self.host.run;
        let folder = self.clones.folder(run, &unit.repository)?;
        self.intents.ask(run, &unit.claims, &plan.drive);
        let take_up = plan.kept(run, self.known, unit, &folder);
        Ok((folder, take_up))
    }
}

/// What a pass asked of flume.
#[derive(Default)]
struct Asked {
    /// Whether it asked for any launch.
    any: bool,
    /// Each unit whose launch flume refused, with its words.
    refused: Vec<(Named, String)>,
    /// Why flume refused the priority of a launch that it took without one.
    no_priority: Option<String>,
}

/// What the records of one read give.
#[derive(Default)]
struct Taken {
    /// The runs to write, in flume's order.
    events: Vec<Event>,
    /// The unit that each run moves, in the same order.
    moved: Vec<Moved>,
    /// The records of the plan's units that no run holds.
    unrecorded: Vec<Unrecorded>,
}

impl Taken {
    /// Takes the run of `unit` that the rules `judged`, from flume's record
    /// `number`, or why there is none, where `is_end` says whether the record
    /// ends the place that the unit runs in.
    fn moves(
        &mut self,
        unit: Named,
        judged: Result<(Event, UnitState), String>,
        number: Option<i64>,
        is_end: bool,
    ) {
        let (event, state) = match judged {
            Ok(judged) => judged,
            Err(why) => {
                self.unrecorded.push(Unrecorded {
                    unit,
                    number,
                    why,
                    is_end,
                });
                return;
            }
        };
        let (branch, commit) = match &event {
            Event::WorkAttemptStarted(start) => (Some(start.branch.0.clone()), None),
            Event::UnitMerged(merge) => {
                (Some(merge.branch.0.clone()), Some(merge.revision.0.clone()))
            }
            _ => (None, None),
        };
        self.events.push(event);
        self.moved.push(Moved {
            unit,
            state,
            number,
            branch,
            commit,
            launch: None,
        });
    }
}

/// A unit in an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Named {
    pub(super) unit: String,
    pub(super) repository: String,
    pub(super) name: String,
}

/// A unit that a run moved to `state`, with the number of flume's record
/// that the run was read from, or none where flume holds none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Moved {
    pub(super) unit: Named,
    pub(super) state: UnitState,
    number: Option<i64>,
    /// The branch that it started from, or that it landed on.
    pub(super) branch: Option<String>,
    /// The commit that it landed at.
    pub(super) commit: Option<String>,
    /// The launch that it started by.
    pub(super) launch: Option<String>,
}

/// What flume did with a unit that Rollway's store does not hold, by the
/// number of its record where one was read, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Unrecorded {
    pub(super) unit: Named,
    number: Option<i64>,
    pub(super) why: String,
    /// Whether the record ends the place that the unit runs in, so that the
    /// unit stays started and nothing more comes of it.
    is_end: bool,
}

/// What a unit says that merged with nothing to merge.
const DONE: &str = "its work was there already, so it counts as merged with nothing to merge";

impl Moved {
    /// Its words, where it merged with nothing to merge.
    pub(super) fn words(&self) -> Option<&'static str> {
        (self.state == UnitState::Merged && self.commit.is_none()).then_some(DONE)
    }
}

impl Unrecorded {
    /// Whether it is the end of the started unit `unit`.
    pub(super) fn is_end_of(&self, unit: &str) -> bool {
        self.is_end && self.unit.unit == unit
    }
}

impl Named {
    pub(super) fn of(unit: &Unit) -> Named {
        Named {
            unit: unit.id.clone(),
            repository: unit.repository.clone(),
            name: unit.name.clone(),
        }
    }

    /// The unit as JSON, with `more` beside its own fields.
    pub(super) fn json(&self, more: Value) -> Value {
        let mut value = json!({
            "unit": self.unit,
            "repository": self.repository,
            "name": self.name,
        });
        if let (Some(fields), Value::Object(more)) = (value.as_object_mut(), more) {
            fields.extend(more);
        }
        value
    }
}

impl Plan {
    /// Gives the plan the amendments of its ended tries, the versions in force and
    /// whether new work may start, so that the rules start no unit that waits for
    /// planning, for Boom or for the drive's join to a cloud.
    fn amended(&mut self) {
        self.standing.new_work = self.new_work.clone();
        let amended = self
            .standing
            .amended_tries(&self.runs.amended, &self.refused);
        self.standing.amended = amended;
        let newest = self.in_force.as_ref().map(|said| said.newest.clone());
        self.standing.newest = newest;
        let stands_for = self.stands_for.iter();
        let stands_for = stands_for.filter_map(|(of, rules)| Some((of.clone(), rules.clone()?)));
        self.standing.stands_for = stands_for.collect();
    }

    /// Asks Boom which rules stand for each repository with a unit that waits for
    /// planning, once for each until a newer version is in force.
    fn ask_what_stands(&mut self, run: &dyn Run) {
        let is_silent = |said: &InForce| said.silent.is_some();
        if self.in_force.as_ref().is_some_and(is_silent) {
            return;
        }
        for repository in amendments::waits_for_an_ask(&self.standing) {
            if !self.stands_for.contains_key(&repository) {
                let rules = boom::rules_for(run, &repository, &self.drive);
                self.stands_for.insert(repository, rules.ok());
            }
        }
        self.amended();
    }

    /// Asks Boom which version is in force in the place of each of `named`, and has
    /// its answer take the place of what the pass knew of them. After a call that
    /// Boom did not answer, the pass asks no more, and none of them is known.
    fn ask_boom(&mut self, run: &dyn Run, named: BTreeSet<String>) {
        let known = self.in_force.get_or_insert_default();
        let before = known.newest.clone();
        known.newest.retain(|one| !named.contains(&one.claim));
        known.unread.retain(|claim, _| !named.contains(claim));
        if let Some(why) = &known.silent {
            let unread = named.into_iter().map(|claim| (claim, why.clone()));
            known.unread.extend(unread);
        } else {
            let said = boom::in_force(run, &named, &self.drive);
            if said.newest.iter().any(|one| !before.contains(one)) {
                self.stands_for.clear();
            }
            known.newest.extend(said.newest);
            known.unread.extend(said.unread);
            known.silent = said.silent;
        }
        self.amended();
        self.ask_what_stands(run);
    }

    /// Whether the pass has asked Boom for what is in force in the place of `claim`.
    fn has_asked(&self, claim: &str) -> bool {
        let said = self.in_force.as_ref();
        said.is_some_and(|said| {
            said.unread.contains_key(claim) || said.newest.iter().any(|one| one.claim == claim)
        })
    }

    /// Why the queued `unit` waits for planning, for Boom or for the drive's join to a
    /// cloud before it starts, or none where it waits for none of them.
    pub(super) fn why_waits(&self, host: &Host, unit: &Unit) -> Option<String> {
        let for_planning = amendments::waits_for_planning(host, &self.standing, unit);
        let why = for_planning.or_else(|| {
            let unread = &self.in_force.as_ref()?.unread;
            amendments::waits_for_boom(&self.standing, unread, unit)
        });
        why.or_else(|| new_work::why_waits(&self.standing, unit))
    }

    /// What is due, where `places` is what is known of the bolts.
    pub(super) fn due(&self, places: &[BoltPlace]) -> Vec<Due> {
        due(&self.standing, places)
    }

    /// Each queued unit whose bolt has landed without it, with what a person
    /// does about it. Nothing starts it there.
    fn landed(&self) -> Vec<(Named, String)> {
        let units = self.standing.plan.units.iter().filter(|unit| {
            let bolt = unit.bolt.as_deref();
            let bolt = bolt.and_then(|bolt| self.standing.plan.bolt(bolt));
            unit.state == UnitState::Queued && bolt.is_some_and(|bolt| !bolt.is_open())
        });
        units
            .map(|unit| (Named::of(unit), LANDED.to_owned()))
            .collect()
    }

    /// Each queued unit that waits for planning, for Boom or for the drive's join to a
    /// cloud before it starts, in a bolt that is open or in none, with what a person
    /// does about it.
    fn wait_before_they_start(&self, host: &Host) -> Vec<(Named, String)> {
        let plan = &self.standing.plan;
        let units = plan.units.iter().filter(|unit| {
            let bolt = unit.bolt.as_deref().and_then(|bolt| plan.bolt(bolt));
            bolt.is_none_or(|bolt| bolt.is_open())
        });
        let waits = units.filter_map(|unit| {
            let why = self.why_waits(host, unit)?;
            Some((Named::of(unit), why))
        });
        waits.collect()
    }

    /// Whether a queued unit waits for Boom, which can answer at any time.
    pub(super) fn waits_for_boom(&self) -> bool {
        let mut units = self.standing.plan.units.iter();
        units.any(|unit| amendments::is_for_boom(&self.standing, unit))
    }

    /// Takes `records`, the launches and ends of one read of flume's store,
    /// in their order. Each end that is a unit's becomes its run, judged over
    /// what the runs before it leave; a launch becomes none, since its unit's
    /// start is in the plan before it. `places` holds the launches of the read
    /// too.
    fn take(&mut self, places: &Places, records: &[Record]) -> Taken {
        let mut taken = Taken::default();
        for record in records {
            let given = match &record.fact {
                Fact::Launch(_)
                | Fact::Unread {
                    is_launch: true, ..
                } => None,
                Fact::End(end) => self.ended(places, record, end),
                Fact::Unread { why, .. } => self.unread(places, record, why),
            };
            let Some((unit, run)) = given else { continue };
            let started = self.runs.started.get(&unit.unit);
            let is_end = started
                .is_some_and(|started| places.place_of(started) == Some(record.place.as_str()));
            let judged = run.and_then(|run| self.judged(run));
            taken.moves(unit, judged, Some(record.number), is_end);
        }
        taken
    }

    /// The unit whose place `end` of `record` ends, with its run, or with why
    /// no run holds the end; none where no unit runs in the place.
    fn ended(
        &self,
        places: &Places,
        record: &Record,
        end: &End,
    ) -> Option<(Named, Result<UnitRun, String>)> {
        let (unit, how) = ended_unit(
            &self.standing,
            &self.runs.started,
            &self.runs.earlier,
            places,
            &record.place,
            end,
        )?;
        let run = match how {
            UnitEnd::Merged { branch, commit } => Ok(UnitRun {
                name: v1::UnitMerged::NAME,
                args: json!({
                    "unit": unit.id,
                    "branch": branch,
                    "revision": commit,
                    "at": end.ended_at,
                    "seq": record.number,
                }),
            }),
            UnitEnd::NoCommit => Err("its place landed, and the end names no commit".to_owned()),
            UnitEnd::Done => Ok(self.finished(unit, "done", record.number, end)),
            UnitEnd::CameBack(outcome) => {
                Ok(self.finished(unit, json!(outcome), record.number, end))
            }
            UnitEnd::Other(outcome) => {
                Err(format!("its place ended {outcome}, which is no unit's end"))
            }
        };
        Some((Named::of(unit), run))
    }

    /// The end of the launch of `unit` that merged nothing on its bolt's
    /// branch, by the end `end` of flume's record `number`, or by a refusal
    /// that flume holds no record of
    /// (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged).
    fn finished(
        &self,
        unit: &Unit,
        outcome: impl Into<Value>,
        number: impl Into<Option<i64>>,
        end: &End,
    ) -> UnitRun {
        let started = self.runs.started.get(&unit.id);
        let launch = started.and_then(|started| started.launch.clone());
        let launch = launch.unwrap_or_else(|| {
            let attempt = self.standing.tries(&unit.id).len() + 1;
            launch_id(&self.drive, WorkType::Unit, &unit.id, attempt)
        });
        finished((WorkType::Unit, &unit.id), &launch, outcome, number, end)
    }

    /// Writes that the branch of `bolt` was made, once for the launch of its
    /// start, where flume's store holds that launch and did not refuse it
    /// (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended). Gives
    /// whether the end of the launch can be written: not where the store did not
    /// take the record, since an ended launch is looked at no more. A launch
    /// whose record gives no moment has none written, and its bolt goes on.
    async fn record_branch(
        &mut self,
        host: &Host,
        bolts: &mut Bolts,
        bolt: &Bolt,
        pass: &mut Pass,
    ) -> bool {
        let id = &bolt.bolt;
        let Some(launch) = OfMerge::of(&self.runs, id).launch.map(str::to_owned) else {
            return true;
        };
        let made = match bolts.branch_made(&self.runs, bolt, &launch) {
            Ok(Some(made)) => made,
            Ok(None) => return true,
            Err(why) => {
                let change = bolts.no_moment(bolt, &launch, &why);
                change
                    .into_iter()
                    .for_each(|change| pass.of_bolt(id, change));
                return true;
            }
        };
        let Err(why) = host.store.write(&made).await else {
            pass.events += 1;
            self.runs.branches.insert(launch);
            return true;
        };
        let why = format!(
            "Rollway's store does not hold that its branch was made: {}; the next pass tries again",
            words_of(why)
        );
        if bolts.has_ended(&self.runs, id) {
            bolts.not_ended(bolt, why, None);
            return false;
        }
        // A live place goes on, so the bolt is not refused.
        let change = change_of(bolt, What::NotRecorded).with_words(why);
        let mut said = pass.bolts.iter();
        if !said.any(|(_, of, said)| of == id && *said == change) {
            pass.of_bolt(id, change);
        }
        false
    }

    /// Writes that the branch of each started bolt was made, and then the end of
    /// each launch of one that flume's store holds ended
    /// with nothing merged, each in a write of its own, so that one which the
    /// store does not take loses no other. A bolt whose end the plan cannot hold,
    /// or does not hold yet, is named in `bolts` with why.
    async fn end_bolts(&mut self, host: &Host, bolts: &mut Bolts, pass: &mut Pass) {
        for (id, started) in self.runs.bolts.clone() {
            let Some(bolt) = self.standing.plan.bolt(&id).cloned() else {
                continue;
            };
            if !self.record_branch(host, bolts, &bolt, pass).await {
                continue;
            }
            let launch = started.launch.as_deref().unwrap_or_default();
            let ended = match bolts.places.of_launch(launch) {
                OfLaunch::CameBack {
                    outcome,
                    number,
                    end,
                } => {
                    let ended = self.end_bolt(host, &bolt, &started, outcome, Some(number), end);
                    ended.await.map_err(|why| (format!("{why}{NEXT}"), None))
                }
                OfLaunch::Other { why, .. } => Err((
                    format!("{why}; it stays started and nothing of it goes on"),
                    Some(drops(&bolt, host.store.named())),
                )),
                _ => continue,
            };
            match ended {
                Ok(()) => pass.events += 1,
                Err((why, drop)) => bolts.not_ended(&bolt, why, drop),
            }
        }
    }

    /// Writes the end `end` of the launch of `bolt` that `started` names, which
    /// merged nothing, by flume's record `number` or by its refusal of the
    /// launch, and only then moves the plan by it; or says why the store did not
    /// take it
    /// (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged).
    async fn end_bolt(
        &mut self,
        host: &Host,
        bolt: &Bolt,
        started: &Started,
        outcome: TryEnd,
        number: Option<i64>,
        end: &End,
    ) -> Result<(), String> {
        let launch = started.launch.as_deref().unwrap_or_default();
        let work = (WorkType::Bolt, bolt.bolt.as_str());
        let run = finished(work, launch, json!(outcome), number, end);
        let event = Event::write(run.name, run.args.clone()).map_err(|why| why.to_string())?;
        host.store.write(&event).await.map_err(words_of)?;
        self.moves_bolt(&bolt.bolt, run).map(|_| ())
    }

    /// Ends the launch of the unit `named`, which flume refused in `words`, at
    /// the moment `at`, in a write of its own, so that an end which the store
    /// does not take loses no other. The plan in memory moves once the store
    /// holds the end. Where there is none, `pass` names the unit with why, and
    /// the next pass asks flume by the same id
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    async fn refused(
        &mut self,
        host: &Host,
        named: Named,
        words: String,
        at: &str,
        pass: &mut Pass,
    ) {
        let Some(unit) = self.standing.plan.unit(&named.unit) else {
            return;
        };
        let end = refusal(words, at.to_owned());
        let run = self.finished(unit, "refused", None, &end);
        match self.written(host, run).await {
            Ok(written) => {
                let mut taken = Taken::default();
                taken.moves(named, Ok(written), None, false);
                pass.wrote(taken);
            }
            Err(why) => pass.unrecorded.push(Unrecorded {
                unit: named,
                number: None,
                why: format!("{why}{ASKS_AGAIN}"),
                is_end: false,
            }),
        }
    }

    /// Writes `run` alone, and only then moves the plan by it: its event and
    /// the state that it leaves its unit in, or why the store did not take it.
    async fn written(&mut self, host: &Host, run: UnitRun) -> Result<(Event, UnitState), String> {
        let event = Event::write(run.name, run.args.clone()).map_err(|why| why.to_string())?;
        host.store.write(&event).await.map_err(words_of)?;
        self.judged(run)
    }

    /// The unit that `record`, an end which does not read because of `why`, is
    /// of. A record of no unit stops nothing.
    fn unread(
        &self,
        places: &Places,
        record: &Record,
        why: &str,
    ) -> Option<(Named, Result<UnitRun, String>)> {
        let unit = unread_unit(&self.standing, &self.runs.started, places, &record.place)?;
        let why = format!("flume's record of it does not read: {why}");
        Some((Named::of(unit), Err(why)))
    }

    /// `run` judged by the rules over the plan, which it moves: its event
    /// and the state that it leaves its unit in, or why it is refused.
    fn judged(&mut self, run: UnitRun) -> Result<(Event, UnitState), String> {
        let event = Event::write(run.name, run.args.clone()).map_err(|why| why.to_string())?;
        let act = Act::from_event(run.name, run.args).map_err(|why| format!("{why:?}"))?;
        judge(&mut self.standing, &act).map_err(|refusal| refusal.words)?;
        let state = match &event {
            Event::WorkAttemptStarted(start) => {
                let id = &start.work.id;
                let started = Started {
                    launch: Some(start.launch.0.clone()),
                    place: None,
                    branch: start.branch.0.clone(),
                };
                self.runs.started.insert(id.clone(), started);
                UnitState::Started
            }
            Event::UnitMerged(merge) => {
                self.runs.started.remove(&merge.unit.0);
                UnitState::Merged
            }
            Event::WorkAttemptFinished(end) => {
                let id = &end.work.id;
                let ran = self.runs.started.remove(id);
                self.runs.earlier.extend(ran.map(|ran| (id.clone(), ran)));
                let unit = self.standing.plan.unit(id);
                unit.map_or(UnitState::CameBack, |unit| unit.state)
            }
            other => return Err(format!("{} is no unit's run", other.name())),
        };
        Ok((event, state))
    }

    /// The event of `run`, which ends the start of the bolt `id`, judged by the
    /// rules over the plan, which it moves, or why it is refused.
    fn moves_bolt(&mut self, id: &str, run: UnitRun) -> Result<Event, String> {
        let event = Event::write(run.name, run.args.clone()).map_err(|why| why.to_string())?;
        let act = Act::from_event(run.name, run.args).map_err(|why| format!("{why:?}"))?;
        judge(&mut self.standing, &act).map_err(|refusal| refusal.words)?;
        self.runs.bolts.remove(id);
        Ok(event)
    }

    /// Has the plan hold a start of `bolt`, whose place is due, right before
    /// flume is asked for it, and gives the folder of its repository's clone and
    /// the head that the launch takes up. Where it holds none, the next try's is written, from the default branch
    /// that flume names. The plan is read again after what other programs give,
    /// since they can take their time, and once more after the write. `made` is
    /// what flume's records give, and `places` what is known of the bolts.
    async fn start_bolt(
        &mut self,
        host: &Host,
        bolt: &Bolt,
        clones: &mut Clones,
        (made, places): (&Places, &[BoltPlace]),
        pass: &mut Pass,
    ) -> Result<(PathBuf, Option<String>), Unasked> {
        let (run, id) = (&*host.run, &bolt.bolt);
        let folder = clones.folder(run, &bolt.repository);
        let folder = folder.map_err(Unasked::Fails)?;
        let take_up = self.kept_of_bolt(run, made, bolt, &folder);
        if !self.runs.bolts.contains_key(id) {
            let branch = flume::default_branch(run, &folder).map_err(Unasked::Fails)?;
            self.is_still_due(host, id, places).await?;
            if !self.runs.bolts.contains_key(id) {
                self.write_start(host, id, &branch).await?;
                pass.events += 1;
            }
        }
        self.is_still_due(host, id, places).await?;
        Ok((folder, take_up))
    }

    /// Reads the plan again, and says why flume is not asked for the place of
    /// the bolt `id` where it is due no more by it.
    async fn is_still_due(
        &mut self,
        host: &Host,
        id: &str,
        places: &[BoltPlace],
    ) -> Result<(), Unasked> {
        let read = self.read_again(host).await;
        read.map_err(|why| Unasked::Fails(unread_plan(&why)))?;
        if self.due(places).contains(&Due::StartBolt(id.to_owned())) {
            return Ok(());
        }
        let bolt = self.standing.plan.bolt(id);
        if !bolt.is_some_and(Bolt::is_open) {
            return Err(Unasked::Over(DROPPED.to_owned()));
        }
        let waits = new_work::wait(&self.new_work);
        Err(Unasked::Over(waits.unwrap_or_else(|| NOT_DUE.to_owned())))
    }

    /// Writes the start of the next try of the bolt `id`, from `branch`, which
    /// the rules judge at the head of the store.
    async fn write_start(&self, host: &Host, id: &str, branch: &str) -> Result<(), Unasked> {
        let attempt = self.standing.bolt_tries(id).len() + 1;
        let start = json!({
            "work": {"type": "bolt", "id": id},
            "launch": launch_id(&self.drive, WorkType::Bolt, id, attempt),
            "attempt": attempt,
            "branch": branch,
            "at": moment((host.clock)()),
        });
        let start = Event::write(v1::WorkAttemptStarted::NAME, start);
        let start = start.map_err(|why| Unasked::Fails(why.to_string()))?;
        let written = host.store.write(&start).await;
        written.map_err(|error| Unasked::Fails(unwritten(&words_of(error))))?;
        Ok(())
    }

    /// Reads the plan again, as it stands right before flume is asked for
    /// work: another command writes to the store beside a run, and the drive can have
    /// begun to join a cloud. Boom is asked, with
    /// the store shut, for each version that a unit queued since then names, and
    /// the plan is read once more after it.
    async fn read_again(&mut self, host: &Host) -> Result<(), String> {
        loop {
            let read = host.store.reading(|reading| reading.plan()).await?;
            (self.standing, self.runs) = read;
            self.new_work = host.new_work();
            self.amended();
            let mut named = amendments::named_by_queued(&self.standing);
            named.retain(|claim| !self.has_asked(claim));
            if named.is_empty() {
                self.ask_what_stands(&*host.run);
                return Ok(());
            }
            self.ask_boom(&*host.run, named);
        }
    }

    /// Why nothing is asked of flume for `unit`, which was due as an earlier
    /// read of the plan gave it, now that the plan stands as it does; none
    /// where it is due as it was. `places` is what is known of the bolts.
    fn passed_over(&self, host: &Host, unit: &Unit, places: &[BoltPlace]) -> Option<String> {
        let Some(now) = self.standing.plan.unit(&unit.id) else {
            return Some(DROPPED.to_owned());
        };
        let before = "before flume was asked for it";
        Some(match now.state {
            UnitState::Dropped => DROPPED.to_owned(),
            UnitState::Queued if now.bolt != unit.bolt => {
                let bolt = now.bolt.as_deref();
                let bolt = bolt.and_then(|bolt| self.standing.plan.bolt(bolt));
                let to = bolt.map_or("out of its bolt".to_owned(), |bolt| {
                    format!("to the bolt {}", bolt.name)
                });
                format!("it was moved {to} {before}, so a later pass starts it there")
            }
            UnitState::Queued if now != unit => {
                format!("it was changed in the plan {before}, so a later pass starts it as it stands now")
            }
            UnitState::Queued => {
                let is_due = self.due(places).contains(&Due::StartUnit(unit.id.clone()));
                let why = self.why_waits(host, now);
                return why.or_else(|| (!is_due).then(|| NOT_DUE.to_owned()));
            }
            state => format!("the plan holds it as {} {before}", state_words(state)),
        })
    }

    /// The started units whose start names a launch that flume's store, whose
    /// places are `known`, does not hold: a pass stopped before flume had it, or
    /// flume did not take it.
    fn unasked(&self, known: &Places) -> Vec<Unit> {
        let units = self.standing.plan.units.iter().filter(|unit| {
            let started = self.runs.started.get(&unit.id);
            let launch = started.and_then(|started| started.launch.as_ref());
            launch.is_some_and(|launch| !known.holds(launch))
        });
        units.cloned().collect()
    }

    /// Asks flume again for each launch that the plan names and flume does not
    /// hold, by the same id, so that flume makes one place of it
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated). Then it
    /// starts each unit that is due by `next`, and asks flume for its launch
    /// once the plan holds that start. It names in `pass` each that it did not
    /// start, or that nobody knows flume refused, with why, and gives each that
    /// flume refused, for whatever reason. `places` is what is known of the
    /// bolts.
    async fn launch(
        &mut self,
        mut asking: Asking<'_>,
        (next, places): (&[Due], &[BoltPlace]),
        pass: &mut Pass,
    ) -> Asked {
        let mut asked = Asked::default();
        for unit in &self.unasked(asking.known) {
            match asking.gathers(self, unit) {
                Ok(given) => self.ask(&asking, unit, given, &mut asked, pass).await,
                Err(why) => pass.not_started.push((Named::of(unit), why)),
            }
        }
        let units = next.iter().filter_map(|next| match next {
            Due::StartUnit(unit) => self.standing.plan.unit(unit).cloned(),
            _ => None,
        });
        let units: Vec<Unit> = units.collect();
        for unit in &units {
            // What other programs give of it comes before the read of the
            // plan, since they can take their time.
            let branch = asking.branch(&self.standing, unit);
            let given = branch.and_then(|branch| Ok((branch, asking.gathers(self, unit)?)));
            let started = match given {
                Ok((branch, given)) => {
                    // Last of what other programs give, since a member can accept a
                    // newer version while flume makes an earlier launch.
                    let named = unit.claims.iter().cloned().collect();
                    self.ask_boom(&*asking.host.run, named);
                    let started = self.start(asking.host, unit, &branch, places).await;
                    started.map(|()| given)
                }
                Err(why) => Err(why),
            };
            match started {
                Ok(given) => {
                    pass.events += 1;
                    self.ask(&asking, unit, given, &mut asked, pass).await;
                }
                Err(why) => pass.not_started.push((Named::of(unit), why)),
            }
        }
        asked
    }

    /// Writes the start of the next try of `unit`, from `branch`, by the plan
    /// as it stands now, or says why there is none: the unit was dropped,
    /// moved or changed since it was due, or the store did not take it
    /// (a-unit-starts-in-the-plan-before-its-launch-is-asked-for).
    async fn start(
        &mut self,
        host: &Host,
        unit: &Unit,
        branch: &str,
        places: &[BoltPlace],
    ) -> Result<(), String> {
        let read = self.read_again(host).await;
        read.map_err(|why| unread_plan(&why))?;
        if let Some(why) = self.passed_over(host, unit, places) {
            return Err(why);
        }
        let attempt = self.standing.tries(&unit.id).len() + 1;
        let start = UnitRun {
            name: v1::WorkAttemptStarted::NAME,
            args: json!({
                "work": {"type": "unit", "id": unit.id},
                "launch": launch_id(&self.drive, WorkType::Unit, &unit.id, attempt),
                "attempt": attempt,
                "branch": branch,
                "at": moment((host.clock)()),
            }),
        };
        let event = Event::write(start.name, start.args.clone()).map_err(|why| why.to_string())?;
        let written = host.store.write(&event).await;
        written.map_err(|error| unwritten(&words_of(error)))?;
        self.judged(start).map(|_| ())
    }

    /// Asks flume for the launch of the started unit `unit` by the id and from
    /// the branch that its start holds, with what the plan says of it now and
    /// `given`, what other programs gave.
    async fn ask(
        &mut self,
        asking: &Asking<'_>,
        unit: &Unit,
        (folder, take_up): (PathBuf, Option<String>),
        asked: &mut Asked,
        pass: &mut Pass,
    ) {
        if let Err(why) = self.read_again(asking.host).await {
            pass.not_started.push((Named::of(unit), unread_plan(&why)));
            return;
        }
        let held = self.standing.plan.unit(&unit.id);
        let Some((unit, started)) = held.zip(self.runs.started.get(&unit.id)) else {
            pass.not_started.push((Named::of(unit), NOT_DUE.to_owned()));
            return;
        };
        let serves = asking
            .intents
            .of_unit(&self.standing, &unit.id, &unit.claims);
        let serves = serves.for_a_brief();
        let launch = Launch {
            priority: asking.host.priority,
            take_up,
            ..launch_of(
                &self.standing,
                (unit, started),
                serves.as_deref(),
                &self.drive,
                folder,
                asking.recipient,
            )
        };
        asked.any = true;
        match flume::launch(&*asking.host.run, &launch) {
            Ok(place) => {
                asked.no_priority = asked.no_priority.take().or(place.no_priority);
                pass.took(unit, started, None);
            }
            Err(why) if why.is_refusal => asked.refused.push((Named::of(unit), why.words)),
            Err(why) => pass.not_started.push((Named::of(unit), why.words)),
        }
    }

    /// The head of the branch that flume kept of the tries of `unit`: the
    /// one that the newest end gave, else that of the branch of its last
    /// place in the clone at `folder`.
    fn kept(&self, run: &dyn Run, places: &Places, unit: &Unit, folder: &Path) -> Option<String> {
        let tries = self.standing.tries(&unit.id).iter().rev();
        let given = tries.filter_map(|each| each.head.clone()).next();
        given.or_else(|| {
            let mut earlier = self.runs.earlier.iter().rev();
            let (_, ran) = earlier.find(|(id, _)| *id == unit.id)?;
            commits::head(run, folder, places.branch_of(ran)?)
        })
    }

    /// The head of the branch of `bolt`, where a try before the next one made
    /// it, or none. The clone at `folder` comes first, since a unit can land on
    /// the branch after the bolt's place ended, and then the last try's end.
    /// Where no try made a place, a branch that stands is another's, and flume
    /// refuses the launch for it.
    fn kept_of_bolt(
        &self,
        run: &dyn Run,
        places: &Places,
        bolt: &Bolt,
        folder: &Path,
    ) -> Option<String> {
        let tries = self.standing.bolt_tries(&bolt.bolt);
        let made_a_place = |launch: &str| {
            !matches!(
                places.of_launch(launch),
                OfLaunch::NotHeld
                    | OfLaunch::CameBack {
                        outcome: TryEnd::Refused,
                        ..
                    }
            )
        };
        if !tries.iter().any(|each| made_a_place(&each.launch)) {
            return None;
        }
        let head = commits::head(run, folder, &branch(&bolt.name));
        head.or_else(|| tries.last()?.head.clone())
    }
}

/// A run to write: its event's name and arguments.
pub(super) struct UnitRun {
    pub(super) name: &'static str,
    pub(super) args: Value,
}

/// The end `end` of the launch `launch` of the work `kind` and `id` that merged
/// nothing, by flume's record `number`, or by a refusal or a member's cancel, of
/// which flume holds no record. flume's words are cleaned here, so that the store takes each end and the
/// plan in memory says the same. A reason of no characters is no words.
pub(super) fn finished(
    (kind, id): (WorkType, &str),
    launch: &str,
    outcome: impl Into<Value>,
    number: impl Into<Option<i64>>,
    end: &End,
) -> UnitRun {
    let words = end.reason.as_deref().map(flume::recorded);
    UnitRun {
        name: v1::WorkAttemptFinished::NAME,
        args: json!({
            "work": {"type": kind, "id": id},
            "launch": launch,
            "outcome": outcome.into(),
            "branch": null,
            "revision": null,
            "words": words.filter(|words| !words.is_empty()),
            "head": end.head,
            "seq": number.into(),
            "at": end.ended_at,
        }),
    }
}

/// The end of a launch that flume refused in `words`, at the moment `at`.
fn refusal(words: String, at: String) -> End {
    End {
        outcome: "refused".to_owned(),
        commit: None,
        ended_at: at,
        reason: Some(words),
        head: None,
    }
}

/// What Rollway asks of flume to run `unit`, by the launch and from the branch
/// that its start `started` names, which `serves` its intents where Boom gave
/// them, on `drive`, in its repository's clone at `folder`, whose place's ends
/// go to `recipient`.
fn launch_of(
    standing: &Standing,
    (unit, started): (&Unit, &Started),
    serves: Option<&[Serves]>,
    drive: &str,
    folder: PathBuf,
    recipient: Option<&str>,
) -> Launch {
    let mut rules: Vec<String> = Vec::new();
    for claim in &unit.claims {
        // flume refuses a launch that names one rule twice.
        if !rules.contains(claim) {
            rules.push(claim.clone());
        }
    }
    Launch {
        drive: drive.to_owned(),
        repository: folder,
        kind: unit.kind.clone(),
        name: unit.name.clone(),
        title: Some(lands_under(&title_of(&unit.words, &unit.name), &unit.name)),
        base: Some(started.branch.clone()),
        rules,
        brief: unit_brief(standing, unit, drive, serves),
        recipient: recipient.map(str::to_owned),
        take_up: None,
        id: started.launch.clone(),
        priority: None,
    }
}

/// What a person does about the started unit `unit`, whose place ended in a
/// way that no run holds, with the command where its claims give one.
fn todo(host: &Host, standing: &Standing, unit: &Named) -> String {
    let claims = standing.plan.unit(&unit.unit).map(|unit| &unit.claims[..]);
    let (by, command) = match claims {
        Some(claims @ [_, ..]) => (
            "ask for",
            format!("ask {} {}", unit.repository, claims.join(" ")),
        ),
        _ => ("propose", "propose <draft>".to_owned()),
    };
    format!(
        "; it stays started and nothing that waits for it starts, so {by} its work again under another name: {}",
        next_command(host, &format!("rollway {command}"))
    )
}

/// What a pass did.
#[derive(Default)]
pub(super) struct Pass {
    /// Each unit that a written run moved, in flume's order.
    pub(super) moved: Vec<Moved>,
    /// Each unit that flume did not start, with why.
    pub(super) not_started: Vec<(Named, String)>,
    pub(super) unrecorded: Vec<Unrecorded>,
    /// Each unit whose launch flume took from this pass, by its id.
    pub(super) launched: Vec<String>,
    /// What changed of each bolt, by its id, with how many units had moved
    /// before it.
    pub(super) bolts: Vec<(usize, String, Change)>,
    /// Each amendment that no place had taken, with what became of it.
    pub(super) amendments: Vec<Judged>,
    /// How many events it wrote to Rollway's store.
    pub(super) events: u64,
}

impl Pass {
    fn of_bolt(&mut self, bolt: &str, change: Change) {
        self.bolts.push((self.moved.len(), bolt.to_owned(), change));
    }

    /// Ends the pass: names each bolt that waits for the person or that flume
    /// refused.
    fn end(&mut self, host: &Host, bolts: &Bolts, plan: &Plan, places: &[BoltPlace]) {
        let standing = &plan.standing;
        for (id, change) in &bolts.refused {
            self.of_bolt(id, change.clone());
        }
        for ended in self.unrecorded.iter_mut().filter(|each| each.is_end) {
            ended.why.push_str(&todo(host, standing, &ended.unit));
        }
        for place in places {
            let bolt = standing.plan.bolt(&place.bolt);
            if let Some(bolt) = bolt.filter(|bolt| waits_for_approval(&standing.plan, bolt, place))
            {
                let head = place.head_commit.as_deref();
                self.of_bolt(&bolt.bolt, approval_awaited(host, bolts, bolt, head));
            }
        }
    }

    /// Takes `unit` as started by `started`, whose launch flume took from this
    /// pass, as its record `number` where that was read.
    fn took(&mut self, unit: &Unit, started: &Started, number: Option<i64>) {
        self.launched.push(unit.id.clone());
        self.moved.push(Moved {
            unit: Named::of(unit),
            state: UnitState::Started,
            number,
            branch: Some(started.branch.clone()),
            commit: None,
            launch: started.launch.clone(),
        });
    }

    /// Gives each start of the pass the number of its launch in `records`,
    /// what flume's store holds since the launches. A unit of `plan` whose
    /// launch it holds, though flume's answer to the ask did not read, is
    /// started too.
    fn numbered(&mut self, plan: &Plan, records: &[Record]) {
        for record in records {
            let launch = match &record.fact {
                Fact::Launch(launch) => &launch.launch_id,
                Fact::Unread { launch_id, .. } => launch_id,
                Fact::End(_) => continue,
            };
            let mut started = plan.runs.started.iter();
            let of = started.find(|(_, started)| launch.is_some() && started.launch == *launch);
            let Some((id, started)) = of else { continue };
            let is_start =
                |run: &&mut Moved| run.unit.unit == *id && run.state == UnitState::Started;
            if let Some(run) = self.moved.iter_mut().find(is_start) {
                run.number = Some(record.number);
                continue;
            }
            let count = self.not_started.len();
            self.not_started.retain(|(unit, _)| unit.unit != *id);
            let unit = plan.standing.plan.unit(id);
            if let Some(unit) = unit.filter(|_| self.not_started.len() < count) {
                self.took(unit, started, Some(record.number));
            }
        }
    }

    /// Says that each bolt of `plan` started whose launch flume's store holds
    /// now, though flume's answer to the ask did not read.
    fn found(&mut self, bolts: &mut Bolts, plan: &Plan) {
        for (id, started) in &plan.runs.bolts {
            let is_unread = |change: &Change| change.change == What::NotStarted;
            let launch = started.launch.as_deref();
            if bolts.refused.get(id).is_some_and(is_unread)
                && launch.is_some_and(|launch| bolts.places.holds(launch))
            {
                bolts.refused.remove(id);
                let bolt = plan.standing.plan.bolt(id);
                let change = bolt.map(|bolt| started_from(bolt, started));
                change
                    .into_iter()
                    .for_each(|change| self.of_bolt(id, change));
            }
        }
    }

    /// Takes what one read gave, once its runs are written.
    fn wrote(&mut self, taken: Taken) {
        self.events += taken.events.len() as u64;
        self.moved.extend(taken.moved);
        self.unrecorded.extend(taken.unrecorded);
    }

    /// Takes what one read gave, whose runs were not written because of
    /// `why`.
    fn lost(&mut self, taken: Taken, why: &str) {
        self.unrecorded.extend(taken.unrecorded);
        self.unrecorded
            .extend(taken.moved.into_iter().map(|run| Unrecorded {
                unit: run.unit,
                number: run.number,
                why: format!("{why}{}", run.number.map_or(ASKS_AGAIN, |_| NEXT)),
                is_end: false,
            }));
    }

    /// The pass's answer over `standing`, the plan as it leaves it: each unit
    /// that came back first and then each bolt that did, then a line for each unit and each record, and
    /// each as JSON in the list of its kind.
    fn answer(&self, host: &Host, standing: &Standing) -> Answer {
        let mut text = String::new();
        let mut json = json!({});
        let back = back::units(host, standing).into_iter();
        let back = back.chain(back::bolts(host, standing));
        let back = back.map(|(_, change)| change.answer());
        let mut listed = Vec::new();
        let mut came_back = Vec::new();
        for answer in back {
            came_back.extend(answer.pages);
            listed.push(answer.json);
        }
        json["came_back"] = Value::Array(listed);
        for (key, state) in [
            ("merged", UnitState::Merged),
            ("started", UnitState::Started),
        ] {
            let runs = self.moved.iter().filter(|run| run.state == state);
            let mut listed = Vec::new();
            for run in runs {
                let Moved { unit, number, .. } = run;
                let record = record_words(*number);
                let words = run.words();
                let said = words.map_or_else(String::new, |words| format!(": {words}"));
                text.push_str(&format!(
                    "{key} {} {}{record}{said}\n",
                    unit.repository, unit.name
                ));
                let mut more = json!({ "number": number });
                if let Some(words) = words {
                    more["words"] = json!(words);
                }
                listed.push(unit.json(more));
            }
            json[key] = Value::Array(listed);
        }
        let mut listed = Vec::new();
        for (unit, why) in &self.not_started {
            text.push_str(&format!(
                "not started {} {}: {}\n",
                unit.repository,
                unit.name,
                flume::plainly(why)
            ));
            listed.push(unit.json(json!({ "why": why })));
        }
        json["not_started"] = Value::Array(listed);
        let mut listed = Vec::new();
        for Unrecorded {
            unit, number, why, ..
        } in &self.unrecorded
        {
            let record = number.map_or_else(String::new, |at| format!(", flume's record {at}"));
            text.push_str(&format!(
                "not recorded {} {}{record}: {}\n",
                unit.repository,
                unit.name,
                flume::plainly(why)
            ));
            listed.push(unit.json(json!({ "number": number, "why": why })));
        }
        json["unrecorded"] = Value::Array(listed);
        for each in &self.amendments {
            let Named {
                repository, name, ..
            } = &each.unit;
            let of = format!("{repository} {name}");
            let (word, told) = (each.word(), each.told());
            text.push_str(&format!("{word} {}: {told}\n", of.trim_start()));
        }
        let listed = self.amendments.iter().map(Judged::json);
        json["amendments"] = Value::Array(listed.collect());
        let slow = |change: &Change| {
            let words = change.words.as_deref();
            change.change == What::NotRead && words.is_some_and(flume::is_slow)
        };
        if self.bolts.iter().any(|(_, _, change)| slow(change)) {
            text.push_str(&format!("{SLOW_WORK}\n"));
        }
        if text.is_empty() && came_back.is_empty() && self.bolts.is_empty() {
            text.push_str(
                "nothing to do: no unit's turn has come, and flume's store holds nothing new of the plan",
            );
        }
        let mut answer = Answer::new(pages::plain(&text), json!(null));
        answer.pages.splice(0..0, came_back);
        let mut listed = Vec::new();
        for (_, _, change) in &self.bolts {
            listed.push(json!(change));
            if !slow(change) {
                let words = change.words.as_deref().map(flume::plainly);
                let change = Change {
                    words,
                    ..change.clone()
                };
                answer.pages.extend(change.answer().pages);
            }
        }
        json["bolts"] = Value::Array(listed);
        answer.json = json;
        answer
    }
}

/// The record `number` that a run was read from, after its unit.
fn record_words(number: Option<i64>) -> String {
    number.map_or_else(String::new, |number| {
        format!(", from flume's record {number}")
    })
}

#[cfg(test)]
pub(super) mod tests {
    use std::io;
    use std::sync::{Arc, Mutex};

    use rollway_rules::records::Launched;
    use rollway_rules::{BoltState, NewWork};
    use weir_resident::children::{Call, Ended};
    use weir_resident::kit::{self, Kit, Setup};

    use super::scripts::{launch_of_unit, starts};
    use super::*;
    use crate::commands::follow::world::{under_test, works, Step, World};
    use crate::commands::support::{
        self, approved, id, joining, logged, made_bolt, new_work, no_bolt, not_known, CLAIM,
        ROLLWAY,
    };

    /// A moment after the tests' units entered the plan.
    pub(super) const LATER: &str = "2026-12-12T10:00:00Z";

    /// The bolt `0xb0 + n` of `ROLLWAY`, open, named `name`.
    pub(in crate::commands) fn bolt(n: u8, name: &str) -> Bolt {
        Bolt {
            bolt: id(0xb0 + n),
            repository: ROLLWAY.into(),
            name: name.into(),
            goal: format!("The goal of {name}."),
            state: BoltState::Open,
            policy: None,
            approvals: Vec::new(),
            came_back: false,
            placed_by_member: false,
            started: false,
            entered_event: 0,
        }
    }

    /// The queued unit `0xc0 + n` of `ROLLWAY` named `name`, in the bolt
    /// `0xb0 + bolt` or in none, that waits for the units `waits`.
    pub(in crate::commands) fn unit(n: u8, bolt: Option<u8>, name: &str, waits: &[u8]) -> Unit {
        Unit {
            id: id(0xc0 + n),
            repository: ROLLWAY.into(),
            bolt: bolt.map(|bolt| id(0xb0 + bolt)),
            name: name.into(),
            kind: if bolt.is_some() { "change" } else { "chore" }.into(),
            words: format!("The words of {name}."),
            points: 3,
            claims: vec![CLAIM.into()],
            waits: waits
                .iter()
                .map(|wait| rollway_rules::Wait::merged(id(0xc0 + wait)))
                .collect(),
            state: UnitState::Queued,
            waits_set: 0,
            entered_event: 0,
        }
    }

    /// The plan of `bolts` in their line and `units`, with no
    /// run of any.
    pub(in crate::commands) fn plan(bolts: Vec<Bolt>, units: Vec<Unit>) -> Plan {
        let mut standing = Standing::default();
        standing.plan.lines.insert(
            ROLLWAY.into(),
            bolts.iter().map(|bolt| bolt.bolt.clone()).collect(),
        );
        standing.plan.bolts = bolts;
        standing.plan.units = units;
        Plan {
            drive: "local".into(),
            standing,
            runs: Runs::default(),
            new_work: NewWork::Starts,
            refused: BTreeSet::new(),
            in_force: None,
            stands_for: BTreeMap::new(),
        }
    }

    /// The place `n`.
    pub(super) fn place(n: u8) -> String {
        id(0xf0 + n)
    }

    /// The launch, as number `number`, of the place `n` for the change named
    /// `name` of `ROLLWAY` from `base`.
    pub(super) fn a_launch(number: i64, n: u8, name: &str, base: &str) -> Record {
        Record {
            number,
            place: place(n),
            fact: Fact::Launch(Launched {
                name: name.into(),
                kind: "flume/change@5".into(),
                repository: Some(ROLLWAY.into()),
                branch: None,
                base: base.into(),
                launched_at: LATER.into(),
                priority: None,
                launch_id: None,
            }),
        }
    }

    /// The end, as number `number`, of the place `n` with `outcome`, at the
    /// commit `a` 40 times where it landed.
    pub(super) fn an_end(number: i64, n: u8, outcome: &str) -> Record {
        Record {
            number,
            place: place(n),
            fact: Fact::End(End {
                outcome: outcome.into(),
                commit: (outcome == "landed").then(|| "a".repeat(40)),
                ended_at: "2026-12-12T11:00:00Z".into(),
                reason: None,
                head: None,
            }),
        }
    }

    /// The host of a test over the kit's store and a made-up flume, whose drive says
    /// `first` of new work until the test changes it.
    fn on_a_world(kit: &Kit, first: NewWork) -> (Host, World, Arc<Mutex<NewWork>>) {
        let mut host = support::host(kit, "");
        let world = World::default();
        host.run = Box::new(world.clone());
        let says = new_work(&mut host, first);
        (host, world, says)
    }

    /// The name of each unit that `answer` says did not start, with why.
    fn not_started(answer: &Answer) -> Vec<(&str, &str)> {
        fn of<'a>(each: &'a Value, field: &str) -> &'a str {
            each[field].as_str().unwrap()
        }
        let listed = answer.json["not_started"].as_array().unwrap().iter();
        listed
            .map(|each| (of(each, "name"), of(each, "why")))
            .collect()
    }

    const FOR_THE_JOIN: &str = "waits for this drive to join a cloud";

    /// A queued unit of a bolt that never started and one in none: neither starts, nor
    /// does the bolt, and the pass names each unit with the join.
    #[test]
    fn joining_holds_back_what_never_started() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = on_a_world(&kit, joining());
            let bolt = id(0xb1);
            let units = [
                support::unit(&id(0xc1), Some(&bolt), "first", &[]),
                no_bolt(&id(0xc2), "tidy"),
            ];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let before = logged(&kit).await;

            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(
                not_started(&answer),
                [("first", FOR_THE_JOIN), ("tidy", FOR_THE_JOIN)]
            );
            let text = answer.text();
            for name in ["first", "tidy"] {
                let line = format!("not started {ROLLWAY} {name}: {FOR_THE_JOIN}");
                assert_eq!(text.matches(&line).count(), 1, "{text}");
            }
            assert_eq!(world.launched(), Vec::<String>::new());
            assert_eq!(logged(&kit).await, before);
        });
    }

    /// A flume whose drive begins to join a cloud once it took the launch of `name`.
    struct JoinsAt {
        world: World,
        name: &'static str,
        says: Arc<Mutex<NewWork>>,
    }

    impl Run for JoinsAt {
        fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
            let arguments: Vec<_> = call
                .command()
                .get_args()
                .map(|each| each.to_owned())
                .collect();
            let ended = self.world.output(call, halt);
            if arguments[0] == "launch" && arguments.iter().any(|each| each == self.name) {
                *self.says.lock().unwrap() = joining();
            }
            ended
        }
    }

    #[test]
    fn joining_that_begins_during_a_pass() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, says) = on_a_world(&kit, NewWork::Starts);
            host.run = Box::new(JoinsAt {
                world: world.clone(),
                name: "tidy",
                says,
            });
            let units = [no_bolt(&id(0xc1), "tidy"), no_bolt(&id(0xc2), "later")];
            approved(&host, id(0xa1), &[], &units).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(world.launched(), ["chore--tidy"]);
            assert_eq!(not_started(&answer), [("later", FOR_THE_JOIN)]);
        });
    }

    /// A join that begins once a bolt was launched holds back the bolt after it, whose
    /// unit then says the join too.
    #[test]
    fn joining_that_begins_between_two_bolts() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, says) = on_a_world(&kit, NewWork::Starts);
            host.run = Box::new(JoinsAt {
                world: world.clone(),
                name: "one-bolt",
                says,
            });
            let (one, other) = (id(0xb1), id(0xb2));
            let bolts = [made_bolt(&one, "one-bolt"), made_bolt(&other, "other-bolt")];
            let units = [
                support::unit(&id(0xc1), Some(&one), "first", &[]),
                support::unit(&id(0xc2), Some(&other), "second", &[]),
            ];
            approved(&host, id(0xa1), &bolts, &units).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(world.launched(), ["bolt--one-bolt"]);
            assert_eq!(
                not_started(&answer),
                [("first", FOR_THE_JOIN), ("second", FOR_THE_JOIN)]
            );
            let bolts = answer.json["bolts"].to_string();
            assert!(!bolts.contains(NOT_DUE), "{bolts}");
        });
    }

    #[test]
    fn joining_that_nobody_knows_of() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, says) = on_a_world(&kit, NewWork::Starts);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.goes("chore--tidy", &[works(1)]);
            run(&mut host, None).await.unwrap();
            approved(&host, id(0xa2), &[], &[no_bolt(&id(0xc2), "later")]).await;

            *says.lock().unwrap() = not_known();
            let answer = run(&mut host, None).await.unwrap();
            let why = "waits until it is known whether this drive is joining a cloud: \
                       host.toml does not read";
            assert_eq!(not_started(&answer), [("later", why)]);
            assert_eq!(world.launched(), ["chore--tidy"]);
            let (standing, _) = host.store.read().await.unwrap();
            let state = |n: u8| standing.plan.unit(&id(0xc0 + n)).unwrap().state;
            assert_eq!(
                (state(1), state(2)),
                (UnitState::Started, UnitState::Queued)
            );
        });
    }

    /// A start that the plan holds is work under way, so flume is asked for its launch
    /// by its id.
    #[test]
    fn joining_leaves_a_start_that_flume_never_had() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world, _) = on_a_world(&kit, joining());
            let units = [no_bolt(&id(0xc1), "tidy"), no_bolt(&id(0xc2), "later")];
            approved(&host, id(0xa1), &[], &units).await;
            starts(&host, 1, "main").await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(world.launched(), ["chore--tidy"]);
            let launch = &world.calls("launch")[0];
            let id = launch.iter().position(|each| each == "--id").unwrap();
            assert_eq!(launch[id + 1], launch_of_unit(1, 1));
            assert_eq!(not_started(&answer), [("later", FOR_THE_JOIN)]);
        });
    }

    /// A unit that joins a bolt whose merge is asked for takes the ask back at any other
    /// time. During a join the merge goes on, and the bolt lands without the unit.
    #[test]
    fn joining_takes_no_merge_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = under_test(&kit, true).await;
            new_work(&mut host, joining());
            let asked = world.calls("merge");
            assert_eq!(asked.len(), 1);
            let second = support::unit(&id(0xc2), Some(&id(0xb1)), "second", &[]);
            approved(&host, id(0xa2), &[], &[second]).await;
            let before = logged(&kit).await;

            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(not_started(&answer), [("second", FOR_THE_JOIN)]);
            assert_eq!(world.calls("merge"), asked);
            assert_eq!(world.calls("withdraw").len(), 0);
            assert_eq!(logged(&kit).await, before);

            world.goes(
                "bolt--the-bolt",
                &[Step::Lands("cccccccccccccccccccccccccccccccccccccccc")],
            );
            let _ = crate::flume::status(&world, "/clones/rollway".as_ref(), "bolt--the-bolt");
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(not_started(&answer), [("second", LANDED)]);
            let (standing, _) = host.store.read().await.unwrap();
            let bolt = standing.plan.bolt(&id(0xb1)).unwrap();
            assert_eq!(bolt.state, BoltState::Closed);
        });
    }
}

/// What a unit's launch asks of flume.
#[cfg(test)]
mod launches {
    use super::tests::{bolt, plan, unit};
    use super::*;
    use crate::commands::support::{self, id, CLAIM, PLACE};
    use rollway_rules::Newest;
    use weir_resident::kit::{self, Setup};

    /// Has the unit 1 of `plan` be tried again after a try that had an amendment.
    fn amended_before(plan: &mut Plan) {
        let launch = launch_id("local", WorkType::Unit, &id(0xc1), 1);
        let ended = json!({
            "launch": launch, "outcome": "dropped", "words": null, "head": null, "asked": null,
        });
        let ended = serde_json::from_value(ended).unwrap();
        plan.standing.tries.insert(id(0xc1), vec![ended]);
        let amended = json!({
            "unit": id(0xc1), "launch": launch, "host": null, "at": super::tests::LATER,
            "amendment": {
                "id": id(0x61), "follows": null, "made_by": PLACE,
                "claims": [{"claim": "a-newer-rule@222222222222", "replaces": CLAIM}],
                "words": "The new words.", "change": "What to change.",
            },
        });
        plan.runs.amended = vec![serde_json::from_value(amended).unwrap()];
        plan.amended();
    }

    /// Has the pass of `plan` know that another version took the place of the unit 1's.
    fn replaced_since(plan: &mut Plan) {
        let newest = Newest {
            claim: CLAIM.to_owned(),
            in_force: Some("rollway-keeps-the-plan@222222222222".to_owned()),
            deprecated: false,
        };
        plan.in_force = Some(InForce {
            newest: vec![newest],
            ..InForce::default()
        });
        plan.amended();
    }

    /// Has Boom not give the pass of `plan` what is in force of the unit 1's rule.
    fn not_given(plan: &mut Plan) {
        plan.in_force = Some(InForce {
            unread: BTreeMap::from([(CLAIM.to_owned(), "boom does not run".to_owned())]),
            ..InForce::default()
        });
        plan.amended();
    }

    fn launch(plan: &Plan, unit: &Unit) -> Launch {
        let folder = PathBuf::from("/clones/rollway");
        let started = Started {
            launch: Some("lch-1".into()),
            place: None,
            branch: base(&plan.standing, unit).unwrap_or_else(|| "trunk".into()),
        };
        launch_of(&plan.standing, (unit, &started), None, "d1", folder, None)
    }

    /// A bolt's unit starts from the bolt's branch, and no field but that
    /// and the brief holds the bolt's name, and none its id.
    #[test]
    fn the_launch_of_a_bolts_unit() {
        let plan = plan(
            vec![bolt(1, "the-bolt")],
            vec![unit(1, Some(1), "first", &[])],
        );
        let asked = launch(&plan, &plan.standing.plan.units[0]);
        assert_eq!(asked.base.as_deref(), Some("bolt/the-bolt"));
        assert_eq!(
            asked.brief,
            unit_brief(&plan.standing, &plan.standing.plan.units[0], "d1", None)
        );
        assert!(!format!("{asked:?}").contains(&id(0xb1)), "{asked:?}");
        let rest = Launch {
            base: None,
            brief: String::new(),
            ..asked
        };
        assert_eq!(
            rest,
            Launch {
                drive: "d1".into(),
                repository: "/clones/rollway".into(),
                kind: "change".into(),
                name: "first".into(),
                title: Some("first".into()),
                rules: vec![CLAIM.into()],
                id: Some("lch-1".into()),
                ..Launch::default()
            }
        );
    }

    /// The launch of a unit gives the title that its words open with, with no
    /// path of the computer, else its name in plain words.
    #[test]
    fn the_title_of_a_units_launch() {
        let of = |words: &str| {
            let mut held = unit(1, None, "greet-a-friend", &[]);
            held.words = words.to_owned();
            let plan = plan(Vec::new(), vec![held]);
            launch(&plan, &plan.standing.plan.units[0]).title.unwrap()
        };
        assert_eq!(of("Rollway greets\n\nThe rest."), "Rollway greets");
        assert_eq!(of("fix: it greets\n\nThe rest."), "fix: it greets");
        assert_eq!(of("Words with no title."), "greet a friend");
        let named = "Fix /Users/ada/notes.md and ~/plans/a.md\n\nThe rest.";
        assert_eq!(of(named), "Fix <path> and <path>");
    }

    /// The launch of a unit names each claim of that unit once, in the
    /// unit's order, and no claim of another unit of its bolt.
    #[test]
    fn the_rules_of_a_units_launch() {
        const B: &str = "b-rule@0123456789ab";
        const A: &str = "a-rule@ba9876543210";
        let of = |claims: &[&str]| {
            let mut held = unit(1, Some(1), "first", &[]);
            held.claims = claims.iter().map(|&claim| claim.to_owned()).collect();
            let other = unit(2, Some(1), "second", &[]);
            let plan = plan(vec![bolt(1, "the-bolt")], vec![held, other]);
            launch(&plan, &plan.standing.plan.units[0])
        };
        let two = of(&[B, A]);
        assert_eq!(two.rules, [B, A]);
        assert!(
            two.brief.contains(B) && two.brief.contains(A),
            "{}",
            two.brief
        );
        assert_eq!(of(&[B, A, B]).rules, [B, A]);
        assert_eq!(of(&[]).rules, [""; 0]);
    }

    /// What a plan that changed since a pass read it says of a unit that was
    /// due: nothing where it is due as it was, and else why nothing is asked
    /// of flume for it.
    #[test]
    fn a_unit_that_is_due_no_more() {
        type Change = fn(&mut Plan);
        let cases: [(Change, Option<&str>); 9] = [
            (|_| {}, None),
            (
                |plan| plan.standing.plan.units[0].state = UnitState::Dropped,
                Some("it was dropped from the plan"),
            ),
            (
                |plan| plan.standing.plan.units[0].bolt = Some(id(0xb2)),
                Some("it was moved to the bolt other-bolt"),
            ),
            (
                |plan| plan.standing.plan.units[0].words = "Other words.".into(),
                Some("it was changed in the plan"),
            ),
            (
                |plan| plan.standing.plan.bolts[0].came_back = true,
                Some("the plan changed before"),
            ),
            (
                |plan| plan.standing.plan.units[0].state = UnitState::Started,
                Some("the plan holds it as started"),
            ),
            (amended_before, Some(amendments::WAITS_FOR_PLANNING)),
            (replaced_since, Some(amendments::WAITS_FOR_PLANNING)),
            (not_given, Some(amendments::WAITS_FOR_BOOM)),
        ];
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            for (changes, why) in cases {
                let bolts = vec![bolt(1, "the-bolt"), bolt(2, "other-bolt")];
                let mut plan = plan(bolts, vec![unit(1, Some(1), "first", &[])]);
                let places = [1, 2].map(|n| BoltPlace {
                    bolt: id(0xb0 + n),
                    stage: BoltStage::BranchCreated,
                    head_commit: None,
                });
                let read = plan.standing.plan.units[0].clone();
                changes(&mut plan);
                let said = plan.passed_over(&host, &read, &places);
                match why {
                    None => assert_eq!(said, None),
                    Some(why) => assert!(said.as_ref().unwrap().starts_with(why), "{said:?}"),
                }
            }
        });
    }

    /// The launch of a unit with no bolt names the branch that its start holds.
    #[test]
    fn the_launch_of_a_unit_with_no_bolt() {
        let plan = plan(Vec::new(), vec![unit(1, None, "tidy", &[])]);
        let asked = launch(&plan, &plan.standing.plan.units[0]);
        assert_eq!(asked.base.as_deref(), Some("trunk"));
        assert_eq!(asked.kind, "chore");
    }
}

/// The runs that flume's records give, over a plan in memory.
#[cfg(test)]
mod records {
    use proptest::prelude::*;
    use weir_resident::check::check;

    use super::tests::{a_launch, an_end, bolt, place, plan, unit, LATER};
    use super::*;
    use crate::commands::support::{id, AT};
    use crate::store;

    const BASE: &str = "bolt/the-bolt";

    /// A plan of the open bolt `the-bolt` with the queued units `first`,
    /// and `second`, which waits for it.
    fn two_units() -> Plan {
        plan(
            vec![bolt(1, "the-bolt")],
            vec![
                unit(1, Some(1), "first", &[]),
                unit(2, Some(1), "second", &[1]),
            ],
        )
    }

    /// Takes `records` as one read of flume's store.
    fn take(plan: &mut Plan, records: &[Record]) -> Taken {
        let mut places = Places::default();
        places.take(records);
        plan.take(&places, records)
    }

    /// The same plan with `first` started by its first launch.
    fn first_started() -> Plan {
        let mut plan = two_units();
        let start = UnitRun {
            name: v1::WorkAttemptStarted::NAME,
            args: json!({
                "work": {"type": "unit", "id": id(0xc1)},
                "launch": launch_id("local", WorkType::Unit, &id(0xc1), 1),
                "attempt": 1,
                "branch": BASE,
                "at": LATER,
            }),
        };
        let (_, state) = plan.judged(start).unwrap();
        assert_eq!(state, UnitState::Started);
        plan
    }

    /// The launch of `first`, by the id that its start names, whose place is
    /// the place 1.
    fn its_launch() -> Record {
        let mut launch = a_launch(20, 1, "first", BASE);
        if let Fact::Launch(launched) = &mut launch.fact {
            launched.launch_id = Some(launch_id("local", WorkType::Unit, &id(0xc1), 1));
        }
        launch
    }

    /// Each event of `taken` by its name and its arguments.
    fn written(taken: &Taken) -> Vec<(&str, Value)> {
        let events = taken.events.iter();
        events.map(|event| (event.name(), event.args())).collect()
    }

    /// The name, the number and why of each record that no run holds.
    fn unrecorded(taken: &Taken) -> Vec<(&str, Option<i64>, &str)> {
        let each = taken.unrecorded.iter();
        each.map(|each| (each.unit.name.as_str(), each.number, each.why.as_str()))
            .collect()
    }

    fn nothing(taken: &Taken) {
        assert_eq!(written(taken), []);
        assert_eq!(unrecorded(taken), []);
    }

    fn merge(number: i64) -> (&'static str, Value) {
        (
            "v1.UnitMerged",
            json!({
                "unit": id(0xc1),
                "branch": BASE,
                "revision": "a".repeat(40),
                "at": "2026-12-12T11:00:00Z",
                "seq": number,
            }),
        )
    }

    /// A launch that flume holds moves no unit: its unit's start is in the
    /// plan before it.
    #[test]
    fn a_launch_writes_no_event() {
        let mut plan = first_started();
        nothing(&take(&mut plan, &[its_launch()]));
        assert_eq!(plan.standing.plan.units[0].state, UnitState::Started);
    }

    /// An event of a Rollway before the starts by a launch names the place,
    /// whose end needs no launch's record.
    #[test]
    fn an_end_of_a_place_that_an_older_start_names() {
        let mut plan = two_units();
        plan.standing.plan.units[0].state = UnitState::Started;
        let started = Started {
            launch: None,
            place: Some(place(1)),
            branch: BASE.into(),
        };
        plan.runs.started.insert(id(0xc1), started);
        let taken = take(&mut plan, &[an_end(31, 1, "landed")]);
        assert_eq!(written(&taken), [merge(31)]);
        assert_eq!(plan.standing.plan.units[0].state, UnitState::Merged);
    }

    #[test]
    fn a_merge() {
        let mut plan = first_started();
        let taken = take(&mut plan, &[its_launch(), an_end(31, 1, "landed")]);
        assert_eq!(written(&taken), [merge(31)]);
        assert_eq!(plan.standing.plan.units[0].state, UnitState::Merged);
    }

    /// The end of the first launch of `first`, by flume's record `number`.
    fn finish(number: i64, outcome: &str) -> (&'static str, Value) {
        (
            "v1.WorkAttemptFinished",
            json!({
                "work": {"type": "unit", "id": id(0xc1)},
                "launch": launch_id("local", WorkType::Unit, &id(0xc1), 1),
                "outcome": outcome,
                "branch": null,
                "revision": null,
                "words": null,
                "head": null,
                "seq": number,
                "at": "2026-12-12T11:00:00Z",
            }),
        )
    }

    #[test]
    fn a_drop() {
        let mut plan = first_started();
        let taken = take(&mut plan, &[its_launch(), an_end(32, 1, "dropped")]);
        assert_eq!(written(&taken), [finish(32, "dropped")]);
        assert_eq!(plan.standing.plan.units[0].state, UnitState::CameBack);
        assert_eq!(plan.standing.plan.units[1].state, UnitState::Queued);
    }

    /// A place that ended dropped and lands all the same merges its unit.
    #[test]
    fn a_landing_after_a_drop() {
        let mut plan = first_started();
        take(&mut plan, &[its_launch(), an_end(32, 1, "dropped")]);
        let taken = take(&mut plan, &[its_launch(), an_end(33, 1, "landed")]);
        assert_eq!(written(&taken), [merge(33)]);
        assert_eq!(plan.standing.plan.units[0].state, UnitState::Merged);
    }

    /// A launch of a queued unit's name is another's, whenever it was asked
    /// for, and so is its end.
    #[test]
    fn a_launch_of_an_earlier_unit_of_the_same_name() {
        for moment in ["2026-12-10T08:59:59Z", AT] {
            let mut launch = a_launch(20, 1, "first", BASE);
            if let Fact::Launch(launched) = &mut launch.fact {
                launched.launched_at = moment.into();
            }
            let mut plan = two_units();
            nothing(&take(&mut plan, &[launch, an_end(21, 1, "landed")]));
            assert_eq!(plan.standing.plan.units[0].state, UnitState::Queued);
        }
    }

    /// A launch that flume holds with its refusal gives one end: its unit
    /// comes back. That of a unit with no start is nothing.
    #[test]
    fn a_launch_that_made_no_place() {
        let mut plan = first_started();
        let refused = [its_launch(), an_end(21, 1, "refused")];
        let taken = take(&mut plan, &refused);
        assert_eq!(written(&taken), [finish(21, "refused")]);
        assert_eq!(plan.standing.plan.units[0].state, UnitState::CameBack);
        nothing(&take(&mut plan, &refused));
        nothing(&take(&mut two_units(), &refused));
    }

    /// An end of flume's store whose reason holds a path gives one end with a
    /// stand-in in the path's place, and its unit comes back.
    #[test]
    fn an_end_with_a_path_in_its_reason() {
        for outcome in ["dropped", "refused"] {
            let mut plan = first_started();
            let mut end = an_end(21, 1, outcome);
            if let Fact::End(end) = &mut end.fact {
                end.reason = Some("the clone at /Users/ada/code/atlas is gone".into());
            }
            let taken = take(&mut plan, &[its_launch(), end]);
            let (name, mut args) = finish(21, outcome);
            args["words"] = json!("the clone at <path> is gone");
            assert_eq!(written(&taken), [(name, args)]);
            assert_eq!(unrecorded(&taken), []);
            assert_eq!(plan.standing.plan.units[0].state, UnitState::CameBack);
        }
    }

    /// A launch of another name, of another repository or from another
    /// branch, and the end of a place that no unit runs in, change nothing.
    #[test]
    fn places_of_no_unit() {
        let mut elsewhere = a_launch(22, 3, "first", BASE);
        if let Fact::Launch(launched) = &mut elsewhere.fact {
            launched.repository = Some("boomdrivedev/boom".into());
        }
        nothing(&take(
            &mut first_started(),
            &[
                a_launch(20, 1, "another", BASE),
                a_launch(21, 2, "first", "main"),
                elsewhere,
                an_end(23, 1, "landed"),
                an_end(24, 9, "dropped"),
            ],
        ));
    }

    /// A place that ended done merges its unit, with nothing to merge.
    #[test]
    fn a_place_that_ended_done() {
        let mut plan = first_started();
        let taken = take(&mut plan, &[its_launch(), an_end(30, 1, "done")]);
        assert_eq!(written(&taken), [finish(30, "done")]);
        assert_eq!(plan.standing.plan.units[0].state, UnitState::Merged);
        assert!(taken.moved[0].words().is_some());
    }

    #[test]
    fn a_landed_end_with_no_commit() {
        let mut plan = first_started();
        let mut end = an_end(31, 1, "landed");
        if let Fact::End(end) = &mut end.fact {
            end.commit = None;
        }
        let taken = take(&mut plan, &[its_launch(), end]);
        assert_eq!(written(&taken), []);
        assert_eq!(
            unrecorded(&taken),
            [(
                "first",
                Some(31),
                "its place landed, and the end names no commit"
            )]
        );
    }

    /// A part of flume's words: any characters, a path of the computer, a token
    /// built from its parts, or a run that alone is about as long as the cut.
    fn a_part() -> impl Strategy<Value = String> {
        prop_oneof![
            4 => any::<String>(),
            2 => "[ -~\n\t]{0,40}",
            2 => "(/Users/|/home/|/private/tmp/|~/|C:\\\\Users\\\\|file:///)[a-z]{1,8}(/[a-zA-Z0-9 ._-]{1,12}){0,4}",
            2 => "[a-zA-Z0-9]{36}".prop_map(|rest| format!("ghp_{rest}")),
            1 => "[a-zA-Z0-9_-]{32,64}",
            1 => ("[a-z/ é]{1,9}", 400usize..900).prop_map(|(each, count)| each.repeat(count)),
        ]
    }

    proptest! {
        /// Whatever words flume ends a launch with, the store's check takes
        /// the end that Rollway makes of them, of 4,000 characters at the most.
        #[test]
        fn any_words_of_flumes_are_taken(
            parts in prop::collection::vec(a_part(), 0..8),
            between in prop::sample::select(vec!["", " ", ": ", "\n", "'"]),
        ) {
            let plan = first_started();
            let end = End {
                outcome: "refused".into(),
                commit: None,
                ended_at: LATER.into(),
                reason: Some(parts.join(between)),
                head: None,
            };
            let run = plan.finished(&plan.standing.plan.units[0], "refused", None, &end);
            let (spoken, fields) = (store::spoken(), store::fields());
            let taken = check(&spoken, &fields, None, "a", None, run.name, &run.args);
            prop_assert!(taken.is_ok(), "{taken:?}: {:?}", end.reason);
            let words = run.args["words"].as_str().unwrap_or_default();
            prop_assert!(words.chars().count() <= 4_000);
        }
    }

    /// A launch by hand of a unit that waits for another changes nothing.
    #[test]
    fn a_launch_before_the_units_turn() {
        let mut plan = first_started();
        nothing(&take(&mut plan, &[a_launch(21, 2, "second", BASE)]));
        assert_eq!(plan.standing.plan.units[1].state, UnitState::Queued);
    }
}

/// flume as the tests of a whole pass script it, on the drive `local`.
#[cfg(test)]
pub(super) mod scripts {
    use std::io;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use weir_bounded::Halt;
    use weir_resident::children::{Call, Ended};
    use weir_resident::kit::{Answer as Said, Kit, Scripted};

    use super::tests::LATER;
    use super::*;
    use crate::commands::support::{self, id, ROLLWAY};
    use crate::drive::local;
    use crate::ledger::given::Given;
    use crate::store::open::tests::build;
    use crate::store::open::Folders;
    use crate::store::DriveStore;

    pub(super) const CLONE: &str = "/clones/rollway";

    /// The id of the launch of the try `attempt` of the unit `0xc0 + n`.
    pub(super) fn launch_of_unit(n: u8, attempt: usize) -> String {
        launch_id("local", WorkType::Unit, &id(0xc0 + n), attempt)
    }

    /// Writes the start of the first try of the unit `0xc0 + n` from `branch`,
    /// as a pass writes it before it asks for the launch.
    pub(in crate::commands) async fn starts(host: &Host, n: u8, branch: &str) {
        let start = json!({
            "work": {"type": "unit", "id": id(0xc0 + n)},
            "launch": launch_of_unit(n, 1),
            "attempt": 1,
            "branch": branch,
            "at": LATER,
        });
        support::write(host, "v1.WorkAttemptStarted", start).await;
    }

    /// The drive `local`'s store in `folders` as another command opens it, with
    /// no wait for a store that another opening holds.
    fn beside(folders: &Folders) -> DriveStore {
        let (data, state) = (folders.data.clone(), folders.state.clone());
        DriveStore::new(Some(data), Some(state), local(), None, build())
            .by_ledger(Arc::new(Given::members()))
            .waiting(Duration::ZERO, Duration::ZERO)
    }

    /// A runtime for a thread of another command's.
    fn runtime() -> tokio::runtime::Runtime {
        let mut runtime = tokio::runtime::Builder::new_current_thread();
        runtime.enable_all().build().unwrap()
    }

    /// The plan of the drive `local`'s store in `folders`, read as another
    /// command reads it, on a thread of its own.
    pub(in crate::commands) fn plan_now(folders: &Folders) -> Standing {
        let store = beside(folders);
        let read = std::thread::spawn(move || runtime().block_on(store.read()));
        read.join().unwrap().expect("the store is shut").0
    }

    /// Approves the whole proposal `proposal` that waits in the drive `local`'s store
    /// in `folders`, as another command does it.
    pub(in crate::commands) fn says_yes(folders: &Folders, proposal: String) {
        let store = beside(folders);
        let says = move || {
            runtime().block_on(async {
                let host = support::host_of(store, "");
                let yes = support::yes_of(&host, &proposal, &support::a_key()).await;
                support::write(&host, "v1.ProposalAnswered", yes).await;
            });
        };
        std::thread::spawn(says).join().unwrap();
    }

    /// Writes `event` into the drive `local`'s store in `folders`, as another
    /// command does it.
    pub(super) fn writes(folders: &Folders, event: Event) {
        let store = beside(folders);
        let write = std::thread::spawn(move || runtime().block_on(store.write(&event)).unwrap());
        write.join().unwrap();
    }

    /// The script, behind another command that reads the drive's plan at each
    /// call. It keeps each call's first argument with the plan read then.
    pub(super) struct Looking {
        pub(super) script: Scripted,
        pub(super) folders: Folders,
        pub(super) read: Arc<Mutex<Vec<(String, Standing)>>>,
    }

    impl Run for Looking {
        fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
            let act = call.command().get_args().next().unwrap();
            let act = act.to_string_lossy().into_owned();
            let read = (act, plan_now(&self.folders));
            self.read.lock().unwrap().push(read);
            self.script.output(call, halt)
        }
    }

    /// The JSON of the launch of the place `place` as number `number`, for
    /// the unit of `ROLLWAY` named `name` of `kind`, from `base`.
    pub(super) fn launched(number: i64, place: &str, name: &str, kind: &str, base: &str) -> Value {
        json!({"number": number, "place": place, "launch": {
            "name": name,
            "kind": kind,
            "repository": ROLLWAY,
            "branch": format!("change/{name}"),
            "base": base,
            "launched_at": "2026-12-12T10:00:00Z",
            "stream": null,
            "priority": null,
        }})
    }

    /// `launch`, a record of `launched`, whose launch had the id `id`.
    pub(super) fn by_id(mut launch: Value, id: &str) -> Value {
        launch["launch"]["launch_id"] = json!(id);
        launch
    }

    /// The JSON of the end of the place `place` as number `number`, landed.
    pub(super) fn landed(number: i64, place: &str) -> Value {
        json!({"number": number, "place": place, "end": {
            "outcome": "landed",
            "commit": "a".repeat(40),
            "ended_at": "2026-12-12T11:00:00Z",
        }})
    }

    /// The id of the launch of the try `attempt` of the bolt `0xb0 + n`.
    pub(in crate::commands) fn launch_of_bolt(n: u8, attempt: usize) -> String {
        launch_id("local", WorkType::Bolt, &id(0xb0 + n), attempt)
    }

    /// Writes the start of the try `attempt` of the bolt `0xb0 + n` from `main`,
    /// as a pass writes it before it asks for the launch.
    pub(in crate::commands) async fn starts_bolt(host: &Host, n: u8, attempt: usize) {
        let start = json!({
            "work": {"type": "bolt", "id": id(0xb0 + n)},
            "launch": launch_of_bolt(n, attempt),
            "attempt": attempt,
            "branch": "main",
            "at": LATER,
        });
        support::write(host, "v1.WorkAttemptStarted", start).await;
    }

    /// A flume that writes `event`, as another command does it, before it
    /// answers the first call whose arguments hold `at`.
    pub(super) struct Meanwhile<T> {
        pub(super) flume: T,
        pub(super) folders: Folders,
        pub(super) at: &'static str,
        pub(super) event: Mutex<Option<Event>>,
    }

    impl<T: Run> Run for Meanwhile<T> {
        fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
            let is_it = call.command().get_args().any(|each| each == self.at);
            if let Some(event) = self.event.lock().unwrap().take_if(|_| is_it) {
                writes(&self.folders, event);
            }
            self.flume.output(call, halt)
        }
    }

    /// The JSON of the launch, as number `number`, of the place of the first try
    /// of the bolt `0xb0 + n` named `name`.
    pub(super) fn based(number: i64, n: u8, name: &str) -> Value {
        let place = format!("{number:032x}");
        let launch = launched(number, &place, name, "rollway/bolt@1", "main");
        by_id(launch, &launch_of_bolt(n, 1))
    }

    /// The brief of the unit `0xc0 + n` named `name`, as `support::unit`
    /// writes it, in the bolt named `bolt`.
    pub(super) fn brief_of(n: u8, name: &str, bolt: &str) -> String {
        let bolt = super::tests::bolt(1, bolt);
        let plan = super::tests::plan(vec![bolt], vec![super::tests::unit(n, Some(1), name, &[])]);
        unit_brief(&plan.standing, &plan.standing.plan.units[0], "local", None)
    }

    /// The brief of the unit `0xc0 + n` named `name`, as
    /// `support::no_bolt` writes it.
    pub(super) fn brief_of_no_bolt(n: u8, name: &str) -> String {
        let mut unit = super::tests::unit(n, None, name, &[]);
        unit.claims.clear();
        unit_brief(&Standing::default(), &unit, "local", Some(&[]))
    }

    /// The host of a test over the kit's store, and flume's script.
    pub(super) fn host(kit: &Kit) -> (Host, Flume) {
        let mut host = support::host(kit, "");
        let flume = Flume(Scripted::default());
        support::holds_in_boom(&flume.0, &[support::CLAIM]);
        host.run = Box::new(flume.0.clone());
        (host, flume)
    }

    /// The script of flume's answers.
    pub(super) struct Flume(pub(super) Scripted);

    impl Flume {
        /// Scripts the read past `after`: `records`, and `last`.
        pub(super) fn holds(&self, after: i64, last: i64, records: &[Value]) {
            let answer = json!({"launches": {
                "drive": "local", "after": after, "launches": records, "last": last,
            }});
            self.read(after, Said::code(0).stdout(answer.to_string()));
        }

        /// Scripts `answer` to the read past `after`.
        pub(super) fn read(&self, after: i64, answer: Said) {
            let after = after.to_string();
            let asked = ["launches", "--json", "--drive", "local", "--after", &after];
            self.0.script("flume", &asked, answer);
        }

        /// Scripts the clone of `ROLLWAY`, in `folder`.
        pub(super) fn clones(&self, folder: Option<&str>) {
            let answer = json!({"clone": {
                "repository": ROLLWAY, "folder": folder, "fetched": null, "copies": null,
            }});
            let said = Said::code(0).stdout(answer.to_string());
            self.0.script("flume", &["clone", "--json", ROLLWAY], said);
        }

        /// Scripts the status of the place of the bolt named `bolt`, whose
        /// merge nobody asked for.
        pub(super) fn unasked(&self, bolt: &str) {
            let waits = json!({"act": "retry", "why": "unsubmitted"});
            let answer = json!({"status": {"places": [{"waiting_on": waits}]}});
            let place = format!("bolt--{bolt}");
            let asked = ["status", &place, "--json", "--repository", CLONE];
            let said = Said::code(0).stdout(answer.to_string());
            self.0.script("flume", &asked, said);
        }

        /// Scripts the status of the place of the bolt named `bolt`, whose merge
        /// is under test.
        pub(super) fn under_test(&self, bolt: &str) {
            let submission = json!({"id": "1", "state": "under_test"});
            let read = json!({"read": {"found": {"submission": submission}}});
            let answer = json!({"status": {"places": [{"submission": read}]}});
            let place = format!("bolt--{bolt}");
            let asked = ["status", &place, "--json", "--repository", CLONE];
            let said = Said::code(0).stdout(answer.to_string());
            self.0.script("flume", &asked, said);
        }

        /// Scripts flume's answer of how it holds the repository in `CLONE`,
        /// whose default branch is `branch`.
        pub(super) fn binds(&self, branch: &str) {
            let answer = json!({"status": {"repositories": [
                {"binding": {"read": {"branch": branch}}, "kinds": []},
            ]}});
            let asked = ["status", "--binding", "--json", "--repository", CLONE];
            let said = Said::code(0).stdout(answer.to_string());
            self.0.script("flume", &asked, said);
        }

        /// Scripts `answer` to the launch of the unit named `name` of `kind`
        /// from `base`, with `rules` and `brief`, by `id`.
        pub(super) fn launch(
            &self,
            (name, kind, base): (&str, &str, &str),
            rules: &[&str],
            brief: &str,
            id: &str,
            answer: Said,
        ) {
            let brief = format!("--brief={brief}");
            let title = format!("--title={}", name.replace('-', " "));
            let mut asked = vec!["launch", "--json", "--drive", "local"];
            asked.extend(["--repository", CLONE, "--kind", kind, "--name", name]);
            asked.push(&title);
            asked.extend(["--base", base]);
            for rule in rules {
                asked.extend(["--rule", rule]);
            }
            asked.extend([&brief, "--id", id]);
            self.0.script("flume", &asked, answer);
        }

        /// Scripts `answer` to the launch of the bolt named `name` from `base`, by
        /// `id`.
        pub(super) fn launch_bolt(&self, (name, base): (&str, &str), id: &str, answer: Said) {
            let title = format!("--title=The goal of {name}");
            let asked = [
                "launch",
                "--json",
                "--drive",
                "local",
                "--repository",
                CLONE,
                "--kind",
                "rollway/bolt",
                "--name",
                name,
                &title,
                "--base",
                base,
                "--id",
                id,
            ];
            self.0.script("flume", &asked, answer);
        }

        /// Each call of flume made, by its command and, of a read or a launch, the
        /// number or the name that it gives.
        pub(super) fn asked(&self) -> Vec<String> {
            let calls = self.0.calls();
            let calls = calls.iter().filter(|call| call.program == "flume");
            let each = calls.map(|call| {
                let after = |option: &str| {
                    let at = call.arguments.iter().position(|each| each == option);
                    at.map(|at| call.arguments[at + 1].as_str())
                };
                let given = after("--after").or(after("--name")).unwrap_or_default();
                format!("{} {given}", call.arguments[0]).trim().to_owned()
            });
            each.collect()
        }
    }

    /// flume's answer to a launch that it took.
    pub(super) fn took(place: &str) -> Said {
        let answer = json!({"launched": {"place": {"place": place}}});
        Said::code(0).stdout(answer.to_string())
    }

    /// flume's refusal with `reason`.
    pub(super) fn refused(reason: &str) -> Said {
        let answer = json!({"refused": {"refusal": {"reason": reason}}});
        Said::code(1).stdout(answer.to_string())
    }
}

/// A whole pass, over the drive `local`'s store and a scripted flume.
#[cfg(test)]
mod pass {
    use weir_resident::kit::{self, Kit, Setup};

    use std::sync::{Arc, Mutex};

    use super::scripts::{
        based, brief_of, brief_of_no_bolt, by_id, host, landed, launch_of_bolt, launch_of_unit,
        launched, refused, starts, starts_bolt, took, Flume, Looking,
    };
    use super::*;
    use crate::commands::follow::world::World;
    use crate::commands::start::Session;
    use crate::commands::support::{
        self, approved, events, flat, id, logged, made_bolt, no_bolt, unit, write, CLAIM, PLACE,
        ROLLWAY,
    };
    use crate::store::open::tests::folders;

    const OTHER_PLACE: &str = "5e884898da28047151d0e56f8dc62927";
    const CHANGE: &str = "flume/change@5";

    /// Approves a plan of the bolt `the-bolt` with the unit `first`, and
    /// `second`, which waits for it; and the bolt has started.
    async fn two_units(host: &Host) {
        let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
        let units = [
            unit(&first, Some(&bolt), "first", &[]),
            unit(&second, Some(&bolt), "second", &[&first]),
        ];
        approved(host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
        starts_bolt(host, 1, 1).await;
    }

    /// Approves a plan of the bolt `the-bolt` with the unit `first` alone; and
    /// the bolt has started.
    async fn one_unit(host: &Host) {
        let (bolt, first) = (id(0xb1), id(0xc1));
        let units = [unit(&first, Some(&bolt), "first", &[])];
        approved(host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
        starts_bolt(host, 1, 1).await;
    }

    /// Scripts flume's taking of the launch of the unit `0xc0 + n` named
    /// `name`, a change of `the-bolt`, in the place `place`.
    fn takes(flume: &Flume, n: u8, name: &str, place: &str) {
        let brief = brief_of(n, name, "the-bolt");
        flume.launch(
            (name, "change", "bolt/the-bolt"),
            &[CLAIM],
            &brief,
            &launch_of_unit(n, 1),
            took(place),
        );
    }

    /// The record 20, the launch of the first try of `first` in `PLACE`.
    fn first_launch() -> Value {
        let launch = launched(20, PLACE, "first", CHANGE, "bolt/the-bolt");
        by_id(launch, &launch_of_unit(1, 1))
    }

    /// The events that the store logged past the plan's two, a proposal's
    /// making and its answer.
    async fn runs(kit: &Kit) -> Vec<String> {
        logged(kit).await.split_off(2)
    }

    async fn state(host: &Host, unit: &str) -> UnitState {
        let (standing, _) = host.store.read().await.unwrap();
        standing.plan.unit(unit).unwrap().state
    }

    /// The names of the units in the list `key` of `answer`.
    fn names<'a>(answer: &'a Answer, key: &str) -> Vec<&'a str> {
        let listed = answer.json[key].as_array().unwrap().iter();
        listed.map(|each| each["name"].as_str().unwrap()).collect()
    }

    #[test]
    fn a_unit_launched_and_recorded() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            one_unit(&host).await;
            flume.holds(0, 5, &[based(1, 1, "the-bolt")]);
            flume.clones(Some(super::scripts::CLONE));
            takes(&flume, 1, "first", PLACE);
            flume.holds(5, 21, &[first_launch()]);

            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(
                answer.text(),
                flat(&format!(
                    "started {ROLLWAY} first, from flume's record 20\n"
                ))
            );
            assert_eq!(
                flume.asked(),
                ["launches 0", "clone", "launch first", "launches 5"]
            );
            let start = json!({
                "work": {"type": "unit", "id": id(0xc1)},
                "launch": launch_of_unit(1, 1),
                "attempt": 1,
                "branch": "bolt/the-bolt",
                "at": support::NOW,
            });
            let made = json!({
                "bolt": id(0xb1), "launch": launch_of_bolt(1, 1),
                "branch": "bolt/the-bolt", "seq": 1, "at": "2026-12-12T10:00:00Z",
            });
            let written = events(&kit).await.split_off(3);
            let expected = [
                ("v1.BoltBranchCreated".to_owned(), made),
                ("v1.WorkAttemptStarted".to_owned(), start),
            ];
            assert_eq!(written, expected);
            // A start carries no number of flume's, so the position stays.
            let position = host.store.reading(|reading| reading.position()).await;
            assert_eq!(position, Ok(0));
        });
    }

    #[test]
    fn a_merge_that_brings_a_units_turn() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            two_units(&host).await;
            starts(&host, 1, "bolt/the-bolt").await;
            let base = based(1, 1, "the-bolt");
            flume.holds(0, 31, &[base, first_launch(), landed(31, PLACE)]);
            flume.clones(Some(super::scripts::CLONE));
            flume.unasked("the-bolt");
            takes(&flume, 2, "second", OTHER_PLACE);
            let start = launched(40, OTHER_PLACE, "second", CHANGE, "bolt/the-bolt");
            flume.holds(31, 40, &[by_id(start, &launch_of_unit(2, 1))]);

            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(names(&answer, "merged"), ["first"]);
            assert_eq!(names(&answer, "started"), ["second"]);
            assert_eq!(state(&host, &id(0xc1)).await, UnitState::Merged);
            assert_eq!(state(&host, &id(0xc2)).await, UnitState::Started);
        });
    }

    #[test]
    fn nothing_to_do() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            flume.holds(0, 9, &[landed(9, PLACE)]);
            let answer = run(&mut host, None).await.unwrap();
            assert!(
                answer.text().starts_with(&flat("nothing to do")),
                "{}",
                answer.text()
            );
            assert_eq!(flume.asked(), ["launches 0"]);
            assert_eq!(logged(&kit).await, Vec::<String>::new());
        });
    }

    /// A yes whose words changed after its signature, as another program could
    /// write it: the plan takes no unit of it, nothing starts, and its
    /// proposal waits.
    #[test]
    fn a_yes_that_does_not_count() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            let (proposal, bolt) = (id(0xa1), id(0xb1));
            let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
            support::made(&host, &proposal, &[made_bolt(&bolt, "the-bolt")], &units).await;
            let mut yes = support::yes_of(&host, &proposal, &support::a_key()).await;
            yes["notes"] = json!("Another's.");
            support::commit(&kit, "v1.ProposalAnswered", yes).await;
            flume.holds(0, 5, &[]);
            let _ = run(&mut host, None).await;
            assert!(flume
                .asked()
                .iter()
                .all(|asked| !asked.starts_with("launch ")));
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.plan.units, []);
            assert!(standing.proposal(&proposal).unwrap().waits());
        });
    }

    /// A unit that another program wrote into the store's tables, queued in an
    /// approved bolt, and that no event of its log made: the run starts the
    /// approved unit alone.
    #[test]
    fn a_unit_that_the_log_does_not_hold() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            one_unit(&host).await;
            let folder = kit.data().join("stores/rollway_local");
            let tables = std::fs::read_dir(folder).unwrap();
            let tables = tables.map(|entry| entry.unwrap().path()).find(|path| {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                name.starts_with("state") && name.ends_with(".db")
            });
            let tables = rusqlite::Connection::open(tables.unwrap()).unwrap();
            let written = tables.execute(
                "INSERT INTO units (unit, repository, bolt, name, kind, words, points, state, waits_set, entered_event, proposal, entered) \
                 SELECT ?1, repository, bolt, 'second', kind, words, points, 'queued', 0, entered_event, proposal, entered FROM units",
                [id(0xc2)],
            );
            assert_eq!(written, Ok(1));
            drop(tables);
            assert_eq!(state(&host, &id(0xc2)).await, UnitState::Queued);

            flume.holds(0, 5, &[based(1, 1, "the-bolt")]);
            flume.clones(Some(super::scripts::CLONE));
            run(&mut host, None).await.unwrap();
            let asked = ["launches 0", "clone", "launch first", "launches 5"];
            assert_eq!(flume.asked(), asked);
        });
    }

    #[test]
    fn two_bolts_and_a_unit_with_no_bolt() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            // The ids run against the order of the line.
            let (first, second) = (id(0xb2), id(0xb1));
            let bolts = [made_bolt(&first, "bolt-a"), made_bolt(&second, "bolt-b")];
            let units = [
                no_bolt(&id(0xc1), "tidy"),
                unit(&id(0xc2), Some(&second), "of-b", &[]),
                unit(&id(0xc3), Some(&first), "of-a", &[]),
            ];
            approved(&host, id(0xa1), &bolts, &units).await;
            for n in [1, 2] {
                starts_bolt(&host, n, 1).await;
            }
            flume.holds(0, 5, &[based(1, 2, "bolt-a"), based(2, 1, "bolt-b")]);
            flume.clones(Some(super::scripts::CLONE));
            flume.binds("main");
            // Each launch is asked, in its order, though flume takes none.
            run(&mut host, None).await.unwrap();
            let (standing, _) = host.store.read().await.unwrap();
            let line = &standing.plan.lines[ROLLWAY];
            let of = |bolt: &String| if *bolt == first { "of-a" } else { "of-b" };
            let expected = [
                "launches 0".to_owned(),
                "clone".to_owned(),
                format!("launch {}", of(&line[0])),
                format!("launch {}", of(&line[1])),
                "status".to_owned(),
                "launch tidy".to_owned(),
                "launches 5".to_owned(),
            ];
            assert_eq!(flume.asked(), expected);
        });
    }

    /// The start and the launch of a unit with no bolt name the default
    /// branch that flume gives of its repository.
    #[test]
    fn a_unit_with_no_bolt_starts_from_the_default_branch() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            let units = [no_bolt(&id(0xc1), "tidy")];
            approved(&host, id(0xa1), &[], &units).await;
            flume.holds(0, 5, &[]);
            flume.clones(Some(super::scripts::CLONE));
            flume.binds("trunk");
            let brief = brief_of_no_bolt(1, "tidy");
            let launch = launch_of_unit(1, 1);
            let base = "trunk";
            flume.launch(("tidy", "chore", base), &[], &brief, &launch, took(PLACE));
            let start = launched(20, PLACE, "tidy", "flume/chore@2", "trunk");
            flume.holds(5, 20, &[by_id(start, &launch)]);
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["started"][0]["number"], 20);
            let held = host.store.reading(|reading| reading.runs()).await.unwrap();
            assert_eq!(held.started[&id(0xc1)].branch, "trunk");
        });
    }

    /// Where flume gives no default branch, the unit stays queued with
    /// flume's words, and flume is asked for no launch of it.
    #[test]
    fn a_default_branch_that_flume_does_not_give() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            flume.holds(0, 5, &[]);
            flume.clones(Some(super::scripts::CLONE));
            let asked = ["status", "--binding", "--json", "--repository"];
            let asked = [&asked[..], &[super::scripts::CLONE]].concat();
            let why = "the repository names no default branch";
            flume.0.script("flume", &asked, refused(why));
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(names(&answer, "not_started"), ["tidy"]);
            assert_eq!(answer.json["not_started"][0]["why"], why);
            assert_eq!(flume.asked(), ["launches 0", "clone", "status"]);
            assert_eq!(runs(&kit).await, Vec::<String>::new());
            assert_eq!(state(&host, &id(0xc1)).await, UnitState::Queued);
        });
    }

    /// Another command that reads the plan while flume is asked for a unit's
    /// launch finds the unit started, and before that finds it queued.
    #[test]
    fn a_start_is_in_the_plan_while_flume_is_asked() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            one_unit(&host).await;
            flume.holds(0, 5, &[based(1, 1, "the-bolt")]);
            flume.clones(Some(super::scripts::CLONE));
            takes(&flume, 1, "first", PLACE);
            flume.holds(5, 20, &[first_launch()]);
            let read = Arc::new(Mutex::new(Vec::new()));
            host.run = Box::new(Looking {
                script: flume.0.clone(),
                folders: folders(&kit),
                read: read.clone(),
            });
            run(&mut host, None).await.unwrap();
            let read = read.lock().unwrap();
            let states = read
                .iter()
                .map(|(act, plan)| (&**act, plan.plan.units[0].state));
            let states: Vec<_> = states.filter(|(act, _)| *act != "show").collect();
            let (queued, started) = (UnitState::Queued, UnitState::Started);
            assert_eq!(
                states,
                [
                    ("launches", queued),
                    ("clone", queued),
                    ("launch", started),
                    ("launches", started)
                ]
            );
        });
    }

    /// A unit that another command moves to another bolt between the pass's
    /// read of the plan and the write of its start: the rules refuse the start
    /// at the head of the store, and flume is asked for nothing of the unit.
    #[test]
    fn a_unit_moved_before_its_start_is_written() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            let (bolt, first) = (id(0xb1), id(0xc1));
            let bolts = [made_bolt(&bolt, "the-bolt"), made_bolt(&id(0xb2), "other")];
            let units = [
                unit(&first, Some(&bolt), "first", &[]),
                unit(&id(0xc2), Some(&id(0xb2)), "second", &[]),
            ];
            approved(&host, id(0xa1), &bolts, &units).await;
            for n in [1, 2] {
                starts_bolt(&host, n, 1).await;
            }
            let mut moved = unit(&first, Some(&id(0xb2)), "first", &[]);
            moved["does"] = json!("move");
            support::made(&host, &id(0xa2), &[], &[moved]).await;
            let yes = support::yes_of(&host, &id(0xa2), &support::a_key()).await;
            let yes = Event::read("v1.ProposalAnswered", yes).unwrap();

            flume.holds(0, 5, &[based(1, 1, "the-bolt"), based(2, 2, "other")]);
            flume.clones(Some(super::scripts::CLONE));
            // The pass reads the clock for the start of `first`, once it has read
            // the plan.
            let (yes, store) = (Mutex::new(Some(yes)), folders(&kit));
            host.clock = Box::new(move || {
                if let Some(yes) = yes.lock().unwrap().take() {
                    super::scripts::writes(&store, yes);
                }
                time::OffsetDateTime::UNIX_EPOCH
            });
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["not_started"][0]["name"], "first");
            let why = answer.json["not_started"][0]["why"].as_str().unwrap();
            assert!(why.starts_with("its start is not in the plan"), "{why}");
            let asked = ["launches 0", "clone", "launch second", "launches 5"];
            assert_eq!(flume.asked(), asked);
            assert_eq!(state(&host, &first).await, UnitState::Queued);
        });
    }

    /// A unit whose place was dropped and that is tried again: each try has
    /// its own number and id, and flume is asked once by each.
    #[test]
    fn a_second_try_has_another_id() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            one_unit(&host).await;
            run(&mut host, None).await.unwrap();
            world
                .0
                .lock()
                .unwrap()
                .end("change--first", "dropped", None);
            run(&mut host, None).await.unwrap();
            assert_eq!(state(&host, &id(0xc1)).await, UnitState::CameBack);
            let agent = Session::Place(Some(PLACE.to_owned()));
            let named = back::Named::Unit("first");
            back::retry(&mut host, &agent, named, None, None)
                .await
                .unwrap();
            run(&mut host, None).await.unwrap();

            let ids = [launch_of_unit(1, 1), launch_of_unit(1, 2)];
            let written = events(&kit).await.into_iter();
            let starts = written.filter(|(name, _)| name == "v1.WorkAttemptStarted");
            let starts = starts.map(|(_, args)| (args["attempt"].clone(), args["launch"].clone()));
            let starts: Vec<_> = starts.collect();
            assert_eq!(
                starts,
                [
                    (json!(1), json!(launch_of_bolt(1, 1))),
                    (json!(1), json!(ids[0])),
                    (json!(2), json!(ids[1])),
                ]
            );
            let launches = world.calls("launch").into_iter();
            let launches = launches.filter(|call| call.contains(&"first".to_owned()));
            let given = launches.map(|call| {
                let at = call.iter().position(|each| each == "--id").unwrap();
                call[at + 1].clone()
            });
            assert_eq!(given.collect::<Vec<_>>(), ids);
        });
    }

    #[test]
    fn a_repository_with_no_clone() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            one_unit(&host).await;
            flume.holds(0, 5, &[based(1, 1, "the-bolt")]);
            flume.clones(None);
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(
                answer.text(),
                flat(&format!(
                    "not started {ROLLWAY} first: the host keeps no clone of {ROLLWAY}\n"
                ))
            );
            assert_eq!(flume.asked(), ["launches 0", "clone"]);
            assert_eq!(state(&host, &id(0xc1)).await, UnitState::Queued);
        });
    }

    /// flume holds the launch that an earlier pass asked for before it
    /// stopped: the pass asks for no second one and writes no second start.
    #[test]
    fn a_pass_that_stopped_after_its_launch() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            one_unit(&host).await;
            starts(&host, 1, "bolt/the-bolt").await;
            flume.holds(0, 20, &[based(1, 1, "the-bolt"), first_launch()]);
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["not_started"], json!([]));
            assert_eq!(answer.json["unrecorded"], json!([]));
            assert_eq!(flume.asked(), ["launches 0"]);
            let start = "v1.WorkAttemptStarted";
            assert_eq!(runs(&kit).await, [start, start, "v1.BoltBranchCreated"]);
            assert_eq!(state(&host, &id(0xc1)).await, UnitState::Started);
        });
    }

    #[test]
    fn an_end_read_once() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            one_unit(&host).await;
            starts(&host, 1, "bolt/the-bolt").await;
            let records = [based(1, 1, "the-bolt"), first_launch(), landed(31, PLACE)];
            flume.holds(0, 35, &records);
            flume.clones(Some(super::scripts::CLONE));
            flume.under_test("the-bolt");
            run(&mut host, None).await.unwrap();
            let answer = run(&mut host, None).await.unwrap();
            assert!(
                answer.text().starts_with(&flat("nothing to do")),
                "{}",
                answer.text()
            );
            let asked = ["launches 0", "clone", "status"];
            assert_eq!(flume.asked(), [asked, asked].concat());
            let start = "v1.WorkAttemptStarted";
            let ends = ["v1.UnitMerged", "v1.BoltBranchCreated"];
            assert_eq!(runs(&kit).await, [[start, start], ends].concat());
        });
    }

    /// flume refuses the first bolt's unit, whose branch does not stand, and
    /// starts the second bolt's.
    #[test]
    fn a_bolt_whose_branch_does_not_stand() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            let bolts = [
                made_bolt(&id(0xb1), "the-bolt"),
                made_bolt(&id(0xb2), "new-bolt"),
            ];
            let units = [
                unit(&id(0xc1), Some(&id(0xb1)), "first", &[]),
                unit(&id(0xc2), Some(&id(0xb2)), "branchless", &[]),
            ];
            approved(&host, id(0xa1), &bolts, &units).await;
            for n in [1, 2] {
                starts_bolt(&host, n, 1).await;
            }
            flume.holds(0, 5, &[based(1, 1, "the-bolt"), based(2, 2, "new-bolt")]);
            flume.clones(Some(super::scripts::CLONE));
            takes(&flume, 1, "first", PLACE);
            let why = "no branch bolt/new-bolt stands";
            let brief = brief_of(2, "branchless", "new-bolt");
            let base = "bolt/new-bolt";
            flume.launch(
                ("branchless", "change", base),
                &[CLAIM],
                &brief,
                &launch_of_unit(2, 1),
                refused(why),
            );
            flume.holds(5, 20, &[first_launch()]);

            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(names(&answer, "started"), ["first"]);
            assert_eq!(answer.json["came_back"][0]["unit"], "branchless");
            assert_eq!(
                answer.text(),
                format!(
                    "came back branchless its launch was refused: {why}; try it again: rollway retry branchless, or drop it: rollway drop --unit branchless \
                     started {ROLLWAY} first, from flume's record 20"
                )
            );
            assert_eq!(state(&host, &id(0xc2)).await, UnitState::CameBack);
        });
    }

    /// flume refuses two launches of one pass, in words that hold a path and in
    /// words that hold a token: each unit comes back with its own words, and
    /// neither the log nor the answer holds the path or the token.
    #[test]
    fn two_refusals_one_with_a_path() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            let bolt = id(0xb1);
            let units = [
                unit(&id(0xc1), Some(&bolt), "first", &[]),
                unit(&id(0xc2), Some(&bolt), "second", &[]),
            ];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            starts_bolt(&host, 1, 1).await;
            flume.holds(0, 5, &[based(1, 1, "the-bolt")]);
            flume.clones(Some(super::scripts::CLONE));
            let token = format!("ghp_{}", "a1B2".repeat(9));
            let of_second = format!("the remote does not take {token}");
            for (n, name, why) in [
                (
                    1,
                    "first",
                    "the clone at /Users/ada/code/atlas has no branch bolt/the-bolt",
                ),
                (2, "second", &of_second),
            ] {
                flume.launch(
                    (name, "change", "bolt/the-bolt"),
                    &[CLAIM],
                    &brief_of(n, name, "the-bolt"),
                    &launch_of_unit(n, 1),
                    refused(why),
                );
            }
            flume.holds(5, 5, &[]);

            let answer = run(&mut host, None).await.unwrap();
            let log = events(&kit).await;
            let ends = log
                .iter()
                .filter(|(name, _)| name == "v1.WorkAttemptFinished");
            let ends: Vec<_> = ends
                .map(|(_, args)| (args["work"]["id"].clone(), args["words"].clone()))
                .collect();
            let words = [
                "the clone at <path> has no branch bolt/the-bolt",
                "the remote does not take <secret>",
            ];
            assert_eq!(
                ends,
                [
                    (json!(id(0xc1)), json!(words[0])),
                    (json!(id(0xc2)), json!(words[1])),
                ]
            );
            for (at, words) in words.iter().enumerate() {
                let back = &answer.json["came_back"][at];
                assert_eq!(back["words"], format!("its launch was refused: {words}"));
            }
            assert_eq!(answer.json["unrecorded"], json!([]));
            for unit in [id(0xc1), id(0xc2)] {
                assert_eq!(state(&host, &unit).await, UnitState::CameBack);
            }
            for said in [format!("{log:?}"), answer.json.to_string(), answer.text()] {
                assert!(!said.contains("/Users/ada"), "{said}");
                assert!(!said.contains(&token), "{said}");
            }
        });
    }

    /// One pass that merges a unit, starts a second and has flume refuse a
    /// third, as its one JSON object.
    #[test]
    fn a_pass_as_json() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
            let units = [
                unit(&first, Some(&bolt), "first", &[]),
                unit(&second, Some(&bolt), "second", &[&first]),
                no_bolt(&id(0xc3), "tidy"),
            ];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let start = json!({
                "unit": first, "place": PLACE, "branch": "bolt/the-bolt",
                "at": support::AT, "seq": 20,
            });
            write(&host, "v1.UnitStarted", start).await;
            flume.holds(0, 31, &[based(1, 1, "the-bolt"), landed(31, PLACE)]);
            flume.unasked("the-bolt");
            flume.clones(Some(super::scripts::CLONE));
            takes(&flume, 2, "second", OTHER_PLACE);
            let why = "no recipient is found";
            let brief = brief_of_no_bolt(3, "tidy");
            let launch = launch_of_unit(3, 1);
            let base = "main";
            flume.binds("main");
            flume.launch(("tidy", "chore", base), &[], &brief, &launch, refused(why));
            let start = launched(40, OTHER_PLACE, "second", CHANGE, "bolt/the-bolt");
            flume.holds(31, 40, &[by_id(start, &launch_of_unit(2, 1))]);

            let answer = run(&mut host, None).await.unwrap();
            let back = &answer.json["came_back"][0];
            assert_eq!(back["unit"], "tidy");
            assert_eq!(back["words"], format!("its launch was refused: {why}"));
            assert_eq!(back["command"], "rollway retry tidy");
            assert_eq!(back["drop_command"], "rollway drop --unit tidy");
            assert_eq!(
                answer.json,
                json!({
                    "came_back": [back],
                    "merged": [{"unit": first, "repository": ROLLWAY, "name": "first", "number": 31}],
                    "started": [{"unit": second, "repository": ROLLWAY, "name": "second", "number": 40}],
                    "not_started": [],
                    "unrecorded": [],
                    "amendments": [],
                    "bolts": [],
                })
            );
        });
    }
}

/// A launch that the plan names and that flume does not hold.
#[cfg(test)]
mod again {
    use std::io;
    use std::sync::{Arc, Mutex};

    use rollway_rules::Rule;
    use tokio::time::Instant;
    use weir_resident::children::{Call, Ended};
    use weir_resident::kit::{self, Answer as Said, Kit, Scripted, Setup};

    use super::scripts::{
        based, brief_of, by_id, host, landed, launch_of_unit, launched, refused, starts,
        starts_bolt, took, Flume, CLONE,
    };
    use super::*;
    use crate::commands::follow::world::World;
    use crate::commands::start::Session;
    use crate::commands::support::{
        self, approved, events, id, logged, made_bolt, unit, CLAIM, OTHER, PLACE,
    };
    use crate::sign::soft::{Made, SoftKeys};

    const BASE: &str = "bolt/the-bolt";

    /// The host over a plan of the bolt `the-bolt` with the units `first` and
    /// each of `more`, none of which waits, and the script of a flume that
    /// holds the bolt's place alone.
    async fn planned(kit: &Kit, more: &[(u8, &str)]) -> (Host, Flume) {
        let (host, flume) = host(kit);
        let bolt = id(0xb1);
        let units = [&[(1, "first")], more].concat();
        let units = units
            .iter()
            .map(|(n, name)| unit(&id(0xc0 + n), Some(&bolt), name, &[]));
        let units: Vec<Value> = units.collect();
        approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
        starts_bolt(&host, 1, 1).await;
        holds_the_bolt(&flume);
        (host, flume)
    }

    fn holds_the_bolt(flume: &Flume) {
        flume.holds(0, 5, &[based(1, 1, "the-bolt")]);
        flume.clones(Some(CLONE));
    }

    /// The script of the same flume of the next pass, in the place of the one
    /// before.
    fn next(host: &mut Host) -> Flume {
        let flume = Flume(Scripted::default());
        support::holds_in_boom(&flume.0, &[support::CLAIM]);
        host.run = Box::new(flume.0.clone());
        flume
    }

    /// Scripts `answer` to the launch of the first try of the unit `0xc0 + n`
    /// named `name`.
    fn answers(flume: &Flume, n: u8, name: &str, answer: Said) {
        let (brief, launch) = (brief_of(n, name, "the-bolt"), launch_of_unit(n, 1));
        flume.launch((name, "change", BASE), &[CLAIM], &brief, &launch, answer);
    }

    fn launch_of_first() -> Value {
        by_id(
            launched(20, PLACE, "first", "flume/change@5", BASE),
            &launch_of_unit(1, 1),
        )
    }

    /// Where the place of `first` stands on the host.
    const AT_FIRST: &str = "/places/1/change--first";

    /// Scripts the places on the host that are named `change--first`, each by its
    /// location and its id.
    fn lists(flume: &Flume, places: &[(&str, &str)]) {
        let listed = places
            .iter()
            .map(|(at, _)| json!({"place": at, "repository": CLONE, "name": "change--first"}));
        let listed = json!({"list": {"places": listed.collect::<Vec<_>>()}});
        let said = Said::code(0).stdout(listed.to_string());
        flume.0.script("flume", &["list", "--json"], said);
        for (at, id) in places {
            let status = json!({"status": {"places": [{"store_id": id}]}});
            let asked = ["status", at, "--json", "--repository", CLONE];
            let said = Said::code(0).stdout(status.to_string());
            flume.0.script("flume", &asked, said);
        }
    }

    /// Scripts `answer` to the drop, with `more`, of the place at `at`.
    fn drops(flume: &Flume, at: &str, more: &[&str], answer: Said) {
        let asked = [&["drop", at], more, &["--json", "--repository", CLONE]].concat();
        flume.0.script("flume", &asked, answer);
    }

    /// The JSON of the end `outcome` of the place `place` as number `number`.
    fn an_end_of(number: i64, place: &str, outcome: &str) -> Value {
        let mut end = landed(number, place);
        end["end"]["outcome"] = json!(outcome);
        end["end"]["commit"] = Value::Null;
        end
    }

    async fn state(host: &Host, n: u8) -> UnitState {
        let (standing, _) = host.store.read().await.unwrap();
        standing.plan.unit(&id(0xc0 + n)).unwrap().state
    }

    /// How many starts the store's log holds, the bolt's among them.
    async fn count_of_starts(kit: &Kit) -> usize {
        let names = logged(kit).await.into_iter();
        names.filter(|name| name == "v1.WorkAttemptStarted").count()
    }

    /// A pass stopped once the plan held the start of `first`: the next asks
    /// for that launch by its id before it starts another unit, and writes no
    /// second start.
    #[test]
    fn a_start_whose_launch_flume_does_not_hold() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = planned(&kit, &[(2, "second")]).await;
            starts(&host, 1, BASE).await;
            answers(&flume, 1, "first", took(PLACE));
            answers(&flume, 2, "second", took(OTHER));
            flume.holds(5, 20, &[launch_of_first()]);
            let answer = run(&mut host, None).await.unwrap();
            let asked = [
                "launches 0",
                "clone",
                "launch first",
                "launch second",
                "launches 5",
            ];
            assert_eq!(flume.asked(), asked);
            let started = &answer.json["started"];
            assert_eq!(
                (&started[0]["name"], &started[0]["number"]),
                (&json!("first"), &json!(20))
            );
            assert_eq!(started[1]["name"], "second");
            assert_eq!(count_of_starts(&kit).await, 3);
        });
    }

    /// flume holds the launch that the start names, beside launches of other
    /// places, one of no repository and one that does not read: nothing is
    /// asked for again, and nothing of them is said.
    #[test]
    fn a_start_whose_launch_flume_holds() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = planned(&kit, &[]).await;
            starts(&host, 1, BASE).await;
            let flume = next(&mut host);
            let mut others = [
                launched(21, OTHER, "first", "flume/change@5", BASE),
                launch_of_first(),
            ];
            others[0]["launch"]["repository"] = Value::Null;
            others[1]["number"] = json!(22);
            others[1]["place"] = json!("f".repeat(32));
            others[1]["launch"]["launch_id"] = json!("lch-another");
            others[1]["launch"]["repository"] = json!({"folder": "/r"});
            let [no_repository, another_form] = others;
            let records = [
                based(1, 1, "the-bolt"),
                launch_of_first(),
                no_repository,
                another_form,
            ];
            flume.holds(0, 22, &records);
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(flume.asked(), ["launches 0"]);
            assert_eq!(answer.json["unrecorded"], json!([]));
            assert_eq!(answer.json["not_started"], json!([]));
            assert_eq!(count_of_starts(&kit).await, 2);
        });
    }

    /// flume refuses the launch as no lock records the kind: the unit comes
    /// back with flume's words and the command that locks it. Once a person
    /// did, no pass asks for it again by itself, and after a retry a pass
    /// starts its second try.
    #[test]
    fn a_kind_that_no_lock_records_and_then_does() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = planned(&kit, &[]).await;
            let world = World::default();
            world.0.lock().unwrap().unlocked_kind = Some("change");
            host.run = Box::new(world.clone());
            let answer = run(&mut host, None).await.unwrap();
            let [back] = &answer.json["came_back"].as_array().unwrap()[..] else {
                panic!("{}", answer.json)
            };
            let why = "the kind change@1 is recorded in no lock: record it";
            let lock = "flume kinds lock --host change@1";
            let words = format!("its launch was refused: {why}; lock its kind first: {lock}");
            assert_eq!(back["words"], words);
            assert_eq!(back["command"], "rollway retry first");
            assert!(answer.text().contains(lock), "{}", answer.text());
            assert_eq!(answer.json["not_started"], json!([]));
            assert_eq!(state(&host, 1).await, UnitState::CameBack);

            let ids = || {
                let launches = world.calls("launch").into_iter();
                let launches = launches.filter(|call| call.contains(&"first".to_owned()));
                let given = launches.map(|call| {
                    let at = call.iter().position(|each| each == "--id").unwrap();
                    call[at + 1].clone()
                });
                given.collect::<Vec<_>>()
            };
            world.0.lock().unwrap().unlocked_kind = None;
            run(&mut host, None).await.unwrap();
            assert_eq!(ids(), [launch_of_unit(1, 1)]);

            let agent = Session::Place(Some(PLACE.to_owned()));
            let first = back::Named::Unit("first");
            let retried = back::retry(&mut host, &agent, first, None, None).await;
            retried.unwrap();
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["started"][0]["name"], "first");
            assert_eq!(ids(), [1, 2].map(|attempt| launch_of_unit(1, attempt)));
            assert_eq!(state(&host, 1).await, UnitState::Started);
        });
    }

    /// A flume too old for the id of a launch is asked once, with the id, and
    /// has refused the launch: the try has one end, and the unit comes back.
    #[test]
    fn a_flume_that_knows_no_id() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = planned(&kit, &[]).await;
            let why = "error: unexpected argument '--id' found";
            answers(&flume, 1, "first", Said::code(2).stderr(why));
            flume.holds(5, 5, &[]);
            let answer = run(&mut host, None).await.unwrap();
            let asked = ["launches 0", "clone", "launch first", "launches 5"];
            assert_eq!(flume.asked(), asked);
            let calls = flume.0.calls();
            let launch = calls.iter().find(|call| call.arguments[0] == "launch");
            assert!(launch.unwrap().arguments.contains(&launch_of_unit(1, 1)));

            let written = events(&kit).await.split_off(3);
            let [(made, _), (start, _), (end, args)] = &written[..] else {
                panic!("{written:?}")
            };
            assert_eq!(
                [&**made, start, end],
                [
                    "v1.BoltBranchCreated",
                    "v1.WorkAttemptStarted",
                    "v1.WorkAttemptFinished"
                ]
            );
            assert_eq!(args["launch"], launch_of_unit(1, 1));
            assert_eq!(
                (&args["outcome"], &args["words"], &args["seq"]),
                (&json!("refused"), &json!(why), &Value::Null)
            );
            let back = &answer.json["came_back"][0];
            assert_eq!(back["words"], format!("its launch was refused: {why}"));
            assert_eq!(state(&host, 1).await, UnitState::CameBack);
        });
    }

    /// flume does not run at the launch: no end is written, the unit stays
    /// started and is named with why, and the next pass asks by the same id.
    #[test]
    fn a_flume_that_did_not_run() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = planned(&kit, &[]).await;
            // No answer is scripted to the launch, so the program is not there.
            flume.holds(5, 5, &[]);
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["not_started"][0]["name"], "first");
            let why = answer.json["not_started"][0]["why"].as_str().unwrap();
            assert!(why.contains("did not run"), "{why}");
            assert_eq!(answer.json["came_back"], json!([]));
            assert_eq!(state(&host, 1).await, UnitState::Started);

            let flume = next(&mut host);
            holds_the_bolt(&flume);
            answers(&flume, 1, "first", took(PLACE));
            flume.holds(5, 20, &[launch_of_first()]);
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["started"][0]["name"], "first");
            assert_eq!(count_of_starts(&kit).await, 2);
        });
    }

    /// A member's key made in software, which `host` signs with from then on.
    fn a_member_signs(kit: &Kit, host: &mut Host) -> (SoftKeys, PathBuf) {
        let keys = SoftKeys::default();
        let path = kit.state().join("id_ed25519_sk");
        keys.make(&path, Made::Ed25519Sk);
        host.keys = Box::new(keys.clone());
        (keys, path)
    }

    /// flume does not run at the launch of a unit, nor when a member drops it:
    /// one touch of the key takes the launch back and drops the unit, in one
    /// write. The place that flume makes later is dropped once, by its id.
    #[test]
    fn a_unit_dropped_that_flume_never_confirmed() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = planned(&kit, &[]).await;
            let (keys, key) = a_member_signs(&kit, &mut host);
            // No answer is scripted to the launch, so the program is not there.
            flume.holds(5, 5, &[]);
            run(&mut host, None).await.unwrap();
            assert_eq!(state(&host, 1).await, UnitState::Started);
            let before = events(&kit).await.len();

            next(&mut host);
            let first = back::Named::Unit("first");
            let dropped = back::drop(&mut host, first, None, Some(&key)).await;
            dropped.unwrap();
            assert_eq!(keys.signatures(), 1);
            let written = events(&kit).await.split_off(before);
            let [(end, ended), (removal, removed)] = &written[..] else {
                panic!("{written:?}")
            };
            assert_eq!(
                [&**end, removal],
                ["v1.WorkAttemptFinished", "v1.WorkRemoved"]
            );
            let launch = launch_of_unit(1, 1);
            assert_eq!([&ended["launch"], &removed["launch"]], [&launch, &launch]);
            assert_eq!(
                (&ended["outcome"], &ended["seq"]),
                (&json!("canceled"), &Value::Null)
            );
            let words = ended["words"].as_str().unwrap();
            assert!(
                words.starts_with("Flume never confirmed the launch"),
                "{words}"
            );
            assert_eq!(state(&host, 1).await, UnitState::Dropped);

            let log = events(&kit).await;
            let flume = next(&mut host);
            let mut records = vec![based(1, 1, "the-bolt"), launch_of_first()];
            flume.holds(0, 20, &records);
            lists(&flume, &[(AT_FIRST, PLACE)]);
            drops(&flume, AT_FIRST, &[], Said::code(0).stdout("{}"));
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(flume.asked(), ["launches 0", "list", "status", "drop"]);
            let [change] = &answer.json["bolts"].as_array().unwrap()[..] else {
                panic!("{}", answer.json)
            };
            assert_eq!(
                (&change["unit"], &change["change"]),
                (&json!("first"), &json!("dropped"))
            );
            let words =
                "Flume made a place for its launch, which you took back, so the place is dropped";
            assert_eq!(change["words"], words);

            let flume = next(&mut host);
            records.push(an_end_of(21, PLACE, "dropped"));
            flume.holds(0, 21, &records);
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(flume.asked(), ["launches 0"]);
            assert_eq!(answer.json["bolts"], json!([]));
            assert_eq!(events(&kit).await, log);
        });
    }

    /// The host over a plan of `first`, which a member dropped before flume
    /// confirmed its launch, and of each of `more`, still queued.
    async fn taken_back(kit: &Kit, more: &[(u8, &str)]) -> Host {
        let (mut host, _) = planned(kit, more).await;
        let (_, key) = a_member_signs(kit, &mut host);
        starts(&host, 1, BASE).await;
        next(&mut host);
        let first = back::Named::Unit("first");
        let dropped = back::drop(&mut host, first, None, Some(&key)).await;
        dropped.unwrap();
        assert_eq!(state(&host, 1).await, UnitState::Dropped);
        host
    }

    /// The one change of the unit `first` that `answer` gives.
    fn change_of_first(answer: &Answer) -> Value {
        let changes = answer.json["bolts"].as_array().unwrap().iter();
        let of_first: Vec<_> = changes.filter(|each| each["unit"] == "first").collect();
        let [change] = of_first[..] else {
            panic!("{}", answer.json)
        };
        change.clone()
    }

    /// What a pass does by what flume holds of a launch that a member took back.
    #[test]
    fn a_launch_taken_back_and_what_flume_holds() {
        #[derive(Clone, Copy, Debug, PartialEq)]
        enum Holds {
            /// Its place, live, which flume drops.
            Live,
            /// A live place by hand of the unit's name alone.
            ByHand,
            /// Its place, which landed.
            Landed,
            /// Its place, live, which flume refuses to drop.
            Refuses,
            /// Its place, live, of whose drop flume gives no answer, though it
            /// drops it.
            Silent,
        }
        const SECOND: [(u8, &str); 1] = [(2, "second")];
        const COMMAND: &str = "flume drop change--first --repository /clones/rollway";
        for (holds, more) in [
            (Holds::Live, &SECOND[..]),
            (Holds::ByHand, &SECOND[..]),
            (Holds::Landed, &[]),
            (Holds::Refuses, &SECOND[..]),
            (Holds::Silent, &[]),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = taken_back(&kit, more).await;
                let before = events(&kit).await;
                let flume = next(&mut host);
                flume.clones(Some(CLONE));
                answers(&flume, 2, "second", took(OTHER));
                let mut records = vec![based(1, 1, "the-bolt")];
                records.push(match holds {
                    Holds::ByHand => launched(20, PLACE, "first", "flume/change@5", BASE),
                    _ => launch_of_first(),
                });
                if holds == Holds::Landed {
                    records.push(landed(21, PLACE));
                }
                flume.holds(0, 21, &records);
                flume.holds(21, 21, &[]);
                lists(
                    &flume,
                    &[("/places/2/change--first", OTHER), (AT_FIRST, PLACE)],
                );
                let why = "the merge queue holds its branch";
                match holds {
                    Holds::Live => drops(&flume, AT_FIRST, &[], Said::code(0).stdout("{}")),
                    Holds::Refuses => drops(&flume, AT_FIRST, &[], refused(why)),
                    _ => {}
                }
                let answer = run(&mut host, None).await.unwrap();
                let asked = flume.asked();
                let at = |call: &str| asked.iter().position(|each| each == call);
                let is_live = matches!(holds, Holds::Live | Holds::Refuses | Holds::Silent);
                assert_eq!(at("drop").is_some(), is_live, "{holds:?} {asked:?}");
                assert_eq!(state(&host, 1).await, UnitState::Dropped);
                if !more.is_empty() {
                    // The other unit is launched all the same, after the drop.
                    assert_eq!(answer.json["started"][0]["name"], "second");
                    assert!(at("drop") < at("launch second"), "{asked:?}");
                }
                match holds {
                    Holds::Live => {
                        assert_eq!(change_of_first(&answer)["change"], "dropped");
                    }
                    Holds::ByHand => {
                        assert!(!answer.json["bolts"].to_string().contains("first"));
                    }
                    Holds::Landed => {
                        let change = change_of_first(&answer);
                        assert_eq!(change["change"], "landed");
                        let commit = "a".repeat(40);
                        let words = format!(
                            "its work landed on {BASE} at {commit} after it was dropped, and nothing is undone"
                        );
                        assert_eq!(change["words"], words);
                        assert!(answer.text().contains(&words), "{}", answer.text());
                        assert_eq!(events(&kit).await, before);
                    }
                    Holds::Refuses => {
                        let change = change_of_first(&answer);
                        assert_eq!(change["change"], "not_ended");
                        assert!(change["words"].as_str().unwrap().contains(why), "{change}");
                        assert_eq!(change["command"], COMMAND);
                        let said = format!("{why}: {COMMAND}");
                        assert!(answer.text().contains(&said), "{}", answer.text());
                    }
                    Holds::Silent => {
                        assert_eq!(change_of_first(&answer)["change"], "not_ended");
                        let flume = next(&mut host);
                        records.push(an_end_of(22, PLACE, "dropped"));
                        flume.holds(0, 22, &records);
                        let answer = run(&mut host, None).await.unwrap();
                        assert_eq!(flume.asked(), ["launches 0"]);
                        assert_eq!(answer.json["bolts"], json!([]));
                    }
                }
            });
        }
    }

    /// The script, with the moment of each drop that flume is asked for on the
    /// kit's clock.
    struct Timed(Scripted, Arc<Mutex<Vec<Instant>>>);

    impl Run for Timed {
        fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
            if call
                .command()
                .get_args()
                .next()
                .is_some_and(|act| act == "drop")
            {
                self.1.lock().unwrap().push(Instant::now());
            }
            self.0.output(call, halt)
        }
    }

    /// flume refuses to drop the place of a launch taken back while its agent
    /// works: a minute later the pass asks once more, by force.
    #[test]
    fn a_place_whose_agent_works_is_dropped_by_force() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = taken_back(&kit, &[]).await;
            let flume = next(&mut host);
            flume.holds(0, 20, &[based(1, 1, "the-bolt"), launch_of_first()]);
            lists(&flume, &[(AT_FIRST, PLACE)]);
            let why = "the place's agent is not quiet: it works";
            drops(&flume, AT_FIRST, &[], refused(why));
            drops(&flume, AT_FIRST, &["--force"], Said::code(0).stdout("{}"));
            let at: Arc<Mutex<Vec<Instant>>> = Arc::default();
            host.run = Box::new(Timed(flume.0.clone(), Arc::clone(&at)));
            let answer = run(&mut host, None).await.unwrap();
            let calls = flume.0.calls().into_iter().map(|call| call.arguments);
            let calls: Vec<_> = calls.filter(|call| call[0] == "drop").collect();
            let rest = ["--json", "--repository", CLONE];
            let asked = [&["drop", AT_FIRST][..], &rest].concat();
            let forced = [&["drop", AT_FIRST, "--force"][..], &rest].concat();
            assert_eq!(calls, [asked, forced]);
            let at = at.lock().unwrap().clone();
            assert!(at[1] - at[0] >= Duration::from_secs(60), "{at:?}");
            let change = change_of_first(&answer);
            assert_eq!(change["change"], "dropped", "{change}");
        });
    }

    /// What a drop of the started `first` does by what flume's store holds of its
    /// launch, by the id alone: refused with the command that comes first where
    /// flume holds it, and taken where it does not, also beside a place by hand
    /// of the unit's name. It never asks for the launch.
    #[test]
    fn a_started_unit_that_a_member_drops() {
        let by_hand = launched(21, OTHER, "first", "flume/change@5", BASE);
        let drops = format!("flume drop change--first --repository {CLONE}");
        let live = "it runs in a place of flume's, so end that first";
        let ended = "its place has ended, and no run has recorded that yet";
        // What flume's store holds, or none of a start that names a place and no
        // launch; why the drop is refused and the command that comes first, or
        // none where it is taken; and flume's calls.
        let cases = [
            (
                Some(vec![launch_of_first()]),
                Some((live, drops.clone())),
                vec!["launches 0", "clone"],
            ),
            (
                Some(vec![launch_of_first(), landed(31, PLACE)]),
                Some((ended, "rollway run".to_owned())),
                vec!["launches 0"],
            ),
            (Some(vec![]), None, vec!["launches 0"]),
            (Some(vec![by_hand]), None, vec!["launches 0"]),
            (None, Some((live, drops)), vec!["clone"]),
        ];
        for (records, refused, calls) in cases {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, _) = planned(&kit, &[]).await;
                let (keys, key) = a_member_signs(&kit, &mut host);
                let flume = next(&mut host);
                flume.clones(Some(CLONE));
                if let Some(records) = &records {
                    starts(&host, 1, BASE).await;
                    flume.holds(0, 31, records);
                } else {
                    let start = json!({
                        "unit": id(0xc1), "place": PLACE, "branch": BASE,
                        "at": support::AT, "seq": 20,
                    });
                    support::write(&host, "v1.UnitStarted", start).await;
                }
                let before = events(&kit).await;
                let first = back::Named::Unit("first");
                let dropped = back::drop(&mut host, first, None, Some(&key)).await;
                let asked = flume.asked().into_iter();
                // The bolt goes with its one unit, and its own place is looked at.
                let asked: Vec<String> = asked.take(calls.len()).collect();
                assert_eq!(asked, calls, "{records:?}");
                let all = flume.asked();
                let reads = all.iter().filter(|call| call.starts_with("launches"));
                assert_eq!(reads.count(), usize::from(records.is_some()));
                assert!(!all.iter().any(|call| call.starts_with("launch ")));
                let Some((why, command)) = refused else {
                    let answer = dropped.unwrap().returned(&host);
                    let words = "Flume never confirmed the launch: its store holds no such launch";
                    let launch = launch_of_unit(1, 1);
                    let canceled = json!({"launch": launch, "words": words});
                    assert_eq!(answer.json["canceled"], canceled);
                    assert!(!answer.text().contains("change--first"));
                    let written = events(&kit).await.split_off(before.len());
                    assert_eq!(written[0].1["words"], words);
                    assert_eq!(state(&host, 1).await, UnitState::Dropped);
                    assert_eq!(keys.signatures(), 1);
                    return;
                };
                let Err(Refused::Rules(refusal)) = dropped else {
                    panic!("{dropped:?}")
                };
                assert_eq!(refusal.rule, Rule::UnitNotQueued);
                let said = format!("(first) is started, not queued: {why}: {command};");
                assert!(refusal.words.contains(&said), "{}", refusal.words);
                let again = "rollway drop --unit first";
                assert!(refusal.words.ends_with(again), "{}", refusal.words);
                let names_drop = refusal.words.contains("flume drop");
                assert_eq!(names_drop, why == live, "{}", refusal.words);
                assert_eq!(refusal.next, Some(command));
                assert_eq!(events(&kit).await, before);
                assert_eq!(keys.signatures(), 0);
            });
        }
    }

    /// flume says that its host was not reached, or broke off at the launch: that
    /// is no refusal, so no end is written, the unit stays started and is named
    /// with flume's words, and the next pass asks by the same id.
    #[test]
    fn a_launch_that_flume_did_not_answer() {
        for why in support::NO_ANSWERS {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, flume) = planned(&kit, &[]).await;
                answers(&flume, 1, "first", refused(why));
                flume.holds(5, 5, &[]);
                let answer = run(&mut host, None).await.unwrap();
                assert_eq!(answer.json["not_started"][0]["name"], "first");
                assert_eq!(answer.json["not_started"][0]["why"], why);
                assert_eq!(answer.json["came_back"], json!([]));
                assert_eq!(state(&host, 1).await, UnitState::Started);
                let written = events(&kit).await;
                let mut names = written.iter().map(|(name, _)| name);
                assert!(!names.any(|name| name == "v1.WorkAttemptFinished"));

                let flume = next(&mut host);
                holds_the_bolt(&flume);
                answers(&flume, 1, "first", took(PLACE));
                flume.holds(5, 20, &[launch_of_first()]);
                let answer = run(&mut host, None).await.unwrap();
                assert_eq!(answer.json["started"][0]["name"], "first");
                assert_eq!(count_of_starts(&kit).await, 2);
            });
        }
    }

    /// A person launched a place of the unit's repository, kind and name: the
    /// unit's own launch is asked for, and refused for that place, so the unit
    /// comes back with flume's words. The place's landing is not the unit's.
    #[test]
    fn a_launch_by_hand_of_a_units_name() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = planned(&kit, &[]).await;
            let flume = next(&mut host);
            let by_hand = launched(2, OTHER, "first", "flume/change@5", BASE);
            let records = [based(1, 1, "the-bolt"), by_hand, landed(6, OTHER)];
            flume.holds(0, 5, &records[..2]);
            flume.clones(Some(CLONE));
            let why = format!("the place change--first stands already as {OTHER}");
            answers(&flume, 1, "first", refused(&why));
            flume.holds(5, 6, &records[2..]);
            let answer = run(&mut host, None).await.unwrap();
            let back = &answer.json["came_back"][0];
            assert_eq!(back["words"], format!("its launch was refused: {why}"));

            let flume = next(&mut host);
            flume.holds(0, 6, &records);
            run(&mut host, None).await.unwrap();
            assert_eq!(flume.asked(), ["launches 0"]);
            assert_eq!(state(&host, 1).await, UnitState::CameBack);
            let written = events(&kit).await.split_off(3);
            let [(made, _), (start, _), (end, args)] = &written[..] else {
                panic!("{written:?}")
            };
            assert_eq!(
                [&**made, start, end],
                [
                    "v1.BoltBranchCreated",
                    "v1.WorkAttemptStarted",
                    "v1.WorkAttemptFinished"
                ]
            );
            assert_eq!((&args["words"], &args["seq"]), (&json!(why), &Value::Null));
        });
    }
}

/// A bolt's start, which is in the plan before flume is asked for its place, and
/// the end of its launch.
#[cfg(test)]
mod of_bolts {
    use std::sync::{Arc, Mutex};

    use rollway_rules::BoltState;
    use weir_resident::kit::{self, Kit, Scripted, Setup};

    use super::scripts::{
        brief_of, by_id, host, landed, launch_of_bolt, launch_of_unit, launched, refused, starts,
        starts_bolt, took, Flume, Looking, Meanwhile, CLONE,
    };
    use super::*;
    use crate::commands::follow::world::{queued, World};
    use crate::commands::support::{
        self, approved, events, id, made_bolt, removal, unit, CLAIM, OTHER, PLACE, ROLLWAY,
    };
    use crate::store::open::tests::folders;

    const BASE: &str = "bolt/the-bolt";

    /// Approves a plan of the bolt `the-bolt` with the unit `first` alone.
    async fn one_unit(host: &Host) {
        let units = [unit(&id(0xc1), Some(&id(0xb1)), "first", &[])];
        approved(host, id(0xa1), &[made_bolt(&id(0xb1), "the-bolt")], &units).await;
    }

    /// The host over the plan of [`one_unit`], and the script of a flume that
    /// holds `records`, names the default branch `main` and takes the launch of
    /// `first`.
    async fn planned(kit: &Kit, records: &[Value]) -> (Host, Flume) {
        let (host, flume) = with_no_branch(kit).await;
        flume.holds(0, 5, records);
        flume.binds("main");
        flume.holds(5, 21, &[]);
        (host, flume)
    }

    /// The same host, and the script of the clone and of flume's taking of the
    /// launch of `first` alone.
    async fn with_no_branch(kit: &Kit) -> (Host, Flume) {
        let (host, flume) = host(kit);
        one_unit(&host).await;
        flume.clones(Some(CLONE));
        takes_first(&flume);
        (host, flume)
    }

    fn takes_first(flume: &Flume) {
        let brief = brief_of(1, "first", "the-bolt");
        let of = ("first", "change", BASE);
        flume.launch(of, &[CLAIM], &brief, &launch_of_unit(1, 1), took(PLACE));
    }

    /// The script of flume at the next pass, in the place of the one before.
    fn next(host: &mut Host) -> Flume {
        let flume = Flume(Scripted::default());
        host.run = Box::new(flume.0.clone());
        flume
    }

    /// The launch, as number `number`, of the place `place` of `the-bolt` by the
    /// id `launch`.
    fn its_launch(number: i64, place: &str, launch: &str) -> Value {
        let launched = launched(number, place, "the-bolt", "rollway/bolt@1", "main");
        by_id(launched, launch)
    }

    /// The events past the plan's two, each by its name and its arguments.
    async fn written(kit: &Kit) -> Vec<(String, Value)> {
        events(kit).await.split_off(2)
    }

    /// How many starts and ends of a bolt's tries the log holds.
    async fn count_of(kit: &Kit) -> (usize, usize) {
        let events = written(kit).await;
        let count = |event: &str| {
            let of_event = events.iter().filter(|(name, _)| name == event);
            let of_bolt = of_event.filter(|(_, args)| args["work"]["type"] == "bolt");
            of_bolt.count()
        };
        (
            count("v1.WorkAttemptStarted"),
            count("v1.WorkAttemptFinished"),
        )
    }

    /// The plan's bolt `the-bolt`.
    async fn held(host: &Host) -> Bolt {
        let (standing, _) = host.store.read().await.unwrap();
        standing.plan.bolt(&id(0xb1)).unwrap().clone()
    }

    /// The one change of the bolts of `answer`, and its words.
    fn the_change(answer: &Answer) -> (&str, &str) {
        let [change] = &answer.json["bolts"].as_array().unwrap()[..] else {
            panic!("{}", answer.json)
        };
        let words = change["words"].as_str().unwrap_or_default();
        (change["change"].as_str().unwrap(), words)
    }

    #[test]
    fn a_bolt_launched_and_recorded() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = planned(&kit, &[]).await;
            let launch = launch_of_bolt(1, 1);
            flume.launch_bolt(("the-bolt", "main"), &launch, took(OTHER));
            let answer = run(&mut host, None).await.unwrap();
            let asked = [
                "launches 0",
                "clone",
                "status",
                "launch the-bolt",
                "launch first",
                "launches 5",
            ];
            assert_eq!(flume.asked(), asked);
            assert_eq!(the_change(&answer), ("started", ""));
            assert_eq!(answer.json["bolts"][0]["branch"], "main");
            assert_eq!(answer.json["started"][0]["name"], "first");

            let written = written(&kit).await;
            let start = json!({
                "work": {"type": "bolt", "id": id(0xb1)},
                "launch": launch,
                "attempt": 1,
                "branch": "main",
                "at": support::NOW,
            });
            assert_eq!(written[0], ("v1.WorkAttemptStarted".to_owned(), start));
            assert_eq!(written[1].1["work"]["type"], "unit");
            assert_eq!(written.len(), 2);
            let position = host.store.reading(|reading| reading.position()).await;
            assert_eq!(position, Ok(0));
        });
    }

    /// Another command that reads the plan finds the bolt started while flume is
    /// asked for its launch, and not before.
    #[test]
    fn a_bolts_start_is_in_the_plan_while_flume_is_asked() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = planned(&kit, &[]).await;
            flume.launch_bolt(("the-bolt", "main"), &launch_of_bolt(1, 1), took(OTHER));
            let read = Arc::new(Mutex::new(Vec::new()));
            host.run = Box::new(Looking {
                script: flume.0.clone(),
                folders: folders(&kit),
                read: Arc::clone(&read),
            });
            run(&mut host, None).await.unwrap();
            let read = read.lock().unwrap();
            let started = read.iter().filter(|(act, _)| act != "show");
            let started = started.map(|(act, plan)| (&**act, plan.plan.bolts[0].started));
            assert_eq!(
                started.collect::<Vec<_>>(),
                [
                    ("launches", false),
                    ("clone", false),
                    ("status", false),
                    ("launch", true),
                    ("launch", true),
                    ("launches", true),
                ]
            );
        });
    }

    /// The host's flume writes the drop of `the-bolt`, which `launch` names, once
    /// it is asked for `at`.
    async fn dropped_at(
        kit: &Kit,
        host: &mut Host,
        flume: &Flume,
        at: &'static str,
        launch: Value,
    ) {
        let work = json!({"type": "bolt", "id": id(0xb1)});
        let drop = removal(host, work, launch).await;
        host.run = Box::new(Meanwhile {
            flume: flume.0.clone(),
            folders: folders(kit),
            at,
            event: Mutex::new(Some(drop)),
        });
    }

    #[test]
    fn a_bolt_dropped_before_its_start_is_written() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = planned(&kit, &[]).await;
            dropped_at(&kit, &mut host, &flume, "--binding", Value::Null).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(the_change(&answer), ("not_started", DROPPED));
            assert_eq!(flume.asked(), ["launches 0", "clone", "status"]);
            assert_eq!(count_of(&kit).await, (0, 0));
        });
    }

    #[test]
    fn a_bolt_dropped_before_flume_is_asked() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = planned(&kit, &[]).await;
            starts_bolt(&host, 1, 1).await;
            let launch = json!(launch_of_bolt(1, 1));
            dropped_at(&kit, &mut host, &flume, "clone", launch).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(the_change(&answer), ("not_started", DROPPED));
            assert_eq!(flume.asked(), ["launches 0", "clone"]);
            assert_eq!(count_of(&kit).await, (1, 0));
        });
    }

    #[test]
    fn a_bolt_from_another_default_branch() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = with_no_branch(&kit).await;
            flume.holds(0, 5, &[]);
            flume.binds("trunk");
            flume.holds(5, 5, &[]);
            flume.launch_bolt(("the-bolt", "trunk"), &launch_of_bolt(1, 1), took(OTHER));
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(the_change(&answer), ("started", ""));
            assert_eq!(answer.json["bolts"][0]["branch"], "trunk");
            assert_eq!(written(&kit).await[0].1["branch"], "trunk");
        });
    }

    /// Where flume names no default branch, nothing is written and flume is asked
    /// for no launch, and the bolt is named with flume's words.
    #[test]
    fn a_default_branch_that_flume_does_not_give_of_a_bolt() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = with_no_branch(&kit).await;
            flume.holds(0, 5, &[]);
            let why = "the repository names no default branch";
            let asked = ["status", "--binding", "--json", "--repository", CLONE];
            flume.0.script("flume", &asked, refused(why));
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(the_change(&answer), ("not_started", why));
            assert_eq!(flume.asked(), ["launches 0", "clone", "status"]);
            assert_eq!(count_of(&kit).await, (0, 0));
        });
    }

    /// A pass stopped once the plan held the start: the next asks for that launch
    /// by its id, from the branch of the start, and writes no second start.
    #[test]
    fn a_bolts_start_whose_launch_flume_does_not_hold() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = planned(&kit, &[]).await;
            starts_bolt(&host, 1, 1).await;
            flume.launch_bolt(("the-bolt", "main"), &launch_of_bolt(1, 1), took(OTHER));
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(the_change(&answer), ("started", ""));
            let asked = [
                "launches 0",
                "clone",
                "launch the-bolt",
                "launch first",
                "launches 5",
            ];
            assert_eq!(flume.asked(), asked);
            assert_eq!(count_of(&kit).await, (1, 0));
        });
    }

    #[test]
    fn a_bolts_start_whose_launch_flume_holds() {
        kit::run(Setup::default(), |kit| async move {
            let launch = its_launch(3, OTHER, &launch_of_bolt(1, 1));
            let (mut host, flume) = planned(&kit, &[launch]).await;
            starts_bolt(&host, 1, 1).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["bolts"], json!([]));
            let asked = ["launches 0", "clone", "launch first", "launches 5"];
            assert_eq!(flume.asked(), asked);
            assert_eq!(count_of(&kit).await, (1, 0));
        });
    }

    /// flume does not run at the launch: the bolt stays started and is named with
    /// why, no unit of it starts, and the next pass asks by the same id. A
    /// launch that flume holds all the same has started.
    #[test]
    fn a_flume_that_did_not_run_at_a_bolts_launch() {
        kit::run(Setup::default(), |kit| async move {
            // No answer is scripted to the launch, so the program is not there.
            let (mut host, flume) = planned(&kit, &[]).await;
            let answer = run(&mut host, None).await.unwrap();
            let (change, words) = the_change(&answer);
            assert_eq!(change, "not_started");
            assert!(words.contains("did not run"), "{words}");
            let asked = [
                "launches 0",
                "clone",
                "status",
                "launch the-bolt",
                "launches 5",
            ];
            assert_eq!(flume.asked(), asked);
            assert!(held(&host).await.started);

            let flume = next(&mut host);
            flume.holds(0, 5, &[]);
            flume.clones(Some(CLONE));
            let launch = its_launch(6, OTHER, &launch_of_bolt(1, 1));
            flume.holds(5, 21, &[launch]);
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(the_change(&answer), ("started", ""));
            assert_eq!(flume.asked()[2], "launch the-bolt");
            assert_eq!(count_of(&kit).await, (1, 0));
        });
    }

    /// flume says that its host was not reached, or broke off at the launch: no
    /// end is written, the bolt stays started and is named with flume's words,
    /// and the next pass asks by the same id.
    #[test]
    fn a_bolts_launch_that_flume_did_not_answer() {
        for why in support::NO_ANSWERS {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, flume) = planned(&kit, &[]).await;
                let launch = launch_of_bolt(1, 1);
                flume.launch_bolt(("the-bolt", "main"), &launch, refused(why));
                let answer = run(&mut host, None).await.unwrap();
                assert_eq!(the_change(&answer), ("not_started", why));
                assert_eq!(count_of(&kit).await, (1, 0));
                assert!(held(&host).await.started);

                let flume = next(&mut host);
                flume.holds(0, 5, &[]);
                flume.clones(Some(CLONE));
                flume.launch_bolt(("the-bolt", "main"), &launch, took(OTHER));
                takes_first(&flume);
                flume.holds(5, 21, &[]);
                let answer = run(&mut host, None).await.unwrap();
                assert_eq!(the_change(&answer), ("started", ""));
                assert_eq!(count_of(&kit).await, (1, 0));
            });
        }
    }

    /// The host over the plan of [`one_unit`], and a flume that goes on as its
    /// places do.
    async fn of_a_world(kit: &Kit) -> (Host, World) {
        let mut host = support::host(kit, "");
        let world = World::default();
        host.run = Box::new(world.clone());
        one_unit(&host).await;
        (host, world)
    }

    /// The one end of a bolt's try that the log holds.
    async fn the_end(kit: &Kit) -> Value {
        let ends = written(kit).await.into_iter();
        let ends = ends.filter(|(name, args)| {
            name == "v1.WorkAttemptFinished" && args["work"]["type"] == "bolt"
        });
        let ends: Vec<Value> = ends.map(|(_, args)| args).collect();
        let [end] = &ends[..] else { panic!("{ends:?}") };
        end.clone()
    }

    /// The names of the events of `the-bolt`'s runs in the log, in its order, and
    /// the arguments of each `v1.BoltBranchCreated`.
    async fn branches(kit: &Kit) -> (Vec<String>, Vec<Value>) {
        let events = written(kit).await.into_iter();
        let of_bolt = events.filter(|(_, args)| {
            args["bolt"] == json!(id(0xb1)) || args["work"]["id"] == json!(id(0xb1))
        });
        let of_bolt: Vec<_> = of_bolt.collect();
        let made = of_bolt.iter().filter(|(name, _)| name == BRANCH);
        let made = made.map(|(_, args)| args.clone()).collect();
        (of_bolt.into_iter().map(|(name, _)| name).collect(), made)
    }

    const BRANCH: &str = "v1.BoltBranchCreated";
    const STARTED: &str = "v1.WorkAttemptStarted";
    const FINISHED: &str = "v1.WorkAttemptFinished";
    const CLOSED: &str = "v1.BoltClosed";

    /// flume's store shows the place that a pass asked for: that pass writes that
    /// the bolt's branch was made, by the launch's own record, and the next writes
    /// it no second time.
    #[test]
    fn a_bolts_branch_that_flumes_store_shows() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = of_a_world(&kit).await;
            for _ in 0..2 {
                run(&mut host, None).await.unwrap();
                let made = json!({
                    "bolt": id(0xb1), "launch": launch_of_bolt(1, 1),
                    "branch": BASE, "seq": 1, "at": "2026-12-12T10:00:00Z",
                });
                let (names, branches) = branches(&kit).await;
                assert_eq!(names, [STARTED, BRANCH]);
                assert_eq!(branches, [made]);
            }
            let position = host.store.reading(|reading| reading.position()).await;
            assert_eq!(position, Ok(0));
        });
    }

    /// A launch that flume refused made no branch, whether flume says so in its
    /// answer or by its store.
    #[test]
    fn a_bolts_branch_of_a_refused_launch() {
        for in_store in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = of_a_world(&kit).await;
                if in_store {
                    starts_bolt(&host, 1, 1).await;
                    launched_beside(&world);
                    world
                        .0
                        .lock()
                        .unwrap()
                        .end("bolt--the-bolt", "refused", None);
                } else {
                    world.0.lock().unwrap().unknown = Some("rollway/bolt");
                }
                for _ in 0..2 {
                    run(&mut host, None).await.unwrap();
                    assert_eq!(branches(&kit).await.0, [STARTED, FINISHED]);
                }
            });
        }
    }

    /// flume took the launch of the first try of `the-bolt`, and no pass read it.
    fn launched_beside(world: &World) {
        let launch = Launch {
            kind: "rollway/bolt".into(),
            name: "the-bolt".into(),
            base: Some("main".into()),
            id: Some(launch_of_bolt(1, 1)),
            ..Launch::default()
        };
        flume::launch(world, &launch).unwrap();
    }

    /// A place that ended before any pass read its launch: the record of its
    /// branch comes first, and the bolt's close or its end after it.
    #[test]
    fn a_bolts_branch_before_its_end() {
        for (outcome, commit, last) in
            [("landed", Some(NEWER), CLOSED), ("dropped", None, FINISHED)]
        {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = of_a_world(&kit).await;
                starts_bolt(&host, 1, 1).await;
                launched_beside(&world);
                world
                    .0
                    .lock()
                    .unwrap()
                    .end("bolt--the-bolt", outcome, commit);
                run(&mut host, None).await.unwrap();
                let (names, made) = branches(&kit).await;
                assert_eq!(names, [STARTED, BRANCH, last]);
                assert_eq!(made[0]["seq"], 1);
            });
        }
    }

    #[test]
    fn a_bolts_branch_of_each_try() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = of_a_world(&kit).await;
            run(&mut host, None).await.unwrap();
            world
                .0
                .lock()
                .unwrap()
                .end("bolt--the-bolt", "dropped", None);
            run(&mut host, None).await.unwrap();
            retried(&host, 1).await;
            for _ in 0..2 {
                run(&mut host, None).await.unwrap();
                let (_, made) = branches(&kit).await;
                let of: Vec<_> = made.iter().map(|each| each["launch"].clone()).collect();
                let tries = [1, 2].map(|attempt| json!(launch_of_bolt(1, attempt)));
                assert_eq!(of, tries);
            }
        });
    }

    /// Has the store take no `v1.BoltBranchCreated`, or take each again.
    fn takes_no_branch(kit: &Kit, takes_none: bool) {
        let log = kit.data().join("stores/rollway_local/eventlog.db");
        let log = rusqlite::Connection::open(log).unwrap();
        let sql = if takes_none {
            "CREATE TRIGGER no_branch BEFORE INSERT ON eventlog \
             WHEN NEW.name = 'v1.BoltBranchCreated' \
             BEGIN SELECT RAISE(ABORT, 'the log is full'); END"
        } else {
            "DROP TRIGGER no_branch"
        };
        log.execute_batch(sql).unwrap();
    }

    /// The store does not take the record that a bolt's branch was made: the bolt
    /// is named with why. A live place goes on, and of one that ended
    /// neither the end nor the close is written until the next pass wrote the
    /// record.
    #[test]
    fn a_bolts_branch_that_the_store_does_not_take() {
        for (outcome, commit, last) in [
            (None, None, None),
            (Some("landed"), Some(NEWER), Some(CLOSED)),
            (Some("dropped"), None, Some(FINISHED)),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = of_a_world(&kit).await;
                starts_bolt(&host, 1, 1).await;
                launched_beside(&world);
                if let Some(outcome) = outcome {
                    world
                        .0
                        .lock()
                        .unwrap()
                        .end("bolt--the-bolt", outcome, commit);
                }
                takes_no_branch(&kit, true);
                let answer = run(&mut host, None).await.unwrap();
                let (change, words) = the_change(&answer);
                assert_eq!(change, "not_recorded");
                assert!(words.ends_with("the next pass tries again"), "{words}");
                assert_eq!(branches(&kit).await.0, [STARTED]);
                let is_live = outcome.is_none();
                assert_eq!(answer.json["started"][0]["name"] == "first", is_live);

                takes_no_branch(&kit, false);
                let answer = run(&mut host, None).await.unwrap();
                let said = answer.json["bolts"].to_string();
                assert!(!said.contains("not_recorded"), "{said}");
                let expected = [STARTED, BRANCH].into_iter().chain(last);
                assert_eq!(branches(&kit).await.0, expected.collect::<Vec<_>>());
            });
        }
    }

    /// flume's record of a bolt's launch does not read, or gives no moment: no
    /// record of the branch is written and the bolt is named with why, while its
    /// unit starts, and a landing closes it.
    #[test]
    fn a_bolts_branch_whose_launch_does_not_read() {
        for value in [json!(7), json!("at noon")] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = of_a_world(&kit).await;
                starts_bolt(&host, 1, 1).await;
                launched_beside(&world);
                world.0.lock().unwrap().records[0]["launch"]["launched_at"] = value;
                let answer = run(&mut host, None).await.unwrap();
                let (change, words) = the_change(&answer);
                assert_eq!(change, "not_recorded");
                assert!(words.contains("when its branch was made"), "{words}");
                assert_eq!(answer.json["started"][0]["name"], "first");
                assert_eq!(branches(&kit).await.0, [STARTED]);

                for (place, commit) in [("change--first", ITS_END), ("bolt--the-bolt", NEWER)] {
                    let mut state = world.0.lock().unwrap();
                    state.end(place, "landed", Some(commit));
                }
                run(&mut host, None).await.unwrap();
                assert_eq!(branches(&kit).await.0, [STARTED, CLOSED]);
            });
        }
    }

    /// A bolt whose place is dropped comes back at the next pass, by flume's
    /// record, and no later pass starts it again or ends it twice.
    #[test]
    fn a_bolts_place_that_is_dropped() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = of_a_world(&kit).await;
            run(&mut host, None).await.unwrap();
            let place = "bolt--the-bolt";
            world.0.lock().unwrap().end(place, "dropped", None);
            for _ in 0..2 {
                run(&mut host, None).await.unwrap();
                let bolt = held(&host).await;
                assert_eq!((bolt.started, bolt.came_back), (false, true));
                assert_eq!(count_of(&kit).await, (1, 1));
                assert_eq!(world.launched(), [place, "change--first"]);
            }
            let end = json!({
                "work": {"type": "bolt", "id": id(0xb1)},
                "launch": launch_of_bolt(1, 1),
                "outcome": "dropped", "branch": null, "revision": null,
                "words": null, "head": null, "seq": 3,
                "at": "2026-12-12T11:00:03Z",
            });
            assert_eq!(the_end(&kit).await, end);
        });
    }

    /// flume refuses the launch of one bolt: it comes back with flume's words, no
    /// unit of it starts, and the bolt beside it and that one's unit start.
    #[test]
    fn a_bolts_launch_that_flume_refuses() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            let bolts = [
                made_bolt(&id(0xb1), "the-bolt"),
                made_bolt(&id(0xb2), "other"),
            ];
            let units = [
                unit(&id(0xc1), Some(&id(0xb1)), "first", &[]),
                unit(&id(0xc2), Some(&id(0xb2)), "second", &[]),
            ];
            approved(&host, id(0xa1), &bolts, &units).await;
            flume.holds(0, 5, &[]);
            flume.clones(Some(CLONE));
            // Asked for each bolt.
            flume.binds("main");
            flume.binds("main");
            let why = "the branch bolt/the-bolt stands already";
            flume.launch_bolt(("the-bolt", "main"), &launch_of_bolt(1, 1), refused(why));
            flume.launch_bolt(("other", "main"), &launch_of_bolt(2, 1), took(OTHER));
            let brief = brief_of(2, "second", "other");
            let of = ("second", "change", "bolt/other");
            flume.launch(of, &[CLAIM], &brief, &launch_of_unit(2, 1), took(PLACE));
            flume.holds(5, 5, &[]);
            let answer = run(&mut host, None).await.unwrap();
            let launches = flume.asked().into_iter();
            let launches: Vec<String> = launches
                .filter(|each| each.starts_with("launch "))
                .collect();
            assert_eq!(launches.len(), 3, "{launches:?}");
            assert!(
                !launches.contains(&"launch first".to_owned()),
                "{launches:?}"
            );
            assert_eq!(answer.json["started"][0]["name"], "second");
            let end = the_end(&kit).await;
            assert_eq!(
                (
                    &end["launch"],
                    &end["outcome"],
                    &end["words"],
                    &end["seq"],
                    &end["at"]
                ),
                (
                    &json!(launch_of_bolt(1, 1)),
                    &json!("refused"),
                    &json!(why),
                    &Value::Null,
                    &json!(support::NOW)
                )
            );
            assert!(held(&host).await.came_back);
        });
    }

    #[test]
    fn a_refusal_of_a_bolt_with_a_path_in_its_words() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = planned(&kit, &[]).await;
            let why = "the clone at /Users/ada/code/atlas is gone";
            flume.launch_bolt(("the-bolt", "main"), &launch_of_bolt(1, 1), refused(why));
            run(&mut host, None).await.unwrap();
            assert_eq!(the_end(&kit).await["words"], "the clone at <path> is gone");
            let (standing, _) = host.store.read().await.unwrap();
            let last = standing.bolt_came_back(&id(0xb1)).unwrap();
            assert_eq!(last.words.as_deref(), Some("the clone at <path> is gone"));
        });
    }

    /// A place launched by hand under the bolt's name is not the bolt's: flume
    /// refuses the bolt's own launch for it, the bolt comes back with flume's
    /// words, and what then becomes of the place changes nothing.
    #[test]
    fn a_bolts_place_launched_by_hand() {
        for outcome in ["landed", "dropped"] {
            kit::run(Setup::default(), move |kit| async move {
                let by_hand = launched(2, OTHER, "the-bolt", "rollway/bolt@1", "main");
                let (mut host, flume) = planned(&kit, std::slice::from_ref(&by_hand)).await;
                let why = format!("the place bolt--the-bolt stands already as {OTHER}");
                flume.launch_bolt(("the-bolt", "main"), &launch_of_bolt(1, 1), refused(&why));
                run(&mut host, None).await.unwrap();
                assert_eq!(the_end(&kit).await["words"], why);

                let flume = next(&mut host);
                let mut end = landed(6, OTHER);
                end["end"]["outcome"] = json!(outcome);
                flume.holds(0, 6, &[by_hand, end]);
                run(&mut host, None).await.unwrap();
                assert_eq!(flume.asked(), ["launches 0"]);
                assert_eq!(count_of(&kit).await, (1, 1));
                let bolt = held(&host).await;
                assert!(bolt.is_open() && bolt.came_back);
            });
        }
    }

    /// The bolt's place landed and its end names no commit, which the plan cannot
    /// hold: each pass says so with the command that drops the bolt, and nothing
    /// of the bolt is due.
    #[test]
    fn a_bolts_landing_with_no_commit() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = planned(&kit, &[]).await;
            starts_bolt(&host, 1, 1).await;
            let mut end = landed(4, OTHER);
            end["end"]["commit"] = Value::Null;
            let records = [its_launch(3, OTHER, &launch_of_bolt(1, 1)), end];
            for _ in 0..2 {
                let flume = next(&mut host);
                flume.holds(0, 5, &records);
                let answer = run(&mut host, None).await.unwrap();
                let (change, words) = the_change(&answer);
                assert_eq!(change, "not_recorded");
                let why = "its place landed, and the end names no commit";
                assert!(words.starts_with(why), "{words}");
                let drop = "rollway drop --bolt the-bolt --repository boomdrivedev/rollway";
                assert_eq!(answer.json["bolts"][0]["drop_command"], drop);
                assert_eq!(flume.asked(), ["launches 0"]);
                assert_eq!(count_of(&kit).await, (1, 0));
            }
        });
    }

    /// The end of a bolt's launch that the store does not take, of a dropped place
    /// and of a refused launch: the bolt is named as not recorded, nothing of
    /// it is due, and no other end is lost.
    #[test]
    fn a_bolts_end_that_the_store_does_not_take() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = planned(&kit, &[]).await;
            starts_bolt(&host, 1, 1).await;
            let end = json!({"number": 4, "place": OTHER, "end": {
                "outcome": "dropped", "commit": null, "head": "no commit",
                "ended_at": "2026-12-12T11:00:00Z",
            }});
            let records = [its_launch(3, OTHER, &launch_of_bolt(1, 1)), end];
            for _ in 0..2 {
                let flume = next(&mut host);
                flume.holds(0, 5, &records);
                let answer = run(&mut host, None).await.unwrap();
                let (change, words) = the_change(&answer);
                assert_eq!(change, "not_recorded");
                assert!(words.ends_with(NEXT), "{words}");
                assert_eq!(flume.asked(), ["launches 0"]);
                assert_eq!(count_of(&kit).await, (1, 0));
            }
        });
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = planned(&kit, &[]).await;
            starts_bolt(&host, 1, 1).await;
            let launch = launch_of_bolt(1, 1);
            flume.launch_bolt(("the-bolt", "main"), &launch, refused("Flume's words."));
            // Another command ends the same launch while flume is asked for it.
            let end = json!({
                "work": {"type": "bolt", "id": id(0xb1)}, "launch": launch,
                "outcome": "refused", "words": "Another command's words.",
                "branch": null, "revision": null, "head": null, "seq": null,
                "at": support::NOW,
            });
            let end = Event::write(v1::WorkAttemptFinished::NAME, end).unwrap();
            host.run = Box::new(Meanwhile {
                flume: flume.0.clone(),
                folders: folders(&kit),
                at: "launch",
                event: Mutex::new(Some(end)),
            });
            let answer = run(&mut host, None).await.unwrap();
            let (change, words) = the_change(&answer);
            assert_eq!(change, "not_recorded");
            assert!(words.ends_with(ASKS_AGAIN), "{words}");
            assert_eq!(answer.json["started"], json!([]));
            assert_eq!(the_end(&kit).await["words"], "Another command's words.");
        });
    }

    /// A member's retry of `the-bolt` after its try `attempt`.
    async fn retried(host: &Host, attempt: usize) {
        let retry = json!({
            "work": {"type": "bolt", "id": id(0xb1)},
            "launch": launch_of_bolt(1, attempt), "words": null,
            "member": "mbr-ada", "place": null, "request_number": null,
            "at": support::NOW,
        });
        support::write(host, "v1.WorkRetryRequested", retry).await;
    }

    /// What `option` gives of each launch of `the-bolt` that flume was asked for.
    fn given(world: &World, option: &str) -> Vec<Option<String>> {
        let launches = world.calls("launch").into_iter();
        let launches = launches.filter(|call| call.contains(&"the-bolt".to_owned()));
        let given = launches.map(|call| {
            let at = call.iter().position(|each| each == option)?;
            Some(call[at + 1].clone())
        });
        given.collect()
    }

    /// The number and the launch of each start of `the-bolt` in the log.
    async fn starts_of(kit: &Kit) -> Vec<(Value, Value)> {
        let starts = written(kit).await.into_iter().filter(|(name, args)| {
            name == "v1.WorkAttemptStarted" && args["work"]["type"] == "bolt"
        });
        let starts = starts.map(|(_, args)| (args["attempt"].clone(), args["launch"].clone()));
        starts.collect()
    }

    /// The start of each of the first two tries of `the-bolt`.
    fn two_starts() -> Vec<(Value, Value)> {
        let of = |attempt| (json!(attempt), json!(launch_of_bolt(1, attempt)));
        vec![of(1), of(2)]
    }

    const NEWER: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const ITS_END: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    /// The first try of `the-bolt` made its place, which was dropped at the head
    /// [`ITS_END`]; and the second takes up `head`, where the clone gives the
    /// branch at `clones`.
    fn takes_up(clones: Option<&'static str>, head: &'static str) {
        kit::run(Setup::default(), move |kit| async move {
            let (mut host, world) = of_a_world(&kit).await;
            run(&mut host, None).await.unwrap();
            {
                let mut state = world.0.lock().unwrap();
                let place = "bolt--the-bolt";
                state.end(place, "dropped", None);
                state.records.last_mut().unwrap()["end"]["head"] = json!(ITS_END);
                let clones = clones.map(|head| (place.to_owned(), head.to_owned()));
                state.heads.extend(clones);
            }
            run(&mut host, None).await.unwrap();
            retried(&host, 1).await;
            run(&mut host, None).await.unwrap();
            assert_eq!(starts_of(&kit).await, two_starts());
            let ids = [1, 2].map(|attempt| Some(launch_of_bolt(1, attempt)));
            assert_eq!(given(&world, "--id"), ids);
            assert_eq!(given(&world, "--take-up"), [None, Some(head.to_owned())]);
        });
    }

    #[test]
    fn a_second_try_of_a_bolt_takes_up_its_branch() {
        takes_up(Some(NEWER), NEWER);
    }

    #[test]
    fn a_second_try_of_a_bolt_whose_clone_gives_no_head() {
        takes_up(None, ITS_END);
    }

    /// Where flume refused the first launch, with a record of it or none, no head
    /// is named, though a branch of the bolt's name stands.
    #[test]
    fn a_second_try_of_a_bolt_whose_first_made_no_place() {
        for has_record in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = of_a_world(&kit).await;
                let place = "bolt--the-bolt";
                let heads = [(place.to_owned(), NEWER.to_owned())];
                world.0.lock().unwrap().heads.extend(heads);
                if !has_record {
                    world.0.lock().unwrap().unlocked_kind = Some("rollway/bolt");
                }
                run(&mut host, None).await.unwrap();
                if has_record {
                    world.0.lock().unwrap().end(place, "refused", None);
                    run(&mut host, None).await.unwrap();
                }
                world.0.lock().unwrap().unlocked_kind = None;
                retried(&host, 1).await;
                run(&mut host, None).await.unwrap();
                assert_eq!(starts_of(&kit).await, two_starts());
                let ids = [1, 2].map(|attempt| Some(launch_of_bolt(1, attempt)));
                assert_eq!(given(&world, "--id"), ids);
                assert_eq!(given(&world, "--take-up"), [None, None]);
            });
        }
    }

    /// The store has the unit `first` of `the-bolt` merged.
    async fn first_merged(host: &Host) {
        starts(host, 1, BASE).await;
        let merged = json!({
            "unit": id(0xc1), "revision": ITS_END, "branch": BASE,
            "at": support::NOW, "seq": 2,
        });
        support::write(host, "v1.UnitMerged", merged).await;
    }

    /// The host over a plan whose bolt a Rollway that wrote no start launched, by
    /// the id `launch`, or a person with none; and flume, which holds its place.
    async fn of_an_older(kit: &Kit, launch: Option<String>) -> (Host, World) {
        let (host, world) = of_a_world(kit).await;
        world.0.lock().unwrap().merges = true;
        let launch = Launch {
            kind: "rollway/bolt".into(),
            name: "the-bolt".into(),
            base: Some("main".into()),
            id: launch,
            ..Launch::default()
        };
        flume::launch(&world, &launch).unwrap();
        (host, world)
    }

    /// A bolt that is under way with no start in the plan, by each way in which
    /// flume's store can hold its place.
    #[test]
    fn a_bolt_from_before_its_start_was_written() {
        let place = "bolt--the-bolt";
        let first = || Some(launch_of_bolt(1, 1));
        // The launch of each record that the bolt's branch was made.
        async fn made(kit: &Kit) -> Vec<Value> {
            let (_, made) = branches(kit).await;
            made.iter().map(|each| each["launch"].clone()).collect()
        }
        // Its place is live, and a unit of it is queued.
        kit::run(Setup::default(), move |kit| async move {
            let (mut host, world) = of_an_older(&kit, first()).await;
            run(&mut host, None).await.unwrap();
            assert_eq!(world.launched(), [place, "change--first"]);
            assert_eq!(given(&world, "--id"), [first()]);
            assert_eq!(count_of(&kit).await, (1, 0));
            assert_eq!(made(&kit).await, [json!(first())]);
        });
        // Each unit has merged, and its merge is asked for.
        kit::run(Setup::default(), move |kit| async move {
            let (mut host, world) = of_an_older(&kit, first()).await;
            first_merged(&host).await;
            world.0.lock().unwrap().head = Some(ITS_END);
            let ask = json!({
                "bolt": id(0xb1), "launch": first(), "request_number": 1,
                "head": ITS_END, "at": support::NOW,
            });
            support::write(&host, "v1.BoltMergeRequested", ask).await;
            flume::merge(&world, "local", &launch_of_bolt(1, 1), 1, Some(ITS_END)).unwrap();
            world.goes(place, &[queued("1", json!("under_test"))]);
            for _ in 0..2 {
                run(&mut host, None).await.unwrap();
            }
            assert_eq!(given(&world, "--id"), [first()]);
            assert_eq!(world.calls("merge").len(), 1);
            assert_eq!(count_of(&kit).await, (1, 0));
            assert!(held(&host).await.is_open());
            assert_eq!(made(&kit).await, [json!(first())]);
        });
        // Its place ended: the next pass closes the bolt, or brings it back.
        for outcome in ["landed", "dropped"] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = of_an_older(&kit, first()).await;
                first_merged(&host).await;
                let commit = (outcome == "landed").then_some(NEWER);
                world.0.lock().unwrap().end(place, outcome, commit);
                run(&mut host, None).await.unwrap();
                assert!(held(&host).await.started);
                // In the pass that writes the start.
                assert_eq!(made(&kit).await, [json!(first())]);
                run(&mut host, None).await.unwrap();
                assert_eq!(given(&world, "--id"), [first()]);
                let bolt = held(&host).await;
                assert_eq!(bolt.state == BoltState::Closed, outcome == "landed");
                assert_eq!(bolt.came_back, outcome == "dropped");
                assert_eq!(made(&kit).await, [json!(first())]);
            });
        }
        // Its place is live by the id of the second try: one retry finds it.
        kit::run(Setup::default(), move |kit| async move {
            let second = Some(launch_of_bolt(1, 2));
            let (mut host, world) = of_an_older(&kit, second.clone()).await;
            run(&mut host, None).await.unwrap();
            assert!(held(&host).await.came_back);
            assert_eq!(made(&kit).await, Vec::<Value>::new());
            retried(&host, 1).await;
            run(&mut host, None).await.unwrap();
            assert_eq!(world.launched(), [place, "change--first"]);
            assert_eq!(given(&world, "--id"), [second.clone(), first()]);
            assert_eq!(made(&kit).await, [json!(second)]);
            assert_eq!(starts_of(&kit).await, two_starts());
        });
        // A person launched its place by hand.
        kit::run(Setup::default(), move |kit| async move {
            let (mut host, world) = of_an_older(&kit, None).await;
            run(&mut host, None).await.unwrap();
            let (standing, _) = host.store.read().await.unwrap();
            let last = standing.bolt_came_back(&id(0xb1)).unwrap();
            let words = last.words.as_deref().unwrap();
            assert!(words.contains("bolt--the-bolt stands already"), "{words}");
            assert_eq!(world.launched(), [place]);
            assert_eq!(made(&kit).await, Vec::<Value>::new());
        });
    }

    /// flume refuses the launch as no lock records the bolt's kind: the answer
    /// gives the bolt once, with the command that locks the kind. Once a person
    /// did, no pass asks for it by itself, and after a retry one starts the second
    /// try.
    #[test]
    fn a_bolt_whose_kind_no_lock_records_and_then_does() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = of_a_world(&kit).await;
            world.0.lock().unwrap().unlocked_kind = Some("rollway/bolt");
            let answer = run(&mut host, None).await.unwrap();
            let [back] = &answer.json["came_back"].as_array().unwrap()[..] else {
                panic!("{}", answer.json)
            };
            let why = "the kind rollway/bolt@1 is recorded in no lock: record it";
            let lock = "flume kinds lock --host rollway/plan@9 rollway/bolt@1";
            let words = format!("its launch was refused: {why}; lock its kind first: {lock}");
            assert_eq!(
                (&back["unit"], &back["words"]),
                (&json!(BASE), &json!(words))
            );
            let named = format!("--bolt the-bolt --repository {ROLLWAY}");
            assert_eq!(back["command"], format!("rollway retry {named}"));
            assert_eq!(back["drop_command"], format!("rollway drop {named}"));
            assert_eq!(answer.text().matches(lock).count(), 1, "{}", answer.text());
            assert_eq!(answer.json["bolts"], json!([]));

            world.0.lock().unwrap().unlocked_kind = None;
            run(&mut host, None).await.unwrap();
            assert_eq!(world.launched(), Vec::<String>::new());
            retried(&host, 1).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["came_back"], json!([]));
            assert_eq!(world.launched(), ["bolt--the-bolt", "change--first"]);
            assert_eq!(starts_of(&kit).await, two_starts());
        });
    }

    /// The place of an earlier bolt of the same repository and name, landed or
    /// live, is another's: the bolt is launched by its own id.
    #[test]
    fn a_place_of_an_earlier_bolt_of_the_same_name() {
        for is_landed in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let earlier = its_launch(1, OTHER, "lch-of-an-earlier-bolt");
                let records = [earlier, landed(2, OTHER)];
                let records = &records[..if is_landed { 2 } else { 1 }];
                let (mut host, flume) = planned(&kit, records).await;
                let place = "a".repeat(32);
                flume.launch_bolt(("the-bolt", "main"), &launch_of_bolt(1, 1), took(&place));
                let answer = run(&mut host, None).await.unwrap();
                assert_eq!(the_change(&answer), ("started", ""));
                assert!(held(&host).await.is_open());
                assert_eq!(count_of(&kit).await, (1, 0));
            });
        }
    }
}

/// A run that is stopped at each point and started again.
#[cfg(test)]
mod stopped {
    use std::io;
    use std::sync::{Arc, Mutex};

    use weir_bounded::Halt;
    use weir_resident::children::{Call, Ended};
    use weir_resident::kit::{self, Kit, Setup};

    use super::scripts::{launch_of_bolt, launch_of_unit};
    use super::*;
    use crate::commands::follow::world::{Step, World};
    use crate::commands::support::{self, approved, events, id, made_bolt, unit};

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    /// The kind of a unit, and that of a bolt's place.
    const UNIT: &str = "change";
    const BOLT: &str = "rollway/bolt";

    /// A point of a run: before or after its call of that number, from 1.
    type Point = (usize, bool);

    /// The world, whose caller is stopped once, at `at`: Rollway writes its
    /// store only between two calls, so a stop at each call is one at each
    /// point.
    #[derive(Clone)]
    struct Stopping {
        world: World,
        at: Option<Point>,
        calls: Arc<Mutex<usize>>,
    }

    impl Run for Stopping {
        fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
            let number = {
                let mut calls = self.calls.lock().unwrap();
                *calls += 1;
                *calls
            };
            let stops = |is_before: bool| {
                if self.at == Some((number, is_before)) {
                    // As a panic, with no words on the test's output.
                    std::panic::resume_unwind(Box::new("stopped"));
                }
            };
            stops(true);
            let ended = self.world.output(call, halt);
            stops(false);
            ended
        }
    }

    /// Makes one pass as a program of its own does, and says whether it was
    /// stopped.
    async fn passes(kit: &Kit, run_of: &Stopping) -> bool {
        let mut host = support::host(kit, "");
        host.run = Box::new(run_of.clone());
        let tasks = tokio::task::LocalSet::new();
        let pass = tasks.spawn_local(async move { run(&mut host, None).await.map(|_| ()) });
        match tasks.run_until(pass).await {
            Ok(outcome) => {
                outcome.unwrap();
                false
            }
            Err(error) => {
                assert!(error.is_panic());
                true
            }
        }
    }

    /// Fails where flume was asked for a launch, a bolt's or a unit's, whose start
    /// the plan does not hold. The id alone hides that from the end of a run, since flume
    /// makes one place of it however often it is asked.
    async fn each_ask_has_its_start(kit: &Kit, world: &World, at: Option<Point>) {
        let log = events(kit).await.into_iter();
        let starts = log.filter(|(name, _)| name == "v1.WorkAttemptStarted");
        let starts: Vec<Value> = starts.map(|(_, args)| args["launch"].clone()).collect();
        for call in world.calls("launch") {
            let id = call.iter().position(|each| each == "--id").unwrap() + 1;
            assert!(starts.contains(&json!(call[id])), "{at:?}: {call:?}");
        }
    }

    /// Whether no pass takes the plan of `host` further: its bolt is closed or
    /// came back, or its first unit came back.
    async fn is_left_as_it_is(host: &Host) -> bool {
        let (standing, _) = host.store.read().await.unwrap();
        let plan = &standing.plan;
        let bolt = &plan.bolts[0];
        !bolt.is_open() || bolt.came_back || plan.units[0].state == UnitState::CameBack
    }

    /// Runs a bolt of two units, the second waiting for the first, to its end,
    /// stopped once at `at`, where flume takes each launch, or refuses each of
    /// the kind `refused`. Gives how many calls it made.
    fn ends(at: Option<Point>, refused: Option<&'static str>) -> usize {
        let calls = Arc::new(Mutex::new(0));
        let counted = Arc::clone(&calls);
        kit::run(Setup::default(), move |kit| async move {
            let world = World::default();
            world.0.lock().unwrap().unknown = refused;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(A)]);
            world.goes("bolt--the-bolt", &[Step::Lands(B)]);
            let host = support::host(&kit, "");
            let (bolt, first) = (id(0xb1), id(0xc1));
            let units = [
                unit(&first, Some(&bolt), "first", &[]),
                unit(&id(0xc2), Some(&bolt), "second", &[&first]),
            ];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;

            let run_of = Stopping {
                world: world.clone(),
                at,
                calls,
            };
            let (mut stops, mut rounds) = (0, 0);
            // Each pass takes the plan a step further, but the one stopped, and
            // the last finds nothing left.
            let mut is_over = false;
            while !std::mem::replace(&mut is_over, is_left_as_it_is(&host).await) {
                rounds += 1;
                assert!(rounds < 10, "{at:?} never ends");
                if passes(&kit, &run_of).await {
                    stops += 1;
                    each_ask_has_its_start(&kit, &world, at).await;
                }
                for place in ["change--first", "change--second"] {
                    if world.launched().contains(&place.to_owned()) {
                        let _ = flume::status(&world, "/clones/rollway".as_ref(), place);
                    }
                }
            }
            assert_eq!(stops, usize::from(at.is_some()), "{at:?}");

            let (standing, _) = host.store.read().await.unwrap();
            let states: Vec<_> = standing.plan.units.iter().map(|unit| unit.state).collect();
            let log = events(&kit).await;
            let of = |name: &str| -> Vec<&Value> {
                let named = log.iter().filter(|(each, _)| each == name);
                named.map(|(_, args)| args).collect()
            };
            let starts = of("v1.WorkAttemptStarted").into_iter();
            let starts: Vec<_> = starts.map(|args| args["launch"].clone()).collect();
            let launched = world.launched();
            assert_eq!(of("v1.UnitStarted"), Vec::<&Value>::new(), "{at:?}");
            let ends: Vec<_> = of("v1.WorkAttemptFinished")
                .into_iter()
                .map(|end| (&end["launch"], &end["outcome"], &end["words"]))
                .collect();
            let of_bolt = launch_of_bolt(1, 1);
            let [of_first, of_second] = [1, 2].map(|n| launch_of_unit(n, 1));
            let [bolt] = &standing.plan.bolts[..] else {
                panic!("{at:?}: {:?}", standing.plan.bolts)
            };
            // None where flume refused the bolt's launch, which made no place.
            let made = of("v1.BoltBranchCreated").into_iter();
            let made: Vec<_> = made.map(|made| made["launch"].clone()).collect();
            let is_made = refused != Some(BOLT);
            let expected = is_made.then(|| json!(of_bolt));
            assert_eq!(made, expected.into_iter().collect::<Vec<_>>(), "{at:?}");
            let Some(kind) = refused else {
                assert_eq!(states, [UnitState::Merged; 2], "{at:?}");
                assert_eq!(starts, [of_bolt, of_first, of_second], "{at:?}");
                assert_eq!(ends, [], "{at:?}");
                let places = ["bolt--the-bolt", "change--first", "change--second"];
                assert_eq!(launched, places, "{at:?}");
                assert!(!bolt.is_open(), "{at:?}");
                return;
            };
            let (why, outcome) = (
                json!(format!("flume knows no kind {kind}")),
                json!("refused"),
            );
            assert!(bolt.is_open(), "{at:?}");
            if kind == BOLT {
                assert_eq!(states, [UnitState::Queued; 2], "{at:?}");
                assert_eq!(starts, [json!(of_bolt)], "{at:?}");
                assert_eq!(ends, [(&starts[0], &outcome, &why)], "{at:?}");
                assert_eq!(launched, Vec::<String>::new(), "{at:?}");
                assert!(bolt.came_back && !bolt.started, "{at:?}: {bolt:?}");
            } else {
                assert_eq!(states, [UnitState::CameBack, UnitState::Queued], "{at:?}");
                assert_eq!(starts, [of_bolt, of_first], "{at:?}");
                assert_eq!(ends, [(&starts[1], &outcome, &why)], "{at:?}");
                assert_eq!(launched, ["bolt--the-bolt"], "{at:?}");
                assert!(bolt.started && !bolt.came_back, "{at:?}: {bolt:?}");
            }
        });
        let count = *counted.lock().unwrap();
        count
    }

    /// A run stopped before or after any one of its calls, and started again
    /// until nothing is left, ends as one that never stopped: one start of the
    /// bolt and of each unit in the plan, each there before flume was asked for
    /// its launch, one launch of each in flume, and one record that the bolt's
    /// branch was made. Where flume refuses the first unit's launch or the bolt's,
    /// one end of it, with flume's words, and nothing after it; a refused bolt has
    /// no such record.
    #[test]
    fn stopped_at_each_point_and_started_again() {
        let each = |refused: Option<&'static str>| {
            let count = ends(None, refused);
            assert!(count > 0);
            for number in 1..=count {
                for is_before in [true, false] {
                    ends(Some((number, is_before)), refused);
                }
            }
        };
        std::thread::scope(|threads| {
            for refused in [None, Some(UNIT), Some(BOLT)] {
                threads.spawn(move || each(refused));
            }
        });
    }
}

/// A pass that is refused, or that fails partway.
#[cfg(test)]
mod fails {
    use std::sync::{Arc, Mutex};

    use weir_resident::kit::{self, Scripted, Setup};
    use weir_resident::store::DriveId;

    use super::scripts::{
        based, brief_of, by_id, host, launch_of_unit, launched, refused, starts_bolt, took,
        Looking, CLONE,
    };
    use super::*;
    use crate::commands::printed;
    use crate::commands::support::{approved, id, logged, made_bolt, unit, CLAIM, PLACE};
    use crate::store::open::tests::{
        accounts, attach, attach_as_written, build, folders, ROLLWAYS, UNLISTED,
    };
    use crate::store::DriveStore;

    /// Approves a plan of the bolt `the-bolt` with the unit `first`.
    async fn one_unit(host: &Host) {
        let (bolt, first) = (id(0xb1), id(0xc1));
        let units = [unit(&first, Some(&bolt), "first", &[])];
        approved(host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
        starts_bolt(host, 1, 1).await;
    }

    /// A drive whose `host.toml` lists Rollway's store is refused, naming
    /// the drive and the broker, with flume asked nothing and no store made;
    /// one whose `host.toml` does not list it has no cloud for its plan, and
    /// the pass reads flume.
    #[test]
    fn a_drive_with_the_cloud() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            let (data, state) = (kit.data().join("data"), kit.state().join("state"));
            let d1 = || DriveId::new("d1").unwrap();
            let synced = accounts(&kit.state().join("synced"));
            attach(synced.folder(), "a", &[("d1", ROLLWAYS)]);
            host.store = DriveStore::new(
                Some(data.clone()),
                Some(state.clone()),
                d1(),
                Some(synced),
                build(),
            );
            match run(&mut host, None).await {
                Err(Refused::Words(why)) => {
                    assert!(why.contains("d1") && why.contains("broker"), "{why}");
                }
                other => panic!("the pass answered {other:?}"),
            }
            assert_eq!(flume.asked(), Vec::<String>::new());
            assert!(!data.exists() && !state.exists(), "a store was opened");

            let unlisted = accounts(&kit.state().join("unlisted"));
            attach_as_written(unlisted.folder(), "a", "d1", UNLISTED[2]);
            host.store = DriveStore::new(Some(data), Some(state), d1(), Some(unlisted), build());
            run(&mut host, None).await.unwrap_err();
            assert_eq!(flume.asked(), ["launches 0"]);
        });
    }

    #[test]
    fn flume_does_not_answer() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            one_unit(&host).await;
            let why = "flume host serves no drive local";
            flume.read(0, refused(why));
            let refusal = run(&mut host, None).await.unwrap_err();
            assert_eq!(refusal, Refused::Words(why.to_owned()));
            assert_eq!(flume.asked(), ["launches 0"]);
            assert_eq!(
                logged(&kit).await.len(),
                3,
                "the plan and its bolt's start alone"
            );
        });
    }

    /// The same with `--json`: an `error` of kind `failed` with flume's
    /// words alone, exit 1.
    #[test]
    fn a_first_read_refused_is_failed() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            let why = "flume host serves no drive local";
            flume.read(0, refused(why));
            let shown = printed(&run(&mut host, None).await, true);
            assert_eq!((shown.exit, shown.stderr.as_str()), (1, ""));
            let value: Value = serde_json::from_str(&shown.stdout()).unwrap();
            assert_eq!(
                value,
                json!({"error": {"kind": "failed", "message": why, "next": []}})
            );
        });
    }

    /// Boom gives the intent of the unit's claim: the launch's brief names
    /// it by its words and its version.
    #[test]
    fn a_launch_whose_brief_names_the_intent() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            one_unit(&host).await;
            flume.holds(0, 5, &[based(1, 1, "the-bolt")]);
            flume.clones(Some(CLONE));
            let intent = "each-act-has-a-maker@5e6f7a8b9c0d";
            let (name, version) = intent.split_once('@').unwrap();
            let gives = json!({"statement": "The words.", "intents": [{
                "intent": name, "version": version,
                "subject": "Each act has a maker.", "state": "in_progress",
            }]});
            let gives = kit::Answer::code(0).stdout(gives.to_string());
            flume.0.script("boom", &["show", CLAIM, "--json"], gives);
            let _ = run(&mut host, None).await;
            let calls = flume.0.calls();
            let mut arguments = calls.iter().flat_map(|call| &call.arguments);
            let brief = arguments.find(|each| each.starts_with("--brief="));
            let brief = brief.unwrap();
            let names =
                format!("- Each act has a maker.\n  The intent `{intent}`. Read it whole: ");
            assert!(brief.contains(&names), "{brief}");
        });
    }

    /// flume takes the launch and refuses the read after it: the unit is
    /// started, with no number, and flume's words are said once. The next pass
    /// finds the launch and asks for no second one.
    #[test]
    fn the_read_after_the_launches_fails() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            one_unit(&host).await;
            flume.holds(0, 5, &[based(1, 1, "the-bolt")]);
            flume.clones(Some(CLONE));
            let brief = brief_of(1, "first", "the-bolt");
            let base = "bolt/the-bolt";
            let launch = launch_of_unit(1, 1);
            flume.launch(
                ("first", "change", base),
                &[CLAIM],
                &brief,
                &launch,
                took(PLACE),
            );
            let why = "the store is held";
            flume.read(5, refused(why));
            let answer = run(&mut host, None).await.unwrap();
            let [started] = &answer.json["started"].as_array().unwrap()[..] else {
                panic!("{}", answer.json)
            };
            assert_eq!(started["name"], "first");
            assert_eq!(started["number"], Value::Null);
            assert_eq!(answer.json["unrecorded"], json!([]));
            let said = &answer.json["bolts"];
            assert_eq!(said.as_array().unwrap().len(), 1, "{said}");
            assert_eq!(
                (&said[0]["change"], &said[0]["words"]),
                (&json!("not_read"), &json!(why))
            );
            assert_eq!(answer.text().matches(why).count(), 1, "{}", answer.text());

            let next = Scripted::default();
            host.run = Box::new(next.clone());
            let flume = super::scripts::Flume(next);
            let start = launched(20, PLACE, "first", "flume/change@5", "bolt/the-bolt");
            flume.holds(0, 20, &[based(1, 1, "the-bolt"), by_id(start, &launch)]);
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(flume.asked(), ["launches 0"]);
            assert_eq!(answer.json["not_started"], json!([]));
            let starts = logged(&kit).await.into_iter();
            let starts = starts.filter(|name| name == "v1.WorkAttemptStarted");
            assert_eq!(starts.count(), 2, "the bolt's and the unit's");
        });
    }

    /// Ends that the store did not take: the next pass reads one of flume's
    /// store again, and asks flume again where it refused the launch.
    #[test]
    fn ends_that_the_store_does_not_take() {
        let moved = [("read", Some(31)), ("refused", None)].map(|(name, number)| Moved {
            unit: Named {
                unit: id(0xc1),
                repository: "acme/atlas".into(),
                name: name.into(),
            },
            state: UnitState::CameBack,
            number,
            branch: None,
            commit: None,
            launch: None,
        });
        let taken = Taken {
            moved: moved.to_vec(),
            ..Taken::default()
        };
        let mut pass = Pass::default();
        pass.lost(taken, "the store is held");
        let why: Vec<&str> = pass.unrecorded.iter().map(|each| &*each.why).collect();
        let expected = [
            "the store is held; the next pass reads it again and records it",
            "the store is held; the next pass asks flume for the launch again",
        ];
        assert_eq!(why, expected);
    }

    #[test]
    fn the_store_is_shut_while_flume_works() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, flume) = host(&kit);
            one_unit(&host).await;
            flume.holds(0, 5, &[based(1, 1, "the-bolt")]);
            flume.clones(Some(CLONE));
            let brief = brief_of(1, "first", "the-bolt");
            let base = "bolt/the-bolt";
            let launch = launch_of_unit(1, 1);
            flume.launch(
                ("first", "change", base),
                &[CLAIM],
                &brief,
                &launch,
                took(PLACE),
            );
            let start = launched(20, PLACE, "first", "flume/change@5", "bolt/the-bolt");
            flume.holds(5, 20, &[by_id(start, &launch_of_unit(1, 1))]);
            let read = Arc::new(Mutex::new(Vec::new()));
            host.run = Box::new(Looking {
                script: flume.0.clone(),
                folders: folders(&kit),
                read: read.clone(),
            });
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["started"][0]["number"], 20);
            // flume is asked four times, and Boom once for the claim's intents and
            // twice for its version in force.
            let read = read.lock().unwrap();
            let units = read.iter().map(|(_, plan)| plan.plan.units.len());
            assert_eq!(units.collect::<Vec<_>>(), [1; 7]);
        });
    }
}
