//! Takes requests to a parse server and follows them: the port of
//! `kit/file_parse/service.py`.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use client::{Api, Detail, Error, Status, Step, TaskState, Uploads};
use pyext::log::Logger;
use serde_json::json;
use tokio::sync::watch;

use super::Refusal;
use super::record::{Fault, Origin, Record, Remote, Stage, Store};
use crate::time::{now, token};

const LOG: Logger = Logger("mineru.file_parse");
/// How often the parse server is asked for the tasks.
const POLL: Duration = Duration::from_secs(2);
/// As many tasks are asked for at the same time.
const MOST_QUERIES: usize = 16;

type Result<T> = std::result::Result<T, Refusal>;

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A file that is deleted when this is dropped.
pub struct Temporary(pub PathBuf);

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

impl From<io::Error> for Refusal {
    fn from(e: io::Error) -> Self {
        LOG.error(&e.to_string());
        Self::new(500, "storage_error", "Cannot access the local storage")
    }
}

impl From<Error> for Refusal {
    fn from(e: Error) -> Self {
        let (code, status) = match &e {
            Error::Transport(Step::Request, _) | Error::Stopped => ("upstream_unreachable", 502),
            Error::Transport(Step::Upload, _) => ("upload_interrupted", 502),
            Error::Transport(Step::Download, _) => ("download_interrupted", 502),
            Error::Protocol(_) => ("upstream_protocol_error", 502),
            Error::Damaged(_) => ("invalid_result", 502),
            Error::Local(_) => ("storage_error", 500),
            Error::Refused { status, detail } => {
                // The client has names of its own for answers without one.
                let is_plain = match detail.code.as_str() {
                    "invalid_api_key" => detail.param.as_deref() == Some("parse_server.remote.api_key"),
                    code => matches!(code, "unknown" | "http_error"),
                };
                let code = if is_plain { "upstream_http_error" } else { &detail.code };
                return Self { upstream: Some(*status), ..Self::new(502, code, &detail.message) };
            }
        };
        Self::new(status, code, &e.to_string())
    }
}

/// Whether the parse server certainly made no task.
fn is_refused(e: &Error) -> bool {
    match e {
        Error::Refused { status: 503, detail } => detail.code == "quality_tier_unavailable",
        Error::Refused { status, .. } => *status < 500 && *status != 408,
        _ => false,
    }
}

pub struct Entry {
    record: Mutex<Record>,
    /// Held while its task is asked for.
    query: Mutex<()>,
    is_preparing: AtomicBool,
    /// Whether it was forgotten. Only changed while the record is held.
    is_gone: AtomicBool,
    changed: watch::Sender<()>,
}

impl Entry {
    fn new(record: Record) -> Arc<Self> {
        let changed = watch::Sender::new(());
        let (is_preparing, is_gone) = (false.into(), false.into());
        Arc::new(Self { record: Mutex::new(record), query: Mutex::default(), is_preparing, is_gone, changed })
    }

    pub fn record(&self) -> Record {
        locked(&self.record).clone()
    }
}

pub struct Gate {
    pub store: Store,
    api: Api,
    /// The seconds for which requests are known after they ended; 0 for ever.
    retention: u64,
    entries: Mutex<HashMap<String, Arc<Entry>>>,
}

impl Gate {
    /// Goes on with the requests that were not over when the last server
    /// ended.
    pub fn start(store: Store, records: Vec<Record>, api: Api, retention: u64) -> io::Result<Arc<Self>> {
        let gate = Arc::new(Self { store, api, retention, entries: Mutex::default() });
        for record in records {
            let entry = Entry::new(record);
            let record = entry.record();
            locked(&gate.entries).insert(record.request_id.clone(), entry.clone());
            if record.status == Stage::Submitting && record.remote.is_none() {
                gate.remember(&entry, unknown())?;
            } else if !record.is_over() {
                gate.prepare(&entry);
            }
        }
        gate.collect();
        let own = gate.clone();
        thread::spawn(move || own.watch());
        Ok(gate)
    }

