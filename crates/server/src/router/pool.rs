//! The parse servers behind the router, which are called workers: the port of
//! `kit/router/workers.py`.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use blocks::document::Tier;
use client::{Api, Detail, Limits};
use pyext::log::Logger;
use serde_json::Value;
use url::Url;

use super::process::{Process, Setup};

const LOG: Logger = Logger("mineru.router");
/// How often a worker is asked how it is.
const REFRESH: Duration = Duration::from_secs(2);
/// How long a worker may take to start, with its models.
const START: Duration = Duration::from_secs(300);
/// The seconds to wait after a worker could not be started.
const DELAYS: [u64; 4] = [5, 10, 20, 30];
/// After so many times in a row a worker is given up.
const MOST_FAILURES: usize = 3;
/// How long the last news of the files is waited for when a worker has to be
/// started again.
const FAREWELL: Duration = Duration::from_secs(3);

const PROBE: Limits =
    Limits { connect: Duration::from_secs(5), answer: Duration::from_secs(5), transfer: Duration::from_secs(5) };
const WORK: Limits =
    Limits { connect: Duration::from_secs(10), answer: Duration::from_secs(60), transfer: Duration::from_secs(60) };

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The usual form of the address of a worker.
pub fn normalize_url(text: &str) -> Option<String> {
    let text = text.trim();
    let is_odd = |c: char| c.is_whitespace() || c.is_control() || matches!(c, '?' | '#' | '\\');
    if text.contains(is_odd) || client::origin(text).is_none() {
        return None;
    }
    Some(Url::parse(text).ok()?.as_str().trim_end_matches('/').into())
}

/// How a worker is reached.
struct Line {
    probe: Api,
    work: Api,
}

impl Line {
    fn new(url: &str) -> Result<Arc<Self>, client::Error> {
        let mut work = Api::new(url, None, WORK)?;
        work.is_closed = true;
        Ok(Arc::new(Self { probe: Api::new(url, None, PROBE)?, work }))
    }
}

/// What a worker says of itself.
#[derive(Clone, Default)]
pub struct Offer {
    /// The tiers with what is said about each.
    pub tiers: Vec<(Tier, Value)>,
    pub models: Vec<Value>,
    pub sources: HashSet<String>,
    pub formats: HashSet<String>,
}

#[derive(Default)]
struct State {
    line: Option<Arc<Line>>,
    is_healthy: bool,
    offer: Offer,
    /// The files that it converts now.
    jobs: usize,
    /// Counts how often it was started.
    generation: u64,
    is_draining: bool,
    is_given_up: bool,
    error: Option<Detail>,
}

pub struct Worker {
    pub id: String,
    /// The address of a worker that others started.
    pub url: String,
    /// How it is started, if the router does that.
    setup: Option<Setup>,
    concurrency: usize,
    is_gone: AtomicBool,
    state: Mutex<State>,
}

/// What a worker is needed for.
#[derive(Clone, Debug, Default)]
pub struct Need {
    /// `None` for files that every worker converts in the same way.
    pub tier: Option<Tier>,
    pub source: &'static str,
    pub formats: Vec<String>,
}

/// A file at a worker, which counts as its load until this is dropped.
pub struct Job {
    pub worker: Arc<Worker>,
    pub api: Api,
    generation: u64,
}

impl Job {
    /// Whether the worker has ended since.
    pub fn is_lost(&self) -> bool {
        locked(&self.worker.state).generation != self.generation
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        let mut state = locked(&self.worker.state);
        if state.generation == self.generation {
            state.jobs = state.jobs.saturating_sub(1);
        }
    }
}

/// An answer that nothing went wrong.
fn read_offer(health: &Value, tiers: &Value, models: &Value) -> Result<Offer, String> {
    let is_ok = health["status"] == "ok";
    if !is_ok {
        return Err(health.to_string());
    }
    let list = |value: &Value| value["data"].as_array().cloned();
    let read = |item: Value| {
        let tier = item["id"].as_str().and_then(Tier::named).ok_or("an unknown tier")?;
        Ok::<_, String>((tier, item))
    };
    let tiers = list(tiers).ok_or("no list of tiers")?.into_iter().map(read).collect::<Result<_, _>>()?;
    let names = |name: &str| {
        let names = health["features"][name].as_array().into_iter().flatten();
        names.filter_map(|name| name.as_str().map(String::from)).collect()
    };
    let (sources, formats) = (names("sources"), names("task_output_formats"));
    Ok(Offer { tiers, models: list(models).unwrap_or_default(), sources, formats })
}

