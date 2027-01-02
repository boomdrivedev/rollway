//! The store's LiveStore schema: its tables, and a materializer for each
//! of its events. Each act, of the
//! plan, of a proposal or its parts, of an elaboration, of
//! a bolt's owner or of the drive's milestones, is judged again by Rollway's rules in the
//! store's order, against the standing that the events before it left,
//! and its rows are what the rules leave. The ask for a bolt's merge, its
//! cancel and the record that a launch made a bolt's branch are no acts and
//! change nothing of the plan: a pass reads them from the log.
//! So is the event of which repositories a planning run planned, which an ask
//! reads there, and an amendment of the plan's work, which a pass judges from there.
//! Nor is each event that Rollway reads nowhere yet. The store's tree grows
//! with them all, and an event of a name that this build does not know, which LiveStore passes
//! over, stops nothing: the tables hold the tree up to it, and no head past it
//! (rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order).
//!
//! A materializer never fails on a refusal: a refused event is a fact of
//! the store's order that every copy must agree on, so it is a row of
//! `passed_over` and the standing's tables stay as they were. So is an act of
//! a member that does not count, as its signature does not verify with a key
//! that the drive's ledger holds for them
//! (a-carried-act-counts-only-by-its-makers-own-signature). An act that
//! nothing can judge, as the ledger does not read or is not known up to it,
//! is no such refusal: the tables hold it as its member gave it, so that
//! nothing approved vanishes or opens again, and a row of `not_judged` says
//! so, by which no command writes. The row
//! keeps the client id of the copy that committed the event, and what the
//! event's arguments name, so that each read shows who took the act and on
//! which host
//! (each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows). Its
//! statements come in a fixed order, the standing's rows by table and by
//! key and then the event's columns, after the position that a unit run
//! which the rules took raises, so that the leader and the session give the same ones.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use livestore_schema::{
    Column, Event as _, MaterializeContext, MaterializeError, Schema, SchemaBuilder, SqlStatement,
    SqlValue, Table,
};
use rollway_rules::act::{AnswerPart, Work, WorkType};
use rollway_rules::counted::{judge_shown, Checked, Place};
use rollway_rules::{Act, PartAnswer, Rule, Standing, UnitState, Unreadable};
use serde_json::{json, Value};
use weir_resident::store::DriveId;
use weir_tree::RightEdge;

use super::drive_store::RUNS;
use super::tables;
use crate::events::v1;
use crate::ledger::Ledger;

