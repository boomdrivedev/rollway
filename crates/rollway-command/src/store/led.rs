//! The lines between `rollway host`, which holds each drive's store open, and a
//! command of this host, beside the three calls that weir answers on the same
//! socket (each-resident-serves-its-stores-to-a-caller-on-the-host,
//! residents-speak-json-lines-over-a-unix-socket). Both ends' lines are here.
//!
//! An ask is read field by field, as weir reads its own, so that a refusal
//! names the field and never what it holds: a ledger's entries and an act's
//! arguments go over the socket.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use weir_resident::serve::wire::{Code, Refusal};

use super::held::Table;
use crate::timber;

/// The resident's socket in Rollway's state folder.
const SOCKET: &str = "host.sock";

/// The version of [`Ask`] and [`Line`]: a change of a line that either end reads
/// takes the next. [`Ask::Lend`] and [`Ask::GiveWay`] never change, nor do their
/// answers, since a command of another version asks them.
pub const PROTOCOL: u32 = 1;

/// The path of the resident's socket in Rollway's state folder `state`.
pub fn socket(state: &Path) -> PathBuf {
    state.join(SOCKET)
}

/// What a command asks beside weir's three calls. Each but [`Ask::GiveWay`] names a
/// store by its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// `{"ask":"read","store":<id>,"ledger":<ledger>,"within_ms":<n>}`: the store
    /// at one moment, its acts counted by `ledger`, once its copy caught up with
    /// the cloud or `within` passed: [`Line::Head`], each [`Line::Table`] with a
    /// [`Line::Row`] for each of its rows, then [`Line::Read`].
    Read {
        store: String,
        ledger: Handed,
        within: Duration,
    },
    /// `{"ask":"settle","store":<id>,"within_ms":<n>}`: how many events wait for
    /// the cloud, once none does or `within` passed.
    Settle { store: String, within: Duration },
    /// `{"ask":"news","store":<id>}`: [`Line::News`] at each event of the store
    /// and each change that Flume tells, until the caller goes. A resident that is
    /// else idle says it again each minute, which shows whether the caller went.
    News { store: String },
    /// `{"ask":"lend","store":<id>}`: [`Line::Lent`] once the store is shut, so
    /// that the caller opens it. The resident takes it back at the end of the
    /// connection.
    Lend { store: String },
    /// `{"ask":"give_way","version":<version>,"managed":<bool>}`: the resident is to
    /// end for the asker, whose version its installer wrote, or is empty: a command, or
    /// where it is `managed` the start of a service. [`Line::GivesWay`], and then the
    /// end of the connection.
    GiveWay { version: String, managed: bool },
}

/// The drive's ledger as a command read it just now, by which the store's acts
/// are to count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Handed {
    /// `{"own":<answer>}`: Timber's answer on the computer's own ledger, whose
    /// entries the resident checks as the command does.
    Own(timber::Answer),
    /// `{"account":<name>}`: what names the command's read of the account's
    /// ledger, which each of them reads from the host's copy.
    Account(String),
    /// `{"unread":<why>}`: there was no ledger to read.
    Unread(String),
}

/// Why an ask does not read, with the store that it names where that reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Misread {
    pub why: String,
    pub store: Option<String>,
}

/// The fields of one object of an ask, read by name.
struct Fields<'a> {
    fields: &'a Map<String, Value>,
    /// What the object is, as a refusal names it.
    what: &'a str,
}

impl<'a> Fields<'a> {
    /// The fields of `value`, which is `what`, each one of `named`.
    fn of(value: &'a Value, what: &'a str, named: &[&str]) -> Result<Fields<'a>, String> {
        let fields = value
            .as_object()
            .ok_or_else(|| format!("{what} is not an object"))?;
        match fields.keys().find(|field| !named.contains(&field.as_str())) {
            Some(_) => Err(format!(
                "{what} has a field that is none of {}",
                each_of(named)
            )),
            None => Ok(Fields { fields, what }),
        }
    }

    fn wrong(&self, name: &str, is: &str) -> String {
        format!("the field `{name}` of {} is {is}", self.what)
    }

    fn field(&self, name: &str) -> Result<&'a Value, String> {
        self.fields
            .get(name)
            .ok_or_else(|| self.wrong(name, "missing"))
    }

    fn text(&self, name: &str) -> Result<String, String> {
        let text = self.field(name)?.as_str();
        text.map(str::to_owned)
            .ok_or_else(|| self.wrong(name, "not a text"))
    }

    fn flag(&self, name: &str) -> Result<bool, String> {
        let flag = self.field(name)?.as_bool();
        flag.ok_or_else(|| self.wrong(name, "neither true nor false"))
    }

    fn within(&self) -> Result<Duration, String> {
        let within = self.field(WITHIN)?.as_u64();
        within
            .map(Duration::from_millis)
            .ok_or_else(|| self.wrong(WITHIN, "not a whole number from 0"))
    }
}

