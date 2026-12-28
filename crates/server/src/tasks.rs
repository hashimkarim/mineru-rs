//! Tasks and what became of them: the port of `tasks/service.py`. Python asks
//! for the state of the files; here whoever converts them reports it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use mineru::pdf::Stop;
use serde::Serialize;

use crate::files::{Blob, Files, Incoming};
use crate::problem::{Detail, Problem, Result};
use crate::request::{Input, Options};
use crate::time::{now, stamp, token};

/// The seconds in which files can be sent.
pub const UPLOAD_SECONDS: u64 = 3600;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    #[default]
    WaitingFile,
    Pending,
    Running,
    Completed,
    /// Some files of the task failed.
    Partial,
    Failed,
    Canceled,
}

impl Status {
    pub fn is_final(self) -> bool {
        matches!(self, Self::Completed | Self::Partial | Self::Failed | Self::Canceled)
    }

    fn name(self) -> &'static str {
        match self {
            Self::WaitingFile => "waiting-file",
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Partial => "partial",
            Self::Failed => "failed",
            Self::Canceled => "canceled",
        }
    }
}

/// How a file was converted.
#[derive(Clone, Debug, Serialize, serde::Deserialize)]
pub struct Parsed {
    pub tier: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parser_version: Option<String>,
}

/// What is known about a file.
#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub status: Status,
    pub started: Option<String>,
    /// The size of what was downloaded.
    pub bytes: Option<u64>,
    pub parsed: Option<Parsed>,
    pub error: Option<Detail>,
}

pub struct Entry {
    pub id: String,
    pub input: Input,
    pub progress: Progress,
    /// Whether it was sent. It is only kept here until it is converted.
    has_source: bool,
    is_receiving: bool,
    /// Only one request at a time sends a file.
    turn: Arc<tokio::sync::Mutex<()>>,
    stop: Stop,
}

pub struct Task {
    pub id: String,
    owner: String,
    pub options: Arc<Options>,
    pub entries: Vec<Entry>,
    pub created: String,
    pub finished: Option<String>,
    pub status: Status,
    /// When files can no longer be sent.
    pub uploads_end: u64,
    /// Until when somebody needs the results in any case.
    lease_end: f64,
    /// When the time began after which the task is forgotten.
    released: Option<f64>,
}

impl Task {
    fn update(&mut self) {
        if self.status.is_final() {
            return;
        }
        let has = |status| self.entries.iter().any(|entry| entry.progress.status == status);
        self.status = if has(Status::Running) {
            Status::Running
        } else if has(Status::Pending) {
            Status::Pending
        } else if has(Status::WaitingFile) {
            Status::WaitingFile
        } else if !has(Status::Completed) {
            Status::Failed
        } else if self.entries.iter().all(|entry| entry.progress.status == Status::Completed) {
            Status::Completed
        } else {
            Status::Partial
        };
        if self.status.is_final() {
            self.finished = Some(stamp());
        }
    }

    /// Gives up files that were not sent in time.
    fn expire_uploads(&mut self) {
        if self.status == Status::Canceled || self.uploads_end as f64 > now() {
            return;
        }
        for entry in &mut self.entries {
            if entry.waits_for_upload() {
                entry.progress.status = Status::Failed;
                entry.progress.error = Some(Detail::new("upload_expired", "Upload expired"));
            }
        }
        self.update();
    }

    /// Whether the file can be sent now.
    pub fn takes_upload(&self, entry: &Entry) -> bool {
        entry.waits_for_upload() && self.status != Status::Canceled && self.uploads_end as f64 > now()
    }

    fn set_lease(&mut self, seconds: Option<u64>) -> Result<()> {
        let Some(seconds) = seconds else { return Ok(()) };
        if seconds > 0 && self.released.is_some() {
            return Err(Problem::new(409, "task_lease_ended", "Task result lease has already ended"));
        }
        self.lease_end = if seconds > 0 { now() + seconds as f64 } else { 0.0 };
        Ok(())
    }
}

