//! The database: the port of `core/db.py`.

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, thread};

use config::Sqlite;
use rusqlite::{Connection, ErrorCode, OptionalExtension, Params, Row, Transaction, TransactionBehavior, params};

use crate::fault::{Fault, Result};

/// The steps from one form of the database to the next. The first also makes
/// what is missing.
const STEPS: [&str; 5] = [
    include_str!("../sql/1.sql"),
    include_str!("../sql/2.sql"),
    include_str!("../sql/3.sql"),
    include_str!("../sql/4.sql"),
    include_str!("../sql/5.sql"),
];

/// Folders whose files are left out at first. The names say that they are
/// from the system.
const LEFT_OUT: [&str; 13] = [
    "*/Library/*",
    "*/.git/*",
    "*/node_modules/*",
    "*/vendor/*",
    "*/go/pkg/*",
    "*/__pycache__/*",
    "*/.venv/*",
    "*/miniconda3/*",
    "*/.nvm/*",
    "*/.docker/*",
    "*/target/*",
    "*/dist/*",
    "*/build/*",
];

/// Milliseconds since 1970.
pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_millis() as i64)
}

pub struct Store {
    pub path: std::path::PathBuf,
    settings: Sqlite,
    /// Connections that nobody uses now.
    idle: Mutex<Vec<Connection>>,
    /// Held by whoever writes, as SQLite has only one writer.
    writer: Mutex<()>,
}

/// Goes on after a panic elsewhere: what a lock keeps here is whole between
/// any two steps.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn is_busy(e: &rusqlite::Error) -> bool {
    matches!(e.sqlite_error_code(), Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked))
}

/// What went wrong while the database was used.
pub enum Stop {
    Sql(rusqlite::Error),
    Other(Fault),
}

impl From<rusqlite::Error> for Stop {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}

impl From<Fault> for Stop {
    fn from(e: Fault) -> Self {
        Self::Other(e)
    }
}

impl Store {
    /// Opens the database, and brings it to the form of this version.
    pub fn open(settings: &Sqlite) -> Result<Self> {
        let path = config::expand(&settings.path);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let store = Self { path, settings: settings.clone(), idle: Mutex::default(), writer: Mutex::default() };
        let mut connection = store.connect()?;
        connection.query_row("PRAGMA journal_mode=WAL", [], |_| Ok(()))?;
        let change = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        change.execute_batch(STEPS[0])?;
        for (version, step) in (1..).zip(STEPS) {
            let is_done = change.query_row("SELECT 1 FROM _migrations WHERE version=?", [version], |_| Ok(()));
            if is_done.optional()?.is_some() {
                continue;
            }
            let has_column = "SELECT 1 FROM pragma_table_info('parses') WHERE name='pagination_plan_sha256'";
            if version != 4 || change.query_row(has_column, [], |_| Ok(())).optional()?.is_none() {
                change.execute_batch(step)?;
            }
            change.execute("INSERT INTO _migrations (version, applied_at) VALUES (?, ?)", [version, now()])?;
        }
        for (key, value) in crate::settings::DEFAULTS {
            change.execute("DELETE FROM config WHERE key=? AND value=?", [key, value])?;
        }
        for pattern in LEFT_OUT {
            change.execute(
                "INSERT INTO exclude_rules (name, pattern, priority, created_at, updated_at) SELECT ?1, ?2, 0, ?3, ?3 \
                 WHERE NOT EXISTS (SELECT 1 FROM exclude_rules WHERE pattern=?2)",
                params![format!("系统-{pattern}"), pattern, now()],
            )?;
        }
        change.commit()?;
        lock(&store.idle).push(connection);
        Ok(store)
    }

