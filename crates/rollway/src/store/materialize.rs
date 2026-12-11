//! The store's LiveStore schema: its tables, and a materializer for each
//! of its thirteen events. Each event of the plan is judged again by
//! Rollway's rules in the store's order, against the standing that the
//! events before it left, and its rows are what the rules leave
//! (rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order).
//!
//! A materializer of the plan never fails on a refusal: a refused event is
//! a fact of the store's order that every copy must agree on, so it is a
//! row of `passed_over` and the plan's tables stay as they were. The row
//! keeps the client id of the copy that committed the event, and what the
//! event's arguments name, so that each read shows who took the act and on
//! which host
//! (each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows). Its
//! statements come in a fixed order, the standing's rows by table and by
//! key and then the event's columns, so that the leader and the session
//! give the same ones. The materializers of an intent's next elaboration
//! give no statement: their events stay in the store's log alone.

use std::collections::BTreeSet;
use std::sync::Arc;

use livestore_schema::{MaterializeContext, MaterializeError, Schema, SqlStatement, SqlValue};
use rollway_rules::{judge, Act, Standing, Unreadable};
use serde_json::Value;

use super::tables;
use crate::events::v1;

/// The store's LiveStore schema: the tables of [`tables::tables`], and the
/// materializer of each event.
pub fn schema() -> Arc<Schema> {
    let mut builder = Schema::builder();
    for table in tables::tables() {
        builder = builder.table(table);
    }
    builder
        .materialize::<v1::ProposalMade, _>(|_, context| judged(context))
        .materialize::<v1::ProposalChanged, _>(|_, context| judged(context))
        .materialize::<v1::ProposalAnswered, _>(|_, context| judged(context))
        .materialize::<v1::UnitAdded, _>(|_, context| judged(context))
        .materialize::<v1::BoltMoved, _>(|_, context| judged(context))
        .materialize::<v1::BoltHeld, _>(|_, context| judged(context))
        .materialize::<v1::BoltReleased, _>(|_, context| judged(context))
        .materialize::<v1::BoltClosed, _>(|_, context| judged(context))
        .materialize::<v1::UnitStarted, _>(|_, context| judged(context))
        .materialize::<v1::UnitMerged, _>(|_, context| judged(context))
        .materialize::<v1::UnitDropped, _>(|_, context| judged(context))
        .materialize::<v1::ElaborationProposed, _>(|_, _| Ok(()))
        .materialize::<v1::ElaborationAnswered, _>(|_, _| Ok(()))
        .build()
}

/// The statements of an event of the plan: it reads the standing through
/// the context's query, reads the event's act by its name and its
/// arguments as the log holds them, and judges it. Where the rules take
/// it, the statements bring the standing's rows to what it leaves, then
/// set the event's columns; where they refuse it or cannot read it, one
/// row of `passed_over` alone. It fails only where the tables cannot be
/// read, as where the context gives no query.
fn judged(context: &MaterializeContext<'_>) -> Result<Vec<SqlStatement>, MaterializeError> {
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
            statements.extend(event_columns(&event.name, &event.args, &before, &after));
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

/// What each event of the plan names, by the path of each argument.
fn named_at(name: &str) -> Named {
    const PROPOSAL: Option<&[&str]> = Some(&["proposal"]);
    const BOLT: Option<&[&str]> = Some(&["bolt"]);
    const UNIT: Option<&[&str]> = Some(&["unit"]);
    const PLACE: Option<&[&str]> = Some(&["place"]);
    const BY: Option<&[&str]> = Some(&["by"]);
    const SIGNATURE: Option<&[&str]> = Some(&["signature"]);
    match name {
        "v1.ProposalMade" => [PROPOSAL, None, None, PLACE, None, None],
        "v1.ProposalChanged" => [PROPOSAL, None, None, PLACE, None, SIGNATURE],
        "v1.ProposalAnswered" => [PROPOSAL, None, None, None, None, SIGNATURE],
        "v1.UnitAdded" => [
            None,
            Some(&["unit", "bolt"]),
            Some(&["unit", "id"]),
            None,
            None,
            SIGNATURE,
        ],
        "v1.BoltMoved" => [None, BOLT, None, PLACE, None, SIGNATURE],
        "v1.BoltHeld" | "v1.BoltReleased" => [None, BOLT, None, None, BY, None],
        "v1.BoltClosed" => [None, BOLT, None, None, None, None],
        "v1.UnitStarted" | "v1.UnitDropped" => [None, None, UNIT, PLACE, None, None],
        "v1.UnitMerged" => [None, None, UNIT, None, None, None],
        _ => [None; 6],
    }
}

/// The proposal, bolt, unit, place, member and signature that the event
/// `name` with `args` names, each its argument where that is text, else
/// null: so an event whose arguments the rules cannot read gives each that
/// it can.
pub(crate) fn named(name: &str, args: &Value) -> Vec<SqlValue> {
    named_at(name)
        .iter()
        .map(|path| {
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

/// The statements that set the event's columns of the rows that the taken
/// event `name`, with `args`, names: a proposal's place, point and
/// reasons; a change's place, signature and time; an answer's last change
/// read, notes and signature, and the proposal on each bolt and unit that
/// its yes makes; a start's place and branch; a merge's revision; and a
/// close's branch and revision.
fn event_columns(
    name: &str,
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
    match name {
        "v1.ProposalMade" => {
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
        "v1.ProposalChanged" => vec![at(
            "place = ?, signature = ?, at = ?",
            "proposal_changes",
            "proposal = ? AND number = ?",
            &["place", "signature", "at"],
            &["proposal", "number"],
        )],
        "v1.ProposalAnswered" => {
            let mut statements = vec![at(
                "changes = ?, notes = ?, signature = ?",
                "proposals",
                "proposal = ?",
                &["changes", "notes", "signature"],
                &["proposal"],
            )];
            let proposal = argument(args, "proposal");
            let bolts = made(
                before.plan.bolts.iter().map(|bolt| bolt.bolt.as_str()),
                after.plan.bolts.iter().map(|bolt| bolt.bolt.as_str()),
            );
            for bolt in bolts {
                statements.push(SqlStatement::new(
                    "UPDATE bolts SET proposal = ? WHERE bolt = ?",
                    [proposal.clone(), SqlValue::Text(bolt.to_string())],
                ));
            }
            let units = made(
                before.plan.units.iter().map(|unit| unit.id.as_str()),
                after.plan.units.iter().map(|unit| unit.id.as_str()),
            );
            for unit in units {
                statements.push(SqlStatement::new(
                    "UPDATE units SET proposal = ? WHERE unit = ?",
                    [proposal.clone(), SqlValue::Text(unit.to_string())],
                ));
            }
            statements
        }
        "v1.UnitStarted" => vec![at(
            "place = ?, branch = ?",
            "units",
            "unit = ?",
            &["place", "branch"],
            &["unit"],
        )],
        "v1.UnitMerged" => vec![at(
            "revision = ?",
            "units",
            "unit = ?",
            &["revision"],
            &["unit"],
        )],
        "v1.BoltClosed" => vec![at(
            "branch = ?, revision = ?",
            "bolts",
            "bolt = ?",
            &["branch", "revision"],
            &["bolt"],
        )],
        _ => Vec::new(),
    }
}
