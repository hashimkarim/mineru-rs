//! What is known about the requests, on disk: the port of
//! `kit/file_parse/{models,store}.py`. The folder is laid out as there.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use client::{Status, TaskState};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::Refusal;

/// What a file is converted with, as the parse server is asked for it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Options {
    pub tier: Option<String>,
    pub ocr_mode: String,
    pub page_range: String,
    pub output_formats: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    #[serde(rename = "prepared")]
    Prepared,
    /// The task is being made. Nobody knows whether it was if this server
    /// ends now.
    #[serde(rename = "submitting")]
    Submitting,
    #[serde(rename = "submission_unknown")]
    Unknown,
    /// There is a task, which is this far.
    #[serde(untagged)]
    Sent(Status),
}

impl Stage {
    pub fn is_final(self) -> bool {
        matches!(self, Self::Unknown | Self::Sent(Status::Completed | Status::Failed | Status::Canceled))
    }
}

/// Where an error came from if this server noticed it.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Origin {
    /// What the parse server answered.
    pub upstream_status: Option<u16>,
    /// What callers get.
    pub http_status: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fault {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param: Option<String>,
    /// `None` if the task itself failed.
    #[serde(flatten)]
    pub origin: Option<Origin>,
}

/// The task on the parse server.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Remote {
    #[serde(flatten)]
    pub task: TaskState,
    /// Whether more is known than what the answer to its creation said.
    pub details_loaded: bool,
}

/// A request and what became of it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub request_id: String,
    pub filename: String,
    pub size: u64,
    pub sha256sum: String,
    pub options: Options,
    /// The file, until the parse server has it.
    pub source_path: Option<PathBuf>,
    pub fingerprint: String,
    pub status: Stage,
    pub remote: Option<Remote>,
    pub error: Option<Fault>,
    /// When it ended, in seconds since 1970.
    pub terminal_at: Option<f64>,
}

impl Record {
    /// Whether nothing more will happen.
    pub fn is_over(&self) -> bool {
        let lacks_details = self.remote.as_ref().is_some_and(|remote| !remote.details_loaded);
        self.status.is_final() && !(self.status == Stage::Sent(Status::Completed) && lacks_details)
    }

    /// Fails with the last error, if there is one.
    pub fn check(&self) -> Result<(), Refusal> {
        let Some(fault) = &self.error else { return Ok(()) };
        let is_conflict = matches!(self.status, Stage::Unknown | Stage::Sent(Status::Canceled));
        let usual = if is_conflict { 409 } else { 502 };
        Err(Refusal {
            status: fault.origin.map_or(usual, |origin| origin.http_status),
            upstream: fault.origin.and_then(|origin| origin.upstream_status),
            ..Refusal::new(usual, &fault.code, &fault.message)
        })
    }
}

/// The same for the same file with the same options.
pub fn fingerprint(filename: &str, size: u64, sha256: &str, options: &Options) -> String {
    let json = |value: &str| serde_json::Value::from(value).to_string();
    let formats: Vec<String> = options.output_formats.iter().map(|format| json(format)).collect();
    let text = format!(
        "{{\"filename\": {}, \"options\": {{\"ocr_mode\": {}, \"output_formats\": [{}], \"page_range\": {}, \
         \"tier\": {}}}, \"sha256sum\": {}, \"size\": {size}}}",
        json(filename),
        json(&options.ocr_mode),
        formats.join(", "),
        json(&options.page_range),
        options.tier.as_deref().map_or("null".into(), json),
        json(sha256),
    );
    hash(text.as_bytes())
}

pub fn hash(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|byte| format!("{byte:02x}")).collect()
}

pub struct Store {
    /// Held as long as this server uses the folder.
    _lock: File,
    pub sources: PathBuf,
    pub results: PathBuf,
    connection: Mutex<Connection>,
}

fn failed(e: rusqlite::Error) -> io::Error {
    io::Error::other(e)
}

