//! Converts the files of tasks on this computer: the port of `ExecutionStore`
//! in `parser/api_server.py`.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use blocks::document::Tier;
use markup::page;
use mineru::error::{Code, Error};
use mineru::input::{self, Origin};
use mineru::models::Models;
use mineru::pdf::Stop;
use mineru::selection::Selection;
use pyext::log::Logger;
use render::Delimiters;

use crate::VERSION;
use crate::download::{Download, Downloads};
use crate::files::{Blob, Files};
use crate::problem::{Detail, Problem, Result};
use crate::request::{Input, Options, choose_tier, web_address};
use crate::tasks::{Backend, Parsed, Progress, Reporter, Status, Work};
use crate::time::{now, stamp};

const LOG: Logger = Logger("mineru.server");

/// How the server converts.
pub struct Settings {
    pub tiers: Vec<Tier>,
    /// Whether they were chosen for this computer.
    pub is_automatic: bool,
    /// How many files are converted at a time.
    pub concurrency: usize,
    /// The longest time for a file.
    pub task_timeout: Duration,
    pub url_timeout: Duration,
    pub max_url_bytes: u64,
    pub allows_http: bool,
    pub options: mineru::pdf::Options,
    pub delimiters: Delimiters,
}

impl From<Error> for Detail {
    fn from(e: Error) -> Self {
        let param = match e.code {
            Code::PageRangeInvalid => Some("page_range".into()),
            Code::FileTypeUnsupported => Some("input".into()),
            _ => None,
        };
        Self { param, ..Self::new(e.code.name(), e.message) }
    }
}

/// What was converted since the start.
#[derive(Clone, Copy, Default)]
pub struct Usage {
    pub pages: usize,
    pub files: usize,
    pub jobs: usize,
}

/// A file with all that is needed to convert it.
struct Job {
    work: Work,
    source: Blob,
    page: page::Source,
    /// A page by what its server said, as its name does not tell.
    is_page: bool,
    started: Option<String>,
    /// The time that the download took.
    before: Duration,
}

/// A conversion that runs.
struct Running {
    number: usize,
    deadline: Instant,
    stop: Stop,
    report: Arc<Reporter>,
}

#[derive(Default)]
struct State {
    downloads: VecDeque<Work>,
    jobs: VecDeque<Job>,
    running: Vec<Running>,
    usage: Usage,
    is_closing: bool,
    /// A conversion hangs, so nothing can be converted any more.
    broken: Option<Detail>,
}

pub struct Local {
    pub settings: Settings,
    files: Arc<Files>,
    models: Models,
    downloads: Downloads,
    /// Why the models could not be loaded at the start.
    unloaded: Mutex<Option<Detail>>,
    state: Mutex<State>,
    changed: Condvar,
}