    /// Ends the work of this server. The tasks go on.
    pub fn close(&self) {
        self.api.stop.ask();
    }

    fn is_expired(&self, record: &Record) -> bool {
        self.retention > 0 && record.terminal_at.is_some_and(|end| end + self.retention as f64 <= now())
    }

    /// Takes a request, or finds that it was taken before.
    pub fn accept(self: &Arc<Self>, record: Record) -> Result<Arc<Entry>> {
        let mut entries = locked(&self.entries);
        if let Some(entry) = entries.get(&record.request_id).cloned() {
            let known = entry.record();
            if !self.is_expired(&known) {
                if known.fingerprint != record.fingerprint {
                    let message = "request_id already identifies a different request";
                    return Err(Refusal::new(409, "request_id_conflict", message));
                }
                if let Some(source) = &record.source_path {
                    let _ = fs::remove_file(source);
                }
                if !known.is_over() {
                    self.prepare(&entry);
                }
                return Ok(entry);
            }
            self.remove(&mut entries, &entry)?;
        }
        self.store.save(&record)?;
        let id = record.request_id.clone();
        let entry = Entry::new(record);
        entries.insert(id, entry.clone());
        self.prepare(&entry);
        Ok(entry)
    }

    /// Any request, even one that expired.
    pub fn find(&self, id: &str) -> Option<Arc<Entry>> {
        locked(&self.entries).get(id).cloned()
    }

    pub fn get(&self, id: &str) -> Result<Arc<Entry>> {
        let entry = self.find(id).filter(|entry| !self.is_expired(&locked(&entry.record)));
        entry.ok_or_else(|| Refusal::new(404, "request_not_found", "Request was not found or its record expired"))
    }

    fn remove(&self, entries: &mut HashMap<String, Arc<Entry>>, entry: &Entry) -> io::Result<()> {
        let record = locked(&entry.record);
        self.store.delete(&record.request_id)?;
        if let Some(source) = &record.source_path {
            let _ = fs::remove_file(source);
        }
        entry.is_gone.store(true, Ordering::Relaxed);
        entries.remove(&record.request_id);
        Ok(())
    }

    fn collect(&self) {
        let mut entries = locked(&self.entries);
        let is_old = |entry: &&Arc<Entry>| {
            !entry.is_preparing.load(Ordering::Acquire) && self.is_expired(&locked(&entry.record))
        };
        let old: Vec<_> = entries.values().filter(is_old).cloned().collect();
        for entry in old {
            if let Err(e) = self.remove(&mut entries, &entry) {
                LOG.error(&format!("a request cannot be deleted: {e}"));
            }
        }
    }

    /// Changes a record on disk and then here.
    fn change(&self, entry: &Arc<Entry>, change: impl FnOnce(&mut Record)) -> io::Result<()> {
        let mut record = locked(&entry.record);
        if entry.is_gone.load(Ordering::Relaxed) {
            return Ok(());
        }
        let mut next = record.clone();
        change(&mut next);
        self.store.save(&next)?;
        if next.source_path.is_none()
            && let Some(source) = &record.source_path
        {
            let _ = fs::remove_file(source);
        }
        *record = next;
        entry.changed.send_replace(());
        Ok(())
    }

    /// Notes how the task is getting on.
    fn apply(&self, entry: &Arc<Entry>, task: &TaskState, has_details: bool) -> io::Result<()> {
        self.change(entry, |record| {
            let (file, status) = (task.file(), task.file().status);
            if record.remote.is_some() && record.status.is_final() && !status.is_final() {
                return;
            }
            record.remote = Some(Remote { task: task.clone(), details_loaded: has_details });
            record.status = Stage::Sent(status);
            if status != Status::WaitingFile {
                let fault = |detail: Detail| Fault {
                    code: detail.code,
                    message: detail.message,
                    param: detail.param,
                    origin: None,
                };
                record.error = file.error.clone().map(fault);
                record.source_path = None;
            }
            if matches!(status, Status::Failed | Status::Canceled) && record.error.is_none() {
                let (code, message) = (format!("task_{}", status.name()), format!("Upstream task {}", status.name()));
                record.error = Some(Fault { code, message, param: None, origin: None });
            }
            if record.status.is_final() {
                record.terminal_at.get_or_insert_with(now);
            }
        })
    }