impl Worker {
    fn new(id: String, url: String, setup: Option<Setup>) -> Arc<Self> {
        let concurrency = setup.as_ref().map_or(1, |setup| setup.concurrency);
        let line = if setup.is_none() { Line::new(&url).ok() } else { None };
        let state = Mutex::new(State { line, ..State::default() });
        Arc::new(Self { id, url, setup, concurrency, is_gone: false.into(), state })
    }

    pub fn is_remote(&self) -> bool {
        self.setup.is_none()
    }

    pub fn is_healthy(&self) -> bool {
        locked(&self.state).is_healthy
    }

    pub fn is_draining(&self) -> bool {
        locked(&self.state).is_draining
    }

    pub fn jobs(&self) -> usize {
        locked(&self.state).jobs
    }

    pub fn offer(&self) -> Offer {
        locked(&self.state).offer.clone()
    }

    /// For questions about a file. `None` if the worker cannot be reached.
    pub fn api(&self) -> Option<Api> {
        locked(&self.state).line.as_ref().map(|line| line.work.clone())
    }

    fn is_able(&self, need: &Need) -> bool {
        let state = locked(&self.state);
        let has_tier = need.tier.is_none_or(|tier| state.offer.tiers.iter().any(|(known, _)| *known == tier));
        state.is_healthy
            && !state.is_draining
            && has_tier
            && state.offer.sources.contains(need.source)
            && need.formats.iter().all(|format| state.offer.formats.contains(format))
    }

    /// Asks a worker how it is. Gives whether it has to be started again.
    fn probe(&self) -> bool {
        let line = locked(&self.state).line.clone();
        let Some(line) = line else { return false };
        let ask = |path: &str| {
            let url = format!("{}{path}", line.probe.base);
            line.probe.ask("GET", &url, &[], client::Send::Nothing).and_then(client::Answer::json)
        };
        let answers = thread::scope(|scope| {
            let others = [scope.spawn(|| ask("/v1/tiers")), scope.spawn(|| ask("/v1/models"))];
            let health = ask("/v1/health");
            let [tiers, models] = others.map(|other| other.join().unwrap_or(Err(client::Error::Stopped)));
            (health, tiers, models)
        });
        let is_broken = matches!(&answers.0, Err(client::Error::Refused { status: 503, detail })
            if matches!(detail.code.as_str(), "engine_dead" | "task_timeout"));
        let offer = match &answers {
            (Ok(health), Ok(tiers), Ok(models)) => read_offer(health, tiers, models),
            (Err(e), ..) | (_, Err(e), _) | (.., Err(e)) => Err(e.to_string()),
        };
        let mut state = locked(&self.state);
        match offer {
            Ok(offer) => {
                if !state.is_healthy {
                    LOG.info(&format!("the worker {} is ready", self.id));
                }
                state.is_healthy = true;
                state.offer = offer;
                state.error = None;
            }
            Err(why) => {
                if state.is_healthy || state.error.as_ref().is_none_or(|known| known.message != why) {
                    LOG.warning(&format!("the worker {} is not usable: {why}", self.id));
                }
                state.is_healthy = false;
                state.error = Some(Detail::new("upstream_unavailable", why));
            }
        }
        is_broken && !self.is_remote()
    }

    /// Starts a worker and waits until it can be used.
    fn start(&self, setup: &Setup, pool: &Pool) -> Result<Process, String> {
        let begin = Instant::now();
        let mut process = Process::start(setup).map_err(|e| e.to_string())?;
        let line = Line::new(&process.url).map_err(|e| e.to_string())?;
        let url = format!("{}/v1/health", process.url);
        loop {
            let answer = line.probe.ask("GET", &url, &[], client::Send::Nothing).and_then(client::Answer::json);
            match answer {
                Ok(_) => break,
                Err(client::Error::Refused { detail, .. }) if detail.code.starts_with("model_preload_") => {
                    return Err(detail.message);
                }
                Err(_) if !process.is_running() => return Err("the worker ended before it was ready".into()),
                Err(e) if begin.elapsed() > START => return Err(e.to_string()),
                Err(_) => {}
            }
            if pool.is_closing.load(Ordering::Relaxed) {
                return Err("the router ends".into());
            }
            thread::sleep(Duration::from_millis(100));
        }
        let mut state = locked(&self.state);
        state.line = Some(line);
        state.generation += 1;
        state.jobs = 0;
        LOG.info(&format!("the worker {} started in {:.1} s", self.id, begin.elapsed().as_secs_f64()));
        Ok(process)
    }

