//! What a read takes of a drive's store, whoever holds it open: the rows of
//! its tables and of its log, its events by their names, and how many of them
//! wait to reach the cloud. [`super::drive_store::Reading`] asks each of its
//! queries through this, so a query has one text however the store is held.
//!
//! The open store answers it, and so does a copy of one at one moment
//! ([`Copied`]), made in memory from the store's dump ([`Dump`]). A process that
//! holds the store open gives another the dump, which then opens no store.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use livestore_schema::SqlValue;
use rusqlite::types::{self, ValueRef};
use rusqlite::{params_from_iter, Connection};
use serde_json::{Map, Value};
use tokio::time::Instant;
use weir_resident::health::SyncHealth;
use weir_resident::store::{Logged, OpenStore};

use super::tables;
use crate::events::NAMES;

/// A drive's store as a read takes it.
pub trait Held: Send + Sync {
    /// The store's id, `rollway_<drive>`.
    fn id(&self) -> &str;

    /// The client id of the copy that is read.
    fn client_id(&self) -> &str;

    /// The rows that `sql` reads from the store's tables with `binds`, each as
    /// a JSON object.
    fn tables(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Value>, String>;

    /// The rows that `sql` reads from the store's log.
    fn log(&self, sql: &str) -> Result<Vec<Map<String, Value>>, String>;

    /// Each event of the log whose name is one of `names`, in its order.
    fn events(&self, names: &[&str]) -> Result<Vec<Logged>, String>;

    /// How many of the store's events wait on the cloud: none with no backend.
    fn waiting(&self) -> usize;
}

impl Held for OpenStore {
    fn id(&self) -> &str {
        self.id()
    }

    fn client_id(&self) -> &str {
        self.client_id()
    }

    fn tables(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Value>, String> {
        let tables = self
            .tables()
            .ok_or_else(|| format!("{} is shut", self.id()))?;
        tables
            .rows(sql, binds)
            .map(|rows| rows.into_iter().map(Value::Object).collect())
            .map_err(|error| no_tables(self.id(), error))
    }

    fn log(&self, sql: &str) -> Result<Vec<Map<String, Value>>, String> {
        let id = self.id();
        let log = self.log().ok_or_else(|| format!("{id} is shut"))?;
        log.rows(sql, &[]).map_err(|error| no_log(id, error))
    }

    fn events(&self, names: &[&str]) -> Result<Vec<Logged>, String> {
        self.events(names).map_err(|error| error.to_string())
    }

    fn waiting(&self) -> usize {
        match self.health() {
            SyncHealth::NoBackend => 0,
            SyncHealth::Cloud(sync) => sync.waiting,
        }
    }
}

/// Why the tables of the store `id` gave no rows.
fn no_tables(id: &str, error: impl std::fmt::Display) -> String {
    format!("{id} does not read its tables: {error}")
}

/// Why the log of the store `id` gave no rows.
fn no_log(id: &str, error: impl std::fmt::Display) -> String {
    format!("{id} does not read its log: {error}")
}

/// How long a dump waits for one moment that no write moves: far longer than
/// the tables need to follow the log.
const STANDS_WITHIN: Duration = Duration::from_secs(10);

/// How long a dump waits before it reads again.
const READS_AGAIN: Duration = Duration::from_millis(10);

/// The table of the store's log.
const LOG: &str = "eventlog";

/// One table of a [`Dump`].
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub name: String,
    /// The statement that made it.
    pub made: String,
    pub columns: Vec<String>,
    /// Each row's values, in the order of the columns: each null, a whole
    /// number or a text.
    pub rows: Vec<Vec<Value>>,
}

/// The tables and the log of a store as they stood at one event.
#[derive(Clone, Debug, PartialEq)]
pub struct Dump {
    /// The number of the log's last event, or 0.
    pub last: u64,
    pub tables: Vec<Table>,
}

impl Dump {
    /// The tables and the log of `store` at one moment, read off the async
    /// runtime.
    pub async fn of(store: &Arc<OpenStore>) -> Result<Dump, String> {
        Dump::with(store, async || ()).await
    }