impl Entry {
    fn waits_for_upload(&self) -> bool {
        self.input.url.is_none()
            && !self.has_source
            && !self.is_receiving
            && self.progress.status == Status::WaitingFile
    }
}

/// A file to convert, for whoever does it.
pub struct Work {
    pub input: Input,
    pub options: Arc<Options>,
    /// What was sent. `None` if it has to be downloaded.
    pub source: Option<Blob>,
    /// Asked when nobody needs the result any more.
    pub stop: Stop,
    pub report: Reporter,
}

/// Converts files, here or on another computer.
pub trait Backend: Send + Sync {
    /// Refuses what it cannot do, and chooses the tier.
    fn check(&self, owner: &str, options: &mut Options, inputs: &[Input]) -> Result<()>;

    /// Takes a file. It must not wait for the end.
    fn start(&self, work: Work);
}

/// Tells how a file is getting on.
pub struct Reporter {
    tasks: Weak<Tasks>,
    task: String,
    pub file: String,
    pub owner: String,
}

impl Reporter {
    /// Changes what is known about the file unless it has its end already.
    fn change(&self, change: impl FnOnce(&Tasks, &mut Progress)) {
        let Some(tasks) = self.tasks.upgrade() else { return };
        let mut state = tasks.state();
        let Some(task) = state.by_id.get_mut(&self.task) else { return };
        let Some(entry) = task.entries.iter_mut().find(|entry| entry.id == self.file) else { return };
        if entry.progress.status.is_final() {
            return;
        }
        change(&tasks, &mut entry.progress);
        task.update();
        tasks.settle(task);
    }

    pub fn report(&self, progress: Progress) {
        self.change(|_, place| *place = progress);
    }

    pub fn fail(&self, error: Detail) {
        self.change(|_, place| {
            place.status = Status::Failed;
            place.error = Some(error);
        });
    }

    /// The file is done, with this result.
    pub fn complete(&self, name: &str, result: &Blob, parsed: Parsed) {
        self.change(|tasks, place| {
            tasks.files.publish(&self.file, name, result, true, &self.owner);
            place.status = Status::Completed;
            place.parsed = Some(parsed);
        });
    }
}

#[derive(Default)]
struct State {
    by_id: HashMap<String, Task>,
    is_closing: bool,
}

pub struct Tasks {
    pub files: Arc<Files>,
    backend: Box<dyn Backend>,
    state: Mutex<State>,
}

fn closing() -> Problem {
    Problem::new(503, "server_shutting_down", "Server is shutting down")
}

fn canceled() -> Problem {
    Problem::new(409, "task_already_terminal", "Task was canceled during upload")
}

fn wrong_size(message: &str) -> Problem {
    Problem::new(400, "upload_size_mismatch", message)
}

/// A file while it is sent. If this is dropped, it can be sent again.
pub struct Receiving {
    tasks: Arc<Tasks>,
    task: String,
    entry: String,
    input: Input,
    stop: Stop,
    incoming: Option<Incoming>,
    _turn: tokio::sync::OwnedMutexGuard<()>,
}

impl Drop for Receiving {
    fn drop(&mut self) {
        let mut state = self.tasks.state();
        let Some(task) = state.by_id.get_mut(&self.task) else { return };
        if let Some(entry) = task.entries.iter_mut().find(|entry| entry.id == self.entry) {
            entry.is_receiving = false;
        }
        task.expire_uploads();
        self.tasks.settle(task);
    }
}

impl Receiving {
    pub fn write(&mut self, data: &[u8]) -> Result<()> {
        if self.stop.is_asked() {
            return Err(canceled());
        }
        let incoming = self.incoming.as_mut().expect("it is not finished");
        if self.input.bytes.is_some_and(|bytes| incoming.bytes + data.len() as u64 > bytes) {
            return Err(wrong_size("Declared size does not match uploaded bytes"));
        }
        Ok(incoming.write(data)?)
    }

