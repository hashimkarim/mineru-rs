//! Gives files to the workers: the port of `kit/router/tasks.py`. Results
//! are loaded from the worker as soon as they are there.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use client::{Api, Detail, Error, Status, TaskState, Uploads};
use mineru::pdf::Stop;
use pyext::log::Logger;
use serde_json::json;

use super::pool::{Job, Need, Pool};
use crate::files::Files;
use crate::outcome;
use crate::problem::{Problem, Result};
use crate::request::{Input, Options, choose_tier, is_flash_only};
use crate::tasks::{Backend, Progress, Work};

const LOG: Logger = Logger("mineru.router");
/// The first and the longest time between two questions about a file.
const POLL: (Duration, Duration) = (Duration::from_millis(100), Duration::from_secs(1));
/// For how many seconds after the last question workers keep results in any
/// case.
const LEASE: &str = "120";

/// What a caller has had done.
#[derive(Clone, Copy, Debug, Default)]
pub struct Usage {
    pub jobs: usize,
    pub files: usize,
}

pub struct Router {
    pub pool: Arc<Pool>,
    files: Arc<Files>,
    usage: Mutex<HashMap<String, Usage>>,
    /// The files that are at workers.
    running: AtomicUsize,
}

fn unavailable(why: &str) -> Problem {
    Problem::new(503, "quality_tier_unavailable", why)
}

/// What a caller gets to know if a worker does not answer as it should.
fn read_error(e: Error, worker: &str) -> Problem {
    match e {
        Error::Transport(_, why) if why.starts_with("timeout") => {
            Problem::new(504, "upstream_timeout", format!("Upstream {worker} timed out"))
        }
        Error::Transport(..) | Error::Stopped => {
            Problem::new(502, "upstream_unavailable", format!("Upstream {worker} is unavailable"))
        }
        Error::Refused { detail, .. } if matches!(detail.code.as_str(), "http_error" | "unknown") => {
            Problem::new(502, "invalid_upstream_response", detail.message)
        }
        Error::Refused { status, detail } => Problem { detail, ..Problem::new(status, "", "") },
        Error::Protocol(why) | Error::Damaged(why) => Problem::new(502, "invalid_upstream_response", why),
        Error::Local(why) => Problem::internal(why),
    }
}

/// The caller as the workers see it.
fn as_caller(api: &Api, owner: &str, stop: Stop) -> Api {
    let login = (!owner.is_empty()).then(|| ("authorization", owner.to_string()));
    let headers = login.into_iter().chain([("x-mineru-task-lease-seconds", LEASE.into())]).collect();
    api.with(headers, stop)
}

fn need(options: &Options, input: &Input) -> Need {
    Need {
        tier: options.tier.filter(|_| !is_flash_only(&input.name)),
        source: if input.url.is_some() { "url" } else { "upload" },
        formats: options.formats.iter().map(|format| format.name().into()).collect(),
    }
}

/// How a file came to its end without a result.
enum End {
    /// `None` if the worker did not say why.
    Failed(Option<Detail>),
    /// Nobody needs it any more.
    Stopped,
}

impl Router {
    pub fn new(pool: Arc<Pool>, files: Arc<Files>) -> Arc<Self> {
        Arc::new(Self { pool, files, usage: Mutex::default(), running: AtomicUsize::new(0) })
    }

    pub fn usage(&self, owner: &str) -> Usage {
        self.usage.lock().unwrap_or_else(PoisonError::into_inner).get(owner).copied().unwrap_or_default()
    }

    fn count(&self, owner: &str, change: impl FnOnce(&mut Usage)) {
        change(self.usage.lock().unwrap_or_else(PoisonError::into_inner).entry(owner.into()).or_default());
    }