    /// The same, which awaits `between` each time that it has read the tables
    /// and not yet the log. The two lie in two databases, so it reads both
    /// again where an event came meanwhile, and where the tables have not
    /// followed the log yet.
    async fn with(store: &Arc<OpenStore>, between: impl AsyncFn()) -> Result<Dump, String> {
        let until = Instant::now() + STANDS_WITHIN;
        loop {
            let read = blocking(store, |store| {
                let mark = Mark::of(store)?;
                Ok((mark, tables_of(store)?))
            });
            let (before, mut tables) = read.await?;
            between().await;
            let read = blocking(store, |store| Ok((log_of(store)?, Mark::of(store)?)));
            let (log, after) = read.await?;
            if before == after && after.has_followed() {
                tables.push(log);
                let last = u64::try_from(after.last).unwrap_or_default();
                return Ok(Dump { last, tables });
            }
            if Instant::now() >= until {
                return Err(format!(
                    "{} changed under each read for {} seconds",
                    store.id(),
                    STANDS_WITHIN.as_secs()
                ));
            }
            tokio::time::sleep(READS_AGAIN).await;
        }
    }
}

/// Runs `read` on `store` where it may block.
async fn blocking<T: Send + 'static>(
    store: &Arc<OpenStore>,
    read: impl FnOnce(&OpenStore) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let store = Arc::clone(store);
    let read = tokio::task::spawn_blocking(move || read(&store));
    read.await
        .map_err(|error| format!("a read of the store failed: {error}"))?
}

/// Where a store's log and its tables stand.
#[derive(Debug, PartialEq, Eq)]
struct Mark {
    /// The number of the log's last event.
    last: i64,
    /// The number of the last event that the store's tree can hold: the last
    /// before the first of a name that this build does not know, since the tree
    /// holds no head past that one.
    grows_to: i64,
    /// The number of the newest event that the store's tree holds.
    tree: i64,
}

impl Mark {
    fn of(store: &OpenStore) -> Result<Mark, String> {
        let known = NAMES.iter().map(|name| format!("'{name}'"));
        let known: Vec<String> = known.collect();
        let log = Held::log(
            store,
            &format!(
                "SELECT max(seqNumGlobal) AS last, \
                 min(CASE WHEN name NOT IN ({}) THEN parentSeqNumGlobal END) AS until \
                 FROM {LOG} WHERE seqNumClient = 0",
                known.join(", ")
            ),
        )?;
        let tree = "SELECT max(number) AS newest FROM store_tree";
        let tree = Held::tables(store, tree, &[])?;
        let last = log.first().and_then(|row| row["last"].as_i64());
        let last = last.unwrap_or_default();
        let until = log.first().and_then(|row| row["until"].as_i64());
        let tree = tree.first().and_then(|row| row["newest"].as_i64());
        Ok(Mark {
            last,
            grows_to: until.unwrap_or(last),
            tree: tree.unwrap_or_default(),
        })
    }

    /// Whether the tables hold what the log holds.
    fn has_followed(&self) -> bool {
        self.tree == self.grows_to
    }
}

/// Each table of the store's schema with its rows.
fn tables_of(store: &OpenStore) -> Result<Vec<Table>, String> {
    let tables = tables::tables();
    let each = tables.iter().map(|table| {
        let query = |sql: &str| Held::tables(store, sql, &[]);
        table_of(store.id(), &table.name, query)
    });
    each.collect()
}

/// The store's log with its rows.
fn log_of(store: &OpenStore) -> Result<Table, String> {
    let query = |sql: &str| {
        let rows = Held::log(store, sql)?;
        Ok(rows.into_iter().map(Value::Object).collect())
    };
    table_of(store.id(), LOG, query)
}