    /// Notes an error. If there is a task, it may still come to its end.
    fn remember(&self, entry: &Arc<Entry>, refusal: Refusal) -> io::Result<()> {
        self.change(entry, |record| {
            let is_gone = matches!(refusal.upstream, Some(404 | 410));
            if record.remote.is_none() || is_gone {
                let is_unknown = record.remote.is_none() && refusal.code == "submission_unknown";
                record.status = if is_unknown { Stage::Unknown } else { Stage::Sent(Status::Failed) };
                record.terminal_at.get_or_insert_with(now);
                record.source_path = None;
            }
            let origin = Some(Origin { upstream_status: refusal.upstream, http_status: refusal.status });
            record.error = Some(Fault { code: refusal.code, message: refusal.message, param: None, origin });
        })
    }

    fn remember_safely(&self, entry: &Arc<Entry>, refusal: Refusal) {
        if self.api.stop.is_asked() {
            return;
        }
        if let Err(e) = self.remember(entry, refusal) {
            LOG.error(&format!("a request cannot be saved: {e}"));
        }
    }

    /// Makes the task and sends the file, if nobody does already.
    fn prepare(self: &Arc<Self>, entry: &Arc<Entry>) {
        if entry.is_preparing.swap(true, Ordering::AcqRel) {
            return;
        }
        let (gate, entry) = (self.clone(), entry.clone());
        thread::spawn(move || {
            if let Err(refusal) = gate.send(&entry) {
                gate.remember_safely(&entry, refusal);
            }
            entry.is_preparing.store(false, Ordering::Release);
            entry.changed.send_replace(());
        });
    }

    fn send(&self, entry: &Arc<Entry>) -> Result<()> {
        locked(&entry.record).error = None;
        let record = entry.record();
        if record.remote.is_none() {
            self.change(entry, |record| record.status = Stage::Submitting)?;
            let created = self.api.create(&order(&record)).map_err(|e| match e {
                Error::Stopped => Refusal::from(e),
                _ if is_refused(&e) => Refusal::from(e),
                _ => unknown(),
            })?;
            self.apply(entry, &created, false)?;
        }
        let mut task = self.refresh(entry)?;
        if task.file().status != Status::WaitingFile {
            return Ok(());
        }
        let missing = || Refusal::new(502, "source_unavailable", "The retained source is unavailable");
        let source = record.source_path.filter(|path| path.is_file()).ok_or_else(missing)?;
        let mut uploads = Uploads::default();
        while task.file().status == Status::WaitingFile {
            let is_late = task.file().upload.as_ref().is_some_and(|link| link.expires_at as f64 <= now());
            if is_late && !uploads.is_there {
                return Err(Refusal::new(410, "upload_expired", "The task upload link has expired"));
            }
            task = self.api.upload(task, &source, &mut uploads)?;
            if task.file().status == Status::WaitingFile {
                self.pause()?;
                task = self.api.query(&task)?;
            }
        }
        Ok(self.apply(entry, &task, true)?)
    }

    fn pause(&self) -> Result<()> {
        let end = Instant::now() + POLL;
        while Instant::now() < end {
            if self.api.stop.is_asked() {
                return Err(Error::Stopped.into());
            }
            thread::sleep(POLL / 20);
        }
        Ok(())
    }

    /// Asks the parse server for the task.
    pub fn refresh(&self, entry: &Arc<Entry>) -> Result<TaskState> {
        let _turn = locked(&entry.query);
        let missing = || Refusal::new(409, "task_not_created", "No confirmed upstream task is available");
        let remote = entry.record().remote.ok_or_else(missing)?;
        let task = self.api.query(&remote.task)?;
        self.apply(entry, &task, true)?;
        Ok(task)
    }

