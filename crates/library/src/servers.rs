//! The parse servers that read documents in good quality: whether they are
//! there and what they can do, and the one on this computer that the library
//! starts. The port of `parse_server_state.py`,
//! `background/parse_server_health.py` and part of `services/parse_policy.py`.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use blocks::document::Tier;
use client::{Api, Limits};
use pyext::log::Logger;

use crate::fault::{Fault, Result};
use crate::names::Local;
use crate::settings::{OWN_KEY, OWN_URL, REMOTE_URL};
use crate::store::{Store, lock, now};

const LOG: Logger = Logger("mineru.health_check");

/// After so many starts without success it is left alone.
pub const MOST_STARTS: u32 = 3;

const UNAVAILABLE: &str = "parse_server_unavailable";

/// Faults that another start does not mend.
const LASTING: [&str; 3] =
    ["model_preload_dependency_missing", "model_preload_files_missing", "model_preload_device_unavailable"];

/// What a server said.
#[derive(Clone, Debug, Default)]
pub struct Probe {
    pub is_healthy: bool,
    pub tiers: Vec<Tier>,
    pub fault: Option<Fault>,
}

impl Probe {
    fn failed(code: &str, message: impl Into<String>) -> Self {
        Self { fault: Some(Fault::new(code, message)), ..Self::default() }
    }

    fn has(&self, code: &str) -> bool {
        self.fault.as_ref().is_some_and(|fault| fault.code == code)
    }
}

/// What is known of a server.
#[derive(Clone, Debug, Default)]
pub struct Known {
    pub url: Option<String>,
    pub probe: Probe,
    pub last_probe_at: Option<i64>,
    pub last_success_at: Option<i64>,
    pub last_failure_at: Option<i64>,
}

impl Known {
    fn note(&mut self, url: &str, probe: Probe) {
        let now = Some(now());
        self.url = Some(url.into());
        self.last_probe_at = now;
        *(if probe.is_healthy { &mut self.last_success_at } else { &mut self.last_failure_at }) = now;
        self.probe = probe;
    }
}

pub struct State {
    pub local: Known,
    pub remote: Known,
    pub mode: Local,
    pub own_url: Option<String>,
    /// Where the started server is.
    pub managed_url: String,
    /// The best tier that it is to have.
    pub tier: Option<Tier>,
    /// The one that it was started with.
    pub running_tier: Option<Tier>,
    process: Option<Process>,
    /// Since when it starts, as long as it does.
    pub starting: Option<Instant>,
    /// When it was started.
    pub started: Option<Instant>,
    pub starts: u32,
    pub is_given_up: bool,
    /// Whether it is started again for another tier.
    pub is_changing: bool,
    /// Counts the changes that make an earlier answer worthless.
    generation: u64,
}

impl State {
    fn begin_change(&mut self, tier: Tier) {
        self.tier = Some(tier);
        self.is_changing = true;
        self.generation += 1;
        let message = format!("Managed parse-server is preparing tier '{}'.", tier.name());
        self.local = Known {
            url: Some(self.managed_url.clone()),
            probe: Probe::failed(UNAVAILABLE, message),
            ..Known::default()
        };
    }

    pub fn process(&mut self) -> Option<(u32, bool)> {
        self.process.as_mut().map(|process| (process.child.id(), process.is_running()))
    }

    fn is_running(&mut self) -> bool {
        self.process().is_some_and(|(_, is_running)| is_running)
    }

    /// Whether the server cannot take work yet, but soon will.
    pub fn is_starting(&self) -> bool {
        self.starting.is_some() || self.is_changing
    }
}

/// A parse server that was started. It ends when its input does.
struct Process {
    child: Child,
    /// For how long it may go on when it is to end.
    limit: Duration,
    is_ready: bool,
}