/// The store's LiveStore schema, not yet built: the tables of
/// [`tables::tables`], and the materializer of each event. weir adds the
/// table `build` at the store's opening, and builds it
/// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
///
/// The materializers count each member's act by `ledger`, the ledger of
/// `drive`. The table `ledger` holds no row and names that read of it by its
/// one column's default, so LiveStore makes the tables again from the store's
/// own log once the ledger registers or revokes a key.
pub fn schema(drive: &DriveId, ledger: Arc<dyn Ledger>) -> SchemaBuilder {
    let named = Column::text("read").default(ledger.named());
    let mut builder = Schema::builder().table(Table::new("ledger").column(named));
    let by = Arc::new(By {
        drive: drive.as_str().to_owned(),
        ledger,
    });
    for table in tables::tables() {
        builder = builder.table(table);
    }
    builder
        .materialize::<v1::ProposalMade, _>(judging(&by))
        .materialize::<v1::ProposalChanged, _>(judging(&by))
        .materialize::<v1::ProposalAnswered, _>(judging(&by))
        .materialize::<v1::ProposalWithdrawn, _>(judging(&by))
        .materialize::<v1::UnitAdded, _>(judging(&by))
        .materialize::<v1::UnitWaitsSet, _>(judging(&by))
        .materialize::<v1::BoltMoved, _>(judging(&by))
        .materialize::<v1::BoltClosed, _>(judging(&by))
        .materialize::<v1::UnitStarted, _>(judging(&by))
        .materialize::<v1::UnitMerged, _>(judging(&by))
        .materialize::<v1::ElaborationProposed, _>(judging(&by))
        .materialize::<v1::ElaborationAnswered, _>(judging(&by))
        .materialize::<v1::ElaborationStarted, _>(judging(&by))
        .materialize::<v1::ElaborationEnded, _>(judging(&by))
        .materialize::<v1::ElaborationRenamed, _>(judging(&by))
        .materialize::<v1::IntentJoined, _>(judging(&by))
        .materialize::<v1::IntentLeft, _>(judging(&by))
        .materialize::<v1::ElaborationSignalsRead, _>(judging(&by))
        .materialize::<v1::IntentOwnerSet, _>(judging(&by))
        .materialize::<v1::BoltPolicySet, _>(judging(&by))
        .materialize::<v1::BoltApproved, _>(judging(&by))
        .materialize::<v1::BoltOwnerSet, _>(judging(&by))
        .materialize::<v1::ProposalPartsSet, _>(judging(&by))
        .materialize::<v1::ProposalPartAnswered, _>(judging(&by))
        .materialize::<v1::BoltOwnerRemoved, _>(judging(&by))
        .materialize::<v1::MilestonesChanged, _>(judging(&by))
        .materialize::<v1::MilestoneTargetEnded, _>(judging(&by))
        .materialize::<v1::MilestoneReached, _>(judging(&by))
        .materialize::<v1::BoltMergeRequested, _>(|_, context| grown(context))
        .materialize::<v1::BoltMergeCancelRequested, _>(|_, context| grown(context))
        .materialize::<v1::RepositoriesPlanned, _>(|_, context| grown(context))
        .materialize::<v1::BoltBranchCreated, _>(|_, context| grown(context))
        .materialize::<v1::BoltMergeStatusChanged, _>(|_, context| grown(context))
        .materialize::<v1::WorkAttemptStarted, _>(judging(&by))
        .materialize::<v1::WorkAttemptAmended, _>(|_, context| grown(context))
        .materialize::<v1::WorkAttemptFinished, _>(judging(&by))
        .materialize::<v1::WorkRemoved, _>(judging(&by))
        .materialize::<v1::WorkRetryRequested, _>(judging(&by))
}

/// The statements of an event: those of [`ruled`], then the store's tree.
fn judged(
    by: &By,
    context: &MaterializeContext<'_>,
) -> Result<Vec<SqlStatement>, MaterializeError> {
    let mut statements = ruled(by, context)?;
    statements.extend(grown(context)?);
    Ok(statements)
}

/// The materializer of an event that the rules judge.
fn judging<E>(
    by: &Arc<By>,
) -> impl Fn(E, &MaterializeContext<'_>) -> Result<Vec<SqlStatement>, MaterializeError>
       + Send
       + Sync
       + 'static {
    let by = Arc::clone(by);
    move |_, context| judged(&by, context)
}

/// What the materializers count a member's act by.
struct By {
    drive: String,
    ledger: Arc<dyn Ledger>,
}

/// The number `number` of the store's order, which begins at 1.
fn unsigned(number: i64) -> u64 {
    u64::try_from(number).unwrap_or_default()
}

/// The right edge of the store's tree over its first `number` events, as the
/// tables hold it, or none where they hold no such event.
fn edge(
    context: &MaterializeContext<'_>,
    number: u64,
) -> Result<Option<RightEdge>, MaterializeError> {
    let held = tables::subtrees(|sql, binds| context.query(sql, binds), number)
        .map_err(MaterializeError::Other)?;
    held.map(|held| RightEdge::of(number, &held).map_err(MaterializeError::Other))
        .transpose()
}

/// The statement that keeps the store's tree with the context's event, or
/// none where the tables hold no tree of the event before it. LiveStore
/// gives a materializer no event whose name this build does not know, so the
/// tables hold the tree up to the first such event, and no head past it. The
/// store goes on, and a build that knows the event makes the tables again
/// ([`super::acts`] reads the log's heads the same).
fn grown(context: &MaterializeContext<'_>) -> Result<Vec<SqlStatement>, MaterializeError> {
    let event = context.event;
    let (number, parent) = (event.seq_num.global, event.parent_seq_num.global);
    let Some(mut edge) = edge(context, unsigned(parent))? else {
        return Ok(Vec::new());
    };
    edge.push(weir_tree::leaf(&weir_tree::Event {
        number: unsigned(number),
        parent: unsigned(parent),
        name: event.name.clone(),
        args: event.args.clone(),
        client: event.client_id.clone(),
        session: event.session_id.clone(),
    }));
    Ok(vec![tables::grown(number, edge.subtrees())])
}

