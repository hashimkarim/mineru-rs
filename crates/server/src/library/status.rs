//! How the server and its library are: the port of `/server/status`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use ::library::fault::Result;
use ::library::lists::{Faults, WatchStats};
use ::library::names::Local;
use ::library::rows::{Scan, Watch};
use ::library::scan;
use ::library::servers::Known;
use ::library::settings::{OWN_URL, REMOTE_URL};
use serde::Serialize;
use serde_json::{Value, json};

use super::Desk;
use crate::VERSION;

/// Where the messages of the servers are.
pub struct Logs {
    pub app: PathBuf,
    pub access: PathBuf,
    pub stdout: PathBuf,
    pub stderr: PathBuf,
    pub parse_server_stdout: PathBuf,
    pub parse_server_stderr: PathBuf,
}

impl Logs {
    pub fn new(log: &config::DoclibLog) -> Self {
        Self {
            app: config::expand(&log.app()),
            access: config::expand(&log.access()),
            stdout: config::expand(&log.stdout()),
            stderr: config::expand(&log.stderr()),
            parse_server_stdout: config::expand(&log.parse_server_stdout()),
            parse_server_stderr: config::expand(&log.parse_server_stderr()),
        }
    }
}

/// The last lines of a file.
fn tail(path: &Path, count: usize) -> Vec<String> {
    let text = fs::read(path).map(|data| String::from_utf8_lossy(&data).into_owned()).unwrap_or_default();
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    lines[lines.len().saturating_sub(count)..].iter().map(ToString::to_string).collect()
}

fn size(path: &Path) -> Option<u64> {
    fs::metadata(path).ok().map(|about| about.len())
}

/// Seconds on a clock that only goes on, and that all programs share.
fn monotonic() -> f64 {
    #[cfg(unix)]
    {
        let mut time = std::mem::MaybeUninit::<libc::timespec>::zeroed();
        // SAFETY: the pointer is valid, and a zeroed time is a valid value.
        let time = unsafe {
            libc::clock_gettime(libc::CLOCK_MONOTONIC, time.as_mut_ptr());
            time.assume_init()
        };
        time.tv_sec as f64 + time.tv_nsec as f64 * 1e-9
    }
    #[cfg(windows)]
    // SAFETY: has no conditions.
    unsafe {
        windows_sys::Win32::System::SystemInformation::GetTickCount64() as f64 / 1000.0
    }
}

fn port(url: &str) -> Option<u16> {
    let url = url::Url::parse(url).ok()?;
    url.port_or_known_default().filter(|_| ["http", "https"].contains(&url.scheme()))
}

/// What is known of a parse server, after `more`.
fn server(known: &Known, url: Option<&str>, more: Value) -> Value {
    let mut out = more;
    let known = json!({
        "healthy": known.probe.is_healthy,
        "url": url,
        "port": url.and_then(port),
        "last_probe_at": known.last_probe_at,
        "last_success_at": known.last_success_at,
        "last_failure_at": known.last_failure_at,
        "supported_tiers": known.probe.tiers.iter().map(|tier| tier.name()).collect::<Vec<_>>(),
        "error_code": known.probe.fault.as_ref().map(|fault| &fault.code),
        "error_msg": known.probe.fault.as_ref().map(|fault| &fault.message),
    });
    if let (Value::Object(out), Value::Object(known)) = (&mut out, known) {
        out.extend(known);
    }
    out
}

#[derive(Serialize)]
pub struct Status {
    running: bool,
    pid: u32,
    server_id: String,
    uptime_seconds: f64,
    mineru_home: PathBuf,
    version: &'static str,
    python_version: &'static str,
    socket_path: PathBuf,
    data_dir: PathBuf,
    sqlite_path: PathBuf,
    log_path: PathBuf,
    access_log_path: PathBuf,
    stdout_log_path: PathBuf,
    stderr_log_path: PathBuf,
    tcp: Value,
    active_scan_count: i64,
    last_scan_at: Option<i64>,
    sqlite_journal_mode: Option<String>,
    sqlite_size_bytes: Option<u64>,
    sqlite_wal_size_bytes: Option<u64>,
    workers: Value,
    files_total: i64,
    docs_total: i64,
    parse_queue_length: i64,
    ingest_queue_length: i64,
    parse_server: Value,
    watch_count: usize,
    watches: Vec<Watch>,
    watch_stats: Vec<WatchStats>,
    recent_scans: Vec<Scan>,
    error_summary: Faults,
    recent_logs: Vec<String>,
    app_logs: Vec<String>,
    access_logs: Vec<String>,
    stdout_logs: Vec<String>,
    stderr_logs: Vec<String>,
    parse_server_stdout_logs: Vec<String>,
    parse_server_stderr_logs: Vec<String>,
}

