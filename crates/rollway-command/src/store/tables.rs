//! The tables of Rollway's store: the plan, its proposals with their parts
//! and each part's answers, the elaborations and the bolts'
//! owners as the rules leave them in the store's order, with what each
//! event adds, and the events passed over, each with the copy that
//! committed it, what it names and who made it
//! (rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order;
//! planning-objects-are-fixed-in-code;
//! each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
//!
//! A table's columns are of two sorts. The standing's columns hold the
//! plan, its proposals, the elaborations and the owners as the rules
//! give them, and one reader reads the standing back from them. The event's columns hold what an event adds
//! that the rules do not read, such as where a unit started, and only the
//! event that names a row sets them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;

use livestore_schema::{Column, SqlStatement, SqlValue, Table};
use rollway_rules::act::Answer;
use rollway_rules::joining::ChangeMaker;
use rollway_rules::{
    Approval, Bolt, BoltState, Change, Does, Elaboration, ElaborationState, HandedOn, Milestone,
    MilestoneState, NewWork, NumberedChange, Owner, OwnerSource, Part, PartAnswer, PartsSet, Plan,
    Policy, Proposal, ProposalState, ProposedBolt, ProposedUnit, Standing, Try, TryEnd, Unit,
    UnitState, Wait,
};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};
use weir_tree::TreeHash;

/// The store's twenty-four tables, in the order in which a materializer gives
/// their statements.
pub fn tables() -> Vec<Table> {
    vec![
        // A bolt, with its promotion policy, `auto`, `manual` or null where
        // it takes its branch's, and who set it and when
        // (a-stores-gate-records-use-the-gates-words). Its last start names
        // its launch and its base, the branch that it is cut from; its close
        // names its branch, the one that it merged into. `entered_event` is
        // the number of the event that put it in the plan, and so it is of a
        // unit: by it the work of all repositories has one order.
        Table::new("bolts")
            .column(Column::text("bolt").primary_key())
            .column(Column::text("repository"))
            .column(Column::text("name"))
            .column(Column::text("goal"))
            .column(Column::text("state"))
            .column(Column::boolean("came_back"))
            .column(Column::boolean("started"))
            .column(Column::integer("entered_event"))
            .column(Column::text("launch").nullable())
            .column(Column::text("base").nullable())
            .column(Column::integer("line").nullable())
            .column(Column::boolean("placed_by_member"))
            .column(Column::text("proposal").nullable())
            .column(Column::text("branch").nullable())
            .column(Column::text("revision").nullable())
            .column(Column::text("policy").nullable())
            .column(Column::text("policy_by").nullable())
            .column(Column::text("policy_at").nullable()),
        // Each approval of one head of a bolt, by its number in the store's
        // order, with the artifact that it lets through, its approver, when
        // it was approved and its signature
        // (a-stores-gate-records-use-the-gates-words;
        // an-approval-lets-through-only-the-artifact-it-names). The rules
        // only add approvals, so the materializer of a taken approval
        // writes its row whole, and no standing's diff writes one.
        Table::new("bolt_approvals")
            .column(Column::text("bolt").primary_key())
            .column(Column::integer("number").primary_key())
            .column(Column::text("artifact"))
            .column(Column::text("approver"))
            .column(Column::text("at").nullable())
            .column(Column::text("signature").nullable()),
        // A unit of the plan, with when it entered the plan: the time of the
        // act that added it, or of the answer that made it. Its last start
        // names its launch, or its place where a `v1.UnitStarted` started it.
        Table::new("units")
            .column(Column::text("unit").primary_key())
            .column(Column::text("repository"))
            .column(Column::text("bolt").nullable())
            .column(Column::text("name"))
            .column(Column::text("kind"))
            .column(Column::text("words"))
            .column(Column::integer("points"))
            .column(Column::text("state"))
            .column(Column::text("proposal").nullable())
            .column(Column::text("launch").nullable())
            .column(Column::text("place").nullable())
            .column(Column::text("branch").nullable())
            .column(Column::text("revision").nullable())
            .column(Column::text("entered").nullable())
            .column(Column::integer("waits_set"))
            .column(Column::integer("entered_event")),
        Table::new("unit_claims")
            .column(Column::text("unit").primary_key())
            .column(Column::integer("position").primary_key())
            .column(Column::text("claim"))
            .column(Column::text("version").nullable()),
        // Each wait whole, by its place in the unit's list, as the claims are.
        // `units.waits_set` is the number of the event by which a member last
        // set them by themselves, 0 where none did.
        Table::new("unit_waits")
            .column(Column::text("unit").primary_key())
            .column(Column::integer("position").primary_key())
            .column(Column::json("wait")),
        // Each proposal, with the number of the event that a drop of a part must
        // have read, and that of the one that a yes must, as the rules leave them,
        // 0 where none, what its answers settled, in their order, and each yes for
        // a bolt that is not work yet
        // (a-proposal-takes-a-yes-for-each-owners-part), what it touches of
        // the plan as the answer that ended it found it, null while it waits,
        // the reasons that it was made with why a claim needs no work, and what
        // it was made to offer the drive's milestones, with the places that
        // its yes left out.
        Table::new("proposals")
            .column(Column::text("proposal").primary_key())
            .column(Column::json("repositories"))
            .column(Column::text("state"))
            .column(Column::integer("must_read"))
            .column(Column::integer("last_no"))
            .column(Column::json("settled"))
            .column(Column::json("yeses"))
            .column(Column::json("found").nullable())
            .column(Column::json("no_work"))
            .column(Column::json("milestones"))
            .column(Column::json("left_out"))
            .column(Column::boolean("member_signed"))
            .column(Column::json("withdrawn").nullable())
            .column(Column::text("place").nullable())
            .column(Column::integer("point").nullable())
            .column(Column::integer("changes").nullable())
            .column(Column::text("notes").nullable())
            .column(Column::text("signature").nullable())
            .column(Column::text("withdrawn_in").nullable())
            .column(Column::text("withdrawn_at").nullable()),
        Table::new("proposal_reasons")
            .column(Column::text("proposal").primary_key())
            .column(Column::integer("position").primary_key())
            .column(Column::text("why"))
            .column(Column::text("link").nullable()),
        Table::new("proposal_bolts")
            .column(Column::text("proposal").primary_key())
            .column(Column::text("bolt").primary_key())
            .column(Column::text("repository"))
            .column(Column::text("name"))
            .column(Column::text("goal"))
            .column(Column::boolean("new")),
        Table::new("proposal_units")
            .column(Column::text("proposal").primary_key())
            .column(Column::text("unit").primary_key())
            .column(Column::text("does"))
            .column(Column::text("repository"))
            .column(Column::text("bolt").nullable())
            .column(Column::text("name"))
            .column(Column::text("kind"))
            .column(Column::text("words"))
            .column(Column::integer("points")),
        Table::new("proposal_claims")
            .column(Column::text("proposal").primary_key())
            .column(Column::text("unit").primary_key())
            .column(Column::integer("position").primary_key())
            .column(Column::text("claim"))
            .column(Column::text("version").nullable()),
        Table::new("proposal_waits")
            .column(Column::text("proposal").primary_key())
            .column(Column::text("unit").primary_key())
            .column(Column::integer("position").primary_key())
            .column(Column::json("wait")),
        Table::new("proposal_changes")
            .column(Column::text("proposal").primary_key())
            .column(Column::integer("number").primary_key())
            .column(Column::json("change"))
            .column(Column::text("place").nullable())
            .column(Column::text("signature").nullable())
            .column(Column::text("at").nullable()),
        // Each part of each parts set of a proposal, by the change that it
        // follows and its place in the set, with its owner, intents, bolts
        // and units as the rules leave them, and the time of the event that
        // set it. A set at a change replaces that change's rows
        // (a-unit-is-in-the-part-of-each-owner-of-its-intents).
        Table::new("proposal_parts")
            .column(Column::text("proposal").primary_key())
            .column(Column::integer("change").primary_key())
            .column(Column::integer("position").primary_key())
            .column(Column::text("owner").nullable())
            .column(Column::json("intents"))
            .column(Column::json("bolts"))
            .column(Column::json("units"))
            .column(Column::text("at").nullable()),
        // Each answer of a part of a proposal, by its number in the store's
        // order, with the owner that names the part, what it answered, the
        // change that it was taken at, the hash of the part that it read,
        // whether the standing keeps it, its notes, signature and time
        // (a-parts-answer-stands-while-its-part-is-as-the-answer-read-it).
        // The rules alone say which answers a later one takes away, so the
        // materializer of a taken answer writes its row whole and marks each
        // row that the rules no longer keep, and no standing's diff writes
        // one, as for an approval.
        Table::new("part_answers")
            .column(Column::text("proposal").primary_key())
            .column(Column::integer("number").primary_key())
            .column(Column::text("owner").nullable())
            .column(Column::text("answer"))
            .column(Column::integer("changes"))
            .column(Column::text("part_hash"))
            .column(Column::boolean("kept"))
            .column(Column::text("notes").nullable())
            .column(Column::text("signature").nullable())
            .column(Column::text("at").nullable()),
        // An elaboration's whole life: its name, its intents, its kind, what
        // it is based on, its state, the number of the newest event about it,
        // the yes that no start took yet, the launch that ran last and its
        // end, as the rules leave them; the place that proposed it and when,
        // the notes, signature and time of its newest answer, the place and
        // time of its last start, and when it closed
        // (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
        Table::new("next_elaborations")
            .column(Column::text("elaboration").primary_key())
            .column(Column::text("subject"))
            .column(Column::json("intents"))
            .column(Column::text("kind"))
            .column(Column::json("based_on"))
            .column(Column::text("place").nullable())
            .column(Column::text("state"))
            .column(Column::integer("last_event"))
            .column(Column::text("yes").nullable())
            .column(Column::text("host").nullable())
            .column(Column::json("signals"))
            .column(Column::text("launch").nullable())
            .column(Column::json("ended").nullable())
            .column(Column::text("at").nullable())
            .column(Column::text("notes").nullable())
            .column(Column::text("signature").nullable())
            .column(Column::text("answered").nullable())
            .column(Column::text("ran_in").nullable())
            .column(Column::text("started").nullable())
            .column(Column::text("closed").nullable()),
        // A bolt's owner: the member or none, where it came from and its
        // intent as the rules leave them, and the branch and the time of
        // the event that set it
        // (work-takes-the-owner-of-the-intent-it-comes-from).
        Table::new("bolt_owners")
            .column(Column::text("bolt").primary_key())
            .column(Column::text("owner").nullable())
            .column(Column::text("from"))
            .column(Column::text("intent").nullable())
            .column(Column::text("branch").nullable())
            .column(Column::text("at").nullable()),
        // The owner of each intent that a member handed on, by the intent's
        // name: the member or none as the rules leave them, who handed it on
        // and when (work-takes-the-owner-of-the-intent-it-comes-from).
        Table::new("intent_owners")
            .column(Column::text("intent").primary_key())
            .column(Column::text("owner").nullable())
            .column(Column::text("set_by").nullable())
            .column(Column::text("at").nullable()),
        // Each try of a unit that merged nothing, by its number from 1: its
        // launch, its outcome, the words of its end, the head that flume
        // kept, what its retry asks and the member or the place that asked,
        // as the rules leave them, with the place that its start named, where it named one, the branch where it
        // ran and when it was tried again
        // (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged).
        Table::new("unit_tries")
            .column(Column::text("unit").primary_key())
            .column(Column::integer("number").primary_key())
            .column(Column::text("launch"))
            .column(Column::text("outcome"))
            .column(Column::text("words").nullable())
            .column(Column::text("head").nullable())
            .column(Column::text("asked").nullable())
            .column(Column::text("asked_member").nullable())
            .column(Column::text("asked_place").nullable())
            .column(Column::text("place").nullable())
            .column(Column::text("branch").nullable())
            .column(Column::text("retried").nullable()),
        // Each try of a bolt that merged nothing, as `unit_tries` holds a
        // unit's. Rollway's store holds no place of a bolt.
        Table::new("bolt_tries")
            .column(Column::text("bolt").primary_key())
            .column(Column::integer("number").primary_key())
            .column(Column::text("launch"))
            .column(Column::text("outcome"))
            .column(Column::text("words").nullable())
            .column(Column::text("head").nullable())
            .column(Column::text("asked").nullable())
            .column(Column::text("asked_member").nullable())
            .column(Column::text("asked_place").nullable())
            .column(Column::text("retried").nullable()),
        // Each milestone of the drive, a dropped one too, by its place in the
        // drive's order, with its targets, its state and the targets in words
        // that ended as the rules leave them; and once it is reached, its
        // targets with the versions that it was reached with, and when
        // (a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once).
        Table::new("milestones")
            .column(Column::text("milestone").primary_key())
            .column(Column::integer("position"))
            .column(Column::text("name"))
            .column(Column::text("says"))
            .column(Column::json("targets"))
            .column(Column::text("state"))
            .column(Column::json("ended"))
            .column(Column::json("reached").nullable())
            .column(Column::text("reached_at").nullable()),
        // The word that ended each target in words, with its signature and
        // when it was given. The materializer of a taken word writes its row
        // whole, and no standing's diff writes one, as for an approval
        // (a-target-in-words-ends-by-the-word-of-the-member-it-names).
        Table::new("milestone_ends")
            .column(Column::text("milestone").primary_key())
            .column(Column::text("target").primary_key())
            .column(Column::text("words"))
            .column(Column::text("signature"))
            .column(Column::text("at")),
        table_of_acts(PASSED_OVER),
        // Each act that nothing can judge, as the drive's ledger does not
        // read or is not known up to it. The other tables hold it as its
        // member gave it, and no command writes while there is one
        // (a-gate-check-fails-what-it-cannot-read).
        table_of_acts(NOT_JUDGED),
        // The position in flume's store of the drive, in one row, whose
        // `id` is 0: the greatest `seq` of the store's unit runs that the
        // rules took. A run takes no signature, so one that they passed over
        // moves nothing, and nor does the end of a bolt's launch, whose number
        // they do not check (a-reader-keeps-its-own-position).
        Table::new("flume_position")
            .column(Column::integer("id").primary_key())
            .column(Column::integer("seq")),
        // The store's hash tree over its events up to each, by the event's
        // number: the roots of its perfect subtrees, the largest first, as
        // weir-tree keeps them. A signed act names a head of it, by which
        // the materializers say how far its member had read
        // (each-stores-log-is-proved-by-a-hash-tree).
        Table::new("store_tree")
            .column(Column::integer("number").primary_key())
            .column(Column::json("subtrees")),
        // The hash of each member's last signed act, whichever of their keys
        // signed it, which their next act names.
        Table::new("last_acts")
            .column(Column::text("member").primary_key())
            .column(Column::text("act")),
    ]
}

/// The table of the acts that the rules passed over.
pub(super) const PASSED_OVER: &str = "passed_over";

/// The table of the acts that nothing can judge.
pub(super) const NOT_JUDGED: &str = "not_judged";

/// The table `name` of acts of the store's log, each a [`PassedOver`].
fn table_of_acts(name: &str) -> Table {
    Table::new(name)
        .column(Column::integer("number").primary_key())
        .column(Column::text("event"))
        .column(Column::text("rule"))
        .column(Column::text("words"))
        .column(Column::text("client"))
        .column(Column::text("proposal").nullable())
        .column(Column::text("bolt").nullable())
        .column(Column::text("unit").nullable())
        .column(Column::text("place").nullable())
        .column(Column::text("member").nullable())
        .column(Column::text("signature").nullable())
}

/// The statement that keeps the store's tree of `number` events, whose
/// perfect subtrees have the roots `subtrees`.
pub fn grown(number: i64, subtrees: &[TreeHash]) -> SqlStatement {
    SqlStatement::new(
        "INSERT OR REPLACE INTO store_tree (number, subtrees) VALUES (?, ?)",
        [SqlValue::Integer(number), json(&subtrees)],
    )
}

/// The roots of the perfect subtrees of the store's tree of `number` events,
/// read through `query`: none for the tree of no event, and nothing where the
/// tables hold no event of that number.
pub fn subtrees<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
    number: u64,
) -> Result<Option<Vec<TreeHash>>, String> {
    if number == 0 {
        return Ok(Some(Vec::new()));
    }
    let table = "store_tree";
    let sql = "SELECT subtrees FROM store_tree WHERE number = ?";
    let binds = [SqlValue::Integer(i64::try_from(number).unwrap_or(i64::MAX))];
    let rows = query(sql, &binds).map_err(|error| format!("{table} does not read: {error}"))?;
    let Some(row) = rows.into_iter().next() else {
        return Ok(None);
    };
    let held = match &row["subtrees"] {
        Value::String(text) => serde_json::from_str(text),
        held => serde_json::from_value(held.clone()),
    };
    held.map(Some).map_err(|error| unread(table, error))
}

/// The statement that keeps `act`, its hash, as the last act of `member`.
pub fn last_act(member: &str, act: &str) -> SqlStatement {
    SqlStatement::new(
        "INSERT OR REPLACE INTO last_acts (member, act) VALUES (?, ?)",
        [text(member), text(act)],
    )
}

/// The hash of each member's last signed act, by the member's id, read
/// through `query`.
pub fn last_acts<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<BTreeMap<String, String>, String> {
    let table = "last_acts";
    let rows = read(&query, table, "SELECT member, act FROM last_acts")?;
    rows.iter()
        .map(|row| Ok((text_of(table, row, "member")?, text_of(table, row, "act")?)))
        .collect()
}

/// The statement that raises the position to `seq` where that is greater.
pub fn raised(seq: i64) -> SqlStatement {
    SqlStatement::new(
        "INSERT INTO flume_position (id, seq) VALUES (0, ?) \
         ON CONFLICT (id) DO UPDATE SET seq = max(seq, excluded.seq)",
        [SqlValue::Integer(seq)],
    )
}

/// The position in flume's store, or 0 where no run gave one, read through
/// `query`.
pub fn flume_position<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<i64, String> {
    let table = "flume_position";
    let rows = read(&query, table, "SELECT seq FROM flume_position")?;
    rows.first()
        .map_or(Ok(0), |row| number_of(table, row, "seq"))
}