    /// Waits until no worker has a file any more, but not for ever.
    pub fn finish(&self, most: Duration) {
        let end = Instant::now() + most;
        while self.running.load(Ordering::Acquire) > 0 && Instant::now() < end {
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn convert(&self, work: &Work) -> std::result::Result<(), End> {
        let (options, input, owner) = (&work.options, &work.input, &work.report.owner);
        let need = need(options, input);
        let failed = |problem: Problem| End::Failed(Some(problem.detail));
        let job = self.pool.reserve(&need).ok_or_else(|| failed(unavailable("No capable worker is available")))?;
        let api = as_caller(&job.api, owner, work.stop.clone());
        let mut file = json!({"file_name": input.name});
        if let Some(url) = &input.url {
            file["url"] = url.as_str().into();
        }
        let source = work.source.as_ref();
        if let Some(bytes) = source.map(|source| source.bytes).or(input.bytes) {
            file["bytes"] = bytes.into();
        }
        if let Some(sha256) = source.map(|source| &source.sha256).or(input.sha256.as_ref()) {
            file["sha256sum"] = sha256.as_str().into();
        }
        if !input.pages.is_empty() {
            file["page_range"] = input.pages.as_str().into();
        }
        let mut order = json!({"files": [file], "ocr_mode": options.ocr.name(), "output_formats": need.formats});
        if let Some(tier) = need.tier {
            order["tier"] = tier.name().into();
        }
        let id = &job.worker.id;
        let created = api.create(&order).map_err(|e| failed(read_error(e, id)))?;
        self.count(owner, |usage| usage.jobs += 1);
        let result = self.follow(work, &job, &api, created.clone(), &need.formats);
        if result.is_err() && !job.is_lost() {
            api.cancel(&created.task_id);
        }
        result
    }

    /// Asks for a file until it is done, however long the worker is away.
    fn follow(
        &self,
        work: &Work,
        job: &Job,
        api: &Api,
        created: TaskState,
        formats: &[String],
    ) -> std::result::Result<(), End> {
        let fail = |e: Error| match e {
            Error::Stopped => End::Stopped,
            _ if job.is_lost() => {
                End::Failed(Some(Detail::new("worker_restarted", "Worker was replaced; please retry")))
            }
            Error::Refused { status: 404, .. } => {
                End::Failed(Some(Detail::new("upstream_task_lost", "Upstream task no longer exists")))
            }
            e => End::Failed(Some(read_error(e, &job.worker.id).detail)),
        };
        let mut task = created;
        if let Some(source) = &work.source
            && task.file().status == Status::WaitingFile
        {
            task = api.upload(task, &source.path, &mut Uploads::default()).map_err(fail)?;
        }
        let mut wait = POLL.0;
        loop {
            if work.stop.is_asked() {
                return Err(End::Stopped);
            }
            match api.query(&task) {
                Ok(now) => task = now,
                Err(Error::Transport(..)) if !job.is_lost() => {}
                Err(Error::Refused { status, .. }) if status != 404 && !job.is_lost() => {}
                Err(e) => return Err(fail(e)),
            }
            let file = task.file();
            let is_waiting = matches!(file.status, Status::WaitingFile | Status::Pending);
            let progress = Progress {
                status: if is_waiting { Status::Pending } else { Status::Running },
                started: task.started_at.clone(),
                bytes: file.bytes.filter(|_| work.input.url.is_some()),
                ..Progress::default()
            };
            work.report.report(progress);
            match file.status {
                Status::Completed => break,
                Status::Failed | Status::Canceled | Status::Partial => {
                    return Err(End::Failed(task.error.clone().or(file.error.clone())));
                }
                _ => {}
            }
            thread::sleep(wait);
            wait = (wait * 3 / 2).min(POLL.1);
        }
        let place = self.files.new_place();
        let task = api.download(&task, &place.0, |path| outcome::check(path, formats)).map_err(fail)?;
        let internal = |e: std::io::Error| End::Failed(Some(Problem::internal(e).detail));
        let result = self.files.adopt(&place.0).and_then(|incoming| incoming.keep()).map_err(internal)?;
        self.count(&work.report.owner, |usage| usage.files += 1);
        work.report.complete(&outcome::name(&work.input.name, formats), &result, task.file().parse.clone());
        Ok(())
    }
}

impl Backend for Arc<Router> {
    fn check(&self, owner: &str, options: &mut Options, inputs: &[Input]) -> Result<()> {
        options.tier = Some(choose_tier(options, inputs, &self.pool.tiers())?);
        let mut asked = Vec::new();
        for input in inputs {
            let able = self.pool.able(&need(options, input));
            let worker = able.first().ok_or_else(|| unavailable("No worker supports requested task formats"))?;
            if asked.contains(&worker.id) {
                continue;
            }
            // Fails if the worker does not let this caller in.
            let api = worker.api().ok_or_else(|| read_error(Error::Stopped, &worker.id))?;
            let api = as_caller(&api, owner, Stop::default());
            api.get(&format!("{}/v1/usage", api.base)).map_err(|e| read_error(e, &worker.id))?;
            asked.push(worker.id.clone());
        }
        Ok(())
    }

    fn start(&self, work: Work) {
        let router = self.clone();
        router.running.fetch_add(1, Ordering::AcqRel);
        thread::spawn(move || {
            if let Err(End::Failed(why)) = router.convert(&work) {
                let said = why.as_ref().map_or("the worker does not say why", |why| &why.message);
                LOG.error(&format!("{} cannot be converted: {said}", work.input.name));
                work.report.fail(why);
            }
            router.running.fetch_sub(1, Ordering::AcqRel);
        });
    }
}