    /// Follows the tasks until this server ends.
    fn watch(self: Arc<Self>) {
        while self.pause().is_ok() {
            let is_waiting = |entry: &Arc<Entry>| {
                let record = locked(&entry.record);
                record.remote.is_some() && !record.is_over() && !entry.is_preparing.load(Ordering::Acquire)
            };
            let entries: Vec<_> = locked(&self.entries).values().cloned().collect();
            let entries: Vec<_> = entries.into_iter().filter(is_waiting).collect();
            for some in entries.chunks(MOST_QUERIES) {
                thread::scope(|scope| {
                    for entry in some {
                        scope.spawn(|| {
                            if let Err(refusal) = self.refresh(entry) {
                                self.remember_safely(entry, refusal);
                            }
                        });
                    }
                });
            }
            self.collect();
        }
    }

    /// Waits for the result, for so many seconds after the parse server has
    /// the file. Gives whether it is there.
    pub async fn wait(&self, entry: &Entry, seconds: u64) -> Result<bool> {
        let mut changes = entry.changed.subscribe();
        // The sender is in the entry, so there is always one.
        while entry.is_preparing.load(Ordering::Acquire) {
            let _ = changes.changed().await;
        }
        loop {
            let record = entry.record();
            record.check()?;
            let is_sent = |remote: &Remote| remote.task.file().status != Status::WaitingFile;
            if record.status.is_final() || record.remote.as_ref().is_some_and(is_sent) {
                break;
            }
            let _ = changes.changed().await;
        }
        if seconds == 0 {
            return Ok(false);
        }
        let end = tokio::time::Instant::now() + Duration::from_secs(seconds);
        loop {
            let record = entry.record();
            record.check()?;
            if record.status == Stage::Sent(Status::Completed) {
                return Ok(true);
            }
            if tokio::time::timeout_at(end, changes.changed()).await.is_err() {
                return Ok(entry.record().status == Stage::Sent(Status::Completed));
            }
        }
    }

    /// Loads the result.
    pub fn load(&self, entry: &Arc<Entry>) -> Result<Temporary> {
        let task = self.refresh(entry)?;
        let status = task.file().status;
        if matches!(status, Status::Failed | Status::Canceled) {
            entry.record().check()?;
        }
        if status != Status::Completed {
            return Err(Refusal::new(409, "result_not_ready", "The result is not ready"));
        }
        let place = Temporary(self.store.results.join(format!("result-{}", token(12))));
        let formats = entry.record().options.output_formats;
        let task = self.api.download(&task, &place.0, |path| check_result(path, &formats))?;
        self.apply(entry, &task, true)?;
        Ok(place)
    }
}

fn unknown() -> Refusal {
    Refusal::new(502, "submission_unknown", "Task creation outcome is unknown; not resubmitting")
}

/// What the parse server is asked for.
fn order(record: &Record) -> serde_json::Value {
    let options = &record.options;
    let mut order = json!({
        "ocr_mode": options.ocr_mode,
        "page_range": options.page_range,
        "output_formats": options.output_formats,
        "files": [{"file_name": record.filename, "bytes": record.size, "sha256sum": record.sha256sum}],
    });
    if let Some(tier) = &options.tier {
        order["tier"] = tier.as_str().into();
    }
    order
}

/// Whether a file is what was asked for.
fn check_result(path: &Path, formats: &[String]) -> std::result::Result<(), String> {
    let is_only = |format: &str| formats == [format];
    if !is_only("html") {
        let names = client::check_archive(path)?;
        let is_whole = !is_only("docx") || names.iter().any(|name| name == "word/document.xml");
        return if is_whole { Ok(()) } else { Err("no Word document".into()) };
    }
    let mut start = Vec::new();
    let file = File::open(path).map_err(|e| e.to_string())?;
    file.take(1 << 18).read_to_end(&mut start).map_err(|e| e.to_string())?;
    let is_page = String::from_utf8_lossy(&start).to_lowercase().contains("<html");
    if is_page { Ok(()) } else { Err("no HTML document".into()) }
}