/// The table `name` of the store `id`, whose database `query` reads. A value
/// that is neither null, nor a whole number, nor a text refuses it.
fn table_of(
    id: &str,
    name: &str,
    query: impl Fn(&str) -> Result<Vec<Value>, String>,
) -> Result<Table, String> {
    let made = query(&format!(
        "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = '{name}'"
    ))?;
    let made = made.first().and_then(|row| row["sql"].as_str());
    let made = made.ok_or_else(|| format!("{id} has no table {name}"))?;
    let columns = query(&format!(
        "SELECT name FROM pragma_table_info('{name}') ORDER BY cid"
    ))?;
    let columns = columns.iter().filter_map(|row| row["name"].as_str());
    let columns: Vec<String> = columns.map(str::to_owned).collect();
    for column in &columns {
        let others = query(&format!(
            "SELECT typeof(\"{column}\") AS type FROM {name} \
             WHERE typeof(\"{column}\") NOT IN ('null', 'integer', 'text') LIMIT 1"
        ))?;
        if let Some(other) = others.first().and_then(|row| row["type"].as_str()) {
            return Err(format!(
                "{id} holds a value of the type {other} in {name}.{column}, which no copy of it holds"
            ));
        }
    }
    let rows = query(&format!("SELECT * FROM {name}"))?;
    let rows = rows.into_iter().map(|mut row| {
        let values = columns.iter().map(|column| row[column.as_str()].take());
        values.collect()
    });
    Ok(Table {
        name: name.to_owned(),
        made: made.to_owned(),
        rows: rows.collect(),
        columns: columns.clone(),
    })
}

/// A copy of a store at one moment, in memory, that is read as the open store
/// is.
pub struct Copied {
    id: String,
    client: String,
    waiting: usize,
    /// The number of the last event of the store as it was copied, or 0.
    last: u64,
    rows: Mutex<Connection>,
}

impl Copied {
    /// The copy that `dump` holds of the store `id` on the client `client`,
    /// `waiting` of whose events waited for the cloud.
    pub fn of(id: &str, client: &str, waiting: usize, dump: &Dump) -> Result<Copied, String> {
        let unmade = |error: rusqlite::Error| format!("no copy of {id} is made: {error}");
        let mut rows = Connection::open_in_memory().map_err(unmade)?;
        let writes = rows.transaction().map_err(unmade)?;
        for table in &dump.tables {
            writes.execute_batch(&table.made).map_err(unmade)?;
            let columns: Vec<String> = table.columns.iter().map(|name| quoted(name)).collect();
            let sql = format!(
                "INSERT INTO {} ({}) VALUES ({})",
                quoted(&table.name),
                columns.join(", "),
                vec!["?"; columns.len()].join(", ")
            );
            let mut insert = writes.prepare(&sql).map_err(unmade)?;
            for row in &table.rows {
                let values: Vec<_> =
                    row.iter()
                        .map(value_of)
                        .collect::<Option<_>>()
                        .ok_or_else(|| {
                            format!("a row of {} is none that a copy of {id} holds", table.name)
                        })?;
                insert.execute(params_from_iter(values)).map_err(unmade)?;
            }
        }
        writes.commit().map_err(unmade)?;
        Ok(Copied {
            id: id.to_owned(),
            client: client.to_owned(),
            waiting,
            last: dump.last,
            rows: Mutex::new(rows),
        })
    }

    /// The number of the last event of the store as it was copied, or 0.
    pub fn last(&self) -> u64 {
        self.last
    }

    /// The rows that `sql` reads with `binds`, each value as LiveStore gives
    /// it.
    fn rows(&self, sql: &str, binds: &[SqlValue]) -> rusqlite::Result<Vec<Map<String, Value>>> {
        let rows = self.rows.lock().unwrap_or_else(PoisonError::into_inner);
        let mut statement = rows.prepare(sql)?;
        let names = statement.column_names().into_iter().map(str::to_owned);
        let names: Vec<String> = names.collect();
        let binds = binds.iter().map(|bind| match bind {
            SqlValue::Null => types::Value::Null,
            SqlValue::Integer(number) => types::Value::Integer(*number),
            SqlValue::Real(number) => types::Value::Real(*number),
            SqlValue::Text(text) => types::Value::Text(text.clone()),
            SqlValue::Blob(bytes) => types::Value::Blob(bytes.clone()),
        });
        let read = statement.query_map(params_from_iter(binds), |row| {
            let each = names.iter().enumerate().map(|(at, name)| {
                let value = match row.get_ref(at)? {
                    ValueRef::Null => Value::Null,
                    ValueRef::Integer(number) => number.into(),
                    ValueRef::Real(number) => number.into(),
                    ValueRef::Text(text) => String::from_utf8_lossy(text).into(),
                    ValueRef::Blob(bytes) => bytes.iter().map(|byte| Value::from(*byte)).collect(),
                };
                Ok((name.clone(), value))
            });
            each.collect()
        })?;
        read.collect()
    }
}

