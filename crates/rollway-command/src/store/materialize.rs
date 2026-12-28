//! The store's LiveStore schema: its tables, and a materializer for each
//! of its thirty-two events, of versions 1, 2, 4 and 5. Each act, of the
//! plan, of a proposal or its parts, of an intent's next elaboration or of
//! a bolt's owner, is judged again by Rollway's rules in the
//! store's order, against the standing that the events before it left,
//! and its rows are what the rules leave. The ask for a bolt's merge and its
//! cancel are no acts and change no row: a pass reads them from the log
//! (rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order).
//!
//! A materializer never fails on a refusal: a refused event is a fact of
//! the store's order that every copy must agree on, so it is a row of
//! `passed_over` and the standing's tables stay as they were. The row
//! keeps the client id of the copy that committed the event, and what the
//! event's arguments name, so that each read shows who took the act and on
//! which host
//! (each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows). Its
//! statements come in a fixed order, the standing's rows by table and by
//! key and then the event's columns, after the position that a unit run
//! raises, so that the leader and the session give the same ones.

use std::collections::BTreeSet;

use livestore_schema::{
    Event as _, MaterializeContext, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue,
};
use rollway_rules::act::{Work, WorkType};
use rollway_rules::{judge, Act, Standing, UnitState, Unreadable};
use serde_json::Value;

use super::drive_store::RUNS;
use super::tables;
use crate::events::{v1, v2, v4, v5};

/// The store's LiveStore schema, not yet built: the tables of
/// [`tables::tables`], and the materializer of each event. weir adds the
/// table `build` at the store's opening, and builds it
/// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
pub fn schema() -> SchemaBuilder {
    let mut builder = Schema::builder();
    for table in tables::tables() {
        builder = builder.table(table);
    }
    builder
        .materialize::<v1::ProposalMade, _>(|_, context| judged(context))
        .materialize::<v1::ProposalChanged, _>(|_, context| judged(context))
        .materialize::<v5::ProposalChanged, _>(|_, context| judged(context))
        .materialize::<v1::ProposalAnswered, _>(|_, context| judged(context))
        .materialize::<v5::ProposalAnswered, _>(|_, context| judged(context))
        .materialize::<v1::UnitAdded, _>(|_, context| judged(context))
        .materialize::<v1::BoltMoved, _>(|_, context| judged(context))
        .materialize::<v1::BoltHeld, _>(|_, context| judged(context))
        .materialize::<v1::BoltReleased, _>(|_, context| judged(context))
        .materialize::<v1::BoltClosed, _>(|_, context| judged(context))
        .materialize::<v1::UnitStarted, _>(|_, context| judged(context))
        .materialize::<v1::UnitMerged, _>(|_, context| judged(context))
        .materialize::<v1::UnitDropped, _>(|_, context| judged(context))
        .materialize::<v1::ElaborationProposed, _>(|_, context| judged(context))
        .materialize::<v1::ElaborationAnswered, _>(|_, context| judged(context))
        .materialize::<v2::BoltPolicySet, _>(|_, context| judged(context))
        .materialize::<v2::BoltApproved, _>(|_, context| judged(context))
        .materialize::<v2::UnitStarted, _>(|_, context| judged(context))
        .materialize::<v2::UnitMerged, _>(|_, context| judged(context))
        .materialize::<v2::UnitDropped, _>(|_, context| judged(context))
        .materialize::<v4::BoltOwned, _>(|_, context| judged(context))
        .materialize::<v5::BoltOwnerSet, _>(|_, context| judged(context))
        .materialize::<v5::ProposalPartsSet, _>(|_, context| judged(context))
        .materialize::<v5::PartAnswered, _>(|_, context| judged(context))
        .materialize::<v5::ProposalPartAnswered, _>(|_, context| judged(context))
        .materialize::<v5::BoltUnowned, _>(|_, context| judged(context))
        .materialize::<v5::BoltOwnerRemoved, _>(|_, context| judged(context))
        .materialize::<v5::WorkAttemptFinished, _>(|_, context| judged(context))
        .materialize::<v5::WorkRetryRequested, _>(|_, context| judged(context))
        .materialize::<v5::WorkRemoved, _>(|_, context| judged(context))
        .materialize::<v5::BoltMergeRequested, _>(|_, _| Ok(Vec::new()))
        .materialize::<v5::BoltMergeCancelRequested, _>(|_, _| Ok(Vec::new()))
}