impl Process {
    fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn wait(&mut self, limit: Duration) -> bool {
        let end = Instant::now() + limit;
        while self.is_running() {
            if Instant::now() >= end {
                return false;
            }
            thread::sleep(Duration::from_millis(20));
        }
        true
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let limit = if self.is_ready { self.limit.mul_f64(0.8) } else { self.limit.mul_f64(0.2) };
        if !self.wait(limit) {
            LOG.warning(&format!("the parse server, process {}, does not end and is killed", self.child.id()));
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

/// How the server on this computer is started.
pub struct Setup {
    pub program: PathBuf,
    pub place: config::ManagedServer,
    pub output: PathBuf,
    pub errors: PathBuf,
    pub interval: Duration,
    pub probe_limit: Duration,
    pub grace: Duration,
    pub start_limit: Duration,
    pub stop_limit: Duration,
}

fn seconds(count: i64) -> Duration {
    Duration::from_secs(count.max(0) as u64)
}

/// Whether another program has the port. Windows also keeps some for itself.
fn is_taken(error: &io::Error) -> bool {
    /// `WSAEACCES`
    const KEPT: i32 = 10013;
    error.kind() == io::ErrorKind::AddrInUse || cfg!(windows) && error.raw_os_error() == Some(KEPT)
}

impl Setup {
    pub fn new(program: PathBuf, own: &config::Doclib) -> Self {
        Self {
            program,
            place: own.managed_parse_server.clone(),
            output: config::expand(&own.log.parse_server_stdout()),
            errors: config::expand(&own.log.parse_server_stderr()),
            interval: seconds(own.parse_server_health_check_interval_sec),
            probe_limit: seconds(own.parse_server_probe_timeout_sec),
            grace: seconds(own.parse_server_startup_grace_sec),
            start_limit: seconds(own.parse_server_startup_timeout_sec),
            stop_limit: seconds(own.parse_server_stop_timeout_sec),
        }
    }

    fn free_port(&self) -> io::Result<u16> {
        let place = &self.place;
        let first = u16::try_from(place.port).map_err(io::Error::other)?;
        let count = if place.strict_port { 1 } else { place.port_probe_count };
        let mut last = io::Error::other("no port to try");
        for port in (first..=u16::MAX).take(count as usize) {
            match TcpListener::bind((&*place.host, port)) {
                Ok(listener) => return Ok(listener.local_addr()?.port()),
                Err(e) if place.strict_port || !is_taken(&e) => return Err(e),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn start(&self, tier: Tier, why: &str) -> io::Result<(Process, String)> {
        let (host, port) = (&*self.place.host, self.free_port()?);
        let log = |path: &PathBuf, name: &str| -> io::Result<File> {
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder)?;
            }
            let mut file = OpenOptions::new().append(true).create(true).open(path)?;
            writeln!(file, "\n--- managed parse-server {name}: {why} ---")?;
            Ok(file)
        };
        let mut command = Command::new(&self.program);
        command.args(["api-server", "--tier", tier.name(), "--host", host, "--port", &port.to_string()]);
        command.args(["--preload-models", "--log-level", "warning"]);
        command.env("MINERU_RS_ENDS_WITH_INPUT", "1").stdin(Stdio::piped());
        command.stdout(log(&self.output, "stdout")?).stderr(log(&self.errors, "stderr")?);
        let child = command.spawn()?;
        // It may hang when its input ends.
        #[cfg(windows)]
        cores::children::tie(&child);
        LOG.info(&format!("started a parse server with tier {}, process {} ({why})", tier.name(), child.id()));
        Ok((Process { child, limit: self.stop_limit, is_ready: false }, format!("http://{host}:{port}")))
    }
}

pub struct Servers {
    state: Mutex<State>,
    setup: Setup,
    /// Whether somebody wants to know the state at once.
    wake: Mutex<bool>,
    waker: Condvar,
}

/// The best tier of a server that is used without being asked for.
pub fn usual_tier(tiers: &[Tier]) -> Option<Tier> {
    [Tier::Standard, Tier::Basic].into_iter().find(|tier| tiers.contains(tier))
}

/// The tier of a rule that names none.
pub fn rule_tier(tiers: &[Tier]) -> Tier {
    if tiers.is_empty() { Tier::Standard } else { usual_tier(tiers).unwrap_or(Tier::Flash) }
}

/// Asks a server what it can do.
fn ask(url: &str, key: Option<String>, limit: Duration) -> Probe {
    let limits = Limits { connect: limit, answer: limit, transfer: limit };
    let base = url.trim_end_matches('/');
    let answer = Api::new(base, key, limits)
        .and_then(|api| api.ask("GET", &format!("{base}/v1/tiers"), &[], client::Send::Nothing))
        .and_then(|answer| Ok((answer.status, answer.read()?)));
    let (status, data) = match answer {
        Ok(answer) => answer,
        Err(e) => return Probe::failed(UNAVAILABLE, client::Failure::from(e).message),
    };
    let body: Option<serde_json::Value> = serde_json::from_slice(&data).ok();
    if status == 200 {
        let Some(body) = body else { return Probe::failed(UNAVAILABLE, "The parse server did not answer with JSON.") };
        let tiers = body["data"].as_array().into_iter().flatten();
        let tiers = tiers.filter_map(|tier| Tier::named(tier["id"].as_str()?)).collect();
        return Probe { is_healthy: true, tiers, fault: None };
    }
    let text = |value: &serde_json::Value| value.as_str().filter(|text| !text.is_empty()).map(String::from);
    let body = body.unwrap_or_default();
    if body["error"].is_object() {
        let error = &body["error"];
        let code = text(&error["code"]).unwrap_or_else(|| "http_error".into());
        return Probe::failed(&code, text(&error["message"]).unwrap_or_else(|| error.to_string()));
    }
    // What stands before the official server answers in its own way.
    let message = text(&body["msg"]);
    let is_refused = body["msgCode"] == "A0202"
        || message.as_ref().is_some_and(|text| text.to_lowercase().contains("authenticate failed"));
    if status == 401 || is_refused {
        let message = message.filter(|_| is_refused);
        let message = message.unwrap_or_else(|| "API key invalid or remote authentication failed.".into());
        return Probe::failed("invalid_api_key", message);
    }
    let text = String::from_utf8_lossy(&data);
    Probe::failed("http_error", format!("HTTP {status}: {}", pyext::slice(&text, 0, 500)))
}

impl Servers {
    pub fn new(setup: Setup) -> Self {
        let state = State {
            local: Known::default(),
            remote: Known::default(),
            mode: Local::Disabled,
            own_url: None,
            managed_url: "http://127.0.0.1:16580".into(),
            tier: None,
            running_tier: None,
            process: None,
            starting: None,
            started: None,
            starts: 0,
            is_given_up: false,
            is_changing: false,
            generation: 0,
        };
        Self { state: Mutex::new(state), setup, wake: Mutex::new(false), waker: Condvar::new() }
    }

    pub fn state(&self) -> MutexGuard<'_, State> {
        lock(&self.state)
    }

    pub fn tiers(&self, is_remote: bool) -> Vec<Tier> {
        let state = self.state();
        if is_remote { state.remote.probe.tiers.clone() } else { state.local.probe.tiers.clone() }
    }

    /// The tier for whoever names none.
    pub fn choose_tier(&self, is_remote: bool) -> Result<Tier> {
        let state = self.state();
        let probe = if is_remote { &state.remote.probe } else { &state.local.probe };
        if let Some(tier) = usual_tier(&probe.tiers) {
            return Ok(tier);
        }
        if probe.has("invalid_api_key") && (is_remote || state.mode == Local::SelfHosted) {
            let (what, param) = if is_remote {
                ("Remote parse-server", crate::settings::REMOTE_KEY)
            } else {
                ("Local self-hosted parse-server", OWN_KEY)
            };
            let message = probe.fault.as_ref().map(|fault| fault.message.as_str()).unwrap_or_default();
            return Err(Fault::new("invalid_api_key", refused(what, message)).at(param));
        }
        let has_remote = !is_remote && state.remote.probe.is_healthy;
        let has_remote = has_remote && usual_tier(&state.remote.probe.tiers).is_some();
        let actions = if has_remote {
            "start a local parse-server, use --remote, or explicitly pass --tier flash for text-only preview"
        } else {
            "start a local parse-server or explicitly pass --tier flash for text-only preview"
        };
        let message = format!("No basic, standard, or advanced engine available. You can {actions}.");
        Err(Fault::new("quality_tier_unavailable", message))
    }

    /// Lets the next look at the servers be at once.
    pub fn look_now(&self) {
        *lock(&self.wake) = true;
        self.waker.notify_all();
    }

    /// Notes that the settings of the local server were changed.
    pub fn settings_changed(&self, mode: Local, tier: Tier) {
        let mut state = self.state();
        state.starts = 0;
        state.is_given_up = false;
        state.generation += 1;
        state.mode = mode;
        if mode == Local::Managed {
            state.begin_change(tier);
        } else {
            state.is_changing = false;
            state.local = Known::default();
        }
        drop(state);
        self.look_now();
    }

    /// Starts the server when the library does.
    pub fn begin(&self, store: &Store) -> Result<()> {
        let mode = store.mode()?;
        self.state().mode = mode;
        if mode == Local::Managed {
            let tier = store.managed_tier()?;
            self.state().tier = Some(tier);
            if let Err(e) = self.start(tier, "start") {
                LOG.error(&format!("the parse server cannot be started: {e}"));
            }
        }
        Ok(())
    }

    fn start(&self, tier: Tier, why: &str) -> io::Result<()> {
        let (process, url) = self.setup.start(tier, why)?;
        let mut state = self.state();
        state.process = Some(process);
        state.managed_url = url;
        state.running_tier = Some(tier);
        state.starting = Some(Instant::now());
        state.started = state.starting;
        Ok(())
    }

    /// Ends the server that the library started. It takes some time, for
    /// which nobody else has to wait.
    pub fn end(&self) {
        let mut state = self.state();
        let process = state.process.take();
        let is_ready = state.starting.is_none();
        state.running_tier = None;
        state.starting = None;
        state.started = None;
        drop(state);
        if let Some(mut process) = process {
            process.is_ready = is_ready;
        }
    }

    fn give_up(&self) {
        let mut state = self.state();
        if !state.is_given_up {
            LOG.error("the parse server did not start several times and is left alone");
            state.is_given_up = true;
            state.generation += 1;
            let message = format!(
                "Managed parse-server failed {MOST_STARTS} restarts. Set managed mode or tier again, or restart \
                 MinerU server to retry."
            );
            state.local.probe = Probe::failed(UNAVAILABLE, message);
        }
        drop(state);
        self.end();
        self.state().is_changing = false;
    }

    /// Starts it again: because it does not answer, or `for_tier`.
    fn start_again(&self, store: &Store, for_tier: bool) -> Result<()> {
        let mut state = self.state();
        if state.is_given_up || (!for_tier && state.starts >= MOST_STARTS) {
            drop(state);
            self.give_up();
            return Ok(());
        }
        let generation = state.generation;
        drop(state);
        let tier = store.managed_tier()?;
        state = self.state();
        if state.generation != generation {
            return Ok(());
        }
        let why = match state.running_tier.filter(|_| for_tier) {
            Some(old) => format!("tier change {}->{}", old.name(), tier.name()),
            None => format!("restart attempt {}", state.starts + 1),
        };
        state.starts += u32::from(!for_tier);
        state.begin_change(tier);
        drop(state);
        self.end();
        if let Err(e) = self.start(tier, &why) {
            LOG.error(&format!("the parse server cannot be started again: {e}"));
            let mut state = self.state();
            state.starts += u32::from(for_tier);
            let is_last = state.starts >= MOST_STARTS;
            drop(state);
            if is_last {
                self.give_up();
            }
        }
        Ok(())
    }

    /// Looks at both servers once, and at the started one also whether it has
    /// to be started again. Says whether the local one was asked in vain.
    /// `None` if the settings were changed meanwhile.
    fn look(&self, store: &Store) -> Result<Option<bool>> {
        let generation = self.state().generation;
        let (mode, tier) = (store.mode()?, store.managed_tier()?);
        let own_url = Some(store.value(OWN_URL)?).filter(|url| !url.is_empty());
        let mut state = self.state();
        if state.generation != generation {
            return Ok(None);
        }
        if mode == Local::Managed && (state.mode != mode || state.tier != Some(tier)) {
            state.starts = 0;
            state.is_given_up = false;
        }
        state.mode = mode;
        state.tier = Some(tier);
        state.own_url.clone_from(&own_url);
        let is_managed = mode == Local::Managed;
        let is_other_tier =
            is_managed && !state.is_given_up && state.running_tier.is_some_and(|running| running != tier);
        let is_needless = !is_managed && state.process.is_some();
        drop(state);
        if is_other_tier {
            self.start_again(store, true)?;
        } else if is_needless {
            self.end();
        }
        if is_managed && self.state().is_given_up {
            self.give_up();
        }
        let state = self.state();
        let (generation, is_given_up) = (state.generation, state.is_given_up);
        let url = match mode {
            Local::Disabled => None,
            Local::Managed => Some(state.managed_url.clone()),
            Local::SelfHosted => own_url,
        };
        drop(state);
        let mut is_vain = false;
        match url {
            None => self.state().local = Known::default(),
            Some(_) if is_managed && is_given_up => {}
            Some(url) => {
                let key = if is_managed { None } else { Some(store.value(OWN_KEY)?) };
                let mut probe = ask(&url, key, self.setup.probe_limit);
                let mut state = self.state();
                if state.generation != generation {
                    return Ok(None);
                }
                if is_managed && probe.is_healthy && (state.running_tier != Some(tier) || !probe.tiers.contains(&tier))
                {
                    let message = format!("Managed parse-server is not ready for tier '{}'.", tier.name());
                    probe = Probe::failed(UNAVAILABLE, message);
                }
                is_vain = !probe.is_healthy;
                if probe.is_healthy {
                    state.starts = 0;
                }
                if probe.is_healthy || !probe.has(UNAVAILABLE) {
                    state.starting = None;
                    state.is_changing = false;
                }
                state.local.note(&url, probe);
            }
        }
        if store.has_remote()? {
            self.ask_remote(store)?;
        }
        let mut state = self.state();
        if state.generation != generation {
            return Ok(None);
        }
        if is_managed && !state.is_given_up && !is_other_tier && !state.local.probe.is_healthy {
            let is_lasting = LASTING.iter().any(|code| state.local.probe.has(code));
            let since = state.starting.filter(|_| state.is_running()).map(|since| since.elapsed());
            let is_late = since.is_none_or(|since| since >= self.setup.start_limit);
            if since.is_some_and(|since| since >= self.setup.grace && !is_late) {
                LOG.info("the parse server is still starting");
            }
            drop(state);
            if is_late && !is_lasting {
                LOG.warning("the parse server does not answer and is started again");
                self.start_again(store, false)?;
            }
        }
        Ok(Some(is_vain))
    }

    fn ask_remote(&self, store: &Store) -> Result<()> {
        let url = store.value(REMOTE_URL)?;
        let probe = ask(&url, store.remote_key()?, self.setup.probe_limit);
        self.state().remote.note(&url, probe);
        Ok(())
    }

    /// Has the remote server looked at for something that it is to convert.
    /// Nothing else leads there unless it was set up: who only works on this
    /// computer does not tell anyone.
    pub fn need_remote(&self, store: &Store) -> Result<()> {
        let url = store.value(REMOTE_URL)?;
        let state = self.state();
        let known = state.remote.last_probe_at.filter(|_| state.remote.url.as_ref() == Some(&url));
        drop(state);
        let limit = self.setup.interval.as_millis() as i64;
        if known.is_none_or(|time| now() - time >= limit) { self.ask_remote(store) } else { Ok(()) }
    }

    /// Looks at the servers again and again until `is_over`.
    pub fn watch(&self, store: &Store, is_over: &dyn Fn() -> bool) {
        let mut failures = 0;
        while !is_over() {
            *lock(&self.wake) = false;
            match self.look(store) {
                Ok(None) => continue,
                Ok(Some(is_vain)) => failures = if is_vain { failures + 1 } else { 0 },
                Err(fault) => LOG.error(&format!("the parse servers cannot be looked at: {fault}")),
            }
            let limit = if failures > 0 { self.setup.interval.min(seconds(failures * 5)) } else { self.setup.interval };
            let end = Instant::now() + limit;
            let mut wake = lock(&self.wake);
            while !*wake && !is_over() {
                let left = end.saturating_duration_since(Instant::now()).min(Duration::from_millis(500));
                if left.is_zero() {
                    break;
                }
                wake = self.waker.wait_timeout(wake, left).unwrap_or_else(std::sync::PoisonError::into_inner).0;
            }
        }
    }
}

/// Says that a server did not take the key.
pub fn refused(what: &str, message: &str) -> String {
    let colon = if message.is_empty() { "" } else { ": " };
    format!("{what} authentication failed{colon}{message}")
}