/// The name `name` as SQL names a table or a column.
fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// `value` as a row of a copy holds it, or none where no row holds it.
fn value_of(value: &Value) -> Option<types::Value> {
    match value {
        Value::Null => Some(types::Value::Null),
        Value::Number(number) => number.as_i64().map(types::Value::Integer),
        Value::String(text) => Some(types::Value::Text(text.clone())),
        _ => None,
    }
}

impl Held for Copied {
    fn id(&self) -> &str {
        &self.id
    }

    fn client_id(&self) -> &str {
        &self.client
    }

    fn tables(&self, sql: &str, binds: &[SqlValue]) -> Result<Vec<Value>, String> {
        let rows = self.rows(sql, binds);
        rows.map(|rows| rows.into_iter().map(Value::Object).collect())
            .map_err(|error| no_tables(&self.id, error))
    }

    fn log(&self, sql: &str) -> Result<Vec<Map<String, Value>>, String> {
        self.rows(sql, &[]).map_err(|error| no_log(&self.id, error))
    }

    fn events(&self, names: &[&str]) -> Result<Vec<Logged>, String> {
        let sql = format!(
            "SELECT seqNumGlobal, name, argsJson FROM {LOG} \
             WHERE seqNumClient = 0 AND name IN ({}) ORDER BY seqNumGlobal",
            vec!["?"; names.len()].join(", ")
        );
        let names = names.iter().map(|name| SqlValue::Text((*name).to_owned()));
        let names: Vec<SqlValue> = names.collect();
        let rows = self.rows(&sql, &names);
        let rows = rows.map_err(|error| no_log(&self.id, error))?.into_iter();
        let events = rows.map(|row| {
            let args = row["argsJson"].as_str().unwrap_or_default();
            Ok(Logged {
                number: row["seqNumGlobal"].as_i64().unwrap_or_default(),
                name: row["name"].as_str().unwrap_or_default().to_owned(),
                args: serde_json::from_str(args).map_err(|error| no_log(&self.id, error))?,
            })
        });
        events.collect()
    }

    fn waiting(&self) -> usize {
        self.waiting
    }
}

#[cfg(test)]
mod tests {
    use livestore_schema::{Event as _, EventInput};
    use serde_json::json;
    use time::format_description::well_known::Rfc3339;
    use time::OffsetDateTime;
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::support::{self, built, id, no_bolt, of_built, AT};
    use crate::drive::local;
    use crate::events::{v1, Event};
    use crate::ledger::Ledger;
    use crate::store::drive_store::Reading;
    use crate::store::open::{self, tests::build, tests::folders};
    use crate::store::tables::tests::example;

    /// A name of the store's version that no build knows.
    const UNKNOWN: &str = "v1.PlanetFound";

    async fn opened(kit: &Kit, ledger: Arc<dyn Ledger>) -> Arc<OpenStore> {
        let store = open::open(
            &folders(kit),
            build(),
            &local(),
            ledger,
            None,
            kit.tasks().tracker(),
            kit.tasks().token().child_token(),
        )
        .await;
        Arc::new(store.unwrap())
    }

    async fn copied(store: &Arc<OpenStore>) -> Copied {
        let dump = Dump::of(store).await.unwrap();
        Copied::of(
            store.id(),
            store.client_id(),
            Held::waiting(&**store),
            &dump,
        )
        .unwrap()
    }

    /// The input of the event `name` with `args`, as another host's build made
    /// it, with no judge.
    fn input(name: &str, args: Value) -> EventInput {
        Event::read(name, args).unwrap().input().unwrap()
    }