/// The context's event as its signature was checked, over the standing
/// `before` it.
fn checked(
    by: &By,
    context: &MaterializeContext<'_>,
    before: &Standing,
) -> Result<Option<Checked>, MaterializeError> {
    let event = context.event;
    let number = unsigned(event.seq_num.global);
    let read = event.args["read_up_to"]["number"].as_u64();
    let edge = match read.filter(|read| *read < number) {
        Some(read) => edge(context, read)?,
        None => None,
    };
    let last_acts = if event.args["signature"].is_string() {
        tables::last_acts(|sql, binds| context.query(sql, binds))
            .map_err(MaterializeError::Other)?
    } else {
        BTreeMap::new()
    };
    let place = Place {
        drive: by.drive.clone(),
        number,
        head: edge.map(|edge| edge.root().to_string()),
        last_acts,
    };
    Ok(by.ledger.checked(before, &event.name, &event.args, &place))
}

/// The statements that the rules give of an event: it reads the standing
/// through the context's query, reads the event's act by its name and its
/// arguments as the log holds them, checks whether it counts, and judges it. Where the rules take
/// it, the statements raise the position by a unit run's number, bring the
/// standing's rows to what it leaves, then
/// set the event's columns, with a row of `not_judged` where nothing can
/// judge it; where they refuse it or cannot read it, one
/// row of `passed_over` alone. It fails only where the tables cannot be
/// read, as where the context gives no query.
fn ruled(by: &By, context: &MaterializeContext<'_>) -> Result<Vec<SqlStatement>, MaterializeError> {
    let before = tables::standing(|sql, binds| context.query(sql, binds))
        .map_err(MaterializeError::Other)?;
    let event = context.event;
    let act = match Act::from_event(&event.name, event.args.clone()) {
        Ok(act) => act,
        Err(unreadable) => {
            let words = match unreadable {
                Unreadable::NoAct(name) => format!("{name} is no act on the plan"),
                Unreadable::Args(name, why) => format!("{name} does not read: {why}"),
            };
            return Ok(vec![passed(context, Rule::Unreadable, &words)]);
        }
    };
    let checked = checked(by, context, &before)?;
    let signed = checked.as_ref();
    let last = signed.and_then(|checked| checked.member.as_ref().zip(checked.last_act.as_ref()));
    let last = last.map(|(member, act)| tables::last_act(member, act));
    let mut after = before.clone();
    let number = unsigned(event.seq_num.global);
    let mut statements = match judge_shown(&mut after, &act, &by.drive, number, signed) {
        Err(refusal) => vec![passed(context, refusal.rule, &refusal.words)],
        Ok(not_judged) => {
            let seq = event.args["seq"].as_i64();
            // The rules check no number of the end of a bolt's launch.
            let is_of_bolt = matches!(&act, Act::FinishTry(end) if end.work.kind == WorkType::Bolt);
            let seq = seq.filter(|_| RUNS.contains(&event.name.as_str()) && !is_of_bolt);
            let mut statements: Vec<_> = seq.map(tables::raised).into_iter().collect();
            statements.extend(tables::brought(&before, &after));
            statements.extend(event_columns(
                event.seq_num.global,
                &act,
                &event.args,
                &before,
                &after,
            ));
            let why = not_judged.as_deref();
            statements
                .extend(why.map(|why| kept(context, tables::NOT_JUDGED, Rule::ActNotJudged, why)));
            statements
        }
    };
    statements.extend(last);
    Ok(statements)
}

/// The row of `passed_over` of the context's event, by its number in the
/// store's order, under `rule` with `words`.
fn passed(context: &MaterializeContext<'_>, rule: Rule, words: &str) -> SqlStatement {
    kept(context, tables::PASSED_OVER, rule, words)
}