    /// Ends a worker that does not work any more. Its files are lost.
    fn give_away(&self, mut process: Process) {
        let set = |change: &dyn Fn(&mut State)| change(&mut locked(&self.state));
        set(&|state| state.is_healthy = false);
        // It can still say which files failed, and why.
        let end = Instant::now() + FAREWELL;
        while process.is_running() && self.jobs() > 0 && Instant::now() < end {
            thread::sleep(Duration::from_millis(50));
        }
        set(&|state| {
            state.generation += 1;
            state.jobs = 0;
            state.line = None;
            state.offer = Offer::default();
        });
    }

    /// Looks after the worker as long as the router needs it. `ready` hears
    /// of the first look at it.
    fn attend(&self, pool: &Pool, ready: Option<mpsc::Sender<()>>) {
        let mut ready = ready;
        let mut process: Option<Process> = None;
        let (mut failures, mut next) = (0, Instant::now());
        let is_over = || pool.is_closing.load(Ordering::Relaxed) || self.is_gone.load(Ordering::Relaxed);
        while !is_over() {
            if let Some(setup) = self.setup.as_ref().filter(|_| process.is_none() && Instant::now() >= next) {
                match self.start(setup, pool) {
                    Ok(started) => {
                        process = Some(started);
                        failures = 0;
                    }
                    Err(why) => {
                        LOG.error(&format!("the worker {} cannot be started: {why}", self.id));
                        next = Instant::now() + Duration::from_secs(DELAYS[failures.min(3)]);
                        failures += 1;
                        let mut state = locked(&self.state);
                        state.error = Some(Detail::new("upstream_unavailable", why));
                        state.is_given_up = failures >= MOST_FAILURES;
                    }
                }
            }
            let mut is_broken = self.probe();
            drop(ready.take());
            if locked(&self.state).is_given_up {
                return;
            }
            let end = Instant::now() + REFRESH;
            while !is_broken && !is_over() && Instant::now() < end {
                is_broken = process.as_mut().is_some_and(|process| !process.is_running());
                thread::sleep(Duration::from_millis(100));
            }
            if is_broken && let Some(process) = process.take() {
                LOG.error(&format!("the worker {} has to be started again", self.id));
                self.give_away(process);
            }
        }
    }
}

#[derive(Default)]
struct Members {
    workers: Vec<Arc<Worker>>,
    /// How many remote workers there have ever been.
    count: usize,
    /// The worker that got the last file.
    last: String,
}

#[derive(Default)]
pub struct Pool {
    members: Mutex<Members>,
    is_closing: AtomicBool,
    threads: Mutex<Vec<thread::JoinHandle<()>>>,
}

impl Pool {
    /// Starts the workers and waits until each was tried once.
    pub fn start(urls: &[String], locals: Vec<(String, Setup)>) -> Arc<Self> {
        let pool = Arc::new(Self::default());
        let (send, wait) = mpsc::channel();
        for url in urls {
            pool.add(url, Some(send.clone()));
        }
        for (id, setup) in locals {
            let worker = Worker::new(id, String::new(), Some(setup));
            locked(&pool.members).workers.push(worker.clone());
            pool.attend(worker, Some(send.clone()));
        }
        drop(send);
        // This fails when all have dropped their ends.
        let _ = wait.recv();
        pool
    }

    fn attend(self: &Arc<Self>, worker: Arc<Worker>, ready: Option<mpsc::Sender<()>>) {
        let pool = self.clone();
        let handle = thread::spawn(move || worker.attend(&pool, ready));
        locked(&self.threads).push(handle);
    }

    /// Adds a worker that others started. Gives whether it is new.
    fn add(self: &Arc<Self>, url: &str, ready: Option<mpsc::Sender<()>>) -> (Arc<Worker>, bool) {
        let mut members = locked(&self.members);
        if let Some(known) = members.workers.iter().find(|worker| worker.is_remote() && worker.url == url) {
            locked(&known.state).is_draining = false;
            return (known.clone(), false);
        }
        members.count += 1;
        let worker = Worker::new(format!("remote-{}", members.count), url.into(), None);
        members.workers.push(worker.clone());
        drop(members);
        self.attend(worker.clone(), ready);
        (worker, true)
    }

    /// The same, and looks at once whether it works.
    pub fn register(self: &Arc<Self>, url: &str) -> (Arc<Worker>, bool) {
        let (worker, is_new) = self.add(url, None);
        worker.probe();
        (worker, is_new)
    }