    /// Adds an event of a name that no build knows to the log of the shut store
    /// after its last event, and has the next opening make the tables again.
    fn adds_an_unknown(kit: &Kit) {
        let folder = kit.data().join("stores/rollway_local");
        let log = Connection::open(folder.join("eventlog.db")).unwrap();
        let last: i64 = log
            .query_row("SELECT max(seqNumGlobal) FROM eventlog", [], |row| {
                row.get(0)
            })
            .unwrap();
        let sql = "INSERT INTO eventlog SELECT seqNumGlobal + 1, 0, seqNumRebaseGeneration, \
                   seqNumGlobal, 0, seqNumRebaseGeneration, ?, '{}', clientId, sessionId, \
                   schemaHash, syncMetadataJson FROM eventlog WHERE seqNumGlobal = ?";
        assert_eq!(
            log.execute(sql, rusqlite::params![UNKNOWN, last]).unwrap(),
            1
        );
        drop(log);
        for entry in std::fs::read_dir(&folder).unwrap() {
            let file = entry.unwrap().path();
            let name = file.file_name().unwrap().to_str().unwrap();
            if name.starts_with("state") {
                std::fs::remove_file(file).unwrap();
            }
        }
    }

    /// What each query of a read answers, by its name.
    fn answers(reading: &Reading<'_>) -> Vec<(&'static str, String)> {
        let now = OffsetDateTime::parse(AT, &Rfc3339).unwrap();
        let acts = reading.acts();
        let acts = acts.as_ref().map(|acts| {
            let whose = [None, Some(&support::a_key().public_key())].map(|key| acts.maker(key));
            format!(
                "{:?} {:?} {:?} {:?} {:?}",
                acts.standing(),
                acts.read_up_to(),
                acts.signed_past(0),
                acts.answers(&id(0xa1)),
                whose,
            )
        });
        let head = reading.head().map(|head| {
            let key = support::a_key().public_key();
            format!("{:?} {:?}", head.standing, head.takes(&[], &key).is_ok())
        });
        let signature = |args: &Value| args["signature"].is_string();
        vec![
            ("standing", format!("{:?}", reading.standing())),
            ("not_judged", format!("{:?}", reading.not_judged())),
            ("judged", format!("{:?}", reading.judged())),
            ("head", format!("{head:?}")),
            ("proposals", format!("{:?}", reading.proposals())),
            ("passed_over", format!("{:?}", reading.passed_over())),
            ("client", reading.client().to_owned()),
            ("approvals", format!("{:?}", reading.approvals())),
            ("part_answers", format!("{:?}", reading.part_answers())),
            ("acts", format!("{acts:?}")),
            ("first", format!("{:?}", reading.first())),
            (
                "acts_not_yet",
                format!("{:?}", reading.acts_not_yet(signature)),
            ),
            ("to_give", format!("{:?}", reading.to_give(None, now))),
            ("count", format!("{:?}", reading.count())),
            ("newest_yes", format!("{:?}", reading.newest_yes())),
            ("starts", format!("{:?}", reading.starts())),
            (
                "events",
                format!(
                    "{:?}",
                    reading.events(v1::UnitMerged::NAME, "unit", &id(0xc1))
                ),
            ),
            ("amendments", format!("{:?}", reading.amendments())),
            ("landed", format!("{:?}", reading.landed(&[&id(0xc1)]))),
            ("merged_units", format!("{:?}", reading.merged_units())),
            ("position", format!("{:?}", reading.position())),
            ("runs", format!("{:?}", reading.runs())),
            ("attempts", format!("{:?}", reading.attempts())),
            (
                "plan",
                format!("{:?}", reading.plan().map(|(standing, _)| standing)),
            ),
            (
                "planned_to",
                format!("{:?}", reading.planned_to(support::ROLLWAY)),
            ),
            ("merge_asks", format!("{:?}", reading.merge_asks())),
            ("merged", format!("{:?}", reading.merged())),
        ]
    }