fn held<T>(place: &Mutex<T>) -> MutexGuard<'_, T> {
    place.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Local {
    /// Starts the threads that convert.
    pub fn start(settings: Settings, files: Arc<Files>, models: Models) -> Arc<Self> {
        let downloads = Downloads::new(settings.url_timeout, settings.max_url_bytes);
        let count = settings.concurrency.max(1);
        let state = Mutex::default();
        let out = Arc::new(Self {
            settings,
            files,
            models,
            downloads,
            unloaded: Mutex::default(),
            state,
            changed: Condvar::new(),
        });
        for number in 0..count {
            let own = out.clone();
            thread::spawn(move || own.download_all());
            let own = out.clone();
            thread::spawn(move || own.convert_all(number));
        }
        let own = out.clone();
        thread::spawn(move || own.watch());
        out
    }

    fn state(&self) -> MutexGuard<'_, State> {
        held(&self.state)
    }

    pub fn usage(&self) -> Usage {
        self.state().usage
    }

    /// What the models run on, once that is known.
    pub fn device(&self) -> Option<&'static str> {
        (self.settings.is_automatic || self.models.are_used()).then_some("cpu")
    }

    /// Fails if the server cannot convert.
    pub fn check_ready(&self) -> Result<()> {
        let broken = self.state().broken.clone().or_else(|| held(&self.unloaded).clone());
        broken.map_or(Ok(()), |detail| Err(Problem::new(503, &detail.code, detail.message)))
    }

    /// Loads the models. If that fails, the server says so from then on.
    pub fn load_models(&self) {
        let tier = self.settings.tiers.iter().max_by_key(|tier| **tier as u8).copied().unwrap_or(Tier::Flash);
        let result = match tier {
            Tier::Flash => return,
            Tier::Basic => self.models.check_all(),
            Tier::Standard | Tier::Advanced => self.models.reader().map(drop).and_then(|()| self.models.check_all()),
        };
        match result {
            Ok(()) => LOG.info(&format!("the models for the tier {} are ready", tier.name())),
            Err(e) => {
                LOG.error(&format!("the models cannot be loaded: {e}"));
                *held(&self.unloaded) = Some(Detail::new("model_preload_failed", e.to_string()));
            }
        }
    }

    /// The next item of a queue, or `None` at the end.
    fn next<T>(&self, queue: impl Fn(&mut State) -> &mut VecDeque<T>) -> Option<T> {
        let mut state = self.state();
        loop {
            if state.is_closing || state.broken.is_some() {
                return None;
            }
            if let Some(item) = queue(&mut state).pop_front() {
                return Some(item);
            }
            state = self.changed.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn download_all(&self) {
        while let Some(work) = self.next(|state| &mut state.downloads) {
            if work.stop.is_asked() {
                continue;
            }
            let (started, start) = (stamp(), Instant::now());
            let progress = Progress { started: Some(started.clone()), ..Progress::default() };
            work.report.report(progress.clone());
            match self.downloads.get(&self.files, &work.input, &work.stop) {
                Ok(Download { blob, page, is_page }) => {
                    let bytes = Some(blob.bytes);
                    work.report.report(Progress { status: Status::Pending, bytes, ..progress });
                    let before = start.elapsed();
                    self.queue(Job { work, source: blob, page, is_page, started: Some(started), before });
                }
                Err(why) => {
                    LOG.error(&format!("{} cannot be downloaded: {}", work.input.name, why.message));
                    work.report.fail(why);
                }
            }
        }
    }

    fn queue(&self, job: Job) {
        let mut state = self.state();
        if let Some(broken) = &state.broken {
            job.work.report.fail(broken.clone());
        } else {
            state.jobs.push_back(job);
            self.changed.notify_all();
        }
    }

    fn convert_all(&self, number: usize) {
        while let Some(job) = self.next(|state| &mut state.jobs) {
            let Job { work, source, page, is_page, started, before } = job;
            if work.stop.is_asked() {
                continue;
            }
            let start = Instant::now();
            let report = Arc::new(work.report);
            let deadline = start + self.settings.task_timeout;
            let running = Running { number, deadline, stop: work.stop.clone(), report: report.clone() };
            self.state().running.push(running);
            self.changed.notify_all();
            let bytes = work.input.url.is_some().then_some(source.bytes);
            let started = Some(started.unwrap_or_else(stamp));
            let progress = Progress { status: Status::Running, started, bytes, ..Progress::default() };
            report.report(progress);
            let result = self.convert(&work.input, &work.options, &source, &page, is_page, &work.stop);
            drop(source);
            match result {
                Ok(Converted { name, result, tier, pages }) => {
                    let mut state = self.state();
                    state.usage.files += 1;
                    state.usage.pages += pages;
                    drop(state);
                    let duration_ms = Some((before + start.elapsed()).as_millis() as u64);
                    let parsed = Parsed { tier: tier.name().into(), duration_ms, parser_version: Some(VERSION.into()) };
                    report.complete(&name, &result, parsed);
                }
                Err(why) => {
                    LOG.error(&format!("{} cannot be converted: {}", work.input.name, why.message));
                    report.fail(why);
                }
            }
            self.state().running.retain(|running| running.number != number);
            self.changed.notify_all();
        }
    }

    fn convert(
        &self,
        input: &Input,
        options: &Options,
        source: &Blob,
        page: &page::Source,
        is_page: bool,
        stop: &Stop,
    ) -> std::result::Result<Converted, Detail> {
        let failed = |why: String| Detail::new("parse_failed", why);
        let (stem, extension) = input::split_name(input.name.as_ref());
        let extension = extension.to_lowercase();
        let extension = if extension.is_empty() && is_page { "html".into() } else { extension };
        if !input::is_convertible(&extension) {
            return Err(failed(format!("Unsupported file type: {}", input.name)));
        }
        let is_plain = input::FLASH_ONLY.contains(&extension.as_str());
        let how = mineru::pdf::Options {
            tier: if is_plain { Tier::Flash } else { options.tier.unwrap_or(Tier::Flash) },
            ocr: options.ocr,
            pages: Selection::parse(&input.pages)?,
            stop: stop.clone(),
            ..self.settings.options.clone()
        };
        let data = source.read().map_err(|e| failed(e.to_string()))?;
        let origin = Origin::Sent { extension: &extension, page };
        let document = input::convert_from(data, origin, &self.models, &how)?;
        let (tier, pages) = (document.tier, document.pages.len());
        let pack = || {
            let (ending, data) = render::output::result(document, &options.formats, &self.settings.delimiters)?;
            let mut incoming = self.files.receive().map_err(|e| e.to_string())?;
            incoming.write(&data).map_err(|e| e.to_string())?;
            Ok((ending, incoming.keep().map_err(|e| e.to_string())?))
        };
        let (ending, result) = pack().map_err(|why: String| Detail::new("result_packaging_failed", why))?;
        Ok(Converted { name: stem + ending, result, tier, pages })
    }

    /// Gives up if a conversion takes too long. A thread cannot be ended from
    /// outside, so nothing more is converted then.
    fn watch(&self) {
        let mut state = self.state();
        while !state.is_closing && state.broken.is_none() {
            let now = Instant::now();
            if state.running.iter().any(|running| running.deadline <= now) {
                self.give_up(&mut state, now);
                return;
            }
            let next = state.running.iter().map(|running| running.deadline - now).min();
            let wait = next.unwrap_or(Duration::from_secs(3600));
            state = self.changed.wait_timeout(state, wait).unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    fn give_up(&self, state: &mut State, now: Instant) {
        LOG.error("a conversion took too long; the server has to be started again");
        state.broken = Some(Detail::new("task_timeout", "Task execution exceeded its time limit"));
        let lost = || Detail::new("worker_restarted", "Worker became unavailable");
        for running in &state.running {
            let is_late = running.deadline <= now;
            running.stop.ask();
            running.report.fail(if is_late { Detail::new("task_timeout", "Task execution timed out") } else { lost() });
        }
        state.jobs.drain(..).for_each(|job| job.work.report.fail(lost()));
        state.downloads.drain(..).for_each(|work| work.report.fail(lost()));
        self.changed.notify_all();
    }

    /// Ends the threads. Waits for conversions to stop, but not for ever.
    pub fn close(&self, most: Duration) {
        let end = now() + most.as_secs_f64();
        let mut state = self.state();
        state.is_closing = true;
        state.running.iter().for_each(|running| running.stop.ask());
        self.changed.notify_all();
        while !state.running.is_empty() && now() < end {
            state =
                self.changed.wait_timeout(state, Duration::from_millis(200)).unwrap_or_else(PoisonError::into_inner).0;
        }
    }
}

struct Converted {
    name: String,
    result: Blob,
    tier: Tier,
    pages: usize,
}

impl Backend for Arc<Local> {
    fn check(&self, _: &str, options: &mut Options, inputs: &[Input]) -> Result<()> {
        self.check_ready()?;
        for (at, input) in inputs.iter().enumerate() {
            let url = input.url.as_deref().and_then(web_address);
            if url.is_some_and(|url| url.scheme() != "https" && !self.settings.allows_http) {
                let message = "url source must use https unless --allow-http-source is enabled";
                return Err(Problem::invalid(message).at(format!("files.{at}.url")));
            }
        }
        options.tier = Some(choose_tier(options, inputs, &self.settings.tiers)?);
        Ok(())
    }

    fn start(&self, mut work: Work) {
        self.state().usage.jobs += 1;
        match work.source.take() {
            Some(source) => {
                let (page, before) = (page::Source::default(), Duration::ZERO);
                self.queue(Job { work, source, page, is_page: false, started: None, before });
            }
            None => {
                let mut state = self.state();
                match &state.broken {
                    Some(broken) => work.report.fail(broken.clone()),
                    None => state.downloads.push_back(work),
                }
                self.changed.notify_all();
            }
        }
    }
}