    /// Gives no more files to a worker that others started. `None` if there
    /// is none with this name.
    pub fn drain(&self, id: &str) -> Option<Arc<Worker>> {
        let worker = self.workers().into_iter().find(|worker| worker.is_remote() && worker.id == id)?;
        locked(&worker.state).is_draining = true;
        Some(worker)
    }

    /// Forgets the workers that are no longer needed.
    pub fn clear_away(&self) {
        locked(&self.members).workers.retain(|worker| {
            let is_needed = !worker.is_remote() || !worker.is_draining() || worker.jobs() > 0;
            if !is_needed {
                worker.is_gone.store(true, Ordering::Relaxed);
            }
            is_needed
        });
    }

    pub fn workers(&self) -> Vec<Arc<Worker>> {
        locked(&self.members).workers.clone()
    }

    pub fn healthy(&self) -> Vec<Arc<Worker>> {
        let is_usable = |worker: &Arc<Worker>| worker.is_healthy() && !worker.is_draining();
        self.workers().into_iter().filter(is_usable).collect()
    }

    /// Whether some worker could not be started, however often that was
    /// tried.
    pub fn has_given_up(&self) -> bool {
        self.workers().iter().any(|worker| locked(&worker.state).is_given_up)
    }

    pub fn tiers(&self) -> Vec<Tier> {
        let offers: Vec<Offer> = self.healthy().iter().map(|worker| worker.offer()).collect();
        let has = |tier: &Tier| offers.iter().any(|offer| offer.tiers.iter().any(|(known, _)| known == tier));
        Tier::ALL.into_iter().filter(has).collect()
    }

    /// The files that all workers together convert at the same time.
    pub fn concurrency(&self) -> usize {
        self.healthy().iter().map(|worker| worker.concurrency).sum()
    }

    pub fn able(&self, need: &Need) -> Vec<Arc<Worker>> {
        self.workers().into_iter().filter(|worker| worker.is_able(need)).collect()
    }

    /// Chooses the worker with the least to do, and among those one after the
    /// other.
    pub fn reserve(&self, need: &Need) -> Option<Job> {
        let mut able = self.able(need);
        able.sort_by(|a, b| a.id.cmp(&b.id));
        let mut members = locked(&self.members);
        let load = |worker: &Worker| {
            let jobs = worker.jobs();
            (jobs as f64 / worker.concurrency.max(1) as f64, jobs)
        };
        let loads: Vec<(f64, usize)> = able.iter().map(|worker| load(worker)).collect();
        let least = loads.iter().copied().min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))?;
        let mut free = able.into_iter().zip(loads).filter(|(_, load)| *load == least).map(|(worker, _)| worker);
        let first = free.next()?;
        let worker = if first.id > members.last { first } else { free.find(|w| w.id > members.last).unwrap_or(first) };
        members.last = worker.id.clone();
        let mut state = locked(&worker.state);
        state.jobs += 1;
        let (generation, line) = (state.generation, state.line.clone());
        drop(state);
        line.map(|line| Job { api: line.work.clone(), worker, generation })
    }

    /// Ends the workers that the router started.
    pub fn close(&self) {
        self.is_closing.store(true, Ordering::Relaxed);
        for handle in std::mem::take(&mut *locked(&self.threads)) {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_of_workers() {
        assert_eq!(normalize_url(" HTTP://A.b:80/c/ ").as_deref(), Some("http://a.b/c"));
        for wrong in ["", "a.b", "ftp://a", "http://a:b@c", "http://a?b", "http://a#b", "http://a b", "http://a\\b"] {
            assert_eq!(normalize_url(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn files_go_to_the_worker_with_the_least_to_do() {
        let pool = Pool::default();
        for id in ["b", "a", "c"] {
            let worker = Worker::new(id.into(), "http://a.b".into(), None);
            let mut state = locked(&worker.state);
            state.is_healthy = true;
            state.offer.sources.insert("url".into());
            if id != "c" {
                state.offer.tiers.push((Tier::Basic, Value::Null));
            }
            drop(state);
            locked(&pool.members).workers.push(worker);
        }
        let need = |tier| Need { tier, source: "url", formats: Vec::new() };
        let next = |tier| pool.reserve(&need(tier)).unwrap();
        let jobs = [next(None), next(None), next(None), next(Some(Tier::Basic))];
        assert_eq!(jobs.each_ref().map(|job| job.worker.id.as_str()), ["a", "b", "c", "a"]);
        assert_eq!(next(None).worker.id, "b");
        assert!(pool.reserve(&need(Some(Tier::Flash))).is_none());
        drop(jobs);
        assert_eq!(pool.workers().iter().map(|worker| worker.jobs()).sum::<usize>(), 0);
    }
}