/// The row of `table`, one of acts, of the context's event, under `rule` with
/// `words`, with the client id of the copy that committed it and what its
/// arguments name.
fn kept(context: &MaterializeContext<'_>, table: &str, rule: Rule, words: &str) -> SqlStatement {
    let rule = match serde_json::to_value(rule) {
        Ok(Value::String(rule)) => rule,
        other => format!("{other:?}"),
    };
    let event = context.event;
    let mut values = vec![
        SqlValue::Integer(event.seq_num.global),
        SqlValue::Text(event.name.clone()),
        SqlValue::Text(rule),
        SqlValue::Text(words.to_string()),
        SqlValue::Text(event.client_id.clone()),
    ];
    values.extend(named(&event.name, &event.args));
    SqlStatement::new(
        format!(
            "INSERT OR REPLACE INTO {table} \
             (number, event, rule, words, client, proposal, bolt, unit, place, member, signature) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        ),
        values,
    )
}

/// Where the event `name`'s arguments name, in turn, the proposal, the
/// bolt, the unit, the place, the member and the signature: each the path
/// of its argument, or none where the event names none.
type Named = [Option<&'static [&'static str]>; 6];

/// What each event names, by the path of each argument, each event by its
/// generated name; none where the event is none of the store's. The member
/// is who took the act: a hold's, a release's and a policy's `by`, an
/// approval's `approver` and a retry's `member`. An event about work names
/// it as its bolt or its unit, by its type. The owner of a bolt or a part, and the member who
/// left a bolt with no owner, took no act, so they are not named. A test
/// holds each event of the definition to its schema's examples
/// (a-reader-names-each-event-by-its-stores-generated-definition).
fn named_at(name: &str) -> Option<Named> {
    const PROPOSAL: Option<&[&str]> = Some(&["proposal"]);
    const BOLT: Option<&[&str]> = Some(&["bolt"]);
    const UNIT: Option<&[&str]> = Some(&["unit"]);
    const PLACE: Option<&[&str]> = Some(&["place"]);
    const BY: Option<&[&str]> = Some(&["by"]);
    const APPROVER: Option<&[&str]> = Some(&["approver"]);
    const SIGNATURE: Option<&[&str]> = Some(&["signature"]);
    const MEMBER: Option<&[&str]> = Some(&["member"]);
    const WORK: Option<&[&str]> = Some(&["work", "id"]);
    Some(match name {
        v1::ProposalMade::NAME | v1::ProposalWithdrawn::NAME => {
            [PROPOSAL, None, None, PLACE, None, None]
        }
        v1::ProposalChanged::NAME => [PROPOSAL, None, None, PLACE, None, SIGNATURE],
        v1::ProposalAnswered::NAME | v1::ProposalPartAnswered::NAME => {
            [PROPOSAL, None, None, None, None, SIGNATURE]
        }
        v1::ProposalPartsSet::NAME => [PROPOSAL, None, None, None, None, None],
        v1::UnitAdded::NAME => [
            None,
            Some(&["unit", "bolt"]),
            Some(&["unit", "id"]),
            None,
            None,
            SIGNATURE,
        ],
        v1::BoltMoved::NAME => [None, BOLT, None, PLACE, None, SIGNATURE],
        v1::BoltPolicySet::NAME => [None, BOLT, None, None, BY, None],
        v1::BoltApproved::NAME => [None, BOLT, None, None, APPROVER, SIGNATURE],
        v1::BoltClosed::NAME | v1::BoltOwnerSet::NAME | v1::BoltOwnerRemoved::NAME => {
            [None, BOLT, None, None, None, None]
        }
        v1::UnitStarted::NAME => [None, None, UNIT, PLACE, None, None],
        v1::UnitMerged::NAME => [None, None, UNIT, None, None, None],
        v1::UnitWaitsSet::NAME => [None, None, UNIT, None, None, SIGNATURE],
        v1::WorkAttemptStarted::NAME | v1::WorkAttemptFinished::NAME => {
            [None, WORK, WORK, None, None, None]
        }
        v1::WorkRetryRequested::NAME => [None, WORK, WORK, PLACE, MEMBER, None],
        v1::WorkRemoved::NAME => [None, WORK, WORK, None, None, SIGNATURE],
        v1::ElaborationProposed::NAME | v1::ElaborationStarted::NAME => {
            [None, None, None, PLACE, None, None]
        }
        v1::ElaborationRenamed::NAME
        | v1::IntentJoined::NAME
        | v1::IntentLeft::NAME
        | v1::ElaborationSignalsRead::NAME
        | v1::IntentOwnerSet::NAME => [None, None, None, None, BY, None],
        v1::ElaborationAnswered::NAME
        | v1::MilestonesChanged::NAME
        | v1::MilestoneTargetEnded::NAME => [None, None, None, None, None, SIGNATURE],
        v1::ElaborationEnded::NAME | v1::MilestoneReached::NAME => {
            [None, None, None, None, None, None]
        }
        _ => return None,
    })
}