/// The field of an ask that says how long the resident waits for the cloud.
const WITHIN: &str = "within_ms";

/// `names`, each as code, in one list.
fn each_of(names: &[&str]) -> String {
    let names: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    names.join(", ")
}

/// The one field of `value`, which is `what`, by its name, one of `named`, and
/// what it holds.
fn one_of<'a>(
    value: &'a Value,
    what: &str,
    named: &[&str],
) -> Result<(&'a str, &'a Value), String> {
    let fields = value
        .as_object()
        .ok_or_else(|| format!("{what} is not an object"))?;
    let mut held = fields.iter();
    match (held.next(), held.next()) {
        (Some((name, value)), None) if named.contains(&name.as_str()) => Ok((name, value)),
        _ => Err(format!("{what} holds not just one of {}", each_of(named))),
    }
}

/// The text of the field `name` of `what`.
fn text_in(value: &Value, name: &str, what: &str) -> Result<String, String> {
    let text = value.as_str().map(str::to_owned);
    text.ok_or_else(|| format!("the field `{name}` of {what} is not a text"))
}

impl Handed {
    fn read(value: &Value) -> Result<Handed, String> {
        const WHAT: &str = "the ledger of the ask `read`";
        const ANSWER: &str = "timber's answer in the ask `read`";
        let (name, held) = one_of(value, WHAT, &["own", "account", "unread"])?;
        if name != "own" {
            let text = text_in(held, name, WHAT)?;
            return Ok(match name {
                "account" => Handed::Account(text),
                _ => Handed::Unread(text),
            });
        }
        let (name, held) = one_of(held, ANSWER, &["given", "absent", "unread"])?;
        Ok(Handed::Own(match name {
            "given" => timber::Answer::Given(held.clone()),
            "absent" => timber::Answer::Absent(text_in(held, name, ANSWER)?),
            _ => timber::Answer::Unread(text_in(held, name, ANSWER)?),
        }))
    }

    fn line(&self) -> Value {
        match self {
            Handed::Own(timber::Answer::Given(value)) => json!({"own": {"given": value}}),
            Handed::Own(timber::Answer::Absent(why)) => json!({"own": {"absent": why}}),
            Handed::Own(timber::Answer::Unread(why)) => json!({"own": {"unread": why}}),
            Handed::Account(name) => json!({"account": name}),
            Handed::Unread(why) => json!({"unread": why}),
        }
    }
}

impl Ask {
    /// The id of the store that the ask names, or none for one of the resident itself.
    pub fn store(&self) -> Option<&str> {
        match self {
            Ask::Read { store, .. }
            | Ask::Settle { store, .. }
            | Ask::News { store }
            | Ask::Lend { store } => Some(store),
            Ask::GiveWay { .. } => None,
        }
    }

    /// Reads the ask `line`.
    pub fn read(line: &Value) -> Result<Ask, Misread> {
        Ask::fields(line).map_err(|why| Misread {
            why,
            store: line["store"].as_str().map(str::to_owned),
        })
    }

    fn fields(line: &Value) -> Result<Ask, String> {
        if !line.is_object() {
            return Err("the line is not an object".to_owned());
        }
        let (what, named): (&str, &[&str]) = match line["ask"].as_str() {
            Some("read") => ("the ask `read`", &["ask", "store", "ledger", WITHIN]),
            Some("settle") => ("the ask `settle`", &["ask", "store", WITHIN]),
            Some("news") => ("the ask `news`", &["ask", "store"]),
            Some("lend") => ("the ask `lend`", &["ask", "store"]),
            Some("give_way") => ("the ask `give_way`", &["ask", "version", "managed"]),
            _ => {
                let asks = ["read", "settle", "news", "lend", "give_way"];
                return Err(format!(
                    "the field `ask` of the line is none of {}",
                    each_of(&asks)
                ));
            }
        };
        let fields = Fields::of(line, what, named)?;
        if line["ask"] == "give_way" {
            return Ok(Ask::GiveWay {
                version: fields.text("version")?,
                managed: fields.flag("managed")?,
            });
        }
        let store = fields.text("store")?;
        Ok(match line["ask"].as_str() {
            Some("read") => Ask::Read {
                store,
                ledger: Handed::read(fields.field("ledger")?)?,
                within: fields.within()?,
            },
            Some("settle") => Ask::Settle {
                store,
                within: fields.within()?,
            },
            Some("news") => Ask::News { store },
            _ => Ask::Lend { store },
        })
    }