fn files_in(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let paths = fs::read_dir(folder)?.map(|entry| entry.map(|entry| entry.path()));
    paths.filter(|path| path.as_ref().map_or(true, |path| path.is_file())).collect()
}

impl Store {
    /// Requests to one parse server with one key are apart from all others.
    pub fn open(root: &Path, url: &str, key: &str) -> io::Result<(Self, Vec<Record>)> {
        fs::create_dir_all(root)?;
        let lock = File::create(root.join(".lock"))?;
        lock.try_lock().map_err(|_| io::Error::other("another file-parse-server is using this state directory"))?;
        let folder = root.join(format!("tasks-v5-{}", hash(format!("{url}\0{key}").as_bytes())));
        let (sources, results) = (folder.join("sources"), folder.join("results"));
        fs::create_dir_all(&sources)?;
        fs::create_dir_all(&results)?;
        for path in files_in(&results)? {
            fs::remove_file(path)?;
        }
        let connection = Connection::open(folder.join("requests.sqlite3")).map_err(failed)?;
        let read = || -> rusqlite::Result<Vec<String>> {
            connection.pragma_update(None, "journal_mode", "WAL")?;
            connection.pragma_update(None, "synchronous", "FULL")?;
            let table = "CREATE TABLE IF NOT EXISTS requests (request_id TEXT PRIMARY KEY, data TEXT NOT NULL)";
            connection.execute(table, [])?;
            connection.prepare("SELECT data FROM requests")?.query_map([], |row| row.get(0))?.collect()
        };
        let records = read().map_err(failed)?;
        let records = records.iter().map(|data| serde_json::from_str(data)).collect::<Result<Vec<Record>, _>>()?;
        let known: HashSet<&PathBuf> = records.iter().filter_map(|record| record.source_path.as_ref()).collect();
        for path in files_in(&sources)?.iter().filter(|path| !known.contains(path)) {
            fs::remove_file(path)?;
        }
        Ok((Self { _lock: lock, sources, results, connection: Mutex::new(connection) }, records))
    }

    pub fn save(&self, record: &Record) -> io::Result<()> {
        let data = serde_json::to_string(record)?;
        let connection = self.connection.lock().unwrap_or_else(PoisonError::into_inner);
        let command = "INSERT INTO requests(request_id, data) VALUES (?, ?) \
            ON CONFLICT(request_id) DO UPDATE SET data=excluded.data";
        connection.execute(command, params![record.request_id, data]).map(drop).map_err(failed)
    }

    pub fn delete(&self, id: &str) -> io::Result<()> {
        let connection = self.connection.lock().unwrap_or_else(PoisonError::into_inner);
        connection.execute("DELETE FROM requests WHERE request_id=?", [id]).map(drop).map_err(failed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_are_written_as_python_does() {
        let options = Options {
            tier: None,
            ocr_mode: "auto".into(),
            page_range: "1".into(),
            output_formats: vec!["default".into(), "html".into()],
        };
        // `fingerprint("ä.pdf", 3, "ab", options)` of Python
        let known = "8099d7f9ad284a805ee8e123bff7866091f700379846b1c65f54d0051545890b";
        assert_eq!(fingerprint("ä.pdf", 3, "ab", &options), known);
        let text = r#"{"request_id":"a","filename":"b","size":1,"sha256sum":"c","options":{"tier":null,"ocr_mode":"auto",
            "page_range":"","output_formats":["html"]},"source_path":null,"fingerprint":"d","status":"failed","remote":null,
            "error":{"code":"x","message":"y","upstream_status":null,"http_status":500},"terminal_at":1.5}"#;
        let record: Record = serde_json::from_str(text).unwrap();
        assert_eq!(record.status, Stage::Sent(Status::Failed));
        assert_eq!(record.check().unwrap_err().status, 500);
        let same: serde_json::Value = serde_json::from_str(text).unwrap();
        assert_eq!(serde_json::to_value(&record).unwrap(), same);
        assert_eq!(serde_json::to_value(Stage::Unknown).unwrap(), "submission_unknown");
    }
}