/// The proposal, bolt, unit, place, member and signature that the event
/// `name` with `args` names, each its argument where that is text, else
/// null: so an event whose arguments the rules cannot read gives each that
/// it can.
pub(crate) fn named(name: &str, args: &Value) -> Vec<SqlValue> {
    named_at(name)
        .unwrap_or_default()
        .iter()
        .zip(["proposal", "bolt", "unit", "place", "member", "signature"])
        .map(|(path, column)| {
            let is_of_work = path.is_some_and(|path| path[0] == "work");
            let path = path.filter(|_| !is_of_work || args["work"]["type"] == column);
            path.and_then(|path| {
                path.iter()
                    .try_fold(args, |value, step| value.get(step))
                    .and_then(Value::as_str)
            })
            .map_or(SqlValue::Null, |text| SqlValue::Text(text.to_string()))
        })
        .collect()
}

/// The argument `name` of `args` as a value of a column.
fn argument(args: &Value, name: &str) -> SqlValue {
    match &args[name] {
        Value::Null => SqlValue::Null,
        Value::Bool(truth) => SqlValue::Integer(i64::from(*truth)),
        Value::Number(number) => number
            .as_i64()
            .map_or_else(|| SqlValue::Text(number.to_string()), SqlValue::Integer),
        Value::String(text) => SqlValue::Text(text.clone()),
        other => SqlValue::Text(other.to_string()),
    }
}

/// The ids of the list `ids` of `after` that `before` does not hold, in
/// order.
fn made<'a>(
    before: impl Iterator<Item = &'a str>,
    after: impl Iterator<Item = &'a str>,
) -> Vec<&'a str> {
    let before: BTreeSet<&str> = before.collect();
    let after: BTreeSet<&str> = after.collect();
    after.difference(&before).copied().collect()
}

/// The statements that name the proposal of `args` on each bolt and unit
/// that the plan of `after` holds and that of `before` does not, those that
/// its yes made, and the yes's time on each unit, as when it entered the
/// plan.
fn made_by(args: &Value, before: &Standing, after: &Standing) -> Vec<SqlStatement> {
    let proposal = argument(args, "proposal");
    let bolts = made(
        before.plan.bolts.iter().map(|bolt| bolt.bolt.as_str()),
        after.plan.bolts.iter().map(|bolt| bolt.bolt.as_str()),
    );
    let units = made(
        before.plan.units.iter().map(|unit| unit.id.as_str()),
        after.plan.units.iter().map(|unit| unit.id.as_str()),
    );
    let bolts = bolts.into_iter().map(|bolt| {
        SqlStatement::new(
            "UPDATE bolts SET proposal = ? WHERE bolt = ?",
            [proposal.clone(), SqlValue::Text(bolt.to_string())],
        )
    });
    let units = units.into_iter().map(|unit| {
        SqlStatement::new(
            "UPDATE units SET proposal = ?, entered = ? WHERE unit = ?",
            [
                proposal.clone(),
                argument(args, "at"),
                SqlValue::Text(unit.to_string()),
            ],
        )
    });
    bolts.chain(units).collect()
}

