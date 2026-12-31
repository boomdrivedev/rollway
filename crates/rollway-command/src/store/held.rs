//! What a read takes of a drive's store, whoever holds it open: the rows of
//! its tables and of its log, its events by their names, and how many of them
//! wait to reach the cloud. [`super::drive_store::Reading`] asks each of its
//! queries through this, so a query has one text however the store is held.

use livestore_schema::SqlValue;
use serde_json::{Map, Value};
use weir_resident::health::SyncHealth;
use weir_resident::store::{Logged, OpenStore};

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