/// The statements of an event: a unit run's raise of the position, whatever
/// the rules say of the run, then those of [`ruled`].
fn judged(context: &MaterializeContext<'_>) -> Result<Vec<SqlStatement>, MaterializeError> {
    let event = context.event;
    let seq = event.args["seq"].as_i64();
    let seq = seq.filter(|_| RUNS.contains(&event.name.as_str()));
    let mut statements: Vec<_> = seq.map(tables::raised).into_iter().collect();
    statements.extend(ruled(context)?);
    Ok(statements)
}

/// The statements that the rules give of an event: it reads the standing
/// through the context's query, reads the event's act by its name and its
/// arguments as the log holds them, and judges it. Where the rules take
/// it, the statements bring the standing's rows to what it leaves, then
/// set the event's columns; where they refuse it or cannot read it, one
/// row of `passed_over` alone. It fails only where the tables cannot be
/// read, as where the context gives no query.
fn ruled(context: &MaterializeContext<'_>) -> Result<Vec<SqlStatement>, MaterializeError> {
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
            return Ok(vec![passed(context, "unreadable", &words)]);
        }
    };
    let mut after = before.clone();
    match judge(&mut after, &act) {
        Err(refusal) => {
            let rule = match serde_json::to_value(refusal.rule) {
                Ok(Value::String(rule)) => rule,
                other => format!("{other:?}"),
            };
            Ok(vec![passed(context, &rule, &refusal.words)])
        }
        Ok(()) => {
            let mut statements = tables::brought(&before, &after);
            statements.extend(event_columns(
                event.seq_num.global,
                &act,
                &event.args,
                &before,
                &after,
            ));
            Ok(statements)
        }
    }
}