/// The statements that mark the rows of the parts' answers that `answer`, the
/// taken event numbered `number`, took away: those that `before` keeps and
/// `after`, by the rules, does not, and its own part's same answer before it. A
/// send back and a later yes of one part can both stand.
fn taken_away(
    number: i64,
    answer: &AnswerPart,
    before: &Standing,
    after: &Standing,
) -> Vec<SqlStatement> {
    let kept_before = before.proposal(&answer.proposal);
    let kept_before = kept_before.map_or(&[][..], |proposal| &proposal.answers);
    let kept_after = after.proposal(&answer.proposal);
    let kept_after = kept_after.map_or(&[][..], |proposal| &proposal.answers);
    let is_kept = |held: &PartAnswer| {
        let is_replaced = held.owner == answer.owner && held.answer == answer.answer;
        !is_replaced && kept_after.iter().any(|kept| is_same(kept, held))
    };
    let gone = kept_before.iter().filter(|held| !is_kept(held));
    gone.map(|held| {
        SqlStatement::new(
            "UPDATE part_answers SET kept = 0 WHERE proposal = ? AND number < ? AND owner IS ? AND answer = ?",
            [
                SqlValue::Text(answer.proposal.clone()),
                SqlValue::Integer(number),
                held.owner.clone().map_or(SqlValue::Null, SqlValue::Text),
                argument(&json!({ "answer": held.answer }), "answer"),
            ],
        )
    })
    .collect()
}

/// Whether two kept answers are one: each part keeps one of each kind.
fn is_same(one: &PartAnswer, other: &PartAnswer) -> bool {
    one.owner == other.owner && one.answer == other.answer
}