    fn connect(&self) -> rusqlite::Result<Connection> {
        let own = &self.settings;
        let connection = Connection::open(&self.path)?;
        connection.busy_timeout(Duration::from_millis(own.busy_timeout_ms.into()))?;
        connection.set_prepared_statement_cache_capacity(64);
        let (cache, map, checkpoint, journal) =
            (own.cache_size, own.mmap_size, own.wal_autocheckpoint, own.journal_size_limit);
        let word = |text: &str| text.chars().filter(char::is_ascii_alphanumeric).collect::<String>();
        connection.execute_batch(&format!(
            "PRAGMA foreign_keys=ON; PRAGMA synchronous={}; PRAGMA mmap_size={map}; PRAGMA cache_size={cache}; \
             PRAGMA temp_store={}; PRAGMA wal_autocheckpoint={checkpoint}; PRAGMA journal_size_limit={journal}",
            word(&own.synchronous),
            word(&own.temp_store),
        ))?;
        Ok(connection)
    }

    /// Tries it again while somebody else uses the database.
    fn attempt<T>(&self, mut act: impl FnMut(&mut Connection) -> std::result::Result<T, Stop>) -> Result<T> {
        let mut tries = 0;
        loop {
            let idle = lock(&self.idle).pop();
            let result = idle.map_or_else(|| self.connect(), Ok).map_err(Stop::Sql).and_then(|mut connection| {
                let result = act(&mut connection);
                lock(&self.idle).push(connection);
                result
            });
            match result {
                Ok(value) => return Ok(value),
                Err(Stop::Other(fault)) => return Err(fault),
                Err(Stop::Sql(e)) if !is_busy(&e) => return Err(e.into()),
                Err(Stop::Sql(_)) if tries == self.settings.lock_retry_attempts => {
                    return Err(Fault::new("server_busy", "The database of the library is in use. Try it again."));
                }
                Err(Stop::Sql(_)) => {}
            }
            let delay = u64::from(self.settings.lock_retry_base_delay_ms) << tries.min(20);
            thread::sleep(Duration::from_millis(delay));
            tries += 1;
        }
    }

    pub fn read<T>(&self, act: impl Fn(&Connection) -> rusqlite::Result<T>) -> Result<T> {
        self.attempt(|connection| Ok(act(connection)?))
    }

    /// Does all of it or nothing.
    pub fn change<T>(&self, act: impl Fn(&Transaction) -> std::result::Result<T, Stop>) -> Result<T> {
        let _only = lock(&self.writer);
        self.attempt(|connection| {
            let change = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let value = act(&change)?;
            change.commit()?;
            Ok(value)
        })
    }

    pub fn rows<T>(
        &self,
        sql: &str,
        values: impl Params + Clone,
        read: impl Fn(&Row) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>> {
        self.read(|connection| connection.prepare_cached(sql)?.query_map(values.clone(), &read)?.collect())
    }

    pub fn row<T>(
        &self,
        sql: &str,
        values: impl Params + Clone,
        read: impl Fn(&Row) -> rusqlite::Result<T>,
    ) -> Result<Option<T>> {
        self.read(|connection| connection.prepare_cached(sql)?.query_row(values.clone(), &read).optional())
    }

    pub fn number(&self, sql: &str, values: impl Params + Clone) -> Result<i64> {
        Ok(self.row(sql, values, |row| row.get::<_, Option<i64>>(0))?.flatten().unwrap_or(0))
    }

    /// Changes rows, and says how many.
    pub fn run(&self, sql: &str, values: impl Params + Clone) -> Result<usize> {
        self.change(|change| Ok(change.prepare_cached(sql)?.execute(values.clone())?))
    }

    /// A change that answers with the row.
    pub fn run_for<T>(
        &self,
        sql: &str,
        values: impl Params + Clone,
        read: impl Fn(&Row) -> rusqlite::Result<T>,
    ) -> Result<Option<T>> {
        self.change(|change| Ok(change.prepare_cached(sql)?.query_row(values.clone(), &read).optional()?))
    }
}

/// So many question marks, for a list of values.
pub fn marks(count: usize) -> String {
    vec!["?"; count].join(",")
}