/// An event that the rules refused, or could not read, in the store's
/// order: a row of `passed_over`, or of `not_judged`, whose words are the
/// ledger's own reason. Each field from `proposal` on is the
/// event's argument that names it, where that argument is text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PassedOver {
    /// The event's number in the store's order.
    pub number: i64,
    /// The event's name, `v<N>.<Name>`.
    pub event: String,
    /// The rule that refused it, as one kebab-case word, or `unreadable`.
    pub rule: String,
    /// Why, in words.
    pub words: String,
    /// The client id of the copy that committed it.
    pub client: String,
    /// The proposal that it names, or none.
    pub proposal: Option<String>,
    /// The bolt that it names, or none.
    pub bolt: Option<String>,
    /// The unit that it names, or none.
    pub unit: Option<String>,
    /// The place that it names, or none.
    pub place: Option<String>,
    /// The member's id that its `by` names, or none.
    pub member: Option<String>,
    /// The signature that it carries, as written, or none.
    pub signature: Option<String>,
}

/// A table's standing columns: its name, its key's columns, and the
/// standing's columns beside the key.
struct Shape {
    table: &'static str,
    keys: &'static [&'static str],
    columns: &'static [&'static str],
}

/// The tables that hold the standing, in the order of [`tables`].
const SHAPES: [Shape; 17] = [
    Shape {
        table: "bolts",
        keys: &["bolt"],
        columns: &[
            "repository",
            "name",
            "goal",
            "state",
            "line",
            "policy",
            "came_back",
            "placed_by_member",
            "started",
            "entered_event",
        ],
    },
    Shape {
        table: "units",
        keys: &["unit"],
        columns: &[
            "repository",
            "bolt",
            "name",
            "kind",
            "words",
            "points",
            "state",
            "waits_set",
            "entered_event",
        ],
    },
    Shape {
        table: "unit_claims",
        keys: &["unit", "position"],
        columns: &["claim", "version"],
    },
    Shape {
        table: "unit_waits",
        keys: &["unit", "position"],
        columns: &["wait"],
    },
    Shape {
        table: "proposals",
        keys: &["proposal"],
        columns: &[
            "repositories",
            "state",
            "must_read",
            "last_no",
            "settled",
            "yeses",
            "found",
            "no_work",
            "milestones",
            "left_out",
            "member_signed",
            "withdrawn",
        ],
    },
    Shape {
        table: "proposal_bolts",
        keys: &["proposal", "bolt"],
        columns: &["repository", "name", "goal", "new"],
    },
    Shape {
        table: "proposal_units",
        keys: &["proposal", "unit"],
        columns: &[
            "does",
            "repository",
            "bolt",
            "name",
            "kind",
            "words",
            "points",
        ],
    },
    Shape {
        table: "proposal_claims",
        keys: &["proposal", "unit", "position"],
        columns: &["claim", "version"],
    },
    Shape {
        table: "proposal_waits",
        keys: &["proposal", "unit", "position"],
        columns: &["wait"],
    },
    Shape {
        table: "proposal_changes",
        keys: &["proposal", "number"],
        columns: &["change"],
    },
    Shape {
        table: "proposal_parts",
        keys: &["proposal", "change", "position"],
        columns: &["owner", "intents", "bolts", "units"],
    },
    Shape {
        table: "next_elaborations",
        keys: &["elaboration"],
        columns: &[
            "subject",
            "intents",
            "kind",
            "based_on",
            "state",
            "last_event",
            "yes",
            "host",
            "signals",
            "launch",
            "ended",
        ],
    },
    Shape {
        table: "bolt_owners",
        keys: &["bolt"],
        columns: &["owner", "from", "intent"],
    },
    Shape {
        table: "unit_tries",
        keys: &["unit", "number"],
        columns: &[
            "launch",
            "outcome",
            "words",
            "head",
            "asked",
            "asked_member",
            "asked_place",
        ],
    },
    Shape {
        table: "bolt_tries",
        keys: &["bolt", "number"],
        columns: &[
            "launch",
            "outcome",
            "words",
            "head",
            "asked",
            "asked_member",
            "asked_place",
        ],
    },
    Shape {
        table: "milestones",
        keys: &["milestone"],
        columns: &["position", "name", "says", "targets", "state", "ended"],
    },
    Shape {
        table: "intent_owners",
        keys: &["intent"],
        columns: &["owner"],
    },
];

/// One part of a row's key, ordered as SQLite orders it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Number(i64),
    Text(String),
}

impl Key {
    fn value(&self) -> SqlValue {
        match self {
            Key::Number(number) => SqlValue::Integer(*number),
            Key::Text(text) => SqlValue::Text(text.clone()),
        }
    }
}

/// The rows of one table by key, each with its standing's columns.
type Rows = BTreeMap<Vec<Key>, Vec<SqlValue>>;

fn key(text: &str) -> Key {
    Key::Text(text.to_string())
}

fn position(index: usize) -> Key {
    Key::Number(number(index as u64))
}

fn number(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn text(value: &str) -> SqlValue {
    SqlValue::Text(value.to_string())
}

fn optional(value: Option<&str>) -> SqlValue {
    value.map_or(SqlValue::Null, text)
}

fn boolean(value: bool) -> SqlValue {
    SqlValue::Integer(i64::from(value))
}

/// `value` as the JSON text that a column keeps.
pub(super) fn json(value: &impl Serialize) -> SqlValue {
    SqlValue::Text(serde_json::to_string(value).expect("a standing's value writes as JSON"))
}

/// `value`, a state or a kind of the rules, as the word that it writes.
fn word(value: &impl Serialize) -> SqlValue {
    match serde_json::to_value(value).expect("a word writes as JSON") {
        Value::String(word) => SqlValue::Text(word),
        other => SqlValue::Text(other.to_string()),
    }
}

/// A claim as Boom cites it, split at its last `@` into the claim and its
/// version; a claim with no `@` has no version.
fn claim(cited: &str) -> [SqlValue; 2] {
    match cited.rsplit_once('@') {
        Some((name, version)) => [text(name), text(version)],
        None => [text(cited), SqlValue::Null],
    }
}

/// The rows of each table of [`SHAPES`] that `standing` gives.
fn rows(standing: &Standing) -> [Rows; 17] {
    let mut tables: [Rows; 17] = Default::default();
    let plan = &standing.plan;
    let mut lines = BTreeMap::new();
    for line in plan.lines.values() {
        for (index, bolt) in line.iter().enumerate() {
            lines.insert(bolt.as_str(), index);
        }
    }
    for bolt in &plan.bolts {
        tables[0].insert(
            vec![key(&bolt.bolt)],
            vec![
                text(&bolt.repository),
                text(&bolt.name),
                text(&bolt.goal),
                word(&bolt.state),
                lines
                    .get(bolt.bolt.as_str())
                    .map_or(SqlValue::Null, |index| {
                        SqlValue::Integer(number(*index as u64))
                    }),
                bolt.policy.as_ref().map_or(SqlValue::Null, word),
                boolean(bolt.came_back),
                boolean(bolt.placed_by_member),
                boolean(bolt.started),
                SqlValue::Integer(number(bolt.entered_event)),
            ],
        );
    }
    for unit in &plan.units {
        tables[1].insert(
            vec![key(&unit.id)],
            vec![
                text(&unit.repository),
                optional(unit.bolt.as_deref()),
                text(&unit.name),
                text(&unit.kind),
                text(&unit.words),
                SqlValue::Integer(i64::from(unit.points)),
                word(&unit.state),
                SqlValue::Integer(number(unit.waits_set)),
                SqlValue::Integer(number(unit.entered_event)),
            ],
        );
        for (index, cited) in unit.claims.iter().enumerate() {
            tables[2].insert(vec![key(&unit.id), position(index)], claim(cited).into());
        }
        for (index, wait) in unit.waits.iter().enumerate() {
            tables[3].insert(vec![key(&unit.id), position(index)], vec![json(wait)]);
        }
    }
    for proposal in &standing.proposals {
        let id = &proposal.proposal;
        tables[4].insert(
            vec![key(id)],
            vec![
                json(&proposal.repositories),
                word(&proposal.state),
                SqlValue::Integer(number(proposal.must_read)),
                SqlValue::Integer(number(proposal.last_no)),
                json(&proposal.settled),
                json(&proposal.yeses),
                proposal.found.as_ref().map_or(SqlValue::Null, json),
                json(&proposal.no_work),
                json(&proposal.milestones),
                json(&proposal.left_out),
                boolean(proposal.member_signed),
                proposal.withdrawn.as_ref().map_or(SqlValue::Null, json),
            ],
        );
        for bolt in &proposal.bolts {
            tables[5].insert(
                vec![key(id), key(&bolt.bolt)],
                vec![
                    text(&bolt.repository),
                    text(&bolt.name),
                    text(&bolt.goal),
                    boolean(bolt.new),
                ],
            );
        }
        for unit in &proposal.units {
            tables[6].insert(
                vec![key(id), key(&unit.id)],
                vec![
                    word(&unit.does),
                    text(&unit.repository),
                    optional(unit.bolt.as_deref()),
                    text(&unit.name),
                    text(&unit.kind),
                    text(&unit.words),
                    SqlValue::Integer(i64::from(unit.points)),
                ],
            );
            for (index, cited) in unit.claims.iter().enumerate() {
                tables[7].insert(
                    vec![key(id), key(&unit.id), position(index)],
                    claim(cited).into(),
                );
            }
            for (index, wait) in unit.waits.iter().enumerate() {
                tables[8].insert(
                    vec![key(id), key(&unit.id), position(index)],
                    vec![json(wait)],
                );
            }
        }
        for change in &proposal.changes {
            tables[9].insert(
                vec![key(id), Key::Number(number(change.number))],
                vec![json(&change.change)],
            );
        }
        for set in &proposal.parts {
            for (index, part) in set.parts.iter().enumerate() {
                tables[10].insert(
                    vec![key(id), Key::Number(number(set.change)), position(index)],
                    vec![
                        optional(part.owner.as_deref()),
                        json(&part.intents),
                        json(&part.bolts),
                        json(&part.units),
                    ],
                );
            }
        }
    }
    for elaboration in &standing.elaborations {
        tables[11].insert(
            vec![key(&elaboration.elaboration)],
            vec![
                text(&elaboration.subject),
                json(&elaboration.intents),
                text(&elaboration.kind),
                json(&elaboration.based_on),
                word(&elaboration.state),
                SqlValue::Integer(number(elaboration.last_event)),
                optional(elaboration.yes.as_deref()),
                optional(elaboration.host.as_deref()),
                json(&elaboration.signals),
                optional(elaboration.launch.as_deref()),
                elaboration.ended.as_ref().map_or(SqlValue::Null, json),
            ],
        );
    }
    for owner in &standing.owners {
        tables[12].insert(
            vec![key(&owner.bolt)],
            vec![
                optional(owner.owner.as_deref()),
                word(&owner.from),
                optional(owner.intent.as_deref()),
            ],
        );
    }
    for (table, of_work) in [(13, &standing.tries), (14, &standing.bolt_tries)] {
        for (work, tries) in of_work {
            for (index, each) in tries.iter().enumerate() {
                tables[table].insert(
                    vec![key(work), position(index + 1)],
                    vec![
                        text(&each.launch),
                        word(&each.outcome),
                        optional(each.words.as_deref()),
                        optional(each.head.as_deref()),
                        optional(each.asked.as_deref()),
                        optional(each.asked_member.as_deref()),
                        optional(each.asked_place.as_deref()),
                    ],
                );
            }
        }
    }
    for (index, held) in standing.milestones.iter().enumerate() {
        tables[15].insert(
            vec![key(&held.milestone)],
            vec![
                SqlValue::Integer(number(index as u64)),
                text(&held.name),
                text(&held.says),
                json(&held.targets),
                word(&held.state),
                json(&held.ended),
            ],
        );
    }
    for held in &standing.intent_owners {
        tables[16].insert(
            vec![key(&held.intent)],
            vec![optional(held.owner.as_deref())],
        );
    }
    tables
}

/// `column` quoted as an SQL name, since a column such as `from` is a word
/// of SQL's own.
fn quoted(column: &str) -> String {
    format!("\"{column}\"")
}

/// The statement that writes the row `key` of `shape` with the standing's
/// columns `values`, keeping the event's columns of a row already there.
fn upsert(shape: &Shape, key: &[Key], values: &[SqlValue]) -> SqlStatement {
    let names: Vec<String> = shape
        .keys
        .iter()
        .chain(shape.columns)
        .map(|column| quoted(column))
        .collect();
    let keys: Vec<String> = shape.keys.iter().map(|column| quoted(column)).collect();
    let marks = vec!["?"; names.len()].join(", ");
    let set = if shape.columns.is_empty() {
        "NOTHING".to_string()
    } else {
        let assigned: Vec<String> = shape
            .columns
            .iter()
            .map(|column| {
                let column = quoted(column);
                format!("{column} = excluded.{column}")
            })
            .collect();
        format!("UPDATE SET {}", assigned.join(", "))
    };
    SqlStatement::new(
        format!(
            "INSERT INTO {} ({}) VALUES ({marks}) ON CONFLICT ({}) DO {set}",
            shape.table,
            names.join(", "),
            keys.join(", ")
        ),
        key.iter()
            .map(Key::value)
            .chain(values.iter().cloned())
            .collect::<Vec<_>>(),
    )
}

/// The statement that deletes the row `key` of `shape`.
fn delete(shape: &Shape, key: &[Key]) -> SqlStatement {
    let matched: Vec<String> = shape
        .keys
        .iter()
        .map(|column| format!("{} = ?", quoted(column)))
        .collect();
    SqlStatement::new(
        format!(
            "DELETE FROM {} WHERE {}",
            shape.table,
            matched.join(" AND ")
        ),
        key.iter().map(Key::value).collect::<Vec<_>>(),
    )
}

/// The statements that bring the rows of the standing's columns from
/// `before` to `after`, by key: a write of each row that is new or that
/// differs, and a delete of each row that is gone. They come in a fixed
/// order, the tables in the order of [`tables`] and the rows of each by
/// key, so that one pair of standings gives one list.
pub fn brought(before: &Standing, after: &Standing) -> Vec<SqlStatement> {
    let (before, after) = (rows(before), rows(after));
    let mut statements = Vec::new();
    for (shape, (before, after)) in SHAPES.iter().zip(before.iter().zip(after.iter())) {
        let keys: BTreeSet<&Vec<Key>> = before.keys().chain(after.keys()).collect();
        for key in keys {
            match (before.get(key), after.get(key)) {
                (was, Some(now)) if was != Some(now) => statements.push(upsert(shape, key, now)),
                (Some(_), None) => statements.push(delete(shape, key)),
                _ => {}
            }
        }
    }
    statements
}

/// Why a row of `table` does not read.
fn unread(table: &str, why: impl Display) -> String {
    format!("a row of {table} does not read: {why}")
}

/// The text of the column `column` of `row`.
fn text_of(table: &str, row: &Map<String, Value>, column: &str) -> Result<String, String> {
    row.get(column)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| unread(table, format!("{column} holds no text")))
}

/// The text of the column `column` of `row`, or none where it is null.
fn optional_of(
    table: &str,
    row: &Map<String, Value>,
    column: &str,
) -> Result<Option<String>, String> {
    match row.get(column) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => text_of(table, row, column).map(Some),
    }
}

/// The whole number of the column `column` of `row`.
fn number_of(table: &str, row: &Map<String, Value>, column: &str) -> Result<i64, String> {
    row.get(column)
        .and_then(Value::as_i64)
        .ok_or_else(|| unread(table, format!("{column} holds no whole number")))
}

/// The number of an event that the column `column` of `row` holds.
fn event_of(table: &str, row: &Map<String, Value>, column: &str) -> Result<u64, String> {
    u64::try_from(number_of(table, row, column)?)
        .map_err(|error| unread(table, format!("{column}: {error}")))
}

/// The truth of the column `column` of `row`, kept as 0 or 1.
fn boolean_of(table: &str, row: &Map<String, Value>, column: &str) -> Result<bool, String> {
    match row.get(column) {
        Some(Value::Bool(truth)) => Ok(*truth),
        Some(Value::Number(number)) => Ok(number.as_i64() != Some(0)),
        _ => Err(unread(table, format!("{column} holds no truth"))),
    }
}

/// The value that the column `column` of `row` holds as JSON text.
fn json_of<T: DeserializeOwned>(
    table: &str,
    row: &Map<String, Value>,
    column: &str,
) -> Result<T, String> {
    let written = text_of(table, row, column)?;
    serde_json::from_str(&written).map_err(|error| unread(table, format!("{column}: {error}")))
}

/// The value that the column `column` of `row` holds as the word that it
/// writes.
fn word_of<T: DeserializeOwned>(
    table: &str,
    row: &Map<String, Value>,
    column: &str,
) -> Result<T, String> {
    let written = text_of(table, row, column)?;
    serde_json::from_value(Value::String(written))
        .map_err(|error| unread(table, format!("{column}: {error}")))
}

/// The points of the column `column` of `row`.
fn points_of(table: &str, row: &Map<String, Value>, column: &str) -> Result<u32, String> {
    u32::try_from(number_of(table, row, column)?)
        .map_err(|error| unread(table, format!("{column}: {error}")))
}

/// A claim read back whole from its columns `claim` and `version`.
fn claim_of(table: &str, row: &Map<String, Value>) -> Result<String, String> {
    let name = text_of(table, row, "claim")?;
    Ok(match optional_of(table, row, "version")? {
        Some(version) => format!("{name}@{version}"),
        None => name,
    })
}

/// Reads the rows that `sql` gives through `query`, each a JSON object.
fn read<E: Display>(
    query: &impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
    table: &str,
    sql: &str,
) -> Result<Vec<Map<String, Value>>, String> {
    query(sql, &[])
        .map_err(|error| format!("{table} does not read: {error}"))?
        .into_iter()
        .map(|row| match row {
            Value::Object(row) => Ok(row),
            other => Err(unread(table, format!("{other} is no row"))),
        })
        .collect()
}