    /// Each query answers over a copy what it answers over the open store: on a
    /// plan with each event of the definition, many of them passed over, an event
    /// of a name that no build knows before a later one, and signed acts that
    /// count, that nothing can judge, and that count for nobody.
    #[test]
    fn each_query_over_the_open_store_and_its_copy() {
        for (n, ledger) in of_built().into_iter().enumerate() {
            kit::run(Setup::default(), move |kit| async move {
                let host = support::host(&kit, "");
                built(&host).await;
                support::approved(&host, id(0xa2), &[], &[no_bolt(&id(0xc2), "tidy")]).await;
                let store = opened(&kit, of_built()[0].clone()).await;
                for name in crate::events::NAMES {
                    let event = vec![input(name, example(name))];
                    store.commit(event).await.unwrap();
                }
                store.shut().await.unwrap();
                drop(store);
                adds_an_unknown(&kit);

                let store = opened(&kit, ledger.clone()).await;
                let last = input("v1.ProposalMade", example("v1.ProposalMade"));
                store.commit(vec![last]).await.unwrap();
                let copy = copied(&store).await;
                let log = Held::log(&*store, "SELECT name FROM eventlog ORDER BY seqNumGlobal");
                let log = log.unwrap();
                assert_eq!(log[log.len() - 2]["name"], UNKNOWN);
                assert_eq!(copy.last(), u64::try_from(log.len()).unwrap());

                let drive = local();
                let of_store = answers(&Reading::of(&*store, &drive, None, &ledger));
                let of_copy = answers(&Reading::of(&copy, &drive, None, &ledger));
                for (open, copied) in of_store.iter().zip(&of_copy) {
                    assert_eq!(open, copied);
                }
                let said = |name: &str| {
                    let mut each = of_store.iter();
                    each.find(|(of, _)| *of == name).unwrap().1.clone()
                };
                assert_ne!(said("passed_over"), "Ok([])");
                assert_eq!(said("not_judged") != "Ok([])", n == 1);
                assert_eq!(said("count"), format!("Ok({})", log.len()));
                store.shut().await.unwrap();
            });
        }
    }

    /// An act that enters the store between the read of its tables and that of
    /// its log is in both parts of the dump, or in neither.
    #[test]
    fn a_commit_between_the_two_reads() {
        kit::run(Setup::default(), |kit| async move {
            built(&support::host(&kit, "")).await;
            let store = opened(&kit, of_built()[0].clone()).await;
            let reads = std::cell::Cell::new(0);
            let dump = Dump::with(&store, async || {
                reads.set(reads.get() + 1);
                if reads.get() == 1 {
                    let policy = json!({
                        "bolt": id(0xb1), "policy": "manual", "by": support::PLACE, "at": AT,
                    });
                    let policy = input(v1::BoltPolicySet::NAME, policy);
                    store.commit(vec![policy]).await.unwrap();
                }
            });
            let dump = dump.await.unwrap();
            assert!(reads.get() > 1);
            let rows = |name: &str| {
                let mut tables = dump.tables.iter();
                tables.find(|table| table.name == name).unwrap().rows.len()
            };
            assert_eq!(rows(LOG), rows("store_tree"));
            assert_eq!(u64::try_from(rows(LOG)).unwrap(), dump.last);
            assert_eq!(rows("passed_over"), 1);
            store.shut().await.unwrap();
        });
    }

    /// A value that a copy can't hold refuses the dump, and is not left out.
    #[test]
    fn a_value_that_no_copy_holds() {
        let id = "rollway_local";
        for (value, kind) in [("x'00'", "blob"), ("1.5", "real")] {
            let rows = Connection::open_in_memory().unwrap();
            let made = format!("CREATE TABLE t (a, b); INSERT INTO t VALUES (1, {value})");
            rows.execute_batch(&made).unwrap();
            let store = Copied {
                id: id.to_owned(),
                client: String::new(),
                waiting: 0,
                last: 0,
                rows: Mutex::new(rows),
            };
            let refused = table_of(id, "t", |sql| store.tables(sql, &[])).unwrap_err();
            assert_eq!(
                refused,
                format!("{id} holds a value of the type {kind} in t.b, which no copy of it holds")
            );
        }
        let table = Table {
            name: "t".to_owned(),
            made: "CREATE TABLE t (a)".to_owned(),
            columns: vec!["a".to_owned()],
            rows: vec![vec![json!([1])]],
        };
        let dump = Dump {
            last: 0,
            tables: vec![table],
        };
        assert!(Copied::of(id, "", 0, &dump).is_err());
    }
}