/// The row of `passed_over` of the context's event, by its number in the
/// store's order, under `rule` with `words`, with the client id of the copy
/// that committed it and what its arguments name.
fn passed(context: &MaterializeContext<'_>, rule: &str, words: &str) -> SqlStatement {
    let event = context.event;
    let mut values = vec![
        SqlValue::Integer(event.seq_num.global),
        SqlValue::Text(event.name.clone()),
        SqlValue::Text(rule.to_string()),
        SqlValue::Text(words.to_string()),
        SqlValue::Text(event.client_id.clone()),
    ];
    values.extend(named(&event.name, &event.args));
    SqlStatement::new(
        "INSERT OR REPLACE INTO passed_over \
         (number, event, rule, words, client, proposal, bolt, unit, place, member, signature) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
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
        v1::ProposalMade::NAME => [PROPOSAL, None, None, PLACE, None, None],
        v1::ProposalChanged::NAME | v5::ProposalChanged::NAME => {
            [PROPOSAL, None, None, PLACE, None, SIGNATURE]
        }
        v1::ProposalAnswered::NAME
        | v5::ProposalAnswered::NAME
        | v5::PartAnswered::NAME
        | v5::ProposalPartAnswered::NAME => [PROPOSAL, None, None, None, None, SIGNATURE],
        v5::ProposalPartsSet::NAME => [PROPOSAL, None, None, None, None, None],
        v1::UnitAdded::NAME => [
            None,
            Some(&["unit", "bolt"]),
            Some(&["unit", "id"]),
            None,
            None,
            SIGNATURE,
        ],
        v1::BoltMoved::NAME => [None, BOLT, None, PLACE, None, SIGNATURE],
        v1::BoltHeld::NAME | v1::BoltReleased::NAME | v2::BoltPolicySet::NAME => {
            [None, BOLT, None, None, BY, None]
        }
        v2::BoltApproved::NAME => [None, BOLT, None, None, APPROVER, SIGNATURE],
        v1::BoltClosed::NAME
        | v4::BoltOwned::NAME
        | v5::BoltOwnerSet::NAME
        | v5::BoltUnowned::NAME
        | v5::BoltOwnerRemoved::NAME => [None, BOLT, None, None, None, None],
        v1::UnitStarted::NAME
        | v2::UnitStarted::NAME
        | v1::UnitDropped::NAME
        | v2::UnitDropped::NAME => [None, None, UNIT, PLACE, None, None],
        v1::UnitMerged::NAME | v2::UnitMerged::NAME => [None, None, UNIT, None, None, None],
        v5::WorkAttemptFinished::NAME => [None, WORK, WORK, None, None, None],
        v5::WorkRetryRequested::NAME => [None, WORK, WORK, PLACE, MEMBER, None],
        v5::WorkRemoved::NAME => [None, WORK, WORK, None, None, SIGNATURE],
        v1::ElaborationProposed::NAME => [None, None, None, PLACE, None, None],
        v1::ElaborationAnswered::NAME => [None, None, None, None, None, SIGNATURE],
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

/// The statements that set the event's columns of the rows that the taken
/// event, number `number` in the store's order, with `args`, names. It
/// reads the act that the rules read the event as, not the event's name, so
/// the rules own the one map from an event's name to its act, and an act
/// that no arm names fails its build (a-rule-two-tools-apply-has-one-owner;
/// rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order).
/// The columns are a proposal's place, point and reasons; a change's place, signature and
/// time; an answer's last change read, notes and signature, and the
/// proposal on each bolt and unit that its yes makes, with when each unit
/// entered the plan; when a unit added entered it; a start's place and
/// branch, and a merge's revision, of either version; a close's branch and
/// revision; a next elaboration's place and time; its answer's notes,
/// signature and time; who set a bolt's policy and when; an approval's
/// row, with its artifact, approver, time and signature; a bolt owner's
/// branch and time, of a bolt owned or left with no owner; a parts set's
/// time; and a part's answer's row, with its owner, answer, last change
/// read, notes, signature and time, and the proposal on each bolt and unit
/// that the answer that ends it makes, with when each unit entered the plan.
/// The end of a unit's launch sets where that try ran, or the revision at
/// which it merged, and a retry sets when it was asked for. A bolt moved,
/// held or released and work dropped set no column of their own.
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
        Act::SetParts(_) => vec![at(
            "at = ?",
            "proposal_parts",
            "proposal = ? AND change = ?",
            &["at"],
            &["proposal", "change"],
        )],
        Act::AnswerPart(_) => {
            let mut statements = vec![SqlStatement::new(
                "INSERT OR REPLACE INTO part_answers (proposal, number, owner, answer, changes, notes, signature, at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                [
                    argument(args, "proposal"),
                    SqlValue::Integer(number),
                    argument(args, "owner"),
                    argument(args, "answer"),
                    argument(args, "changes"),
                    argument(args, "notes"),
                    argument(args, "signature"),
                    argument(args, "at"),
                ],
            )];
            statements.extend(made_by(args, before, after));
            statements
        }
        Act::StartUnit(_) => vec![at(
            "place = ?, branch = ?",
            "units",
            "unit = ?",
            &["place", "branch"],
            &["unit"],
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
            "UPDATE next_elaborations SET notes = ?, signature = ?, answered = ? WHERE elaboration = ?",
            [
                argument(args, "notes"),
                argument(args, "signature"),
                argument(args, "at"),
                argument(args, "elaboration"),
            ],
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
            let (unit, launch) = (retry.work.id.clone(), retry.launch.clone());
            vec![SqlStatement::new(
                "UPDATE unit_tries SET retried = ? WHERE unit = ? AND launch = ?",
                [
                    argument(args, "at"),
                    SqlValue::Text(unit),
                    SqlValue::Text(launch),
                ],
            )]
        }
        Act::MoveBolt(_)
        | Act::HoldBolt(_)
        | Act::ReleaseBolt(_)
        | Act::DropUnit(_)
        | Act::Remove(_) => Vec::new(),
    }
}

/// The statements that the end of a launch of `work` sets, with `args`: on
/// a unit that merged, its revision, and on the try of one that came back
/// from a place, that place and its branch.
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