/// The statements that set the event's columns of the rows that the taken
/// event, number `number` in the store's order, with `args`, names. It
/// reads the act that the rules read the event as, not the event's name, so
/// the rules own the one map from an event's name to its act, and an act
/// that no arm names fails its build (a-rule-two-tools-apply-has-one-owner;
/// rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order).
/// The columns are a proposal's place, point and reasons; a change's place, signature and
/// time; an answer's last change read, notes and signature, and the
/// proposal on each bolt and unit that its yes makes, with when each unit
/// entered the plan; when a unit added entered it; a start's launch or its
/// place, and its branch, which for a bolt is its base, and a merge's revision; a close's branch and
/// revision; a withdrawal's place and time; an elaboration's place and time; its answer's notes,
/// signature and time; its start's place and time, and the time of its end; who set a bolt's policy and when; an approval's
/// row, with its artifact, approver, time and signature; a bolt owner's
/// branch and time, of a bolt owned or left with no owner; a parts set's
/// time; and a part's answer's row, with its owner, answer, the change that it
/// was taken at, the hash of the part read, notes, signature and time, and the proposal on each bolt and unit
/// that the answer that ends it makes, with when each unit entered the plan.
/// The end of a unit's launch sets where that try ran, or the revision at
/// which it merged, and a retry sets when it was asked for. A target in words
/// ended gives its row, and a milestone reached sets with which targets and
/// when. A bolt moved, held or released, a unit's waits set, work dropped, a
/// change of the milestones, an elaboration's new name and an intent that joins
/// or leaves one set no column of their own.
fn event_columns(
    number: i64,
    act: &Act,
    args: &Value,
    before: &Standing,
    after: &Standing,
) -> Vec<SqlStatement> {
    let at = |columns: &str, table: &str, keys: &str, given: &[&str], key: &[&str]| {
        SqlStatement::new(
            format!("UPDATE {table} SET {columns} WHERE {keys}"),
            given
                .iter()
                .chain(key)
                .map(|name| argument(args, name))
                .collect::<Vec<_>>(),
        )
    };
    match act {
        Act::Propose(_) => {
            let mut statements = vec![at(
                "place = ?, point = ?",
                "proposals",
                "proposal = ?",
                &["place", "point"],
                &["proposal"],
            )];
            let reasons = args["reasons"].as_array().cloned().unwrap_or_default();
            for (position, reason) in reasons.iter().enumerate() {
                statements.push(SqlStatement::new(
                    "INSERT OR REPLACE INTO proposal_reasons (proposal, position, why, link) VALUES (?, ?, ?, ?)",
                    [
                        argument(args, "proposal"),
                        SqlValue::Integer(i64::try_from(position).unwrap_or(i64::MAX)),
                        argument(reason, "why"),
                        argument(reason, "link"),
                    ],
                ));
            }
            statements
        }
        Act::Change(_) => vec![at(
            "place = ?, signature = ?, at = ?",
            "proposal_changes",
            "proposal = ? AND number = ?",
            &["place", "signature", "at"],
            &["proposal", "number"],
        )],
        Act::Answer(_) => {
            let mut statements = vec![at(
                "changes = ?, notes = ?, signature = ?",
                "proposals",
                "proposal = ?",
                &["changes", "notes", "signature"],
                &["proposal"],
            )];
            statements.extend(made_by(args, before, after));
            statements
        }
        Act::Withdraw(_) => vec![at(
            "withdrawn_in = ?, withdrawn_at = ?",
            "proposals",
            "proposal = ?",
            &["place", "at"],
            &["proposal"],
        )],
        Act::SetParts(_) => vec![at(
            "at = ?",
            "proposal_parts",
            "proposal = ? AND change = ?",
            &["at"],
            &["proposal", "change"],
        )],
        Act::AnswerPart(answer) => {
            let taken = after.proposal(&answer.proposal);
            let taken = taken.and_then(|made| made.answer_of(answer.owner.as_deref()));
            let part_hash = taken.map_or("", |taken| &taken.part_hash);
            let changes = taken.map_or(answer.changes, |taken| taken.changes);
            let mut statements = taken_away(number, answer, before, after);
            statements.push(SqlStatement::new(
                "INSERT OR REPLACE INTO part_answers (proposal, number, owner, answer, changes, part_hash, kept, notes, signature, at) VALUES (?, ?, ?, ?, ?, ?, 1, ?, ?, ?)",
                [
                    argument(args, "proposal"),
                    SqlValue::Integer(number),
                    argument(args, "owner"),
                    argument(args, "answer"),
                    SqlValue::Integer(i64::try_from(changes).unwrap_or(i64::MAX)),
                    SqlValue::Text(part_hash.to_owned()),
                    argument(args, "notes"),
                    argument(args, "signature"),
                    argument(args, "at"),
                ],
            ));
            statements.extend(made_by(args, before, after));
            statements
        }
        Act::StartUnit(_) => vec![at(
            "place = ?, branch = ?, launch = NULL",
            "units",
            "unit = ?",
            &["place", "branch"],
            &["unit"],
        )],
        Act::StartTry(start) if start.work.kind == WorkType::Unit => vec![SqlStatement::new(
            "UPDATE units SET launch = ?, branch = ?, place = NULL WHERE unit = ?",
            [
                argument(args, "launch"),
                argument(args, "branch"),
                SqlValue::Text(start.work.id.clone()),
            ],
        )],
        Act::StartTry(start) => vec![SqlStatement::new(
            "UPDATE bolts SET launch = ?, base = ? WHERE bolt = ?",
            [
                argument(args, "launch"),
                argument(args, "branch"),
                SqlValue::Text(start.work.id.clone()),
            ],
        )],
        Act::MergeUnit(_) => vec![at(
            "revision = ?",
            "units",
            "unit = ?",
            &["revision"],
            &["unit"],
        )],
        Act::CloseBolt(_) => vec![at(
            "branch = ?, revision = ?",
            "bolts",
            "bolt = ?",
            &["branch", "revision"],
            &["bolt"],
        )],
        Act::ProposeElaboration(_) => vec![at(
            "place = ?, at = ?",
            "next_elaborations",
            "elaboration = ?",
            &["place", "at"],
            &["elaboration"],
        )],
        Act::AnswerElaboration(_) => vec![SqlStatement::new(
            "UPDATE next_elaborations SET notes = ?, signature = ?, answered = ?, closed = NULL WHERE elaboration = ?",
            [
                argument(args, "notes"),
                argument(args, "signature"),
                argument(args, "at"),
                argument(args, "elaboration"),
            ],
        )],
        Act::StartElaboration(_) => vec![at(
            "ran_in = ?, started = ?, closed = NULL",
            "next_elaborations",
            "elaboration = ?",
            &["place", "at"],
            &["elaboration"],
        )],
        Act::EndElaboration(_) => vec![at(
            "closed = ?",
            "next_elaborations",
            "elaboration = ?",
            &["at"],
            &["elaboration"],
        )],
        Act::SetPolicy(_) => vec![at(
            "policy_by = ?, policy_at = ?",
            "bolts",
            "bolt = ?",
            &["by", "at"],
            &["bolt"],
        )],
        Act::Approve(_) => vec![SqlStatement::new(
            "INSERT OR REPLACE INTO bolt_approvals (bolt, number, artifact, approver, at, signature) VALUES (?, ?, ?, ?, ?, ?)",
            [
                argument(args, "bolt"),
                SqlValue::Integer(number),
                argument(args, "artifact"),
                argument(args, "approver"),
                argument(args, "at"),
                argument(args, "signature"),
            ],
        )],
        Act::OwnIntent(_) => vec![at(
            "set_by = ?, at = ?",
            "intent_owners",
            "intent = ?",
            &["by", "at"],
            &["intent"],
        )],
        Act::OwnBolt(_) | Act::UnownBolt(_) => vec![at(
            "branch = ?, at = ?",
            "bolt_owners",
            "bolt = ?",
            &["branch", "at"],
            &["bolt"],
        )],
        Act::AddUnit(_) => vec![SqlStatement::new(
            "UPDATE units SET entered = ? WHERE unit = ?",
            [argument(args, "at"), argument(&args["unit"], "id")],
        )],
        Act::FinishTry(end) => finished(&end.work, args, before, after),
        Act::Retry(retry) => {
            // One that answers a request to merge answers no try.
            if retry.request_number.is_some() {
                return Vec::new();
            }
            let (id, launch) = (retry.work.id.clone(), retry.launch.clone());
            let sql = match retry.work.kind {
                WorkType::Unit => "UPDATE unit_tries SET retried = ? WHERE unit = ? AND launch = ?",
                WorkType::Bolt => "UPDATE bolt_tries SET retried = ? WHERE bolt = ? AND launch = ?",
            };
            vec![SqlStatement::new(
                sql,
                [
                    argument(args, "at"),
                    SqlValue::Text(id),
                    SqlValue::Text(launch),
                ],
            )]
        }
        Act::EndTarget(_) => vec![SqlStatement::new(
            "INSERT OR REPLACE INTO milestone_ends (milestone, target, words, signature, at) VALUES (?, ?, ?, ?, ?)",
            ["milestone", "target", "words", "signature", "at"].map(|name| argument(args, name)),
        )],
        Act::ReachMilestone(_) => vec![at(
            "reached = ?, reached_at = ?",
            "milestones",
            "milestone = ?",
            &["targets", "at"],
            &["milestone"],
        )],
        Act::SetWaits(_) | Act::MoveBolt(_) | Act::Remove(_) | Act::RenameElaboration(_)
        | Act::JoinIntent(_)
        | Act::LeaveIntent(_)
        | Act::ReadSignals(_)
        | Act::ChangeMilestones(_) => {
            Vec::new()
        }
    }
}

/// The statements that the end of a launch of `work` sets, with `args`: on
/// a unit that merged, its revision, and on the try of one that came back,
/// the place that its start named, where it named one, and its branch.
fn finished(work: &Work, args: &Value, before: &Standing, after: &Standing) -> Vec<SqlStatement> {
    let state = |standing: &Standing| {
        let unit = standing.plan.unit(&work.id);
        unit.filter(|_| work.kind == WorkType::Unit)
            .map(|unit| unit.state)
    };
    let id = SqlValue::Text(work.id.clone());
    match (state(before), state(after)) {
        (_, Some(UnitState::Merged)) => vec![SqlStatement::new(
            "UPDATE units SET revision = ? WHERE unit = ?",
            [argument(args, "revision"), id],
        )],
        (Some(UnitState::Started), Some(UnitState::CameBack)) => vec![SqlStatement::new(
            "UPDATE unit_tries SET (place, branch) = \
             (SELECT place, branch FROM units WHERE units.unit = unit_tries.unit) \
             WHERE unit = ? AND launch = ?",
            [id, argument(args, "launch")],
        )],
        _ => Vec::new(),
    }
}