    /// Checks the file and has it converted.
    pub fn finish(mut self) -> Result<()> {
        let incoming = self.incoming.take().expect("it is only finished once");
        if incoming.bytes == 0 {
            return Err(Problem::invalid("Empty files are not supported").at("files"));
        }
        if self.input.bytes.is_some_and(|bytes| incoming.bytes != bytes) {
            return Err(wrong_size("Declared size does not match uploaded bytes"));
        }
        if self.input.sha256.as_ref().is_some_and(|sha256| *sha256 != incoming.sha256()) {
            return Err(Problem::new(400, "file_hash_mismatch", "SHA-256 mismatch"));
        }
        let blob = incoming.keep()?;
        if self.stop.is_asked() {
            return Err(canceled());
        }
        self.tasks.start(&self.task, &self.entry, Some(blob));
        Ok(())
    }
}

impl Tasks {
    pub fn new(files: Arc<Files>, backend: Box<dyn Backend>) -> Arc<Self> {
        Arc::new(Self { files, backend, state: Mutex::default() })
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Lets the results expire once nobody needs the task any more.
    fn settle(&self, task: &mut Task) {
        let is_over = task.status.is_final() && !task.entries.iter().any(|entry| entry.is_receiving);
        if is_over && task.released.is_none() && task.lease_end <= now() {
            let now = now();
            let ids: Vec<String> = task.entries.iter().map(|entry| entry.id.clone()).collect();
            self.files.release(&ids, now);
            task.released = Some(now);
        }
    }

    /// Gives up and forgets what is due. To be called about once a second.
    pub fn sweep(&self) {
        let mut state = self.state();
        for task in state.by_id.values_mut() {
            task.expire_uploads();
            self.settle(task);
        }
        let is_over = |from| self.files.expiry(from).is_some_and(|end| end <= now());
        state.by_id.retain(|_, task| !task.released.is_some_and(is_over));
    }

    pub fn create(
        self: &Arc<Self>,
        owner: &str,
        mut options: Options,
        inputs: Vec<Input>,
        lease: Option<u64>,
    ) -> Result<String> {
        if self.state().is_closing {
            return Err(closing());
        }
        self.backend.check(owner, &mut options, &inputs)?;
        let id = format!("job_{}", token(12));
        let mut ready = Vec::new();
        let mut entries = Vec::new();
        for input in inputs {
            let file = format!("file-{}", token(12));
            let hash = input.sha256.as_ref().filter(|_| input.url.is_none());
            let known = hash.and_then(|sha256| self.files.find(sha256, owner));
            if known.as_ref().is_some_and(|blob| Some(blob.bytes) != input.bytes) {
                return Err(wrong_size("Declared size does not match cached bytes"));
            }
            if known.is_some() || input.url.is_some() {
                ready.push((file.clone(), known));
            }
            entries.push(Entry {
                id: file,
                input,
                progress: Progress::default(),
                has_source: false,
                is_receiving: false,
                turn: Arc::default(),
                stop: Stop::default(),
            });
        }
        let mut task = Task {
            id: id.clone(),
            owner: owner.into(),
            options: Arc::new(options),
            entries,
            created: stamp(),
            finished: None,
            status: Status::WaitingFile,
            uploads_end: now() as u64 + UPLOAD_SECONDS,
            lease_end: 0.0,
            released: None,
        };
        task.set_lease(lease)?;
        self.state().by_id.insert(id.clone(), task);
        for (file, blob) in ready {
            self.start(&id, &file, blob);
        }
        Ok(id)
    }

    /// Has a file converted that was sent, or that has to be downloaded.
    fn start(self: &Arc<Self>, id: &str, file: &str, source: Option<Blob>) {
        let work = {
            let mut state = self.state();
            let Some(task) = state.by_id.get_mut(id) else { return };
            let is_canceled = task.status == Status::Canceled;
            let Some(entry) = task.entries.iter_mut().find(|entry| entry.id == file) else { return };
            if is_canceled || entry.progress.status.is_final() {
                return;
            }
            if let Some(source) = &source {
                // Kept under a name of its own, so that it need not be sent
                // again soon.
                let name = format!("source-{file}");
                self.files.publish(&name, &entry.input.name, source, false, &task.owner);
                self.files.release(&[name], now());
                entry.has_source = true;
                entry.progress.status = Status::Pending;
            }
            let owner = task.owner.clone();
            let report = Reporter { tasks: Arc::downgrade(self), task: id.into(), file: file.into(), owner };
            let (input, stop) = (entry.input.clone(), entry.stop.clone());
            task.update();
            Work { input, options: task.options.clone(), source, stop, report }
        };
        self.backend.start(work);
    }

    /// Looks at a task of this caller, or changes it.
    pub fn with<T>(&self, owner: &str, id: &str, look: impl FnOnce(&mut Task) -> Result<T>) -> Result<T> {
        self.sweep();
        let mut state = self.state();
        let task = state.by_id.get_mut(id).filter(|task| task.owner == owner);
        look(task.ok_or_else(|| Problem::new(404, "task_not_found", format!("Task {id} not found")))?)
    }

    pub fn set_lease(&self, owner: &str, id: &str, seconds: Option<u64>) -> Result<()> {
        self.with(owner, id, |task| task.set_lease(seconds))
    }

    /// Prepares for a file to be sent. `length` is what the request says of
    /// its size. `None` if it was sent before.
    pub async fn receive(
        self: &Arc<Self>,
        owner: &str,
        id: &str,
        file: &str,
        length: Option<&str>,
    ) -> Result<Option<Receiving>> {
        let turn = self.with(owner, id, |task| {
            let entry = task.entries.iter().find(|entry| entry.id == file);
            let entry = entry.ok_or_else(|| Problem::new(404, "upload_not_found", "Unknown file_id"))?;
            if entry.input.url.is_some() {
                return Err(Problem::invalid("URL inputs do not accept uploads"));
            }
            Ok(entry.turn.clone())
        })?;
        let turn = turn.lock_owned().await;
        let (input, stop) = match self.with(owner, id, |task| {
            if task.uploads_end as f64 <= now() {
                return Err(Problem::new(410, "upload_expired", "Upload link expired"));
            }
            if task.status == Status::Canceled {
                return Err(Problem::new(409, "task_already_terminal", "Task was canceled"));
            }
            let entry = task.entries.iter_mut().find(|entry| entry.id == file);
            let entry = entry.ok_or_else(|| Problem::new(404, "upload_not_found", "Unknown file_id"))?;
            if entry.has_source {
                return Ok(None);
            }
            if entry.progress.status != Status::WaitingFile {
                return Err(Problem::new(409, "file_already_terminal", "File no longer accepts uploads"));
            }
            if let Some(length) = length {
                let length = length.trim().parse().map_err(|_| wrong_size("Invalid Content-Length"))?;
                if entry.input.bytes != Some(length) {
                    return Err(wrong_size("Content-Length does not match declared file size"));
                }
            }
            entry.is_receiving = true;
            Ok(Some((entry.input.clone(), entry.stop.clone())))
        })? {
            Some(expected) => expected,
            None => return Ok(None),
        };
        let (task, entry) = (id.into(), file.into());
        let mut out = Receiving { tasks: self.clone(), task, entry, input, stop, incoming: None, _turn: turn };
        out.incoming = Some(self.files.receive()?);
        Ok(Some(out))
    }

    /// Stops what is not done yet.
    pub fn cancel(&self, owner: &str, id: &str) -> Result<()> {
        self.with(owner, id, |task| {
            if task.status.is_final() {
                let message = format!("Task is {}", task.status.name());
                return Err(Problem::new(409, "task_already_terminal", message));
            }
            self.cancel_task(task);
            Ok(())
        })
    }

    fn cancel_task(&self, task: &mut Task) {
        task.status = Status::Canceled;
        task.finished = Some(stamp());
        for entry in &mut task.entries {
            if !entry.progress.status.is_final() {
                entry.progress.status = Status::Canceled;
                entry.stop.ask();
            }
        }
        self.settle(task);
    }

    /// Takes no more tasks and stops those that there are.
    pub fn close(&self) {
        let mut state = self.state();
        state.is_closing = true;
        for task in state.by_id.values_mut().filter(|task| !task.status.is_final()) {
            self.cancel_task(task);
        }
    }
}