    /// The line of the ask.
    pub fn line(&self) -> Value {
        match self {
            Ask::Read {
                store,
                ledger,
                within,
            } => json!({
                "ask": "read", "store": store, "ledger": ledger.line(), WITHIN: millis(*within),
            }),
            Ask::Settle { store, within } => {
                json!({"ask": "settle", "store": store, WITHIN: millis(*within)})
            }
            Ask::News { store } => json!({"ask": "news", "store": store}),
            Ask::Lend { store } => json!({"ask": "lend", "store": store}),
            Ask::GiveWay { version, managed } => {
                json!({"ask": "give_way", "version": version, "managed": managed})
            }
        }
    }
}

/// `within` in whole milliseconds, as an ask gives it.
fn millis(within: Duration) -> u64 {
    u64::try_from(within.as_millis()).unwrap_or(u64::MAX)
}

/// One line of the answer to an [`Ask`], an object with one key.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Line {
    Head(Head),
    /// A table, whose rows follow.
    Table(Made),
    /// The values of one row of the last table, in the order of its columns.
    Row(Vec<Value>),
    /// The read has given each row.
    Read {},
    Settled {
        /// How many of the store's events wait for the cloud still.
        waiting: usize,
    },
    News {},
    Lent {},
    /// The resident ends now.
    GivesWay {
        /// Whether a service keeps the resident, and so starts the next one.
        managed: bool,
    },
    Refused(Refusal),
}

/// Where the store stands that a read gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Head {
    /// The client id of the resident's copy.
    pub client: String,
    /// The number of the log's last event, or 0.
    pub last: u64,
    /// How many of the store's events wait for the cloud.
    pub waiting: usize,
    pub source: Source,
    /// What names the ledger that the tables count by.
    pub ledger: String,
}

/// How a store's copy stands to its source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The store has no cloud, and is its own source.
    Own,
    CaughtUp,
    /// The copy did not catch up in the time that the ask gave, in weir's words.
    Behind(String),
}

/// A table of a read without its rows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Made {
    pub name: String,
    /// The statement that made it.
    pub made: String,
    pub columns: Vec<String>,
}

impl Line {
    /// The lines of `table`, itself and then each of its rows.
    pub fn of_table(table: Table) -> impl Iterator<Item = Line> {
        let made = Line::Table(Made {
            name: table.name,
            made: table.made,
            columns: table.columns,
        });
        std::iter::once(made).chain(table.rows.into_iter().map(Line::Row))
    }

    /// The refusal of an ask by `code` for `why`, of the store `store` where the
    /// ask names one.
    pub fn refused(code: Code, why: String, store: Option<&str>) -> Line {
        Line::Refused(Refusal {
            code,
            why,
            store: store.map(str::to_owned),
            at: None,
            event: None,
            last: None,
        })
    }
}