/// The standing that the tables hold, the plan, its proposals, the next
/// elaborations, the owners and the drive's milestones, read through `query`, which gives the rows
/// of an SQL query with its values: each list in the order of its ids,
/// each waits list in its own order, each line by its place, each proposal's changes
/// by number, its parts sets by change and each part's newest answer in
/// the order of its answers, as the rules leave a standing.
pub fn standing<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<Standing, String> {
    let mut plan = Plan::default();
    let mut approvals: BTreeMap<String, Vec<Approval>> = BTreeMap::new();
    let table = "bolt_approvals";
    for row in read(
        &query,
        table,
        "SELECT bolt, number, artifact, approver FROM bolt_approvals ORDER BY bolt, number",
    )? {
        approvals
            .entry(text_of(table, &row, "bolt")?)
            .or_default()
            .push(Approval {
                artifact: text_of(table, &row, "artifact")?,
                approver: text_of(table, &row, "approver")?,
            });
    }
    let mut lines: BTreeMap<String, Vec<(i64, String)>> = BTreeMap::new();
    let table = "bolts";
    for row in read(
        &query,
        table,
        "SELECT bolt, repository, name, goal, state, line, policy, came_back, placed_by_member, started, entered_event FROM bolts ORDER BY bolt",
    )? {
        let id = text_of(table, &row, "bolt")?;
        let policy = match optional_of(table, &row, "policy")? {
            Some(_) => Some(word_of::<Policy>(table, &row, "policy")?),
            None => None,
        };
        let bolt = Bolt {
            repository: text_of(table, &row, "repository")?,
            name: text_of(table, &row, "name")?,
            goal: text_of(table, &row, "goal")?,
            state: word_of::<BoltState>(table, &row, "state")?,
            policy,
            approvals: approvals.remove(&id).unwrap_or_default(),
            came_back: boolean_of(table, &row, "came_back")?,
            placed_by_member: boolean_of(table, &row, "placed_by_member")?,
            started: boolean_of(table, &row, "started")?,
            entered_event: event_of(table, &row, "entered_event")?,
            bolt: id,
        };
        if let Some(line) = row.get("line").and_then(Value::as_i64) {
            lines
                .entry(bolt.repository.clone())
                .or_default()
                .push((line, bolt.bolt.clone()));
        }
        plan.bolts.push(bolt);
    }
    for (repository, mut line) in lines {
        line.sort();
        plan.lines
            .insert(repository, line.into_iter().map(|(_, bolt)| bolt).collect());
    }

    let mut claims: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let table = "unit_claims";
    for row in read(
        &query,
        table,
        "SELECT unit, position, claim, version FROM unit_claims ORDER BY unit, position",
    )? {
        claims
            .entry(text_of(table, &row, "unit")?)
            .or_default()
            .push(claim_of(table, &row)?);
    }
    let mut waits: BTreeMap<String, Vec<Wait>> = BTreeMap::new();
    let table = "unit_waits";
    for row in read(
        &query,
        table,
        "SELECT unit, wait FROM unit_waits ORDER BY unit, position",
    )? {
        waits
            .entry(text_of(table, &row, "unit")?)
            .or_default()
            .push(json_of(table, &row, "wait")?);
    }
    let table = "units";
    for row in read(
        &query,
        table,
        "SELECT unit, repository, bolt, name, kind, words, points, state, waits_set, entered_event FROM units ORDER BY unit",
    )? {
        let id = text_of(table, &row, "unit")?;
        plan.units.push(Unit {
            repository: text_of(table, &row, "repository")?,
            bolt: optional_of(table, &row, "bolt")?,
            name: text_of(table, &row, "name")?,
            kind: text_of(table, &row, "kind")?,
            words: text_of(table, &row, "words")?,
            points: points_of(table, &row, "points")?,
            claims: claims.remove(&id).unwrap_or_default(),
            waits: waits.remove(&id).unwrap_or_default(),
            state: word_of::<UnitState>(table, &row, "state")?,
            waits_set: event_of(table, &row, "waits_set")?,
            entered_event: event_of(table, &row, "entered_event")?,
            id,
        });
    }

    let mut bolts: BTreeMap<String, Vec<ProposedBolt>> = BTreeMap::new();
    let table = "proposal_bolts";
    for row in read(
        &query,
        table,
        "SELECT proposal, bolt, repository, name, goal, new FROM proposal_bolts ORDER BY proposal, bolt",
    )? {
        bolts
            .entry(text_of(table, &row, "proposal")?)
            .or_default()
            .push(ProposedBolt {
                bolt: text_of(table, &row, "bolt")?,
                repository: text_of(table, &row, "repository")?,
                name: text_of(table, &row, "name")?,
                goal: text_of(table, &row, "goal")?,
                new: boolean_of(table, &row, "new")?,
            });
    }
    let mut unit_claims: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    let table = "proposal_claims";
    for row in read(
        &query,
        table,
        "SELECT proposal, unit, position, claim, version FROM proposal_claims ORDER BY proposal, unit, position",
    )? {
        unit_claims
            .entry((
                text_of(table, &row, "proposal")?,
                text_of(table, &row, "unit")?,
            ))
            .or_default()
            .push(claim_of(table, &row)?);
    }
    let mut unit_waits: BTreeMap<(String, String), Vec<Wait>> = BTreeMap::new();
    let table = "proposal_waits";
    for row in read(
        &query,
        table,
        "SELECT proposal, unit, wait FROM proposal_waits ORDER BY proposal, unit, position",
    )? {
        unit_waits
            .entry((
                text_of(table, &row, "proposal")?,
                text_of(table, &row, "unit")?,
            ))
            .or_default()
            .push(json_of(table, &row, "wait")?);
    }
    let mut units: BTreeMap<String, Vec<ProposedUnit>> = BTreeMap::new();
    let table = "proposal_units";
    for row in read(
        &query,
        table,
        "SELECT proposal, unit, does, repository, bolt, name, kind, words, points FROM proposal_units ORDER BY proposal, unit",
    )? {
        let proposal = text_of(table, &row, "proposal")?;
        let id = text_of(table, &row, "unit")?;
        let both = (proposal.clone(), id.clone());
        units.entry(proposal).or_default().push(ProposedUnit {
            does: word_of::<Does>(table, &row, "does")?,
            repository: text_of(table, &row, "repository")?,
            bolt: optional_of(table, &row, "bolt")?,
            name: text_of(table, &row, "name")?,
            kind: text_of(table, &row, "kind")?,
            words: text_of(table, &row, "words")?,
            points: points_of(table, &row, "points")?,
            claims: unit_claims.remove(&both).unwrap_or_default(),
            waits: unit_waits.remove(&both).unwrap_or_default(),
            id,
        });
    }
    let mut changes: BTreeMap<String, Vec<NumberedChange>> = BTreeMap::new();
    let table = "proposal_changes";
    for row in read(
        &query,
        table,
        "SELECT proposal, number, change FROM proposal_changes ORDER BY proposal, number",
    )? {
        let number = u64::try_from(number_of(table, &row, "number")?)
            .map_err(|error| unread(table, format!("number: {error}")))?;
        changes
            .entry(text_of(table, &row, "proposal")?)
            .or_default()
            .push(NumberedChange {
                number,
                change: json_of::<Change>(table, &row, "change")?,
            });
    }
    let mut parts: BTreeMap<String, Vec<PartsSet>> = BTreeMap::new();
    let table = "proposal_parts";
    for row in read(
        &query,
        table,
        "SELECT proposal, change, position, owner, intents, bolts, units FROM proposal_parts ORDER BY proposal, change, position",
    )? {
        let change = u64::try_from(number_of(table, &row, "change")?)
            .map_err(|error| unread(table, format!("change: {error}")))?;
        let part = Part {
            owner: optional_of(table, &row, "owner")?,
            intents: json_of(table, &row, "intents")?,
            bolts: json_of(table, &row, "bolts")?,
            units: json_of(table, &row, "units")?,
        };
        let sets = parts.entry(text_of(table, &row, "proposal")?).or_default();
        match sets.last_mut() {
            Some(set) if set.change == change => set.parts.push(part),
            _ => sets.push(PartsSet {
                change,
                parts: vec![part],
            }),
        }
    }
    let mut answers: BTreeMap<String, Vec<PartAnswer>> = BTreeMap::new();
    let table = "part_answers";
    for row in read(
        &query,
        table,
        "SELECT proposal, number, owner, answer, changes, part_hash FROM part_answers WHERE kept = 1 ORDER BY proposal, number",
    )? {
        let answer = PartAnswer {
            owner: optional_of(table, &row, "owner")?,
            answer: word_of::<Answer>(table, &row, "answer")?,
            changes: u64::try_from(number_of(table, &row, "changes")?)
                .map_err(|error| unread(table, format!("changes: {error}")))?,
            part_hash: text_of(table, &row, "part_hash")?,
        };
        let kept = answers.entry(text_of(table, &row, "proposal")?).or_default();
        kept.push(answer);
    }
    let mut proposals = Vec::new();
    let table = "proposals";
    for row in read(
        &query,
        table,
        "SELECT proposal, repositories, state, must_read, last_no, settled, yeses, found, no_work, milestones, left_out, member_signed, withdrawn FROM proposals ORDER BY proposal",
    )? {
        let id = text_of(table, &row, "proposal")?;
        proposals.push(Proposal {
            repositories: json_of(table, &row, "repositories")?,
            bolts: bolts.remove(&id).unwrap_or_default(),
            units: units.remove(&id).unwrap_or_default(),
            no_work: json_of(table, &row, "no_work")?,
            milestones: json_of(table, &row, "milestones")?,
            left_out: json_of(table, &row, "left_out")?,
            member_signed: boolean_of(table, &row, "member_signed")?,
            withdrawn: match optional_of(table, &row, "withdrawn")? {
                Some(_) => Some(json_of(table, &row, "withdrawn")?),
                None => None,
            },
            changes: changes.remove(&id).unwrap_or_default(),
            state: word_of::<ProposalState>(table, &row, "state")?,
            parts: parts.remove(&id).unwrap_or_default(),
            answers: answers.remove(&id).unwrap_or_default(),
            must_read: event_of(table, &row, "must_read")?,
            last_no: event_of(table, &row, "last_no")?,
            settled: json_of(table, &row, "settled")?,
            yeses: json_of(table, &row, "yeses")?,
            found: match optional_of(table, &row, "found")? {
                Some(_) => Some(json_of(table, &row, "found")?),
                None => None,
            },
            proposal: id,
        });
    }

    let mut elaborations = Vec::new();
    let table = "next_elaborations";
    for row in read(
        &query,
        table,
        "SELECT elaboration, subject, intents, kind, based_on, state, last_event, yes, host, signals, launch, ended FROM next_elaborations ORDER BY elaboration",
    )? {
        elaborations.push(Elaboration {
            elaboration: text_of(table, &row, "elaboration")?,
            subject: text_of(table, &row, "subject")?,
            intents: json_of(table, &row, "intents")?,
            kind: text_of(table, &row, "kind")?,
            based_on: json_of(table, &row, "based_on")?,
            state: word_of::<ElaborationState>(table, &row, "state")?,
            last_event: event_of(table, &row, "last_event")?,
            yes: optional_of(table, &row, "yes")?,
            host: optional_of(table, &row, "host")?,
            signals: json_of(table, &row, "signals")?,
            launch: optional_of(table, &row, "launch")?,
            ended: match optional_of(table, &row, "ended")? {
                Some(_) => Some(json_of(table, &row, "ended")?),
                None => None,
            },
        });
    }

    let mut owners = Vec::new();
    let table = "bolt_owners";
    for row in read(
        &query,
        table,
        "SELECT bolt, owner, \"from\", intent FROM bolt_owners ORDER BY bolt",
    )? {
        owners.push(Owner {
            bolt: text_of(table, &row, "bolt")?,
            owner: optional_of(table, &row, "owner")?,
            from: word_of::<OwnerSource>(table, &row, "from")?,
            intent: optional_of(table, &row, "intent")?,
        });
    }

    let mut intent_owners = Vec::new();
    let table = "intent_owners";
    for row in read(
        &query,
        table,
        "SELECT intent, owner FROM intent_owners ORDER BY intent",
    )? {
        intent_owners.push(HandedOn {
            intent: text_of(table, &row, "intent")?,
            owner: optional_of(table, &row, "owner")?,
        });
    }

    let mut milestones = Vec::new();
    let table = "milestones";
    for row in read(
        &query,
        table,
        "SELECT milestone, name, says, targets, state, ended FROM milestones ORDER BY position",
    )? {
        milestones.push(Milestone {
            milestone: text_of(table, &row, "milestone")?,
            name: text_of(table, &row, "name")?,
            says: text_of(table, &row, "says")?,
            targets: json_of(table, &row, "targets")?,
            state: word_of::<MilestoneState>(table, &row, "state")?,
            ended: json_of(table, &row, "ended")?,
        });
    }

    let tries = tries_of(&query, "unit_tries", "unit")?;
    let bolt_tries = tries_of(&query, "bolt_tries", "bolt")?;
    let mut standing = Standing {
        plan,
        proposals,
        elaborations,
        owners,
        intent_owners,
        milestones,
        tries,
        bolt_tries,
        // The store proves none of them, so the caller says which there are.
        amended: Vec::new(),
        // A start that the log holds stays taken, whatever is in force since.
        newest: None,
        stands_for: BTreeMap::new(),
        // Whoever asks what is due says it.
        new_work: NewWork::Starts,
    };
    standing.normalize();
    Ok(standing)
}

/// The tries that `table` holds, in their order, by the work that its column
/// `work` names.
fn tries_of<E: Display>(
    query: &impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
    table: &str,
    work: &str,
) -> Result<BTreeMap<String, Vec<Try>>, String> {
    let sql = format!(
        "SELECT {work}, launch, outcome, words, head, asked, asked_member, asked_place \
         FROM {table} ORDER BY {work}, number"
    );
    let mut tries: BTreeMap<String, Vec<Try>> = BTreeMap::new();
    for row in read(query, table, &sql)? {
        tries
            .entry(text_of(table, &row, work)?)
            .or_default()
            .push(Try {
                launch: text_of(table, &row, "launch")?,
                outcome: word_of::<TryEnd>(table, &row, "outcome")?,
                words: optional_of(table, &row, "words")?,
                head: optional_of(table, &row, "head")?,
                asked: optional_of(table, &row, "asked")?,
                asked_member: optional_of(table, &row, "asked_member")?,
                asked_place: optional_of(table, &row, "asked_place")?,
            });
    }
    Ok(tries)
}

/// Why a proposal is due, as a row of `proposal_reasons` holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Reason {
    /// What made the repository due, as one kebab-case word.
    pub why: String,
    /// What it names, or none.
    pub link: Option<String>,
}

/// A proposal's own columns: what its making and its answer give it that
/// the rules do not read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProposalColumns {
    pub proposal: String,
    /// The place that made it, or none.
    pub place: Option<String>,
    /// How many events of the store's log it was made after.
    pub point: Option<i64>,
    /// The last change that its answer read, once it is answered.
    pub changes: Option<i64>,
    /// Its answer's notes, once it is answered.
    pub notes: Option<String>,
    /// Its answer's signature, once it is answered.
    pub signature: Option<String>,
    /// Why it is due, in its order.
    pub reasons: Vec<Reason>,
    /// Who made each of its changes, in their order.
    pub makers: Vec<ChangeMaker>,
}

/// The whole number of the column `column` of `row`, or none where it is
/// null.
fn optional_number_of(
    table: &str,
    row: &Map<String, Value>,
    column: &str,
) -> Result<Option<i64>, String> {
    match row.get(column) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => number_of(table, row, column).map(Some),
    }
}

/// Each proposal's own columns, in the order of their ids, read through
/// `query`.
pub fn proposal_columns<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<Vec<ProposalColumns>, String> {
    let mut reasons: BTreeMap<String, Vec<Reason>> = BTreeMap::new();
    let table = "proposal_reasons";
    for row in read(
        &query,
        table,
        "SELECT proposal, position, why, link FROM proposal_reasons ORDER BY proposal, position",
    )? {
        reasons
            .entry(text_of(table, &row, "proposal")?)
            .or_default()
            .push(Reason {
                why: text_of(table, &row, "why")?,
                link: optional_of(table, &row, "link")?,
            });
    }
    let mut makers: BTreeMap<String, Vec<ChangeMaker>> = BTreeMap::new();
    let table = "proposal_changes";
    for row in read(
        &query,
        table,
        "SELECT proposal, number, place, signature IS NOT NULL AS signed FROM proposal_changes ORDER BY proposal, number",
    )? {
        let number = number_of(table, &row, "number")?;
        makers
            .entry(text_of(table, &row, "proposal")?)
            .or_default()
            .push(ChangeMaker {
                number: u64::try_from(number)
                    .map_err(|_| unread(table, format!("number is {number}")))?,
                place: optional_of(table, &row, "place")?,
                signed: boolean_of(table, &row, "signed")?,
            });
    }
    let table = "proposals";
    read(
        &query,
        table,
        "SELECT proposal, place, point, changes, notes, signature FROM proposals ORDER BY proposal",
    )?
    .into_iter()
    .map(|row| {
        let proposal = text_of(table, &row, "proposal")?;
        Ok(ProposalColumns {
            place: optional_of(table, &row, "place")?,
            point: optional_number_of(table, &row, "point")?,
            changes: optional_number_of(table, &row, "changes")?,
            notes: optional_of(table, &row, "notes")?,
            signature: optional_of(table, &row, "signature")?,
            reasons: reasons.remove(&proposal).unwrap_or_default(),
            makers: makers.remove(&proposal).unwrap_or_default(),
            proposal,
        })
    })
    .collect()
}

/// A unit's own columns, which its row of `units` holds beside what the
/// rules keep of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitColumns {
    pub unit: String,
    /// Its bolt, or none where it is in none.
    pub bolt: Option<String>,
    pub state: UnitState,
    /// The proposal whose yes made it, or none where a member added it.
    pub proposal: Option<String>,
    /// The launch that its last start named, or none where that start named
    /// a place.
    pub launch: Option<String>,
    /// The place that its last start named, or none where that start named a
    /// launch.
    pub place: Option<String>,
    /// The branch that its start named.
    pub branch: Option<String>,
    /// When it entered the plan, in RFC 3339.
    pub entered: Option<String>,
}