impl Desk {
    fn parse_servers(&self) -> Result<Value> {
        let store = &self.library.store;
        let mode = store.mode()?;
        let given = |url: String| Some(url).filter(|url| !url.is_empty());
        let (own, remote) = (given(store.value(OWN_URL)?), given(store.value(REMOTE_URL)?));
        let tier = store.managed_tier()?;
        let mut state = self.library.servers.state();
        let process = state.process();
        let url = if mode == Local::Managed { Some(state.managed_url.clone()) } else { own.clone() };
        // The names in the order of the interface
        let local = json!({
            "mode": mode,
            "healthy": state.local.probe.is_healthy,
            "starting": state.starting.is_some() || mode == Local::Managed && state.is_changing,
            "started_at": state.started.map(|start| monotonic() - start.elapsed().as_secs_f64()),
            "url": url,
            "port": url.as_deref().and_then(port),
            "managed_pid": process.map(|(pid, _)| pid),
            "managed_running": process.is_some_and(|(_, is_running)| is_running),
            "managed_tier": tier.name(),
            "self_hosted_url": own,
            "restart_count": state.starts,
            "max_restart_attempts": 3,
        });
        let local = server(&state.local, url.as_deref(), local);
        let remote = server(&state.remote, remote.as_deref(), json!({}));
        Ok(json!({"local": local, "remote": remote}))
    }

    pub fn status(&self) -> Result<Status> {
        let store = &self.library.store;
        let (plan, running) = (&self.work.plan, &self.work.running);
        let alive = |count: &std::sync::atomic::AtomicUsize| count.load(Ordering::Relaxed) > 0;
        let watches = store.watches()?;
        let app_logs = tail(&self.logs.app, 25);
        let last_scan = "SELECT MAX(COALESCE(finished_at, updated_at)) FROM scans WHERE status IN ('done', 'failed')";
        let mut wal = store.path.clone().into_os_string();
        wal.push("-wal");
        Ok(Status {
            running: true,
            pid: std::process::id(),
            server_id: self.id.clone(),
            uptime_seconds: self.started.elapsed().as_secs_f64(),
            mineru_home: config::home(),
            version: VERSION,
            python_version: "",
            socket_path: self.socket.clone(),
            data_dir: self.library.batches.0.clone(),
            sqlite_path: store.path.clone(),
            log_path: self.logs.app.clone(),
            access_log_path: self.logs.access.clone(),
            stdout_log_path: self.logs.stdout.clone(),
            stderr_log_path: self.logs.stderr.clone(),
            tcp: json!({"enabled": self.tcp.is_some(), "host": self.host, "port": self.tcp}),
            active_scan_count: store.number("SELECT COUNT(*) FROM scans WHERE status IN ('pending', 'running')", [])?,
            last_scan_at: store.row(last_scan, [], |row| row.get(0))?.flatten(),
            sqlite_journal_mode: store.row("PRAGMA journal_mode", [], |row| row.get(0))?,
            sqlite_size_bytes: size(&store.path),
            sqlite_wal_size_bytes: size(Path::new(&wal)),
            workers: json!({
                "watch_running": alive(&running.watch),
                "scan_running": alive(&running.scan),
                "scan_workers": 1,
                "ingest_running": alive(&running.ingest),
                "ingest_workers": plan.readers,
                "parse_running": alive(&running.parse),
                "parse_workers": plan.parsers,
                "device_monitor_running": alive(&running.disks),
                "compaction_running": alive(&running.compact),
                "health_check_running": alive(&running.servers),
            }),
            files_total: store.number("SELECT COUNT(*) FROM files WHERE status='active'", [])?,
            docs_total: store.number("SELECT COUNT(*) FROM docs", [])?,
            parse_queue_length: store.queue_length(self.library.parse_timeout)?,
            ingest_queue_length: store.number(
                "SELECT COUNT(*) FROM files WHERE sha256 IS NULL AND status='active' AND error_code IS NULL",
                [],
            )?,
            parse_server: self.parse_servers()?,
            watch_count: watches.len(),
            watches,
            watch_stats: store.watch_stats()?,
            recent_scans: store.scans(&scan::Filter::default(), 5, 0)?,
            error_summary: store.faults()?,
            recent_logs: app_logs.clone(),
            app_logs,
            access_logs: tail(&self.logs.access, 10),
            stdout_logs: tail(&self.logs.stdout, 10),
            stderr_logs: tail(&self.logs.stderr, 10),
            parse_server_stdout_logs: tail(&self.logs.parse_server_stdout, 10),
            parse_server_stderr_logs: tail(&self.logs.parse_server_stderr, 10),
        })
    }
}