impl From<Misread> for Line {
    fn from(misread: Misread) -> Line {
        Line::refused(Code::Unread, misread.why, misread.store.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "rollway_local";

    /// Each line that is no ask, with the refusal that answers it as its
    /// snapshot. What a wrong field holds is in none of them.
    #[test]
    fn what_does_not_read() {
        let secret = "ghp_secret";
        let read =
            |ledger: Value| json!({"ask": "read", "store": ID, "ledger": ledger, "within_ms": 5});
        let cases = [
            ("no-object", json!([secret])),
            ("a-text", json!(secret)),
            ("no-ask", json!({"store": ID})),
            ("an-unknown-ask", json!({"ask": secret, "store": ID})),
            ("an-ask-of-a-wrong-type", json!({"ask": 7, "store": ID})),
            ("no-store", json!({"ask": "news"})),
            (
                "a-store-of-a-wrong-type",
                json!({"ask": "lend", "store": [secret]}),
            ),
            (
                "a-field-too-many",
                json!({"ask": "lend", "store": ID, secret: 1}),
            ),
            (
                "a-give-way-with-no-version",
                json!({"ask": "give_way", "managed": false}),
            ),
            (
                "a-give-way-whose-version-is-no-text",
                json!({"ask": "give_way", "version": [secret], "managed": false}),
            ),
            (
                "a-give-way-whose-managed-is-no-boolean",
                json!({"ask": "give_way", "version": "0.9.0", "managed": secret}),
            ),
            (
                "a-settle-with-no-time",
                json!({"ask": "settle", "store": ID}),
            ),
            (
                "a-time-below-zero",
                json!({"ask": "settle", "store": ID, "within_ms": -1}),
            ),
            (
                "a-time-as-text",
                json!({"ask": "settle", "store": ID, "within_ms": secret}),
            ),
            (
                "a-read-with-no-ledger",
                json!({"ask": "read", "store": ID, "within_ms": 5}),
            ),
            (
                "a-read-with-no-time",
                json!({"ask": "read", "store": ID, "ledger": {"account": "a"}}),
            ),
            ("a-ledger-of-a-wrong-type", read(json!(secret))),
            ("a-ledger-of-no-kind", read(json!({}))),
            ("a-ledger-of-an-unknown-kind", read(json!({secret: 1}))),
            (
                "a-ledger-of-two-kinds",
                read(json!({"account": "a", "unread": "b"})),
            ),
            (
                "an-account-of-a-wrong-type",
                read(json!({"account": {"a": secret}})),
            ),
            ("an-own-ledger-with-no-answer", read(json!({"own": secret}))),
            (
                "an-own-ledger-of-an-unknown-answer",
                read(json!({"own": {"lost": secret}})),
            ),
            (
                "an-absence-with-no-words",
                read(json!({"own": {"absent": null}})),
            ),
        ];
        for (name, line) in cases {
            let answer = Line::from(Ask::read(&line).unwrap_err());
            let answer = serde_json::to_string_pretty(&answer).unwrap();
            assert!(!answer.contains(secret), "{name}: {answer}");
            insta::assert_snapshot!(name, answer);
        }
    }

    #[test]
    fn each_ask_reads_back_as_it_was_written() {
        let store = || ID.to_owned();
        let within = Duration::from_millis(1500);
        let read = |ledger: Handed| Ask::Read {
            store: store(),
            ledger,
            within,
        };
        let entries = json!({"entries": [{"note": "a\nb"}]});
        let words = || "it has none yet".to_owned();
        for ask in [
            read(Handed::Own(timber::Answer::Given(entries))),
            read(Handed::Own(timber::Answer::Absent(words()))),
            read(Handed::Own(timber::Answer::Unread(words()))),
            read(Handed::Account("account a at 7".to_owned())),
            read(Handed::Unread(words())),
            Ask::Settle {
                store: store(),
                within: Duration::ZERO,
            },
            Ask::News { store: store() },
            Ask::Lend { store: store() },
            Ask::GiveWay {
                version: "0.9.0".to_owned(),
                managed: false,
            },
            Ask::GiveWay {
                version: String::new(),
                managed: true,
            },
        ] {
            let line = ask.line().to_string();
            assert!(!line.contains('\n'), "{line}");
            let line: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(Ask::read(&line).as_ref(), Ok(&ask));
            let is_of_a_store = !matches!(ask, Ask::GiveWay { .. });
            assert_eq!(ask.store(), is_of_a_store.then_some(ID));
        }
    }

    #[test]
    fn each_answer_reads_back_as_it_was_written() {
        let head = |source| {
            Line::Head(Head {
                client: "9f86d081".to_owned(),
                last: 97,
                waiting: 2,
                source,
                ledger: "own at 7".to_owned(),
            })
        };
        let table = Table {
            name: "bolts".to_owned(),
            made: "CREATE TABLE \"bolts\" (\"bolt\" text, \"line\" integer)".to_owned(),
            columns: vec!["bolt".to_owned(), "line".to_owned()],
            rows: vec![
                vec![json!("a\nb"), json!(null)],
                vec![json!(""), json!(i64::MIN)],
            ],
        };
        let of_table: Vec<Line> = Line::of_table(table).collect();
        assert_eq!(of_table.len(), 3);
        let others = [
            head(Source::Own),
            head(Source::CaughtUp),
            head(Source::Behind("no answer in 10 s".to_owned())),
            Line::Read {},
            Line::Settled { waiting: 3 },
            Line::News {},
            Line::Lent {},
            Line::GivesWay { managed: true },
            Line::refused(Code::Unserved, "it is lent".to_owned(), Some(ID)),
        ];
        for line in of_table.into_iter().chain(others) {
            let text = serde_json::to_string(&line).unwrap();
            assert!(!text.contains('\n'), "{text}");
            assert_eq!(serde_json::from_str::<Line>(&text).unwrap(), line);
            let read: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(read.as_object().unwrap().len(), 1);
        }
        assert_eq!(json!(Line::Lent {}), json!({"lent": {}}));
        assert_eq!(json!(Line::News {}), json!({"news": {}}));
        // Each later version keeps these two as they are.
        assert_eq!(
            json!(Line::GivesWay { managed: true }),
            json!({"gives_way": {"managed": true}})
        );
        let asks = Ask::GiveWay {
            version: "0.9.0".to_owned(),
            managed: false,
        };
        assert_eq!(
            asks.line(),
            json!({"ask": "give_way", "version": "0.9.0", "managed": false})
        );
    }

    #[test]
    fn the_path_of_the_socket() {
        assert_eq!(
            socket(Path::new("/s/rollway")),
            Path::new("/s/rollway/host.sock")
        );
    }
}