/// Each unit's own columns, in the order of their ids, read through
/// `query`.
pub fn unit_columns<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<Vec<UnitColumns>, String> {
    let table = "units";
    read(
        &query,
        table,
        "SELECT unit, bolt, state, proposal, launch, place, branch, entered FROM units ORDER BY unit",
    )?
    .into_iter()
    .map(|row| {
        Ok(UnitColumns {
            unit: text_of(table, &row, "unit")?,
            bolt: optional_of(table, &row, "bolt")?,
            state: word_of::<UnitState>(table, &row, "state")?,
            proposal: optional_of(table, &row, "proposal")?,
            launch: optional_of(table, &row, "launch")?,
            place: optional_of(table, &row, "place")?,
            branch: optional_of(table, &row, "branch")?,
            entered: optional_of(table, &row, "entered")?,
        })
    })
    .collect()
}

/// The start of a bolt's last try and who set its policy, which its row of `bolts`
/// holds beside what the rules keep of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoltColumns {
    pub bolt: String,
    /// Whether that try has started and has not ended with nothing merged.
    pub started: bool,
    /// The launch that the start named, or none where there is none.
    pub launch: Option<String>,
    /// The branch that the start named, from which the bolt's own is cut.
    pub base: Option<String>,
    /// The member or the place that set its policy, or none where no act did.
    pub policy_by: Option<String>,
    /// When it was set, in RFC 3339.
    pub policy_at: Option<String>,
}

/// Each bolt's own columns, in the order of their ids, read through `query`.
pub fn bolt_columns<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<Vec<BoltColumns>, String> {
    let table = "bolts";
    let sql = "SELECT bolt, started, launch, base, policy_by, policy_at FROM bolts ORDER BY bolt";
    let rows = read(&query, table, sql)?.into_iter();
    rows.map(|row| {
        Ok(BoltColumns {
            bolt: text_of(table, &row, "bolt")?,
            started: boolean_of(table, &row, "started")?,
            launch: optional_of(table, &row, "launch")?,
            base: optional_of(table, &row, "base")?,
            policy_by: optional_of(table, &row, "policy_by")?,
            policy_at: optional_of(table, &row, "policy_at")?,
        })
    })
    .collect()
}

/// Where a try of a unit that merged nothing ran, which its row of
/// `unit_tries` holds beside what the rules keep of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TryColumns {
    pub unit: String,
    /// Its launch, by its id.
    pub launch: String,
    /// The place that its start named, or none where that start named its
    /// launch.
    pub place: Option<String>,
    /// The branch that its start named, or none where it had no start.
    pub branch: Option<String>,
    /// When it was tried again, in RFC 3339, or none where it was not.
    pub retried: Option<String>,
}

/// Each try's own columns, by unit and in the order of its tries, read
/// through `query`.
pub fn try_columns<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<Vec<TryColumns>, String> {
    let table = "unit_tries";
    read(
        &query,
        table,
        "SELECT unit, launch, place, branch, retried FROM unit_tries ORDER BY unit, number",
    )?
    .into_iter()
    .map(|row| {
        Ok(TryColumns {
            unit: text_of(table, &row, "unit")?,
            launch: text_of(table, &row, "launch")?,
            place: optional_of(table, &row, "place")?,
            branch: optional_of(table, &row, "branch")?,
            retried: optional_of(table, &row, "retried")?,
        })
    })
    .collect()
}

/// An approval of one head of a bolt, as a row of `bolt_approvals` holds
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovalColumns {
    pub bolt: String,
    /// The approval's number in the store's order.
    pub number: i64,
    /// The head that it lets through, a full commit id.
    pub artifact: String,
    /// The approver, by their member id.
    pub approver: String,
    /// When it was approved.
    pub at: Option<String>,
    /// Its signature.
    pub signature: Option<String>,
}

/// Each approval of each bolt, by bolt and in the store's order, read
/// through `query`.
pub fn approvals<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<Vec<ApprovalColumns>, String> {
    let table = "bolt_approvals";
    read(
        &query,
        table,
        "SELECT bolt, number, artifact, approver, at, signature FROM bolt_approvals ORDER BY bolt, number",
    )?
    .into_iter()
    .map(|row| {
        Ok(ApprovalColumns {
            bolt: text_of(table, &row, "bolt")?,
            number: number_of(table, &row, "number")?,
            artifact: text_of(table, &row, "artifact")?,
            approver: text_of(table, &row, "approver")?,
            at: optional_of(table, &row, "at")?,
            signature: optional_of(table, &row, "signature")?,
        })
    })
    .collect()
}

/// When each milestone was reached and each target in words ended, as the
/// tables hold it. The standing of the rules holds no time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MilestoneTimes {
    /// By the milestone's id. An open one is not here.
    pub reached: BTreeMap<String, String>,
    /// By the milestone's id and the target's.
    pub ended: BTreeMap<(String, String), String>,
}

/// The times of the drive's milestones, read through `query`.
pub fn milestone_times<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<MilestoneTimes, String> {
    let mut times = MilestoneTimes::default();
    let table = "milestones";
    for row in read(
        &query,
        table,
        "SELECT milestone, reached_at FROM milestones",
    )? {
        if let Some(at) = optional_of(table, &row, "reached_at")? {
            times.reached.insert(text_of(table, &row, "milestone")?, at);
        }
    }
    let table = "milestone_ends";
    for row in read(
        &query,
        table,
        "SELECT milestone, target, at FROM milestone_ends",
    )? {
        let of = (
            text_of(table, &row, "milestone")?,
            text_of(table, &row, "target")?,
        );
        times.ended.insert(of, text_of(table, &row, "at")?);
    }
    Ok(times)
}

/// An answer of a part of a proposal, as a row of `part_answers` holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartAnswerColumns {
    pub proposal: String,
    /// The answer's number in the store's order.
    pub number: i64,
    /// The owner that names the part, or none for the part of no owner.
    pub owner: Option<String>,
    /// What it answered, as one kebab-case word.
    pub answer: String,
    /// The last change that it read.
    pub changes: i64,
    /// Its notes.
    pub notes: Option<String>,
    /// Its signature.
    pub signature: Option<String>,
    /// When it was answered.
    pub at: Option<String>,
    /// The member whose key signed it, which no column holds: none until
    /// [`Acts::signed`](super::acts::Acts::signed) gives it.
    pub by: Option<String>,
}

/// Each answer of each part, by proposal and in the store's order, read
/// through `query`.
pub fn part_answers<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<Vec<PartAnswerColumns>, String> {
    let table = "part_answers";
    read(
        &query,
        table,
        "SELECT proposal, number, owner, answer, changes, notes, signature, at FROM part_answers ORDER BY proposal, number",
    )?
    .into_iter()
    .map(|row| {
        Ok(PartAnswerColumns {
            proposal: text_of(table, &row, "proposal")?,
            number: number_of(table, &row, "number")?,
            owner: optional_of(table, &row, "owner")?,
            answer: text_of(table, &row, "answer")?,
            changes: number_of(table, &row, "changes")?,
            notes: optional_of(table, &row, "notes")?,
            signature: optional_of(table, &row, "signature")?,
            at: optional_of(table, &row, "at")?,
            by: None,
        })
    })
    .collect()
}

/// The events passed over, in the store's order, read through `query`.
pub fn passed_over<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<Vec<PassedOver>, String> {
    acts_of(query, PASSED_OVER)
}

/// The acts that nothing can judge, in the store's order, read through
/// `query`.
pub fn not_judged<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
) -> Result<Vec<PassedOver>, String> {
    acts_of(query, NOT_JUDGED)
}

