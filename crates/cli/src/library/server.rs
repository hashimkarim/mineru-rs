//! `mineru server`: the port of `cli/commands/server.py`, and the server that
//! it starts.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::time::{Duration, Instant, SystemTime};

use blocks::document::{Tier, VERSION};
use library::endpoint::{Endpoint, own_home, owned_message};
use library::fault::{Fault, Result};
use mineru::error::{Code, Error};
use serde::Deserialize;
use serde_json::{Value, json};

use super::client::own;
use super::folders::Scan;
use super::show::{Column, Show, Table};
use super::{Answer, Client, Given, JSON, Node, command, or_dash, yes_or_no};
use crate::say::say;

pub const COMMANDS: &[Node] = &[
    command("start", "Start the mineru server in the background.", &[], &[], |_| Ok(Answer::text(start()?))),
    command("stop", "Stop the mineru server gracefully.", &[], &[], |_| Ok(Answer::text(stop()?))),
    command("restart", "Restart the mineru server.", &[], &[], |_| {
        if !is_running()? {
            return Ok(Answer::text(start()?));
        }
        let stopped = stop()?;
        Ok(Answer::text(format!("{stopped}\n{}", start()?)))
    }),
    command("status", "Show server status.", &[], &[JSON], status),
];

/// How long the server may take to answer after its start.
const PATIENCE: Duration = Duration::from_secs(30);

fn unavailable(message: String) -> Fault {
    Fault::new("service_unavailable", message)
}

fn is_running() -> Result<bool> {
    match Client::new(3)?.get(&["server", "status"], &[]) {
        Ok(_) => Ok(true),
        Err(fault) if ["invalid_doclib_token", "doclib_upgrade_required"].contains(&&*fault.code) => Err(fault),
        Err(_) => Ok(false),
    }
}

/// Whether no server has the home.
fn is_free() -> Result<bool> {
    Ok(own_home().map_err(own)?.is_some())
}

fn settings() -> Result<config::Doclib> {
    Ok(config::Loaded::load().map_err(own)?.config.doclib)
}

fn owned(settings: &config::Doclib) -> Fault {
    unavailable(owned_message(&config::expand(&settings.endpoint_path)))
}

/// Keeps two programs from starting the server at once.
struct Turn {
    path: PathBuf,
    token: String,
}

impl Turn {
    /// `None` if the server is there after all.
    fn take(path: PathBuf) -> Result<Option<Self>> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(own)?;
        }
        let since = SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default();
        let token = format!("{}:{}", std::process::id(), since.as_nanos());
        let end = Instant::now() + Duration::from_secs(20);
        while Instant::now() < end {
            match File::create_new(&path) {
                Ok(mut file) => {
                    let (pid, now) = (std::process::id(), since.as_secs());
                    let _ = write!(file, "token={token}\npid={pid}\ncreated_at={now}\n");
                    return Ok(Some(Self { path, token }));
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(own(e)),
            }
            if is_running()? {
                return Ok(None);
            }
            let changed = fs::metadata(&path).and_then(|about| about.modified()).ok();
            let age = changed.and_then(|changed| changed.elapsed().ok()).unwrap_or_default();
            // Left behind by a program that was killed.
            if age > Duration::from_secs(60) && fs::remove_file(&path).is_ok() {
                continue;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        if is_running()? {
            return Ok(None);
        }
        Err(own(say!("Another mineru server start is already in progress.")))
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        let owner = fs::read_to_string(&self.path).unwrap_or_default();
        if owner.lines().next() == Some(&format!("token={}", self.token)) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// Opens a log after a line that says what follows.
fn log_file(path: &str, line: &str) -> io::Result<(PathBuf, File)> {
    let path = config::expand(path);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file = File::options().create(true).append(true).open(&path)?;
    write!(file, "\n--- {line} ---\n")?;
    Ok((path, file))
}

/// Waits until the server answers. False if it ended, or takes too long.
fn is_started(server: &mut Child) -> Result<bool> {
    let end = Instant::now() + PATIENCE;
    while Instant::now() < end {
        if is_running()? {
            return Ok(true);
        }
        if server.try_wait().map_err(own)?.is_some() {
            return Ok(false);
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    Ok(false)
}

/// Starts what stays when this program ends.
#[cfg(not(windows))]
fn spawn(command: &mut Command) -> io::Result<Child> {
    command.spawn()
}

#[cfg(windows)]
fn spawn(command: &mut Command) -> io::Result<Child> {
    use std::os::windows::process::CommandExt;
    // It gets a console of its own that nobody sees, for all that it starts.
    const FLAGS: u32 = 0x200 | 0x0800_0000; // CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW
    const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
    // `mineru.exe` ends with all that runs below it. Others that started this
    // program may not let anything leave.
    let child = command.creation_flags(FLAGS | CREATE_BREAKAWAY_FROM_JOB).spawn();
    child.or_else(|_| command.creation_flags(FLAGS).spawn())
}

fn start() -> Result<String> {
    let there = || say!("Server is already running.");
    if is_running()? {
        return Ok(there());
    }
    let settings = settings()?;
    let sign = config::expand(&settings.endpoint_path);
    let Some(_turn) = Turn::take(sign.with_file_name("doclib.start.lock"))? else { return Ok(there()) };
    if is_running()? {
        return Ok(there());
    }
    if !is_free()? {
        return Err(owned(&settings));
    }
    let log = &settings.log;
    let (app, _) = log_file(&log.app(), "mineru server start").map_err(own)?;
    let (output, output_file) = log_file(&log.stdout(), "mineru server stdout").map_err(own)?;
    let (errors, errors_file) = log_file(&log.stderr(), "mineru server stderr").map_err(own)?;
    let mut command = Command::new(kit().map_err(own)?);
    command.arg("library-server").stdin(Stdio::null()).stdout(output_file).stderr(errors_file);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: `setsid` may be called between fork and exec.
        unsafe {
            command.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
    }
    let [log, stdout, stderr] = [&app, &output, &errors].map(|path| path.display().to_string());
    let mut server = spawn(&mut command).map_err(|error| {
        let text = "Server failed to start: {error}. See log: {log}; stdout: {stdout}; stderr: {stderr}";
        unavailable(say!(text, error, log = &log, stdout = &stdout, stderr = &stderr))
    })?;
    let pid = server.id();
    if is_started(&mut server)? {
        return Ok(say!("Server started (PID {pid}).", pid));
    }
    if server.try_wait().map_err(own)?.is_none() {
        let text = say!("Server is still starting (PID {pid}).", pid);
        return Ok(format!("{text}\nCheck status: mineru server status"));
    }
    let text = "Server failed to start within {seconds} seconds. See log: {log}; stdout: {stdout}; stderr: {stderr}";
    Err(unavailable(say!(text, seconds = PATIENCE.as_secs(), log, stdout, stderr)))
}

fn stop() -> Result<String> {
    if !is_running()? {
        return if is_free()? { Ok(say!("Server is not running.")) } else { Err(owned(&settings()?)) };
    }
    Client::new(5)?.act(&["server", "shutdown"]).map_err(|error| {
        unavailable(say!("Failed to request MinerU server shutdown: {error}", error = error.message))
    })?;
    let end = Instant::now() + Duration::from_secs(15);
    while Instant::now() < end {
        if !is_running()? && is_free()? {
            return Ok(say!("Server stopped."));
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    let text = "MinerU server did not stop within 15 seconds. The server was not restarted.";
    Err(unavailable(say!(text)))
}

/// What is known of a server that is not there.
fn absent(settings: &config::Doclib) -> Value {
    let log = &settings.log;
    let place = |path: &str| config::expand(path);
    json!({
        "running": false, "pid": null, "server_id": "", "uptime_seconds": null,
        "mineru_home": config::home(), "version": VERSION, "python_version": "",
        "socket_path": settings.uds.path, "data_dir": place(&settings.data_dir),
        "sqlite_path": place(&settings.sqlite.path), "log_path": place(&log.app()),
        "access_log_path": place(&log.access()), "stdout_log_path": place(&log.stdout()),
        "stderr_log_path": place(&log.stderr()), "tcp": {"enabled": false, "host": null, "port": null},
        "active_scan_count": 0, "last_scan_at": null, "sqlite_journal_mode": null, "sqlite_size_bytes": null,
        "sqlite_wal_size_bytes": null,
        "workers": {
            "watch_running": false, "scan_running": false, "scan_workers": 0, "ingest_running": false,
            "ingest_workers": 0, "parse_running": false, "parse_workers": 0, "device_monitor_running": false,
            "compaction_running": false, "health_check_running": false,
        },
        "files_total": 0, "docs_total": 0, "parse_queue_length": 0, "ingest_queue_length": 0,
        "parse_server": null, "watch_count": 0, "watches": [], "watch_stats": [], "recent_scans": [],
        "error_summary": null, "recent_logs": [], "app_logs": [], "access_logs": [], "stdout_logs": [],
        "stderr_logs": [], "parse_server_stdout_logs": [], "parse_server_stderr_logs": [],
    })
}

fn status(_: &Given) -> Result<Answer> {
    if is_running()? {
        let data = Client::new(5)?.get(&["server", "status"], &[])?;
        return Answer::of(data, |status: Status| status.shown());
    }
    let settings = settings()?;
    if is_free()? {
        let text = say!("Server is not running.");
        return Ok(Answer { data: Some(absent(&settings)), ..Answer::text(text) });
    }
    let pid = Endpoint::read(&config::expand(&settings.endpoint_path)).and_then(|endpoint| endpoint.pid);
    let text = match pid {
        None => say!("Server is still starting."),
        Some(pid) => say!("Server is still starting (PID {pid}).", pid),
    };
    let data = json!({"status": "starting", "pid": pid});
    Ok(Answer { data: Some(data), ..Answer::text(format!("{text}\nCheck again: mineru server status")) })
}

#[derive(Deserialize)]
struct Tcp {
    enabled: bool,
    host: Option<String>,
    port: Option<u16>,
}

#[derive(Deserialize)]
struct Workers {
    watch_running: bool,
    scan_running: bool,
    scan_workers: i64,
    ingest_running: bool,
    ingest_workers: i64,
    parse_running: bool,
    parse_workers: i64,
    device_monitor_running: bool,
    compaction_running: bool,
    health_check_running: bool,
}

#[derive(Deserialize)]
struct WatchStats {
    path: String,
    status: String,
    total_files: i64,
    active_files: i64,
    deleted_files: i64,
    unreachable_files: i64,
    pending_ingest_files: i64,
    file_error_count: i64,
    doc_count: i64,
    parse_done_count: i64,
    parse_pending_count: i64,
    parse_parsing_count: i64,
    parse_failed_count: i64,
}

#[derive(Deserialize)]
struct Count {
    code: String,
    count: i64,
}

#[derive(Deserialize)]
struct Faults {
    file_errors: Vec<Count>,
    doc_errors: Vec<Count>,
    parse_errors: Vec<Count>,
}

/// A parse server. What is only known of the one here comes last.
#[derive(Deserialize)]
struct Server {
    healthy: bool,
    url: Option<String>,
    last_probe_at: Option<i64>,
    last_success_at: Option<i64>,
    last_failure_at: Option<i64>,
    supported_tiers: Vec<String>,
    mode: Option<String>,
    #[serde(default)]
    starting: bool,
    managed_pid: Option<u32>,
    #[serde(default)]
    managed_running: bool,
    managed_tier: Option<String>,
    self_hosted_url: Option<String>,
    #[serde(default)]
    restart_count: i64,
    #[serde(default)]
    max_restart_attempts: i64,
}

#[derive(Deserialize)]
struct Servers {
    local: Server,
    remote: Server,
}

#[derive(Deserialize)]
struct Status {
    pid: Option<u32>,
    uptime_seconds: Option<f64>,
    mineru_home: String,
    version: String,
    python_version: String,
    socket_path: String,
    data_dir: String,
    sqlite_path: String,
    sqlite_size_bytes: Option<u64>,
    log_path: String,
    tcp: Tcp,
    active_scan_count: i64,
    last_scan_at: Option<i64>,
    workers: Workers,
    files_total: i64,
    docs_total: i64,
    parse_queue_length: i64,
    ingest_queue_length: i64,
    parse_server: Option<Servers>,
    watch_count: i64,
    watch_stats: Vec<WatchStats>,
    recent_scans: Vec<Scan>,
    error_summary: Option<Faults>,
    app_logs: Vec<String>,
    access_logs: Vec<String>,
    stdout_logs: Vec<String>,
    stderr_logs: Vec<String>,
    parse_server_stdout_logs: Vec<String>,
    parse_server_stderr_logs: Vec<String>,
}

fn size(bytes: Option<u64>) -> String {
    let Some(bytes) = bytes else { return "-".into() };
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut units = ["B", "KB", "MB", "GB", "TB"].iter().peekable();
    while value >= 1024.0 && units.len() > 1 {
        value /= 1024.0;
        units.next();
    }
    format!("{value:.1} {}", units.next().unwrap_or(&"TB"))
}

fn age(time: Option<i64>) -> String {
    let Some(time) = time else { return "-".into() };
    let age = ((library::store::now() - time) as f64 / 1000.0).max(0.0);
    let (text, unit) = match age {
        _ if age < 60.0 => ("{age}s ago", 1.0),
        _ if age < 3600.0 => ("{age}m ago", 60.0),
        _ if age < 86_400.0 => ("{age}h ago", 3600.0),
        _ => ("{age}d ago", 86_400.0),
    };
    say!(text, age = format!("{:.0}", age / unit))
}

impl Status {
    fn overview(&self) -> Table {
        let mut table = Table::pairs(say!("MinerU Server"));
        table.pair(say!("PID"), self.pid.map_or_else(|| "?".into(), |pid| pid.to_string()));
        table.pair(say!("Uptime"), format!("{:.0}s", self.uptime_seconds.unwrap_or_default()));
        table.pair(say!("Home"), &self.mineru_home);
        table.pair(say!("Version"), &self.version);
        if !self.python_version.is_empty() {
            table.pair(say!("Python"), &self.python_version);
        }
        table.pair(say!("Socket"), &self.socket_path);
        table.pair(say!("Data dir"), &self.data_dir);
        table.pair(say!("SQLite"), &self.sqlite_path);
        table.pair(say!("SQLite size"), size(self.sqlite_size_bytes));
        table.pair(say!("Log"), &self.log_path);
        let host = or_dash(&self.tcp.host);
        let tcp = match self.tcp.port {
            _ if !self.tcp.enabled => say!("disabled"),
            Some(port) => format!("http://{host}:{port}"),
            None => format!("http://{host}:{}", say!("(pending)")),
        };
        table.pair(say!("TCP"), tcp);
        table.pair(say!("Files tracked"), self.files_total);
        table.pair(say!("Docs indexed"), self.docs_total);
        table.pair(say!("Active scans"), self.active_scan_count);
        let last = self.last_scan_at.map(|time| pyext::log::local_time((time / 1000).max(0) as u64));
        table.pair(say!("Last scan"), last.unwrap_or_else(|| "-".into()));
        table.pair(say!("Parse queue"), self.parse_queue_length);
        table.pair(say!("Ingest queue"), self.ingest_queue_length);
        table.pair(say!("Watches"), self.watch_count);
        table
    }

    fn workers(&self) -> Table {
        let columns = vec![
            Column::new(say!("Component")).cyan().whole(),
            Column::new(say!("Running")).green().whole(),
            Column::new(say!("Workers")).right().whole(),
        ];
        let mut table = Table::new(say!("Workers"), columns);
        let workers = &self.workers;
        let mut add = |name: String, is_running: bool, count: Option<i64>| {
            let count = count.map_or_else(|| "-".into(), |count| count.to_string());
            table.add([name, yes_or_no(is_running), count]);
        };
        add(say!("Watch"), workers.watch_running, None);
        add(say!("Scan"), workers.scan_running, Some(workers.scan_workers));
        add(say!("Ingest"), workers.ingest_running, Some(workers.ingest_workers));
        add(say!("Parse"), workers.parse_running, Some(workers.parse_workers));
        add(say!("Device monitor"), workers.device_monitor_running, None);
        add(say!("Compaction"), workers.compaction_running, None);
        add(say!("Health check"), workers.health_check_running, None);
        table
    }

    fn watches(&self) -> Table {
        let number = |title: String| Column::new(title).right();
        let columns = vec![
            Column::new(say!("Status")).green(),
            number(say!("Files")),
            number(say!("Active")),
            number(say!("Deleted")),
            number(say!("Unreachable")),
            number(say!("Pending ingest")),
            number(say!("Errors")),
            number(say!("Docs")),
            number(say!("Parses done/pending/parsing/failed")),
            Column::new(say!("Path")).cyan(),
        ];
        let mut table = Table::new(say!("Watch Stats"), columns);
        for item in &self.watch_stats {
            let parses =
                [item.parse_done_count, item.parse_pending_count, item.parse_parsing_count, item.parse_failed_count];
            table.add([
                item.status.clone(),
                item.total_files.to_string(),
                item.active_files.to_string(),
                item.deleted_files.to_string(),
                item.unreachable_files.to_string(),
                item.pending_ingest_files.to_string(),
                item.file_error_count.to_string(),
                item.doc_count.to_string(),
                parses.map(|count| count.to_string()).join("/"),
                item.path.clone(),
            ]);
        }
        table
    }

    fn faults(&self) -> Option<Table> {
        let faults = self.error_summary.as_ref()?;
        let columns = vec![
            Column::new(say!("Scope")).cyan().whole(),
            Column::new(say!("Code")).red().whole(),
            Column::new(say!("Count")).right().whole(),
        ];
        let mut table = Table::new(say!("Error Summary"), columns);
        let all = [("file", &faults.file_errors), ("doc", &faults.doc_errors), ("parse", &faults.parse_errors)];
        for (scope, counts) in all {
            for item in counts {
                table.add([scope.into(), item.code.clone(), item.count.to_string()]);
            }
        }
        all.iter().any(|(_, counts)| !counts.is_empty()).then_some(table)
    }

    fn scans(&self) -> Table {
        let number = |title: String| Column::new(title).right();
        let columns = vec![
            number(say!("ID")).whole(),
            Column::new(say!("Kind")).cyan(),
            Column::new(say!("Source")),
            Column::new(say!("Status")).green(),
            number(say!("Seen")),
            number(say!("New")),
            number(say!("Changed")),
            number(say!("Deleted")),
            number(say!("Errors")),
            Column::new(say!("Error code")).red(),
            Column::new(say!("Path")).cut(),
        ];
        let mut table = Table::new(say!("Recent Scans"), columns);
        for item in &self.recent_scans {
            table.add([
                item.id.to_string(),
                item.kind.clone(),
                item.source.clone(),
                item.status.clone(),
                item.files_seen.to_string(),
                item.files_new.to_string(),
                item.files_changed.to_string(),
                item.files_deleted.to_string(),
                item.files_error.to_string(),
                item.error_code.clone().unwrap_or_default(),
                item.path.clone(),
            ]);
        }
        table
    }

    fn servers(servers: &Servers) -> Table {
        let columns = vec![
            Column::new(say!("Target")).cyan(),
            Column::new(say!("Healthy")).green().whole(),
            Column::new(say!("Endpoint")).dim(),
            Column::new(say!("Managed")).dim(),
            Column::new(say!("Restart")).right().whole(),
            Column::new(say!("Last probe")).dim(),
            Column::new(say!("Last ok")).dim(),
            Column::new(say!("Last fail")).dim(),
            Column::new(say!("Tiers")).green(),
        ];
        let mut table = Table::new(say!("Parse Server"), columns);
        for (label, server) in [(say!("Local"), &servers.local), (say!("Remote"), &servers.remote)] {
            let managed = match server.mode.as_deref() {
                Some("managed") => {
                    let tier = or_dash(&server.managed_tier);
                    let pid = server.managed_pid.map_or_else(|| "-".into(), |pid| pid.to_string());
                    format!("tier={tier}, pid={pid}, running={}", yes_or_no(server.managed_running))
                }
                Some("self_hosted") => or_dash(&server.self_hosted_url),
                _ => "-".into(),
            };
            let starts = format!("{}/{}", server.restart_count, server.max_restart_attempts);
            let tiers = Some(server.supported_tiers.join(", "));
            table.add([
                server.mode.as_ref().map_or_else(|| label.clone(), |mode| format!("{label} ({mode})")),
                if server.starting { say!("starting") } else { yes_or_no(server.healthy) },
                or_dash(&server.url),
                managed,
                if server.mode.is_some() { starts } else { "-".into() },
                age(server.last_probe_at),
                age(server.last_success_at),
                age(server.last_failure_at),
                or_dash(&tiers),
            ]);
        }
        table
    }

    fn shown(&self) -> Vec<Show> {
        let mut out: Vec<Show> = vec![self.overview().into()];
        let mut add = |show: Show| out.extend([String::new().into(), show]);
        add(self.workers().into());
        if !self.watch_stats.is_empty() {
            add(self.watches().into());
        }
        if let Some(faults) = self.faults() {
            add(faults.into());
        }
        if !self.recent_scans.is_empty() {
            add(self.scans().into());
        }
        if let Some(servers) = &self.parse_server {
            add(Self::servers(servers).into());
        }
        let logs = [
            (say!("Recent App Logs"), &self.app_logs),
            (say!("Recent Access Logs"), &self.access_logs),
            (say!("Recent Stderr Logs"), &self.stderr_logs),
            (say!("Recent Stdout Logs"), &self.stdout_logs),
            (say!("Recent Parse Server Stderr Logs"), &self.parse_server_stderr_logs),
            (say!("Recent Parse Server Stdout Logs"), &self.parse_server_stdout_logs),
        ];
        for (title, lines) in logs {
            if !lines.is_empty() {
                let text = lines.concat().trim().to_string();
                add(Show::Box { title, text: if text.is_empty() { say!("(empty)") } else { text } });
            }
        }
        out
    }
}

/// The program that has all servers: this one, or the one that it is a copy
/// of.
fn kit() -> io::Result<PathBuf> {
    let own = std::env::current_exe()?;
    let kit = own.with_file_name(format!("mineru-kit{}", std::env::consts::EXE_SUFFIX));
    Ok(if Path::exists(&kit) { kit } else { own })
}

/// Says which models are missing for a tier.
fn lacking(config: &config::Config, tier: Tier) -> Option<String> {
    let store = mineru::settings::store(config);
    let has_server = !config.model.vlm.server_url.is_empty();
    let is_large = matches!(tier, Tier::Standard | Tier::Advanced);
    let repos = [Some(&fetch::SMALL), (is_large && !has_server).then_some(&fetch::LARGE)];
    let missing = repos.into_iter().flatten().find(|repo| !store.missing(repo, false).is_empty())?;
    let command = format!("mineru-kit models download --tier {}", if is_large { "standard" } else { "basic" });
    Some(format!("The models of {} are not ready. Download them first: {command}", missing.name))
}

/// `library-server`: runs the server of the library until it is stopped.
pub fn serve() -> mineru::error::Result<ExitCode> {
    let failed = |message: String| Error::new(Code::InvalidRequest, message);
    let config = config::load_for_library().map_err(failed)?.config;
    // Whatever may be asked for
    let best = Tier::Advanced;
    let tools = server::library::Tools {
        models: mineru::settings::models(&config, best)?,
        options: mineru::settings::options(&config, best)?,
        delimiters: mineru::settings::delimiters(&config),
        kit: kit().map_err(|e| failed(e.to_string()))?,
        check_tier: Box::new({
            let config = config.clone();
            move |tier| lacking(&config, tier)
        }),
    };
    server::library::run(&config, tools).map_err(|e| failed(e.to_string()))?;
    Ok(ExitCode::SUCCESS)
}