/// The rows of `table`, one of acts, in the store's order.
fn acts_of<E: Display>(
    query: impl Fn(&str, &[SqlValue]) -> Result<Vec<Value>, E>,
    table: &'static str,
) -> Result<Vec<PassedOver>, String> {
    read(
        &query,
        table,
        &format!("SELECT number, event, rule, words, client, proposal, bolt, unit, place, member, signature FROM {table} ORDER BY number"),
    )?
    .into_iter()
    .map(|row| {
        Ok(PassedOver {
            number: number_of(table, &row, "number")?,
            event: text_of(table, &row, "event")?,
            rule: text_of(table, &row, "rule")?,
            words: text_of(table, &row, "words")?,
            client: text_of(table, &row, "client")?,
            proposal: optional_of(table, &row, "proposal")?,
            bolt: optional_of(table, &row, "bolt")?,
            unit: optional_of(table, &row, "unit")?,
            place: optional_of(table, &row, "place")?,
            member: optional_of(table, &row, "member")?,
            signature: optional_of(table, &row, "signature")?,
        })
    })
    .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use livestore_schema::{Event as _, EventInput};
    use rollway_rules::Rule;
    use serde_json::json;
    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::store::OpenStore;

    use super::*;
    use crate::drive::local;
    use crate::events::{self, v1, Event};
    use crate::store::open::{
        self,
        tests::{build, folders},
    };
    use crate::store::{materialize, query, spoken, SPOKEN};

    /// The client id of another host's copy of the drive's store.
    pub(crate) const OTHER: &str = "9f86d081884c7d659a2feaa0c55ad015";

    /// The client id of the drive `local`'s copy in Rollway's
    /// folder `tools`, as the file `client-id` of its folder keeps it.
    pub(crate) fn client_of(tools: &std::path::Path) -> String {
        std::fs::read_to_string(
            tools
                .join("stores/rollway_local")
                .join(weir_resident::store::CLIENT_ID),
        )
        .unwrap()
        .trim()
        .to_string()
    }

    /// Makes the drive `local`'s copy in Rollway's folder `tools` the copy
    /// whose client id is `client`, while the store is shut: the events
    /// that its next opening commits carry `client`, as a sync leaves
    /// another host's events in the store's order.
    pub(crate) fn client_is(tools: &std::path::Path, client: &str) {
        let folder = tools.join("stores/rollway_local");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join(weir_resident::store::CLIENT_ID),
            format!("{client}\n"),
        )
        .unwrap();
    }

    pub(crate) const ROLLWAY: &str = "boomdrivedev/rollway";
    pub(crate) const AT: &str = "2026-12-10T09:00:00Z";
    pub(crate) const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";
    pub(crate) const SIGNATURE: &str =
        "-----BEGIN SSH SIGNATURE-----\nU1NIU0lH\n-----END SSH SIGNATURE-----\n";
    pub(crate) const CLAIM: &str = "rollway-keeps-the-plan@0123456789ab";

    /// The id `n`, as Rollway gives one: 32 hexadecimal digits.
    pub(crate) fn id(n: u8) -> String {
        format!("{n:032x}")
    }

    /// Rollway's store for the drive `local`, opened in the kit's data
    /// folder or state folder with its schema, as the cloud speaks it and
    /// with Rollway's build.
    async fn opened(kit: &Kit) -> OpenStore {
        open::open(
            &folders(kit),
            build(),
            &local(),
            std::sync::Arc::new(crate::ledger::given::Given::members()),
            None,
            kit.tasks().tracker(),
            kit.tasks().token().child_token(),
        )
        .await
        .unwrap_or_else(|error| panic!("the store did not open: {error}"))
    }

    /// LiveStore's input of the event `name` with `args`, once it passes its
    /// check.
    fn input(name: &str, args: Value) -> EventInput {
        Event::read(name, args)
            .and_then(|event| event.input())
            .unwrap_or_else(|refused| panic!("{name} is refused: {refused}"))
    }

    /// Shuts `store`, and opens it again as the copy whose client id is
    /// `client`.
    async fn on_host(kit: &Kit, store: OpenStore, client: &str) -> OpenStore {
        store.shut().await.unwrap();
        drop(store);
        client_is(kit.data(), client);
        opened(kit).await
    }

    /// Commits the event `name` with `args` alone, with no judge at the
    /// head.
    pub(crate) async fn committed(store: &OpenStore, name: &str, args: Value) {
        let read = u64::try_from(logged(store).len()).unwrap();
        let args = as_made(&held(store), read, name, args);
        store
            .commit(vec![input(name, args)])
            .await
            .unwrap_or_else(|error| panic!("{name} was not committed: {error}"));
    }

    fn held(store: &OpenStore) -> Standing {
        standing(|sql, binds| query(store, sql, binds)).unwrap()
    }

    fn passed(store: &OpenStore) -> Vec<PassedOver> {
        passed_over(|sql, binds| query(store, sql, binds)).unwrap()
    }

    /// Every row of `table`, in the order of its key.
    fn rows(store: &OpenStore, table: &str) -> Vec<Value> {
        query(store, &format!("SELECT * FROM {table} ORDER BY 1, 2"), &[]).unwrap()
    }

    /// Every row of every table but the store's tree, which each event grows.
    fn every_row(store: &OpenStore) -> Vec<(String, Vec<Value>)> {
        tables()
            .iter()
            .filter(|table| table.name != "store_tree")
            .map(|table| (table.name.clone(), rows(store, &table.name)))
            .collect()
    }

    /// The name of each event of the store's log, in its order.
    pub(crate) fn logged(store: &OpenStore) -> Vec<String> {
        let events = events(store).into_iter();
        events.map(|(name, _)| name).collect()
    }

    /// Each event of the store's log by its name and its arguments, in its
    /// order.
    pub(crate) fn events(store: &OpenStore) -> Vec<(String, Value)> {
        let log = store.log().expect("the store is open");
        let sql = "SELECT name, argsJson FROM eventlog ORDER BY seqNumGlobal, seqNumClient";
        let rows = log.rows(sql, &[]).unwrap().into_iter();
        let text = |value: &Value| value.as_str().unwrap().to_owned();
        rows.map(|row| {
            let args = serde_json::from_str(&text(&row["argsJson"])).unwrap();
            (text(&row["name"]), args)
        })
        .collect()
    }

    /// A unit of `ROLLWAY` in `bolt`, named `name`, that waits for `waits`.
    pub(crate) fn unit(unit: &str, bolt: &str, name: &str, waits: &[&str]) -> Value {
        json!({
            "id": unit,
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

    /// The arguments of `v1.ProposalMade` of `proposal` for `ROLLWAY`, which
    /// makes the bolt `bolt` with `units`, each added.
    pub(crate) fn proposal_made(proposal: &str, bolt: &str, units: &[Value]) -> Value {
        let units: Vec<Value> = units
            .iter()
            .map(|unit| {
                let mut unit = unit.clone();
                unit["does"] = json!("add");
                unit
            })
            .collect();
        json!({
            "proposal": proposal,
            "repositories": [ROLLWAY],
            "place": PLACE,
            "point": 7,
            "no_work": [],
            "milestones": {"new": [], "places": []},
            "reasons": [{"why": "asked", "link": null}, {"why": "not-holding", "link": CLAIM}],
            "bolts": [{
                "bolt": bolt,
                "repository": ROLLWAY,
                "name": format!("bolt-{bolt}"),
                "goal": "The plan is kept.",
                "new": true,
            }],
            "units": units,
            "at": AT,
        })
    }

    /// `args` of the event `name` with each field of the form `rollway-act/1`
    /// that a test leaves out, as one who read the `read` events that leave
    /// `standing` makes them. What `standing` does not hold gets a hash that
    /// nothing has, and a yes to an elaboration starts some digest.
    pub(crate) fn as_made(standing: &Standing, read: u64, name: &str, mut args: Value) -> Value {
        const ACTS: [&str; 9] = [
            "ProposalChanged",
            "ProposalAnswered",
            "ProposalPartAnswered",
            "ElaborationAnswered",
            "UnitAdded",
            "BoltMoved",
            "BoltApproved",
            "MilestonesChanged",
            "MilestoneTargetEnded",
        ];
        use rollway_rules::signed::{elaboration_hash, part_hash, proposal_hash};
        let act = name.trim_start_matches("v1.");
        if !ACTS.contains(&act) || args.get("format").is_some() {
            return args;
        }
        let of_milestones = act.starts_with("Milestone");
        let none = "0".repeat(64);
        let named = |pointer: &str| {
            let id = args.pointer(pointer).and_then(Value::as_str);
            id.unwrap_or_default().to_owned()
        };
        let proposal = named("/proposal");
        let (field, hash) = match act {
            "ElaborationAnswered" => {
                let hash = elaboration_hash(standing, &named("/elaboration"));
                ("elaboration_hash", hash)
            }
            "UnitAdded" => ("bolt_hash", standing.bolt_hash(&named("/unit/bolt"))),
            "BoltMoved" => ("bolt_hash", standing.bolt_hash(&named("/bolt"))),
            _ => ("proposal_hash", proposal_hash(standing, &proposal)),
        };
        if act != "BoltApproved" && !of_milestones {
            args[field] = json!(hash.as_deref().unwrap_or(&none));
        }
        if act == "ElaborationAnswered" && args.get("starts").is_none() {
            let starts = (args["answer"] == "approved").then(|| "5".repeat(64));
            args["starts"] = json!(starts);
            args["host"] = Value::Null;
            args["signals"] = json!([]);
        }
        if act == "ProposalPartAnswered" {
            let hash = part_hash(standing, &proposal, args["owner"].as_str());
            args["part_hash"] = json!(hash.as_deref().unwrap_or(&none));
        }
        args["format"] = json!("rollway-act/1");
        args["act"] = json!(act);
        args["drive"] = json!("local");
        args["read_up_to"] = json!({"number": read, "head": none});
        args["signers_last_act"] = Value::Null;
        args
    }

    /// The standing that the rules leave over `events`, each judged in
    /// turn, passing over each that they refuse.
    fn judged(events: &[(&str, Value)]) -> Standing {
        let mut standing = Standing::default();
        for (number, (name, args)) in (1..).zip(events) {
            let args = as_made(&standing, number - 1, name, args.clone());
            if let Ok(act) = rollway_rules::Act::from_event(name, args) {
                let _ = rollway_rules::judge_at(&mut standing, &act, number);
            }
        }
        standing
    }

    /// A commit that holds an event that the version does not have is refused
    /// whole, naming the store and the event, as a name that the cloud does not
    /// speak, and the store holds neither event.
    #[test]
    fn a_commit_of_another_version() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let policy = json!({"bolt": id(1), "policy": "manual", "by": "member-7f3a", "at": AT});
            let answer = store
                .commit(vec![
                    input("v1.BoltPolicySet", policy.clone()),
                    EventInput::raw("v3.BoltPolicySet", policy),
                ])
                .await;
            let words = answer.expect_err("the commit was taken").to_string();
            for named in ["rollway_local", "v3.BoltPolicySet", "the cloud speaks"] {
                assert!(words.contains(named), "{named}: {words}");
            }
            assert_eq!(logged(&store), Vec::<String>::new());
            assert_eq!(held(&store), Standing::default());
            assert_eq!(passed(&store), Vec::new());
        });
    }

    /// The store speaks version 1, and names no event whose maker its commit
    /// checks.
    #[test]
    fn the_makers_of_the_stores_events() {
        let spoken = spoken();
        for name in events::NAMES {
            assert!(spoken.names.contains(name), "{name}");
        }
        assert_eq!(SPOKEN, [1]);
        assert_eq!(spoken.makers, []);
    }

    /// Each version that the store speaks is one that the pinned published
    /// copy holds, and that its `marks.json` marks
    /// (each-tool-offers-only-schema-versions-the-cloud-speaks).
    #[test]
    fn each_spoken_version_is_published() {
        assert_eq!(events::VERSIONS, [1]);
        let schema = crate::check::schema().unwrap_or_else(|why| panic!("{why}"));
        let marks: Vec<Value> =
            serde_json::from_slice(&std::fs::read(schema.join("marks.json")).unwrap()).unwrap();
        for spoken in SPOKEN {
            assert!(events::VERSIONS.contains(spoken), "{spoken}");
            assert!(
                marks.iter().any(|mark| mark["version"] == *spoken),
                "marks.json marks no version {spoken}"
            );
        }
    }

    /// The first example of the published file of the event `name`, as the
    /// pinned published copy holds it.
    pub(crate) fn example(name: &str) -> Value {
        let (version, event) = name.split_once('.').expect("a name v<N>.<Name>");
        let path = crate::check::schema()
            .unwrap_or_else(|why| panic!("{why}"))
            .join(version)
            .join(format!("{event}.schema.json"));
        let file: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        file["examples"][0].clone()
    }

    /// The first example of `v1.BoltPolicySet` and the first of
    /// `v1.BoltApproved` in one commit: the store takes the commit, and its
    /// log holds both events in that order.
    #[test]
    fn a_policy_and_an_approval_in_one_commit() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            store
                .commit(vec![
                    input("v1.BoltPolicySet", example("v1.BoltPolicySet")),
                    input("v1.BoltApproved", example("v1.BoltApproved")),
                ])
                .await
                .unwrap_or_else(|error| panic!("the commit was refused: {error}"));
            assert_eq!(logged(&store), ["v1.BoltPolicySet", "v1.BoltApproved"]);
        });
    }

    /// Each event of the definition has a materializer, so the store's tree
    /// grows with it: one that the store takes and Rollway reads nowhere is
    /// followed by a proposal, which the store folds.
    #[test]
    fn a_proposal_after_an_event_that_rollway_reads_nowhere() {
        let ledger = std::sync::Arc::new(crate::ledger::given::Given::members());
        let schema = materialize::schema(&local(), ledger).build();
        for name in events::NAMES {
            let event = schema.event(name);
            assert!(
                event.is_some_and(|event| event.materializer.is_some()),
                "{name}"
            );
        }
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let nowhere = ["v1.BoltMergeStatusChanged", "v1.WorkAttemptAmended"];
            for name in nowhere {
                committed(&store, name, example(name)).await;
            }
            let bolt = id(0xb1);
            let made = proposal_made(&id(0xa1), &bolt, &[unit(&id(0xc1), &bolt, "one", &[])]);
            committed(&store, "v1.ProposalMade", made).await;
            assert_eq!(held(&store).proposals.len(), 1);
            assert_eq!(rows(&store, "store_tree").len(), nowhere.len() + 1);
        });
    }

    /// The arguments of `v1.BoltOwnerSet` of `bolt` of `ROLLWAY` on `branch`
    /// at `at`: `owner`, from `from`, naming `intent`.
    pub(crate) fn bolt_owned(
        bolt: &str,
        branch: &str,
        owner: Option<&str>,
        from: &str,
        intent: Option<&str>,
        at: &str,
    ) -> Value {
        json!({
            "bolt": bolt,
            "repository": ROLLWAY,
            "branch": branch,
            "owner": owner,
            "from": from,
            "intent": intent,
            "at": at,
        })
    }

    /// A proposal that makes a bolt, and that bolt's owner, in one commit:
    /// the store takes it, its log holds both events in that order, and its
    /// tables hold the proposal waiting and the bolt's owner.
    #[test]
    fn a_proposal_and_a_bolts_owner_in_one_commit() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (proposal, bolt) = (id(0xa0), id(0xb0));
            let made = proposal_made(&proposal, &bolt, &[unit(&id(0xc1), &bolt, "one", &[])]);
            let owned = bolt_owned(
                &bolt,
                &format!("bolt/bolt-{bolt}"),
                Some("mbr-ada"),
                "drive",
                None,
                AT,
            );
            store
                .commit(vec![
                    input("v1.ProposalMade", made.clone()),
                    input("v1.BoltOwnerSet", owned.clone()),
                ])
                .await
                .unwrap_or_else(|error| panic!("the commit was refused: {error}"));

            assert_eq!(logged(&store), ["v1.ProposalMade", "v1.BoltOwnerSet"]);
            let standing = held(&store);
            assert_eq!(
                standing,
                judged(&[("v1.ProposalMade", made), ("v1.BoltOwnerSet", owned)])
            );
            assert!(standing.proposals[0].waits());
            assert_eq!(
                rows(&store, "bolt_owners"),
                [json!({
                    "bolt": bolt,
                    "owner": "mbr-ada",
                    "from": "drive",
                    "intent": null,
                    "branch": format!("bolt/bolt-{bolt}"),
                    "at": AT,
                })]
            );
            assert_eq!(passed(&store), Vec::new());
        });
    }

    /// The arguments of `v1.ProposalPartsSet` of `proposal` as of `change`,
    /// with `parts`, at `at`.
    pub(crate) fn parts_set(proposal: &str, change: u64, parts: Value, at: &str) -> Value {
        json!({"proposal": proposal, "change": change, "parts": parts, "at": at})
    }

    /// The arguments of `v1.ProposalPartAnswered` of the part of `owner` of
    /// `proposal`, which read its changes up to `changes`: `answer`, naming
    /// `units`, with `notes`, at `at`.
    pub(crate) fn part_answered(
        proposal: &str,
        owner: Option<&str>,
        answer: &str,
        changes: u64,
        units: Value,
        notes: &str,
        at: &str,
    ) -> Value {
        json!({
            "proposal": proposal,
            "owner": owner,
            "answer": answer,
            "changes": changes,
            "units": units,
            "notes": notes,
            "signature": SIGNATURE,
            "at": at,
        })
    }

    /// A proposal and its parts set at change 0 in one commit: the store
    /// takes it, its log holds both events in that order, and its tables
    /// hold the proposal waiting with its part.
    #[test]
    fn a_proposal_and_its_parts_in_one_commit() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (proposal, bolt, one) = (id(0xa0), id(0xb0), id(0xc1));
            let made = proposal_made(&proposal, &bolt, &[unit(&one, &bolt, "one", &[])]);
            let set = parts_set(
                &proposal,
                0,
                json!([{"owner": "mbr-ada", "intents": [], "bolts": [bolt], "units": [one]}]),
                AT,
            );
            store
                .commit(vec![
                    input("v1.ProposalMade", made.clone()),
                    input("v1.ProposalPartsSet", set.clone()),
                ])
                .await
                .unwrap_or_else(|error| panic!("the commit was refused: {error}"));

            assert_eq!(logged(&store), ["v1.ProposalMade", "v1.ProposalPartsSet"]);
            let standing = held(&store);
            assert_eq!(
                standing,
                judged(&[("v1.ProposalMade", made), ("v1.ProposalPartsSet", set)])
            );
            assert!(standing.proposals[0].waits());
            assert_eq!(standing.proposals[0].parts.len(), 1);
            assert_eq!(
                rows(&store, "proposal_parts"),
                [json!({
                    "proposal": proposal,
                    "change": 0,
                    "position": 0,
                    "owner": "mbr-ada",
                    "intents": "[]",
                    "bolts": format!("[\"{bolt}\"]"),
                    "units": format!("[\"{one}\"]"),
                    "at": AT,
                })]
            );
            assert_eq!(passed(&store), Vec::new());
        });
    }

    /// A proposal made with two parts, A's and B's, A's part sent back with
    /// notes and then approved, and B's part approved: the tables give the
    /// proposal approved, its parts set with each part's owner, intents,
    /// bolts and units, and each part's answers in the store's order, each
    /// with its notes, signature and time, and the standing's reader gives
    /// each part's newest answer.
    #[test]
    fn a_proposals_parts_and_answers_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (proposal, bolt, one, two) = (id(0xa0), id(0xb0), id(0xc1), id(0xc2));
            let (ada, sam) = ("mbr-ada", "mbr-sam");
            let (intent, other) = (
                "every-act-is-signed@4b6d8f0a2c1e",
                "a-promotion-names-what-it-makes-hold@9e1c3a5f7b2d",
            );
            let notes = "Make it a unit of the parser's bolt.";
            let (back, yes, last) = (
                "2026-12-10T10:00:00Z",
                "2026-12-10T10:10:00Z",
                "2026-12-10T10:20:00Z",
            );
            let units = [unit(&one, &bolt, "one", &[]), unit(&two, &bolt, "two", &[])];
            let events = [
                ("v1.ProposalMade", proposal_made(&proposal, &bolt, &units)),
                (
                    "v1.ProposalPartsSet",
                    parts_set(
                        &proposal,
                        0,
                        json!([
                            {"owner": ada, "intents": [intent], "bolts": [bolt], "units": [one]},
                            {"owner": sam, "intents": [other], "bolts": [bolt], "units": [two]},
                        ]),
                        AT,
                    ),
                ),
                (
                    "v1.ProposalPartAnswered",
                    part_answered(&proposal, Some(ada), "sent-back", 0, json!([]), notes, back),
                ),
                (
                    "v1.ProposalPartAnswered",
                    part_answered(
                        &proposal,
                        Some(ada),
                        "approved",
                        0,
                        json!([{"unit": one, "claims": [CLAIM]}]),
                        "",
                        yes,
                    ),
                ),
                (
                    "v1.ProposalPartAnswered",
                    part_answered(
                        &proposal,
                        Some(sam),
                        "approved",
                        0,
                        json!([{"unit": two, "claims": [CLAIM]}]),
                        "Yes.",
                        last,
                    ),
                ),
            ];
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }

            let proposals = rows(&store, "proposals");
            assert_eq!(proposals[0]["state"], "approved");
            let parts = rows(&store, "proposal_parts");
            assert_eq!(parts.len(), 2, "{parts:?}");
            assert_eq!(parts[0]["owner"], ada);
            assert_eq!(parts[0]["intents"], format!("[\"{intent}\"]"));
            assert_eq!(parts[0]["bolts"], format!("[\"{bolt}\"]"));
            assert_eq!(parts[0]["units"], format!("[\"{one}\"]"));
            assert_eq!(parts[1]["owner"], sam);
            assert_eq!(parts[1]["units"], format!("[\"{two}\"]"));
            let read = |owner| {
                let made = judged(&events[..2]);
                rollway_rules::signed::part_hash(&made, &proposal, Some(owner))
            };
            assert_eq!(
                rows(&store, "part_answers"),
                [
                    json!({"proposal": proposal, "number": 3, "owner": ada, "answer": "sent-back", "changes": 0, "part_hash": read(ada), "kept": 0, "notes": notes, "signature": SIGNATURE, "at": back}),
                    json!({"proposal": proposal, "number": 4, "owner": ada, "answer": "approved", "changes": 0, "part_hash": read(ada), "kept": 1, "notes": "", "signature": SIGNATURE, "at": yes}),
                    json!({"proposal": proposal, "number": 5, "owner": sam, "answer": "approved", "changes": 0, "part_hash": read(sam), "kept": 1, "notes": "Yes.", "signature": SIGNATURE, "at": last}),
                ]
            );
            let units = rows(&store, "units");
            assert_eq!(units.len(), 2, "{units:?}");
            assert_eq!(units[0]["proposal"], json!(proposal));
            let standing = held(&store);
            assert_eq!(standing, judged(&events));
            let newest: Vec<(Option<&str>, Answer)> = standing.proposals[0]
                .answers
                .iter()
                .map(|answer| (answer.owner.as_deref(), answer.answer))
                .collect();
            assert_eq!(
                newest,
                [(Some(ada), Answer::Approved), (Some(sam), Answer::Approved)]
            );
            assert_eq!(passed(&store), Vec::new());
        });
    }

    /// A yes that was taken back never stands again, in the tables as in the
    /// rules: A's part is approved, a parts set gives its unit to another
    /// owner's name, that part is sent back, the first set is written again,
    /// and B's part is approved. A's part has no answer, and nothing starts.
    #[test]
    fn a_yes_taken_back_under_another_owners_name() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (ada, sam, eve) = ("mbr-ada", "mbr-sam", "mbr-eve");
            let (proposal, bolt) = (id(0xa1), id(0xb1));
            let (one, two) = (id(0xc1), id(0xc2));
            let units = [unit(&one, &bolt, "one", &[]), unit(&two, &bolt, "two", &[])];
            let set = |first: &str| {
                let parts = json!([
                    {"owner": first, "intents": [], "bolts": [bolt], "units": [one]},
                    {"owner": sam, "intents": [], "bolts": [bolt], "units": [two]},
                ]);
                ("v1.ProposalPartsSet", parts_set(&proposal, 0, parts, AT))
            };
            let answered = |owner: &str, answer: &str, units: Value| {
                let args = part_answered(&proposal, Some(owner), answer, 0, units, "", AT);
                ("v1.ProposalPartAnswered", args)
            };
            let events = [
                ("v1.ProposalMade", proposal_made(&proposal, &bolt, &units)),
                set(ada),
                answered(ada, "approved", json!([{"unit": one, "claims": [CLAIM]}])),
                set(eve),
                answered(eve, "sent-back", json!([])),
                set(ada),
                answered(sam, "approved", json!([{"unit": two, "claims": [CLAIM]}])),
            ];
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }
            assert_eq!(passed(&store), Vec::new());
            let standing = held(&store);
            assert_eq!(standing, judged(&events));
            assert!(standing.proposals[0].waits());
            assert_eq!(standing.proposals[0].answer_of(Some(ada)), None);
            assert_eq!(standing.plan.units, []);
        });
    }

    /// The proposal that [`held_as_told`] makes, its bolt and its two units.
    const PARTED: (u8, u8, u8, u8) = (0xa1, 0xb1, 0xc1, 0xc2);

    /// The parts set that gives the first unit of [`PARTED`] to
    /// `first` and the second to `mbr-sam`.
    fn set_for(first: &str) -> (&'static str, Value) {
        let (proposal, bolt, one, two) = PARTED;
        let parts = json!([
            {"owner": first, "intents": [], "bolts": [id(bolt)], "units": [id(one)]},
            {"owner": "mbr-sam", "intents": [], "bolts": [id(bolt)], "units": [id(two)]},
        ]);
        (
            "v1.ProposalPartsSet",
            parts_set(&id(proposal), 0, parts, AT),
        )
    }

    /// The change `number` of [`PARTED`], which nobody signed.
    fn changed(number: u64, change: Value) -> (&'static str, Value) {
        let args = json!({
            "proposal": id(PARTED.0), "number": number, "change": change,
            "place": PLACE, "signature": null, "at": AT,
        });
        ("v1.ProposalChanged", args)
    }

    /// The answer `answer` to the part of `owner` of [`PARTED`], of the form
    /// `rollway-act/1`, by a member who read the events of `log`.
    fn answer_after(
        log: &[(&'static str, Value)],
        owner: Option<&str>,
        answer: &str,
    ) -> (&'static str, Value) {
        use rollway_rules::signed::{made, Maker, ReadUpTo};
        let standing = judged(log);
        let proposal = id(PARTED.0);
        let changes = standing.proposal(&proposal).unwrap().last_change();
        let units = standing.part_yes_units(&proposal, owner, changes);
        let units = units.filter(|_| answer == "approved").unwrap_or_default();
        let own = json!({
            "proposal": proposal, "owner": owner, "answer": answer, "changes": changes,
            "units": units, "notes": "", "at": AT,
        });
        let maker = Maker {
            drive: "local".to_owned(),
            read_up_to: ReadUpTo {
                number: u64::try_from(log.len()).unwrap(),
                head: "0".repeat(64),
            },
            signers_last_act: None,
        };
        let mut args = made(&standing, "ProposalPartAnswered", own, &maker).unwrap();
        args["signature"] = json!(SIGNATURE);
        ("v1.ProposalPartAnswered", args)
    }

    /// Commits each event that `tell` gives to a new store, and holds that the
    /// tables give what the rules give, with `passed_by` as the numbers of the
    /// events passed over, each as a proposal that changed since. It gives the
    /// standing to `then`.
    fn held_as_told(
        tell: impl FnOnce(&mut Vec<(&'static str, Value)>) + 'static,
        passed_by: &'static [i64],
        then: impl FnOnce(&Standing) + 'static,
    ) {
        kit::run(Setup::default(), move |kit| async move {
            let store = opened(&kit).await;
            let (proposal, bolt, one, two) = PARTED;
            let bolt = id(bolt);
            let units = [
                unit(&id(one), &bolt, "one", &[]),
                unit(&id(two), &bolt, "two", &[]),
            ];
            let mut log = vec![
                (
                    "v1.ProposalMade",
                    proposal_made(&id(proposal), &bolt, &units),
                ),
                set_for("mbr-ada"),
            ];
            tell(&mut log);
            for (name, args) in &log {
                committed(&store, name, args.clone()).await;
            }
            let standing = held(&store);
            assert_eq!(standing, judged(&log));
            let over = passed(&store);
            let numbers: Vec<i64> = over.iter().map(|act| act.number).collect();
            assert_eq!(numbers, passed_by, "{over:?}");
            assert!(over.iter().all(|act| act.rule == "proposal-changed-since"));
            then(&standing);
        });
    }

    /// A yes taken back under another unit's id stands no more in the tables:
    /// changes that nobody signed take the approved unit out and put the same
    /// work in under another id, that is sent back and taken out, or dropped, one
    /// more puts the unit back, and the other part is approved.
    #[test]
    fn a_yes_taken_back_under_another_units_id() {
        for no in ["sent-back", "dropped"] {
            held_as_told(
                move |log| {
                    let (_, bolt, one, _) = PARTED;
                    let out = |number, unit: u8| {
                        changed(number, json!({"act": "drop", "unit": id(unit)}))
                    };
                    let put = |number, put: u8| {
                        let work = unit(&id(put), &id(bolt), "one", &[]);
                        changed(number, json!({"act": "add", "unit": work}))
                    };
                    log.push(answer_after(log, Some("mbr-ada"), "approved"));
                    log.extend([out(1, one), put(2, 0xc9)]);
                    log.push(answer_after(log, None, no));
                    // A drop takes its part's units out by itself.
                    let mut last = 2;
                    if no == "sent-back" {
                        last += 1;
                        log.push(out(last, 0xc9));
                    }
                    log.push(put(last + 1, one));
                    log.push(answer_after(log, Some("mbr-sam"), "approved"));
                },
                &[],
                |standing| {
                    assert!(standing.proposals[0].waits());
                    assert_eq!(standing.proposals[0].answer_of(Some("mbr-ada")), None);
                    assert_eq!(standing.plan.units, []);
                },
            );
        }
    }

    /// A send back of a part that a parts set renamed while its member read it
    /// takes the yes away in the tables, and the first set brings none back.
    #[test]
    fn a_send_back_of_a_part_that_changed() {
        held_as_told(
            |log| {
                log.push(answer_after(log, Some("mbr-ada"), "approved"));
                let back = answer_after(log, Some("mbr-ada"), "sent-back");
                log.push(set_for("mbr-eve"));
                log.push(back);
                log.push(set_for("mbr-ada"));
                log.push(answer_after(log, Some("mbr-sam"), "approved"));
            },
            &[],
            |standing| {
                let sent_back = standing.proposals[0].answer_of(Some("mbr-ada"));
                assert_eq!(sent_back.unwrap().answer, Answer::SentBack);
                assert_eq!(standing.plan.units, []);
            },
        );
    }

    /// The tables pass over a last drop that a change of the proposal overtook,
    /// though the change touches no part, and nothing of the proposal is
    /// applied.
    #[test]
    fn a_drop_that_a_change_to_no_part_overtook() {
        held_as_told(
            |log| {
                log.push(answer_after(log, Some("mbr-ada"), "approved"));
                let drop = answer_after(log, Some("mbr-sam"), "dropped");
                let bolt = json!({
                    "act": "new-bolt", "bolt": id(0xb9), "repository": ROLLWAY,
                    "name": "another", "goal": "Nobody read it.",
                });
                log.push(changed(1, bolt));
                log.push(drop);
            },
            &[5],
            |standing| {
                assert!(standing.proposals[0].waits());
                assert_eq!(standing.plan.bolts, []);
            },
        );
    }

    /// The tables pass over a yes that another part's send back or drop overtook,
    /// and take one that the same parts set again or another's yes came before.
    #[test]
    fn a_yes_that_a_no_overtook() {
        for (came, over) in [
            ("sent-back", &[4][..]),
            ("dropped", &[4]),
            ("set", &[]),
            ("approved", &[]),
        ] {
            held_as_told(
                move |log| {
                    let yes = answer_after(log, Some("mbr-ada"), "approved");
                    log.push(if came == "set" {
                        set_for("mbr-ada")
                    } else {
                        answer_after(log, Some("mbr-sam"), came)
                    });
                    log.push(yes);
                },
                over,
                move |standing| {
                    assert_eq!(standing.proposals[0].waits(), came != "approved");
                },
            );
        }
    }

    /// An open bolt owned by A from `intent`, left with no owner by a
    /// `v1.BoltOwnerRemoved`: the tables give the bolt with no owner, from
    /// `left`, with no intent, and the branch and the time of the
    /// `v1.BoltOwnerRemoved`.
    #[test]
    fn a_bolt_left_with_no_owner_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (bolt, left) = (id(0xb1), "2026-12-14T11:00:00Z");
            let mut events = a_bolt_with_a_unit(&id(0xa1), &bolt, &id(0xc1));
            events.extend([
                (
                    "v1.BoltOwnerSet",
                    bolt_owned(
                        &bolt,
                        "bolt/the-bolt",
                        Some("mbr-ada"),
                        "intent",
                        Some("rollways-work-has-one-owner@3c1d9e0a7b52"),
                        AT,
                    ),
                ),
                (
                    "v1.BoltOwnerRemoved",
                    json!({
                        "bolt": bolt,
                        "repository": ROLLWAY,
                        "branch": "bolt/the-bolt-after",
                        "member": "mbr-ada",
                        "entry": format!("sha256:{}", "4d".repeat(32)),
                        "units": [{"unit": id(0xc1), "name": "the-unit"}],
                        "at": left,
                    }),
                ),
            ]);
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }

            assert_eq!(
                rows(&store, "bolt_owners"),
                [json!({
                    "bolt": bolt,
                    "owner": null,
                    "from": "left",
                    "intent": null,
                    "branch": "bolt/the-bolt-after",
                    "at": left,
                })]
            );
            let standing = held(&store);
            assert_eq!(standing, judged(&events));
            assert_eq!(
                standing.owners,
                [Owner {
                    bolt: bolt.clone(),
                    owner: None,
                    from: OwnerSource::Left,
                    intent: None,
                }]
            );
            assert_eq!(passed(&store), Vec::new());
        });
    }

    /// A proposal that makes a bolt, made with the bolt's owner from
    /// `intent`, the bolt owned again from `drive`, and the proposal
    /// approved: the tables give the bolt open, with its newest owner, from
    /// `drive`, and the branch and the time of the second `v1.BoltOwnerSet`.
    #[test]
    fn a_bolts_owner_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (proposal, bolt, first) = (id(0xa0), id(0xb0), id(0xc1));
            let intent = "rollways-work-has-one-owner@3c1d9e0a7b52";
            let again = "2026-12-10T10:30:00Z";
            let events = [
                (
                    "v1.ProposalMade",
                    proposal_made(&proposal, &bolt, &[unit(&first, &bolt, "one", &[])]),
                ),
                (
                    "v1.BoltOwnerSet",
                    bolt_owned(
                        &bolt,
                        "bolt/first-name",
                        Some("mbr-sam"),
                        "intent",
                        Some(intent),
                        AT,
                    ),
                ),
                (
                    "v1.BoltOwnerSet",
                    bolt_owned(
                        &bolt,
                        "bolt/second-name",
                        Some("mbr-ada"),
                        "drive",
                        None,
                        again,
                    ),
                ),
                (
                    "v1.ProposalAnswered",
                    json!({
                        "proposal": proposal,
                        "answer": "approved",
                        "changes": 0,
                        "units": [{"unit": first, "claims": [CLAIM]}],
                        "notes": "",
                        "signature": SIGNATURE,
                        "at": again,
                    }),
                ),
            ];
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }

            let bolts = rows(&store, "bolts");
            assert_eq!(bolts.len(), 1, "{bolts:?}");
            assert_eq!(bolts[0]["state"], "open");
            assert_eq!(
                rows(&store, "bolt_owners"),
                [json!({
                    "bolt": bolt,
                    "owner": "mbr-ada",
                    "from": "drive",
                    "intent": null,
                    "branch": "bolt/second-name",
                    "at": again,
                })]
            );
            let standing = held(&store);
            assert_eq!(standing, judged(&events));
            assert_eq!(
                standing.owners,
                [Owner {
                    bolt: bolt.clone(),
                    owner: Some("mbr-ada".to_owned()),
                    from: OwnerSource::Drive,
                    intent: None,
                }]
            );
            assert_eq!(passed(&store), Vec::new());
        });
    }

    /// A proposal that makes a bolt with two units, approved, and one unit
    /// started and merged: the tables give the bolt open at the head of its
    /// line, made by the proposal, the merged unit with its place, branch
    /// and revision, the other unit queued, and the proposal approved.
    #[test]
    fn read_back_as_written() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (proposal, bolt, first, second) = (id(0xa0), id(0xb0), id(0xc1), id(0xc2));
            let units = [
                unit(&first, &bolt, "first-unit", &[]),
                unit(&second, &bolt, "second-unit", &[&first]),
            ];
            let revision = "a".repeat(40);
            let events = [
                ("v1.ProposalMade", proposal_made(&proposal, &bolt, &units)),
                (
                    "v1.ProposalAnswered",
                    json!({
                        "proposal": proposal,
                        "answer": "approved",
                        "changes": 0,
                        "units": [
                            {"unit": first, "claims": [CLAIM]},
                            {"unit": second, "claims": [CLAIM]},
                        ],
                        "notes": "Yes.",
                        "signature": SIGNATURE,
                        "at": AT,
                    }),
                ),
                (
                    "v1.UnitStarted",
                    json!({"unit": first, "place": PLACE, "branch": "unit/first-unit", "at": AT, "seq": 20}),
                ),
                (
                    "v1.UnitMerged",
                    json!({"unit": first, "branch": format!("bolt/bolt-{bolt}"), "revision": revision, "at": AT, "seq": 21}),
                ),
            ];
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }

            let bolts = rows(&store, "bolts");
            assert_eq!(bolts.len(), 1, "{bolts:?}");
            assert_eq!(bolts[0]["bolt"], json!(bolt));
            assert_eq!(bolts[0]["state"], "open");
            assert_eq!(bolts[0]["line"], 0);
            assert_eq!(bolts[0]["proposal"], json!(proposal));
            let units = rows(&store, "units");
            assert_eq!(units.len(), 2, "{units:?}");
            assert_eq!(units[0]["unit"], json!(first));
            assert_eq!(units[0]["state"], "merged");
            assert_eq!(units[0]["place"], PLACE);
            assert_eq!(units[0]["branch"], "unit/first-unit");
            assert_eq!(units[0]["revision"], json!(revision));
            assert_eq!(units[0]["proposal"], json!(proposal));
            assert_eq!(units[1]["unit"], json!(second));
            assert_eq!(units[1]["state"], "queued");
            assert_eq!(units[1]["place"], Value::Null);
            let claims = rows(&store, "unit_claims");
            assert_eq!(claims[0]["claim"], "rollway-keeps-the-plan");
            assert_eq!(claims[0]["version"], "0123456789ab");
            assert_eq!(
                rows(&store, "unit_waits"),
                [
                    json!({"unit": second, "wait": json!(Wait::merged(&first)).to_string(), "position": 0})
                ]
            );
            let proposals = rows(&store, "proposals");
            assert_eq!(proposals.len(), 1, "{proposals:?}");
            assert_eq!(proposals[0]["state"], "approved");
            assert_eq!(proposals[0]["place"], PLACE);
            assert_eq!(proposals[0]["point"], 7);
            assert_eq!(proposals[0]["changes"], 0);
            assert_eq!(proposals[0]["notes"], "Yes.");
            assert_eq!(proposals[0]["signature"], SIGNATURE);
            let reasons = rows(&store, "proposal_reasons");
            assert_eq!(reasons.len(), 2, "{reasons:?}");
            assert_eq!(reasons[1]["why"], "not-holding");
            assert_eq!(reasons[1]["link"], CLAIM);

            let standing = held(&store);
            assert_eq!(standing, judged(&events));
            assert_eq!(standing.plan.lines[ROLLWAY], std::slice::from_ref(&bolt));
            assert_eq!(passed(&store), Vec::new());
        });
    }

    /// The events of a store's log that a Rollway whose yes was for a whole part
    /// wrote, each with its arguments, in their order. The copy whose client id is
    /// [`OTHER`] wrote it, and its signed acts name that log's heads.
    fn older_log() -> Vec<(String, Value)> {
        let log = include_str!("../../tests/older/two-proposals.json");
        let log: Vec<Value> = serde_json::from_str(log).unwrap();
        let events = log.into_iter().map(|mut event| {
            let name = event["name"].as_str().unwrap().to_owned();
            (name, event["args"].take())
        });
        events.collect()
    }

    /// The log of an older Rollway gives the work that it gave there: its first
    /// proposal waits, its second, of two parts that were approved in turn with new
    /// work between the two, is approved, and a unit of each of its bolts runs.
    #[test]
    fn an_older_log_is_read() {
        kit::run(Setup::default(), |kit| async move {
            client_is(kit.data(), OTHER);
            let store = opened(&kit).await;
            for (name, args) in older_log() {
                committed(&store, &name, args).await;
            }
            assert_eq!(passed(&store), Vec::new());
            let standing = held(&store);
            let states: Vec<(&str, ProposalState)> = (standing.proposals.iter())
                .map(|proposal| (proposal.proposal.as_str(), proposal.state))
                .collect();
            let (first, second) = (id(0xa1), id(0xa2));
            assert_eq!(
                states,
                [
                    (first.as_str(), ProposalState::Waiting),
                    (second.as_str(), ProposalState::Approved)
                ]
            );
            let units: Vec<(&str, UnitState)> = (standing.plan.units.iter())
                .map(|unit| (unit.id.as_str(), unit.state))
                .collect();
            let started = [id(0xc7), id(0xc8), id(0xc9)];
            assert_eq!(
                units,
                started
                    .each_ref()
                    .map(|unit| (unit.as_str(), UnitState::Started))
            );
        });
    }

    /// The older log's waiting proposal takes a yes for one of its three bolts: that
    /// bolt is work, and the other two wait.
    #[test]
    fn an_older_proposal_takes_a_yes_for_one_bolt() {
        kit::run(Setup::default(), |kit| async move {
            client_is(kit.data(), OTHER);
            let store = opened(&kit).await;
            for (name, args) in older_log() {
                committed(&store, &name, args).await;
            }
            let of_list = [id(0xc1), id(0xc2)];
            let named = of_list.each_ref().map(|unit| {
                let claims = &held(&store).proposed(&id(0xa1), 1).unwrap().units;
                let proposed = claims.iter().find(|proposed| proposed.id == *unit);
                json!({"unit": unit, "claims": proposed.unwrap().claims})
            });
            let yes = part_answered(&id(0xa1), None, "approved", 1, json!(named), "", AT);
            committed(&store, "v1.ProposalPartAnswered", yes).await;

            assert_eq!(passed(&store), Vec::new());
            let standing = held(&store);
            for unit in &of_list {
                let work = standing.plan.unit(unit).unwrap();
                assert_eq!(work.bolt, Some(id(0xb1)));
                assert_eq!(work.state, UnitState::Queued);
            }
            assert!(standing.proposal(&id(0xa1)).unwrap().waits());
            let waits = standing.proposed(&id(0xa1), 1).unwrap();
            let bolts: Vec<&String> = waits.bolts.iter().map(|bolt| &bolt.bolt).collect();
            assert_eq!(bolts, [&id(0xb2), &id(0xb3)]);
            assert_eq!(waits.units.len(), 4);
            for unit in &waits.units {
                assert!(standing.plan.unit(&unit.id).is_none());
            }
        });
    }

    /// The log of the waiting proposal [`THREE`] of three bolts with two units
    /// each.
    fn of_three() -> Vec<(&'static str, Value)> {
        let bolts = [0xb1, 0xb2, 0xb3].map(|bolt: u8| {
            json!({
                "bolt": id(bolt), "repository": ROLLWAY, "name": format!("bolt-{bolt:x}"),
                "goal": "It holds.", "new": true,
            })
        });
        let units = of_bolts(&[0xb1, 0xb2, 0xb3])
            .into_iter()
            .map(|(one, bolt)| {
                let mut unit = unit(&id(one), &id(bolt), &format!("unit-{one:x}"), &[]);
                unit["does"] = json!("add");
                unit
            });
        let mut made = proposal_made(&id(THREE), &id(0xb1), &[]);
        made["bolts"] = json!(bolts);
        made["units"] = json!(units.collect::<Vec<Value>>());
        vec![("v1.ProposalMade", made)]
    }

    /// The proposal of three bolts.
    const THREE: u8 = 0xa1;

    /// The units of `bolts`, each with its bolt.
    fn of_bolts(bolts: &[u8]) -> Vec<(u8, u8)> {
        let units = bolts.iter().map(|bolt| (2 * (bolt - 0xb0), *bolt));
        let units = units.flat_map(|(last, bolt)| [(last - 1, bolt), (last, bolt)]);
        units.map(|(unit, bolt)| (0xc0 + unit, bolt)).collect()
    }

    /// The answer `answer` of the part of `owner` of [`THREE`] for `bolts`, at `at`.
    fn of_three_answered(
        owner: Option<&str>,
        answer: &str,
        bolts: &[u8],
        at: &str,
    ) -> (&'static str, Value) {
        let named = of_bolts(bolts).into_iter();
        let named = named.map(|(unit, _)| json!({"unit": id(unit), "claims": [CLAIM]}));
        let named = json!(named.collect::<Vec<Value>>());
        let args = part_answered(&id(THREE), owner, answer, 0, named, "", at);
        ("v1.ProposalPartAnswered", args)
    }

    /// Each unit of the store that the proposal [`THREE`] made, with when it entered the
    /// plan.
    fn entered(store: &OpenStore) -> Vec<(String, String)> {
        let units = rows(store, "units").into_iter();
        let units = units.map(|row| {
            assert_eq!(row["proposal"], json!(id(THREE)));
            let text = |name: &str| row[name].as_str().unwrap_or_default().to_owned();
            (text("unit"), text("entered"))
        });
        units.collect()
    }

    /// A yes for one bolt of three, then one for the other two: after each the tables
    /// give what the rules give, and each bolt and unit has its proposal and the time of
    /// the yes that made it work.
    #[test]
    fn one_bolt_of_three_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let later = "2026-12-12T11:00:00.000Z";
            let mut log = of_three();
            log.push(of_three_answered(None, "approved", &[0xb1], AT));
            for (name, args) in &log {
                committed(&store, name, args.clone()).await;
            }
            let standing = held(&store);
            assert_eq!(standing, judged(&log));
            assert!(standing.proposals[0].waits());
            assert_eq!(standing.proposals[0].settled.len(), 1);
            let of_first = [(id(0xc1), AT.to_owned()), (id(0xc2), AT.to_owned())];
            assert_eq!(entered(&store), of_first);

            log.push(of_three_answered(None, "approved", &[0xb2, 0xb3], later));
            let (name, args) = &log[2];
            committed(&store, name, args.clone()).await;
            assert_eq!(passed(&store), Vec::new());
            let standing = held(&store);
            assert_eq!(standing, judged(&log));
            assert_eq!(standing.proposals[0].state, ProposalState::Approved);
            let of_last = [0xc3, 0xc4, 0xc5, 0xc6].map(|unit| (id(unit), later.to_owned()));
            assert_eq!(entered(&store), [&of_first[..], &of_last[..]].concat());
            let bolts = rows(&store, "bolts");
            assert_eq!(bolts.len(), 3);
            assert!(bolts.iter().all(|row| row["proposal"] == json!(id(THREE))));
            let kept = rows(&store, "part_answers");
            let kept: Vec<&Value> = kept.iter().map(|row| &row["kept"]).collect();
            assert_eq!(kept, [&json!(0), &json!(1)]);
        });
    }

    /// A send back of one part, then its yes for one bolt: both stand, in the rules, in
    /// the tables and in the log's answers, until a yes for the rest.
    #[test]
    fn a_send_back_beside_a_later_yes() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let mut log = of_three();
            log.push(of_three_answered(None, "sent-back", &[], AT));
            log.push(of_three_answered(None, "approved", &[0xb1], AT));
            log.push(of_three_answered(None, "approved", &[0xb2], AT));
            let kept = |store: &OpenStore| -> Vec<(i64, String)> {
                let rows = rows(store, "part_answers").into_iter();
                let kept = rows.filter(|row| row["kept"] == 1);
                kept.map(|row| {
                    let answer = row["answer"].as_str().unwrap().to_owned();
                    (row["number"].as_i64().unwrap(), answer)
                })
                .collect()
            };
            for (name, args) in &log {
                committed(&store, name, args.clone()).await;
            }
            let standing = held(&store);
            assert_eq!(standing, judged(&log));
            let both = [(2, "sent-back".to_owned()), (4, "approved".to_owned())];
            assert_eq!(kept(&store), both);

            log.push(of_three_answered(None, "approved", &[0xb3], AT));
            let (name, args) = &log[4];
            committed(&store, name, args.clone()).await;
            assert_eq!(held(&store), judged(&log));
            assert_eq!(kept(&store), [(5, "approved".to_owned())]);
            assert_eq!(passed(&store), Vec::new());
        });
    }

    /// The events that make the bolt `bolt` of `ROLLWAY` with the queued
    /// unit `unit`, by a proposal and its yes.
    fn a_bolt_with_a_unit(proposal: &str, bolt: &str, unit_id: &str) -> Vec<(&'static str, Value)> {
        vec![
            (
                "v1.ProposalMade",
                proposal_made(proposal, bolt, &[unit(unit_id, bolt, "the-unit", &[])]),
            ),
            (
                "v1.ProposalAnswered",
                json!({
                    "proposal": proposal,
                    "answer": "approved",
                    "changes": 0,
                    "units": [{"unit": unit_id, "claims": [CLAIM]}],
                    "notes": "",
                    "signature": SIGNATURE,
                    "at": AT,
                }),
            ),
        ]
    }

    /// A milestone made, its target in words ended and the milestone reached:
    /// the tables give its place, its state, the word with its signature and
    /// its time, and the targets that it was reached with. The read of the
    /// times gives both, and none of a milestone that is open.
    #[test]
    fn a_milestone_reached_reads_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (milestone, word, spot) = (id(0xd1), id(0xe1), id(0xe2));
            let in_words = json!({
                "type": "words", "id": word, "words": "The address is confirmed.",
                "by": "member-7f3a",
            });
            let on = |claim: &str| {
                json!({
                    "type": "channel", "id": spot, "claim": claim, "repository": ROLLWAY,
                    "component": "rollway", "channel": "stable",
                })
            };
            let hash = rollway_rules::signed::milestones_hash;
            let made = json!({
                "milestones_hash": hash(&Standing::default()),
                "changes": [{"act": "make", "after": null, "milestone": {
                    "milestone": milestone, "name": "the-plan-is-kept", "says": "It is kept.",
                    "targets": [in_words, on(CLAIM)],
                }}],
                "signature": SIGNATURE,
                "at": AT,
            });
            committed(&store, "v1.MilestonesChanged", made).await;
            let ended = json!({
                "milestone": milestone, "target": word, "milestones_hash": hash(&held(&store)),
                "words": "It is.", "signature": SIGNATURE, "at": AT,
            });
            committed(&store, "v1.MilestoneTargetEnded", ended).await;
            let times = || milestone_times(|sql, binds| query(&store, sql, binds)).unwrap();
            let mut expected = MilestoneTimes::default();
            let of_word = (milestone.clone(), word.clone());
            expected.ended.insert(of_word, AT.to_owned());
            assert_eq!(times(), expected);
            let newer = [in_words, on("rollway-keeps-the-plan@ba9876543210")];
            let reached = json!({"milestone": milestone, "targets": newer, "at": AT});
            committed(&store, "v1.MilestoneReached", reached).await;
            expected.reached.insert(milestone.clone(), AT.to_owned());
            assert_eq!(times(), expected);

            let held_rows = rows(&store, "milestones");
            assert_eq!(held_rows.len(), 1, "{held_rows:?}");
            assert_eq!(held_rows[0]["position"], 0);
            assert_eq!(held_rows[0]["state"], "reached");
            let reached_with = held_rows[0]["reached"].as_str().unwrap();
            let reached_with: Value = serde_json::from_str(reached_with).unwrap();
            assert_eq!(reached_with, json!(newer));
            assert_eq!(held_rows[0]["reached_at"], AT);
            assert_eq!(
                rows(&store, "milestone_ends"),
                [
                    json!({"milestone": milestone, "target": word, "words": "It is.", "signature": SIGNATURE, "at": AT})
                ]
            );
            let standing = held(&store);
            assert!(standing.milestones[0].ended.contains(&word));
            assert_eq!(json!(standing.milestones[0].targets[1]), on(CLAIM));
            assert_eq!(passed(&store), Vec::new());
        });
    }

    /// An open bolt set manual by `member-7f3a`, then approved at one head
    /// by `member-7f3a` and at the same head by `member-91c2`: the tables
    /// give the bolt manual, set by `member-7f3a` at the policy's time, and
    /// both approvals in the store's order, each with its artifact, its
    /// approver, its time and its signature.
    #[test]
    fn a_policy_and_two_approvals_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (bolt, head) = (id(0xb1), "4e1f0a29c0de".repeat(3) + "4e1f");
            let (set, first, second) = (
                "2026-12-12T09:00:00Z",
                "2026-12-12T09:30:00Z",
                "2026-12-12T09:40:00Z",
            );
            let mut events = a_bolt_with_a_unit(&id(0xa1), &bolt, &id(0xc1));
            events.extend([
                (
                    "v1.BoltPolicySet",
                    json!({"bolt": bolt, "policy": "manual", "by": "member-7f3a", "at": set}),
                ),
                (
                    "v1.BoltApproved",
                    json!({"bolt": bolt, "artifact": head, "approver": "member-7f3a", "at": first, "signature": SIGNATURE}),
                ),
                (
                    "v1.BoltApproved",
                    json!({"bolt": bolt, "artifact": head, "approver": "member-91c2", "at": second, "signature": SIGNATURE}),
                ),
            ]);
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }

            let bolts = rows(&store, "bolts");
            assert_eq!(bolts.len(), 1, "{bolts:?}");
            assert_eq!(bolts[0]["policy"], "manual");
            assert_eq!(bolts[0]["policy_by"], "member-7f3a");
            assert_eq!(bolts[0]["policy_at"], set);
            assert_eq!(
                rows(&store, "bolt_approvals"),
                [
                    json!({"bolt": bolt, "number": 4, "artifact": head, "approver": "member-7f3a", "at": first, "signature": SIGNATURE}),
                    json!({"bolt": bolt, "number": 5, "artifact": head, "approver": "member-91c2", "at": second, "signature": SIGNATURE}),
                ]
            );
            let standing = held(&store);
            assert_eq!(standing, judged(&events));
            assert_eq!(standing.plan.bolts[0].policy, Some(Policy::Manual));
            let approvers: Vec<&str> = standing.plan.bolts[0]
                .approvals
                .iter()
                .map(|approval| approval.approver.as_str())
                .collect();
            assert_eq!(approvers, ["member-7f3a", "member-91c2"]);
            assert_eq!(passed(&store), Vec::new());
        });
    }

    /// A queued unit started by a `v1.UnitStarted` and merged by a
    /// `v1.UnitMerged`: the tables give the unit merged with its place, branch
    /// and revision.
    #[test]
    fn a_unit_run() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (bolt, unit_id) = (id(0xb1), id(0xc1));
            let revision = "a".repeat(40);
            let mut events = a_bolt_with_a_unit(&id(0xa1), &bolt, &unit_id);
            events.extend([
                (
                    "v1.UnitStarted",
                    json!({"unit": unit_id, "place": PLACE, "branch": "unit/the-unit", "at": AT, "seq": 20}),
                ),
                (
                    "v1.UnitMerged",
                    json!({"unit": unit_id, "branch": format!("bolt/bolt-{bolt}"), "revision": revision, "at": AT, "seq": 21}),
                ),
            ]);
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }
            assert_eq!(held(&store), judged(&events));
            assert_eq!(passed(&store), Vec::new());
            let units = rows(&store, "units");
            assert_eq!(units.len(), 1, "{units:?}");
            assert_eq!(units[0]["state"], "merged");
            assert_eq!(units[0]["place"], PLACE);
            assert_eq!(units[0]["branch"], "unit/the-unit");
            assert_eq!(units[0]["revision"], json!(revision));
        });
    }

    /// The start of the try number `attempt` of the unit `unit` by the launch
    /// `launch`, from the branch of `a_bolt_with_a_unit`'s bolt `bolt`.
    fn try_started(unit: &str, launch: &str, attempt: u64, bolt: &str) -> (&'static str, Value) {
        let args = json!({
            "work": {"type": "unit", "id": unit}, "launch": launch, "attempt": attempt,
            "branch": format!("bolt/bolt-{bolt}"), "at": AT,
        });
        ("v1.WorkAttemptStarted", args)
    }

    /// A unit started by its launch and merged has that launch and no place.
    /// One whose try was dropped and is tried again has the try with its
    /// launch and its branch, and its next start names the next launch.
    #[test]
    fn a_units_try_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (bolt, unit_id) = (id(0xb1), id(0xc1));
            let [first, second] = [1, 2].map(|n: u8| format!("lch-{}", id(n)));
            let branch = format!("bolt/bolt-{bolt}");
            let revision = "a".repeat(40);
            let mut events = a_bolt_with_a_unit(&id(0xa1), &bolt, &unit_id);
            events.extend([
                try_started(&unit_id, &first, 1, &bolt),
                (
                    "v1.WorkAttemptFinished",
                    json!({
                        "work": {"type": "unit", "id": unit_id}, "launch": first,
                        "outcome": "dropped", "words": "Not this way.", "head": null,
                        "branch": null, "revision": null, "seq": 21, "at": AT,
                    }),
                ),
                (
                    "v1.WorkRetryRequested",
                    json!({
                        "work": {"type": "unit", "id": unit_id}, "launch": first,
                        "words": "Read the log.", "member": null, "place": PLACE,
                        "request_number": null, "at": "2026-12-12T12:00:00Z",
                    }),
                ),
            ]);
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }
            assert_eq!(held(&store), judged(&events));
            assert_eq!(rows(&store, "units")[0]["state"], "queued");
            assert_eq!(
                rows(&store, "unit_tries"),
                [json!({
                    "unit": unit_id, "number": 1, "launch": first, "outcome": "dropped",
                    "words": "Not this way.", "head": null, "asked": "Read the log.",
                    "asked_member": null, "asked_place": PLACE,
                    "place": null, "branch": branch, "retried": "2026-12-12T12:00:00Z",
                })]
            );

            let more = [
                try_started(&unit_id, &second, 2, &bolt),
                (
                    "v1.UnitMerged",
                    json!({"unit": unit_id, "branch": branch, "revision": revision, "at": AT, "seq": 31}),
                ),
            ];
            for (name, args) in &more {
                committed(&store, name, args.clone()).await;
            }
            events.extend(more);
            assert_eq!(held(&store), judged(&events));
            assert_eq!(passed(&store), Vec::new());
            let units = rows(&store, "units");
            assert_eq!(units[0]["state"], "merged");
            assert_eq!(units[0]["launch"], json!(second));
            assert_eq!(units[0]["place"], Value::Null);
            assert_eq!(units[0]["branch"], json!(branch));
            assert_eq!(units[0]["revision"], json!(revision));
        });
    }

    /// The start of the try number `attempt` of the bolt `bolt` by the launch
    /// `launch`, from `base`.
    fn bolt_started(bolt: &str, launch: &str, attempt: u64, base: &str) -> (&'static str, Value) {
        let args = json!({
            "work": {"type": "bolt", "id": bolt}, "launch": launch, "attempt": attempt,
            "branch": base, "at": AT,
        });
        ("v1.WorkAttemptStarted", args)
    }

    /// A bolt started by its launch, whose place is dropped, and that a member
    /// tries again: its row names the launch and the base of its last start,
    /// and says whether that try goes on. Its close alone sets its branch.
    #[test]
    fn a_bolts_start_read_back() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (bolt, unit_id) = (id(0xb1), id(0xc1));
            let [first, second] = [1, 2].map(|n: u8| format!("lch-{}", id(n)));
            let mut events = a_bolt_with_a_unit(&id(0xa1), &bolt, &unit_id);
            let work = json!({"type": "bolt", "id": bolt});
            let ended = (
                "v1.WorkAttemptFinished",
                json!({
                    "work": work, "launch": first, "outcome": "dropped",
                    "words": "Not this way.", "head": null, "branch": null,
                    "revision": null, "seq": 21, "at": AT,
                }),
            );
            let retry = (
                "v1.WorkRetryRequested",
                json!({
                    "work": work, "launch": first, "words": null, "member": "member-7f3a",
                    "place": null, "request_number": null, "at": AT,
                }),
            );
            // What the bolt's row says after each: whether it has started and
            // came back, and its last start's launch and base.
            let steps = [
                (None, (0, 0), None),
                (
                    Some(bolt_started(&bolt, &first, 1, "main")),
                    (1, 0),
                    Some((&first, "main")),
                ),
                (Some(ended), (0, 1), Some((&first, "main"))),
                (Some(retry), (0, 0), Some((&first, "main"))),
                (
                    Some(bolt_started(&bolt, &second, 2, "trunk")),
                    (1, 0),
                    Some((&second, "trunk")),
                ),
            ];
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }
            for (event, (started, came_back), start) in steps {
                if let Some((name, args)) = event {
                    committed(&store, name, args.clone()).await;
                    events.push((name, args));
                }
                assert_eq!(held(&store), judged(&events));
                let row = &rows(&store, "bolts")[0];
                assert_eq!(
                    (&row["started"], &row["came_back"]),
                    (&json!(started), &json!(came_back))
                );
                let (launch, base) = start.unzip();
                assert_eq!(
                    (&row["launch"], &row["base"]),
                    (&json!(launch), &json!(base))
                );
                assert_eq!(row["branch"], Value::Null);
            }
            let tries = rows(&store, "bolt_tries");
            assert_eq!(tries.len(), 1, "{tries:?}");
            assert_eq!(tries[0]["launch"], json!(first));
            assert_eq!(passed(&store), Vec::new());
        });
    }

    /// Two starts of one bolt's first try, as two hosts write them: the tables
    /// hold the first, and the second is passed over under the bolt's id.
    #[test]
    fn a_second_start_of_a_bolts_try_is_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (bolt, unit_id) = (id(0xb1), id(0xc1));
            let launch = format!("lch-{}", id(1));
            let mut events = a_bolt_with_a_unit(&id(0xa1), &bolt, &unit_id);
            events.push(bolt_started(&bolt, &launch, 1, "main"));
            events.push(bolt_started(&bolt, &launch, 1, "trunk"));
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }
            let row = &rows(&store, "bolts")[0];
            assert_eq!(row["started"], 1);
            assert_eq!(
                (&row["launch"], &row["base"]),
                (&json!(launch), &json!("main"))
            );
            let [over] = &passed(&store)[..] else {
                panic!("{:?}", passed(&store))
            };
            assert_eq!(over.event, "v1.WorkAttemptStarted");
            assert_eq!(over.rule, "launch-not-last");
            assert_eq!(over.bolt, Some(bolt));
            assert_eq!((&over.unit, &over.place), (&None, &None));
        });
    }

    /// The same start again is refused, since the unit runs: it is passed
    /// over under the unit's id, and the unit keeps its launch.
    #[test]
    fn a_start_that_the_rules_refuse_is_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (bolt, unit_id) = (id(0xb1), id(0xc1));
            let [first, second] = [1, 2].map(|n: u8| format!("lch-{}", id(n)));
            let mut events = a_bolt_with_a_unit(&id(0xa1), &bolt, &unit_id);
            events.push(try_started(&unit_id, &first, 1, &bolt));
            events.push(try_started(&unit_id, &second, 1, &bolt));
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }
            assert_eq!(rows(&store, "units")[0]["launch"], json!(first));
            let [over] = &passed(&store)[..] else {
                panic!("{:?}", passed(&store))
            };
            assert_eq!(over.event, "v1.WorkAttemptStarted");
            assert_eq!(over.rule, "unit-not-queued");
            assert_eq!(over.unit, Some(unit_id));
            assert_eq!((&over.bolt, &over.place), (&None, &None));
        });
    }

    /// Two proposals for one repository in the store's order, each made at
    /// one head on its own host, the second under another client id: the
    /// tables hold the first, waiting, and no row of the second, which
    /// `passed_over` holds under `repository-waits`, with the client id of
    /// the second host's copy, the second proposal's id and its place.
    #[test]
    fn two_hosts_propose_for_one_repository() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (one, two) = (id(0xa1), id(0xa2));
            let first = proposal_made(&one, &id(0xb1), &[unit(&id(0xc1), &id(0xb1), "one", &[])]);
            let mut second =
                proposal_made(&two, &id(0xb2), &[unit(&id(0xc2), &id(0xb2), "two", &[])]);
            let place = "5e884898da28047151d0e56f8dc62927";
            second["place"] = json!(place);
            committed(&store, "v1.ProposalMade", first).await;
            let this = store.client_id().to_string();
            assert_ne!(this, OTHER);
            let store = on_host(&kit, store, OTHER).await;
            committed(&store, "v1.ProposalMade", second).await;

            let standing = held(&store);
            assert_eq!(standing.proposals.len(), 1, "{standing:?}");
            assert_eq!(standing.proposals[0].proposal, one);
            assert!(standing.proposals[0].waits());
            for table in [
                "proposals",
                "proposal_bolts",
                "proposal_units",
                "proposal_reasons",
            ] {
                for row in rows(&store, table) {
                    assert_eq!(row["proposal"], json!(one), "{table}: {row}");
                }
            }
            let over = passed(&store);
            assert_eq!(over.len(), 1, "{over:?}");
            assert_eq!(over[0].number, 2);
            assert_eq!(over[0].event, "v1.ProposalMade");
            assert_eq!(
                Value::String(over[0].rule.clone()),
                serde_json::to_value(Rule::RepositoryWaits).unwrap()
            );
            assert_eq!(over[0].rule, "repository-waits");
            assert!(over[0].words.contains(&one), "{}", over[0].words);
            assert_eq!(
                over[0],
                PassedOver {
                    number: 2,
                    event: "v1.ProposalMade".into(),
                    rule: "repository-waits".into(),
                    words: over[0].words.clone(),
                    client: OTHER.into(),
                    proposal: Some(two.clone()),
                    place: Some(place.into()),
                    ..PassedOver::default()
                }
            );
            assert_eq!(logged(&store), ["v1.ProposalMade", "v1.ProposalMade"]);
        });
    }

    /// A log of an older build, whose rules took a wait on a unit that merged
    /// into another open bolt: one such unit came by a proposal and ran, and
    /// one was added alone. The store opens. The first proposal, its yes and
    /// all that its unit did are passed over, and so is the unit added, each
    /// named with its rule. The tables hold neither unit, and every other
    /// event stands, those after them too.
    #[test]
    fn an_older_wait_on_a_merge_into_another_open_bolt_is_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let (one, two, three) = (id(0xa1), id(0xa2), id(0xa3));
            let (base, other, third) = (id(0xb1), id(0xb2), id(0xb3));
            let (merged, waits, stays, added) = (id(0xc1), id(0xc2), id(0xc3), id(0xc4));
            let starts = |unit: &str| json!({"unit": unit, "place": PLACE, "branch": "unit/the-unit", "at": AT, "seq": 20});
            let merges = |unit: &str| {
                json!({
                    "unit": unit, "branch": "bolt/the-bolt", "revision": "a".repeat(40), "at": AT,
                    "seq": 21,
                })
            };
            let mut events = a_bolt_with_a_unit(&one, &base, &merged);
            events.extend([
                ("v1.UnitStarted", starts(&merged)),
                ("v1.UnitMerged", merges(&merged)),
            ]);
            let mut old = a_bolt_with_a_unit(&two, &other, &waits);
            old[0].1["units"][0]["waits"] = json!([{"type": "merged", "unit": merged}]);
            events.extend(old);
            events.extend([
                ("v1.UnitStarted", starts(&waits)),
                ("v1.UnitMerged", merges(&waits)),
            ]);
            events.extend(a_bolt_with_a_unit(&three, &third, &stays));
            events.extend([
                (
                    "v1.UnitAdded",
                    json!({
                        "unit": unit(&added, &third, "added", &[&merged]),
                        "signature": SIGNATURE,
                        "at": AT,
                    }),
                ),
                (
                    "v1.BoltPolicySet",
                    json!({"bolt": base, "policy": "manual", "by": "member-7f3a", "at": AT}),
                ),
            ]);
            for (name, args) in &events {
                committed(&store, name, args.clone()).await;
            }

            store.shut().await.unwrap();
            drop(store);
            let store = opened(&kit).await;
            let standing = held(&store);
            assert_eq!(standing, judged(&events));
            let units = standing.plan.units.iter();
            let units: Vec<_> = units.map(|unit| unit.id.as_str()).collect();
            assert_eq!(units, [merged.as_str(), stays.as_str()]);
            let policy = standing.plan.bolt(&base).unwrap().policy;
            assert_eq!(policy, Some(Policy::Manual));
            assert!(standing.plan.bolt(&other).is_none());
            let over = passed(&store);
            let over: Vec<_> = over
                .iter()
                .map(|over| (over.number, over.event.as_str(), over.rule.as_str()))
                .collect();
            assert_eq!(
                over,
                [
                    (5, "v1.ProposalMade", "wait-across-bolts"),
                    (6, "v1.ProposalAnswered", "proposal-unknown"),
                    (7, "v1.UnitStarted", "unit-unknown"),
                    (8, "v1.UnitMerged", "unit-unknown"),
                    (11, "v1.UnitAdded", "wait-across-bolts"),
                ]
            );
        });
    }

    /// An open bolt set manual by a member on one host and again by a member
    /// on another, and a waiting proposal changed by a change numbered 1 on
    /// each host, each signed: `passed_over` holds the second policy under
    /// `bolt-manual`, with its bolt, its member and no place, and the second
    /// change under `change-out-of-order`, with its proposal, its signature
    /// and no place, each with the client id of the copy that committed it.
    #[test]
    fn what_an_event_passed_over_names() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let this = store.client_id().to_string();
            let (approved, waiting) = (id(0xa1), id(0xa2));
            let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
            let made = proposal_made(&approved, &bolt, &[unit(&first, &bolt, "one", &[])]);
            committed(&store, "v1.ProposalMade", made).await;
            let answer = json!({
                "proposal": approved,
                "answer": "approved",
                "changes": 0,
                "units": [{"unit": first, "claims": [CLAIM]}],
                "notes": "",
                "signature": SIGNATURE,
                "at": AT,
            });
            committed(&store, "v1.ProposalAnswered", answer).await;
            let next = proposal_made(&waiting, &id(0xb2), &[unit(&second, &id(0xb2), "two", &[])]);
            committed(&store, "v1.ProposalMade", next).await;
            let policy = |by: &str| json!({"bolt": bolt, "policy": "manual", "by": by, "at": AT});
            let change = |points: u32| {
                json!({
                    "proposal": waiting,
                    "number": 1,
                    "change": {"act": "points", "unit": second, "points": points},
                    "place": null,
                    "signature": SIGNATURE,
                    "at": AT,
                })
            };
            committed(&store, "v1.BoltPolicySet", policy("m1")).await;
            let store = on_host(&kit, store, OTHER).await;
            committed(&store, "v1.ProposalChanged", change(5)).await;
            committed(&store, "v1.BoltPolicySet", policy("m2")).await;
            let store = on_host(&kit, store, &this).await;
            committed(&store, "v1.ProposalChanged", change(8)).await;

            let over = passed(&store);
            assert_eq!(over.len(), 2, "{over:?}");
            assert_eq!(
                over[0],
                PassedOver {
                    number: 6,
                    event: "v1.BoltPolicySet".into(),
                    rule: "bolt-manual".into(),
                    words: over[0].words.clone(),
                    client: OTHER.into(),
                    bolt: Some(bolt.clone()),
                    member: Some("m2".into()),
                    ..PassedOver::default()
                }
            );
            assert!(over[0].words.contains(&bolt), "{}", over[0].words);
            assert_eq!(
                over[1],
                PassedOver {
                    number: 7,
                    event: "v1.ProposalChanged".into(),
                    rule: "change-out-of-order".into(),
                    words: over[1].words.clone(),
                    client: this.clone(),
                    proposal: Some(waiting.clone()),
                    signature: Some(SIGNATURE.into()),
                    ..PassedOver::default()
                }
            );
            assert!(over[1].words.contains(&waiting), "{}", over[1].words);
            let standing = held(&store);
            let set = standing.plan.bolt(&bolt).unwrap().policy;
            assert_eq!(set, Some(Policy::Manual));
            assert_eq!(standing.proposal(&waiting).unwrap().changes.len(), 1);
        });
    }

    /// An event whose arguments the rules cannot read names each column
    /// whose argument is text, and an event that is no act names none.
    #[test]
    fn what_an_event_that_does_not_read_names() {
        let named = |name: &str, args: Value| materialize::named(name, &args);
        assert_eq!(
            named(
                "v1.UnitAdded",
                json!({"unit": {"id": 7, "bolt": "b"}, "signature": "s"})
            ),
            [
                SqlValue::Null,
                SqlValue::Text("b".into()),
                SqlValue::Null,
                SqlValue::Null,
                SqlValue::Null,
                SqlValue::Text("s".into()),
            ]
        );
        assert_eq!(
            named("v1.Unknown", json!({"proposal": "p"})),
            vec![SqlValue::Null; 6]
        );
    }

    /// Each event of the generated list of names of a version that the store
    /// speaks, by each example of its schema: it names each proposal, bolt,
    /// unit, place and signature that the example gives as text, and as its
    /// member who took the act, the text of `by` or `approver`, or a retry's
    /// `member`. So an event that a new version adds, or a renamed one,
    /// fails here until it is named
    /// (a-reader-names-each-event-by-its-stores-generated-definition).
    #[test]
    fn what_each_event_of_the_definition_names() {
        let spoken = |name: &&&str| {
            SPOKEN
                .iter()
                .any(|version| name.starts_with(&format!("v{version}.")))
        };
        for name in events::NAMES.iter().filter(spoken) {
            let (version, event) = name.split_once('.').unwrap();
            let path = crate::check::schema()
                .unwrap_or_else(|why| panic!("{why}"))
                .join(version)
                .join(format!("{event}.schema.json"));
            let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            let examples = file["examples"].as_array().unwrap();
            assert!(!examples.is_empty(), "{name} gives no example");
            // The store never judges an event that is no act, so it never
            // passes one over.
            if rollway_rules::Act::from_event(name, examples[0].clone()).is_err() {
                continue;
            }
            // The member whom an owner's event names took no act.
            let member: &[&str] = if *name == v1::WorkRetryRequested::NAME {
                &["/member"]
            } else {
                &["/by", "/approver"]
            };
            for example in examples {
                let given = |pointers: &[&str]| {
                    pointers
                        .iter()
                        .find_map(|pointer| example.pointer(pointer).and_then(Value::as_str))
                        .map_or(SqlValue::Null, |text| SqlValue::Text(text.into()))
                };
                let work = |kind: &str| match example.pointer("/work/type") {
                    Some(held) if held == kind => "/work/id",
                    _ => "/work/none",
                };
                assert_eq!(
                    materialize::named(name, example),
                    [
                        given(&["/proposal"]),
                        given(&["/bolt", "/unit/bolt", work("bolt")]),
                        given(&["/unit", "/unit/id", work("unit")]),
                        given(&["/place"]),
                        given(member),
                        given(&["/signature"]),
                    ],
                    "{name}"
                );
            }
        }
    }

    /// The arguments of `v1.ElaborationProposed` of `elaboration` for
    /// `intent`, of the kind `research`, from the place `PLACE`.
    fn elaboration_proposed(elaboration: &str, intents: &[&str]) -> Value {
        json!({
            "elaboration": elaboration,
            "subject": "Which acts a member signs",
            "intents": intents,
            "kind": "research",
            "based_on": [],
            "place": PLACE,
            "at": AT,
        })
    }

    /// An elaboration proposed beside a waiting proposal, and
    /// a member's yes to it with notes: the table holds one row, the
    /// elaboration approved with its subject, its two intents, its kind, its place, when it
    /// was proposed, the notes, the signature and when it was answered, and
    /// the rows of the plan and the proposals are as the proposal left them.
    #[test]
    fn an_elaboration_read_back_as_written() {
        kit::run(Setup::default(), |kit| async move {
            let store = opened(&kit).await;
            let made = proposal_made(
                &id(0xa1),
                &id(0xb1),
                &[unit(&id(0xc1), &id(0xb1), "one", &[])],
            );
            committed(&store, "v1.ProposalMade", made.clone()).await;
            let before: Vec<(String, Vec<Value>)> = every_row(&store)
                .into_iter()
                .filter(|(table, _)| table != "next_elaborations")
                .collect();

            let elaboration = id(0xe1);
            let intents = [
                "members-sign-every-act@5e6f7a8b9c0d",
                "a-drive-trusts-its-acts@0a1b2c3d4e5f",
            ];
            let answered = "2026-12-10T10:05:00Z";
            let events = [
                ("v1.ProposalMade", made),
                (
                    "v1.ElaborationProposed",
                    elaboration_proposed(&elaboration, &intents),
                ),
                (
                    "v1.ElaborationAnswered",
                    json!({
                        "elaboration": elaboration,
                        "answer": "approved",
                        "notes": "Run it as research.",
                        "signature": SIGNATURE,
                        "at": answered,
                    }),
                ),
            ];
            for (name, args) in &events[1..] {
                committed(&store, name, args.clone()).await;
            }

            let standing = held(&store);
            assert_eq!(standing, judged(&events));
            assert!(standing.elaborations[0].yes.is_some());
            assert_eq!(
                rows(&store, "next_elaborations"),
                [json!({
                    "elaboration": elaboration,
                    "subject": "Which acts a member signs",
                    "intents": json!(intents).to_string(),
                    "kind": "research",
                    "based_on": "[]",
                    "place": PLACE,
                    "state": "approved",
                    "last_event": 3,
                    "yes": standing.elaborations[0].yes,
                    "host": null,
                    "signals": "[]",
                    "launch": null,
                    "ended": null,
                    "at": AT,
                    "notes": "Run it as research.",
                    "signature": SIGNATURE,
                    "answered": answered,
                    "ran_in": null,
                    "started": null,
                    "closed": null,
                })]
            );
            let after: Vec<(String, Vec<Value>)> = every_row(&store)
                .into_iter()
                .filter(|(table, _)| table != "next_elaborations")
                .collect();
            assert_eq!(after, before);
            assert!(standing.proposals[0].waits());
            assert_eq!(passed(&store), Vec::new());
            assert_eq!(
                logged(&store),
                [
                    "v1.ProposalMade",
                    "v1.ElaborationProposed",
                    "v1.ElaborationAnswered"
                ]
            );
        });
    }

    /// A change of a place, one that a member signed and one of neither: the
    /// proposal's columns say so of each by its number, and those of a
    /// proposal with no change say nothing.
    #[test]
    fn the_columns_give_who_made_each_change() {
        kit::run(Setup::default(), |kit| async move {
            let (first, other) = (id(0xa1), id(0xa2));
            let store = opened(&kit).await;
            let made = proposal_made(&first, &id(1), &[unit(&id(2), &id(1), "first", &[])]);
            committed(&store, "v1.ProposalMade", made).await;
            let mut made = proposal_made(&other, &id(3), &[]);
            made["repositories"] = json!(["boomdrivedev/flume"]);
            made["bolts"][0]["repository"] = json!("boomdrivedev/flume");
            committed(&store, "v1.ProposalMade", made).await;
            let makers = [(Some(PLACE), None), (None, Some(SIGNATURE)), (None, None)];
            for (number, (place, signature)) in (1..).zip(makers) {
                let change = json!({
                    "proposal": first,
                    "number": number,
                    "change": {"act": "points", "unit": id(2), "points": 5},
                    "place": place,
                    "signature": signature,
                    "at": AT,
                });
                committed(&store, "v1.ProposalChanged", change).await;
            }
            let columns = proposal_columns(|sql, binds| query(&store, sql, binds)).unwrap();
            let [first, other] = &columns[..] else {
                panic!("{columns:?}");
            };
            let maker = |number, place: Option<&str>, signed| ChangeMaker {
                number,
                place: place.map(str::to_owned),
                signed,
            };
            assert_eq!(
                first.makers,
                [
                    maker(1, Some(PLACE), false),
                    maker(2, None, true),
                    maker(3, None, false),
                ]
            );
            assert_eq!(other.makers, []);
        });
    }

    /// Two elaborations of one name under one intent in the store's order, the
    /// second at another version and committed under another client id, as a
    /// second host's copy gives it: the table holds the first, waiting, and
    /// no row of the second, which `passed_over` holds under
    /// `elaboration-name-taken`.
    #[test]
    fn two_hosts_propose_for_one_intent() {
        kit::run(Setup::default(), |kit| async move {
            let (first, second) = (id(0xe1), id(0xe2));
            let store = opened(&kit).await;
            committed(
                &store,
                "v1.ElaborationProposed",
                elaboration_proposed(&first, &["members-sign-every-act@5e6f7a8b9c0d"]),
            )
            .await;
            let (folder, client) = (store.folder().to_path_buf(), store.client_id().to_owned());
            store.shut().await.unwrap();
            std::fs::write(
                folder.join(weir_resident::store::CLIENT_ID),
                "0123456789abcdef0123456789abcdef\n",
            )
            .unwrap();

            let store = opened(&kit).await;
            assert_ne!(store.client_id(), client);
            committed(
                &store,
                "v1.ElaborationProposed",
                elaboration_proposed(&second, &["members-sign-every-act@0a1b2c3d4e5f"]),
            )
            .await;

            let held_rows = rows(&store, "next_elaborations");
            assert_eq!(held_rows.len(), 1, "{held_rows:?}");
            assert_eq!(held_rows[0]["elaboration"], json!(first));
            assert_eq!(held_rows[0]["state"], "waiting");
            let over = passed(&store);
            assert_eq!(over.len(), 1, "{over:?}");
            assert_eq!(over[0].number, 2);
            assert_eq!(over[0].event, "v1.ElaborationProposed");
            assert_eq!(over[0].rule, "elaboration-name-taken");
            assert!(over[0].words.contains(&first), "{}", over[0].words);
            assert_eq!(
                logged(&store),
                ["v1.ElaborationProposed", "v1.ElaborationProposed"]
            );
        });
    }
}
