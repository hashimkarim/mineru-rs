//! The requests, and when they are tried again.

use std::fmt;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::thread;
use std::time::{Duration, SystemTime};

use mineru::pdf::Stop;
use pyext::log::Logger;
use serde_json::Value;
use ureq::http::{HeaderMap, Request, header};
use ureq::{Agent, SendBody};
use url::{Host, Url};

use crate::wire::{Detail, Link, Status, TaskState};

const LOG: Logger = Logger("mineru.client");
/// How often something is tried.
const TRIES: u32 = 3;
/// Longer waits that a server asks for are not worth it.
const LONGEST_WAIT: Duration = Duration::from_secs(60);
/// What is read of an answer that is no result.
const MOST_JSON: u64 = 64 << 20;

/// What was going on when a connection broke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Request,
    Upload,
    Download,
}

/// Why a request came to nothing.
#[derive(Clone, Debug)]
pub enum Error {
    /// The server cannot be reached, or the connection broke.
    Transport(Step, String),
    /// It refused, with this status.
    Refused { status: u16, detail: Detail },
    /// It said something that cannot be right.
    Protocol(String),
    /// Something is wrong on this computer.
    Local(String),
    /// The result is damaged.
    Damaged(String),
    /// Nobody needs the answer any more.
    Stopped,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Transport(Step::Request, why) => write!(f, "the parse server cannot be reached: {why}"),
            Self::Transport(Step::Upload, why) => write!(f, "the file could not be sent: {why}"),
            Self::Transport(Step::Download, why) => write!(f, "the result could not be loaded: {why}"),
            Self::Refused { status, detail } => write!(f, "{} (HTTP {status}, {})", detail.message, detail.code),
            Self::Protocol(why) => write!(f, "the parse server gave a wrong answer: {why}"),
            Self::Local(why) => f.write_str(why),
            Self::Damaged(why) => write!(f, "the result is damaged: {why}"),
            Self::Stopped => f.write_str("the work was stopped"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

fn wrong(why: impl fmt::Display) -> Error {
    Error::Protocol(why.to_string())
}

fn local(why: impl fmt::Display) -> Error {
    Error::Local(why.to_string())
}

impl Error {
    fn during(self, step: Step) -> Self {
        if let Self::Transport(_, why) = self { Self::Transport(step, why) } else { self }
    }

    /// Whether another try may help.
    pub fn is_passing(&self) -> bool {
        match self {
            Self::Transport(..) | Self::Damaged(_) => true,
            Self::Refused { status, .. } => matches!(status, 408 | 429 | 500 | 502 | 503 | 504),
            Self::Protocol(_) | Self::Local(_) | Self::Stopped => false,
        }
    }
}

/// How long the parts of a request may take.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub connect: Duration,
    /// For the answer to begin, and between its parts.
    pub answer: Duration,
    /// The same while a file is sent or loaded.
    pub transfer: Duration,
}

/// The scheme, the host and the port of an address. `None` if it is none of
/// a web server or if it holds a password.
pub fn origin(url: &str) -> Option<(String, String, u16)> {
    let url = Url::parse(url).ok()?;
    let is_plain = matches!(url.scheme(), "http" | "https") && url.username().is_empty() && url.password().is_none();
    let host = url.host_str()?.to_lowercase();
    is_plain.then_some(())?;
    Some((url.scheme().into(), host, url.port_or_known_default()?))
}

/// Whether the server is on this computer or in its own network, so that no
/// proxy is between.
pub fn is_near(url: &str) -> bool {
    match Url::parse(url).ok().as_ref().and_then(Url::host) {
        Some(Host::Domain(name)) => name == "localhost" || name.ends_with(".localhost"),
        Some(Host::Ipv4(address)) => address.is_loopback() || address.is_private() || address.is_link_local(),
        Some(Host::Ipv6(address)) => {
            address.is_loopback() || address.is_unique_local() || address.is_unicast_link_local()
        }
        None => false,
    }
}

/// What is sent with a request.
pub enum Send<'a> {
    Nothing,
    Json(&'a Value),
    /// This many bytes.
    File(File, u64),
}

pub struct Answer {
    pub status: u16,
    pub headers: HeaderMap,
    pub body: Box<dyn Read + std::marker::Send + Sync>,
}

impl Answer {
    pub fn header(&self, name: impl header::AsHeaderName) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    /// The whole body.
    pub fn read(self) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        self.body
            .take(MOST_JSON + 1)
            .read_to_end(&mut out)
            .map_err(|e| Error::Transport(Step::Request, e.to_string()))?;
        if out.len() as u64 > MOST_JSON { Err(wrong("the answer is too long")) } else { Ok(out) }
    }

    /// The body as JSON, if the server did not refuse.
    pub fn json(self) -> Result<Value> {
        let status = self.status;
        let body = self.read()?;
        let value: Option<Value> = serde_json::from_slice(&body).ok().filter(Value::is_object);
        let is_locked = value.as_ref().and_then(login_message);
        if status < 400 && is_locked.is_none() {
            return value.ok_or_else(|| wrong("no JSON object"));
        }
        Err(Error::Refused { status, detail: read_error(status, value.as_ref(), is_locked, &body) })
    }
}

/// What the official server says if somebody is not logged in.
fn login_message(value: &Value) -> Option<String> {
    let message = value["msg"].as_str();
    let is_locked = value["msgCode"] == "A0202"
        || message.is_some_and(|message| message.to_lowercase().contains("authenticate failed"));
    is_locked.then(|| message.unwrap_or("user authenticate failed").into())
}

fn read_error(status: u16, value: Option<&Value>, login: Option<String>, body: &[u8]) -> Detail {
    let error = value.and_then(|value| value["error"].as_object());
    if let Some(error) = error {
        let text = |name: &str| match error.get(name) {
            None | Some(Value::Null) => None,
            Some(Value::String(text)) => Some(text.clone()),
            Some(other) => Some(other.to_string()),
        };
        let code = text("code").unwrap_or_else(|| "unknown".into());
        return Detail { code, message: text("message").unwrap_or_default(), param: text("param") };
    }
    if status == 401 || login.is_some() {
        let why = login.unwrap_or_else(|| "API key invalid or remote authentication failed.".into());
        let param = Some("parse_server.remote.api_key".into());
        return Detail { param, ..Detail::new("invalid_api_key", format!("Remote authentication failed: {why}")) };
    }
    let start: String = String::from_utf8_lossy(body).chars().take(500).collect();
    Detail::new("http_error", format!("HTTP {status}: {start}"))
}

/// A bit more or less than twice as long each time.
fn usual_wait(tries: u32) -> Duration {
    let mut byte = [128];
    let _ = getrandom::fill(&mut byte);
    let base = (0.25 * f64::from(1 << (tries - 1))).min(2.0);
    Duration::from_secs_f64(base * (0.5 + f64::from(byte[0]) / 255.0))
}

/// How long a server wants to be left alone. `None` if that is too long.
fn asked_wait(answer: &Answer, tries: u32) -> Option<Duration> {
    let said = answer.header(header::RETRY_AFTER).unwrap_or_default().trim();
    let wait = if !said.is_empty() && said.bytes().all(|c| c.is_ascii_digit()) {
        Duration::from_secs(said.parse().unwrap_or(u64::MAX))
    } else if let Ok(time) = httpdate::parse_http_date(said) {
        time.duration_since(SystemTime::now()).unwrap_or_default()
    } else {
        usual_wait(tries)
    };
    (wait <= LONGEST_WAIT).then_some(wait)
}

fn pause(wait: Duration, stop: &Stop) -> Result<()> {
    let end = SystemTime::now() + wait;
    while let Ok(left) = end.duration_since(SystemTime::now()) {
        if stop.is_asked() {
            return Err(Error::Stopped);
        }
        thread::sleep(left.min(Duration::from_millis(100)));
    }
    if stop.is_asked() { Err(Error::Stopped) } else { Ok(()) }
}

/// How often a file was sent, and whether it arrived.
#[derive(Default)]
pub struct Uploads {
    tries: u32,
    pub is_there: bool,
}

/// A parse server.
#[derive(Clone)]
pub struct Api {
    /// Its address without a slash at the end.
    pub base: String,
    key: Option<String>,
    agent: Agent,
    limits: Limits,
    /// Asked if the work is to end.
    pub stop: Stop,
    /// Sent with every request to the server.
    pub headers: Vec<(&'static str, String)>,
    /// Whether files are only on the server itself.
    pub is_closed: bool,
}

impl Api {
    pub fn new(base: &str, key: Option<String>, limits: Limits) -> Result<Self> {
        let base = base.trim_end_matches('/').to_string();
        if origin(&base).is_none() {
            return Err(local(format!("not the address of a server: {base}")));
        }
        let mut config = Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .max_redirects_will_error(false)
            .timeout_connect(Some(limits.connect))
            .user_agent("mineru-rs");
        if is_near(&base) {
            config = config.proxy(None);
        }
        let key = key.filter(|key| !key.is_empty());
        Ok(Self {
            base,
            key,
            agent: config.build().into(),
            limits,
            stop: Stop::default(),
            headers: Vec::new(),
            is_closed: false,
        })
    }

    /// The same server for another purpose.
    pub fn with(&self, headers: Vec<(&'static str, String)>, stop: Stop) -> Self {
        Self { headers, stop, ..self.clone() }
    }

    /// An address that the server gave, which may be a part of one.
    fn resolve(&self, url: &str, base: Option<&str>) -> Result<String> {
        let base = base.map_or_else(|| format!("{}/", self.base), String::from);
        let url = Url::parse(&base).and_then(|base| base.join(url)).map_err(wrong)?;
        origin(url.as_str()).ok_or_else(|| wrong("not the address of a server"))?;
        if self.is_closed && !self.is_own(url.as_str()) {
            return Err(wrong("the address of another server"));
        }
        Ok(url.into())
    }

    /// Whether an address belongs to the server, which then may have the key.
    fn is_own(&self, url: &str) -> bool {
        origin(url) == origin(&self.base)
    }

    /// Sends a request once.
    pub fn ask(&self, method: &str, url: &str, headers: &[(&str, &str)], send: Send) -> Result<Answer> {
        self.ask_within(self.limits.answer, method, url, headers, send)
    }

    fn ask_within(
        &self,
        limit: Duration,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        send: Send,
    ) -> Result<Answer> {
        let mut request = Request::builder().method(method).uri(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        if self.is_own(url) {
            for (name, value) in &self.headers {
                request = request.header(*name, value);
            }
            let has_login = headers.iter().any(|(name, _)| name.eq_ignore_ascii_case("authorization"));
            if let Some(key) = self.key.as_ref().filter(|_| !has_login) {
                request = request.header(header::AUTHORIZATION, format!("Bearer {key}"));
            }
        }
        let body = match send {
            Send::Nothing if matches!(method, "POST" | "PUT") => {
                request = request.header(header::CONTENT_LENGTH, "0");
                SendBody::none()
            }
            Send::Nothing => SendBody::none(),
            Send::Json(value) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                let text = value.to_string();
                request = request.header(header::CONTENT_LENGTH, text.len().to_string());
                SendBody::from_owned_reader(io::Cursor::new(text))
            }
            Send::File(file, size) => {
                request = request.header(header::CONTENT_LENGTH, size.to_string());
                SendBody::from_owned_reader(file)
            }
        };
        let request = request.body(body).map_err(wrong)?;
        let request = self.agent.configure_request(request);
        let request = request.timeout_recv_response(Some(limit)).timeout_per_read(Some(limit));
        let request = request.timeout_per_write(Some(limit)).build();
        let answer = self.agent.run(request).map_err(|e| Error::Transport(Step::Request, e.to_string()))?;
        let (head, body) = answer.into_parts();
        let body = Box::new(body.into_reader());
        Ok(Answer { status: head.status.as_u16(), headers: head.headers, body })
    }

    /// Asks for JSON, which can be asked for again.
    pub fn get(&self, url: &str) -> Result<Value> {
        for tries in 1.. {
            let (asked, result) = match self.ask("GET", url, &[], Send::Nothing) {
                Ok(answer) => {
                    let is_passing = matches!(answer.status, 408 | 429 | 500 | 502 | 503 | 504);
                    (is_passing.then(|| asked_wait(&answer, tries)), answer.json())
                }
                Err(e) => (None, Err(e)),
            };
            let wait = match (asked, &result) {
                _ if tries == TRIES => None,
                (Some(wait), _) => wait,
                (None, Err(Error::Transport(..))) => Some(usual_wait(tries)),
                (None, _) => None,
            };
            let Some(wait) = wait else { return result };
            if let Err(e) = result {
                LOG.warning(&format!("{e}; trying again"));
            }
            pause(wait, &self.stop)?;
        }
        unreachable!("the last try returns")
    }

    fn task_url(&self, id: &str) -> String {
        format!("{}/v1/tasks/{}", self.base, pyext::quote(id.as_bytes()).replace('/', "%2F"))
    }

    /// Makes a task with one file. This is never tried again, as nobody knows
    /// whether a lost request made one.
    pub fn create(&self, order: &Value) -> Result<TaskState> {
        let answer = self.ask("POST", &format!("{}/v1/tasks", self.base), &[], Send::Json(order))?;
        let mut task: TaskState = serde_json::from_value(answer.json()?).map_err(wrong)?;
        task.check().map_err(wrong)?;
        let file = &order["files"][0];
        if file["file_name"] != task.file().file_name.as_str() {
            return Err(wrong("the task is for another file"));
        }
        task.files[0].bytes = file["bytes"].as_u64();
        let formats = order["output_formats"].as_array().into_iter().flatten();
        task.output_formats = formats.filter_map(|format| format.as_str().map(String::from)).collect();
        Ok(task)
    }

    /// How a task is getting on.
    pub fn query(&self, earlier: &TaskState) -> Result<TaskState> {
        let answer = self.get(&self.task_url(&earlier.task_id))?;
        let task: TaskState = serde_json::from_value(answer).map_err(wrong)?;
        task.check().and_then(|()| task.follows(earlier)).map_err(wrong)?;
        Ok(task)
    }

    /// Where a file goes, and what is said with it.
    fn check_link<'a>(&self, link: &'a Link) -> Result<(String, Vec<(&'a str, &'a str)>)> {
        let url = self.resolve(&link.url, None)?;
        let login = self.key.as_ref().map(|key| format!("Bearer {key}"));
        let mut headers = Vec::new();
        for (name, value) in &link.headers {
            let is_login = name.eq_ignore_ascii_case("authorization");
            if is_login && !self.is_own(&url) && login.as_deref() == Some(value.trim()) {
                return Err(wrong("the key must not go to another server"));
            }
            if !["transfer-encoding", "content-length"].iter().any(|own| name.eq_ignore_ascii_case(own)) {
                headers.push((name.as_str(), value.as_str()));
            }
        }
        Ok((url, headers))
    }

    fn send_file(&self, (url, headers): (String, Vec<(&str, &str)>), path: &Path) -> Result<()> {
        let file = File::open(path).map_err(local)?;
        let size = file.metadata().map_err(local)?.len();
        let answer = self.ask_within(self.limits.transfer, "PUT", &url, &headers, Send::File(file, size))?;
        if answer.status >= 400 { answer.json().map(drop) } else { Ok(()) }
    }

    /// Sends the file if the server waits for it. Gives the state after that.
    pub fn upload(&self, task: TaskState, path: &Path, uploads: &mut Uploads) -> Result<TaskState> {
        let mut task = task;
        uploads.is_there |= task.file().status != Status::WaitingFile;
        while !uploads.is_there {
            let Some(link) = task.file().upload.clone() else { return Ok(task) };
            if uploads.tries == TRIES {
                return Err(wrong("the file was sent too often"));
            }
            uploads.tries += 1;
            let result = self.send_file(self.check_link(&link)?, path).map_err(|e| e.during(Step::Upload));
            uploads.is_there = result.is_ok();
            task = self.query(&task)?;
            if let Err(e) = result {
                // it may have arrived nevertheless
                uploads.is_there = task.file().status != Status::WaitingFile;
                if uploads.is_there || task.file().upload.is_none() {
                    return Ok(task);
                }
                if !e.is_passing() || uploads.tries == TRIES {
                    return Err(e);
                }
                pause(usual_wait(uploads.tries), &self.stop)?;
            }
        }
        Ok(task)
    }

    fn download_once(&self, url: &str, path: &Path) -> Result<()> {
        let mut url = self.resolve(url, None)?;
        for _ in 0..6 {
            let answer = self.ask_within(self.limits.transfer, "GET", &url, &[], Send::Nothing)?;
            if matches!(answer.status, 301 | 302 | 303 | 307 | 308) {
                let next = answer.header(header::LOCATION).ok_or_else(|| wrong("a redirect without an address"))?;
                url = self.resolve(next, Some(&url))?;
                continue;
            }
            if answer.status >= 400 {
                return answer.json().map(drop);
            }
            let mut file = File::create(path).map_err(local)?;
            let mut body = answer.body;
            let mut buffer = vec![0; 1 << 17];
            loop {
                let count = match body.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => count,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(Error::Transport(Step::Download, e.to_string())),
                };
                if self.stop.is_asked() {
                    return Err(Error::Stopped);
                }
                file.write_all(&buffer[..count]).map_err(local)?;
            }
            return Ok(());
        }
        Err(wrong("too many redirects"))
    }

    /// Loads the result of a task into a file, which `check` looks at.
    pub fn download(
        &self,
        task: &TaskState,
        path: &Path,
        check: impl Fn(&Path) -> std::result::Result<(), String>,
    ) -> Result<TaskState> {
        let mut task = task.clone();
        for tries in 1.. {
            let url = task.file().result_url.clone().filter(|_| task.file().status == Status::Completed);
            let url = url.ok_or_else(|| wrong("the task has no result"))?;
            let result = self
                .download_once(&url, path)
                .map_err(|e| e.during(Step::Download))
                .and_then(|()| check(path).map_err(Error::Damaged));
            let Err(e) = result else { return Ok(task) };
            // whatever it was, the task may have a better address by then
            if tries == TRIES || matches!(e, Error::Local(_) | Error::Stopped) {
                return Err(e);
            }
            LOG.warning(&format!("{e}; trying again"));
            pause(usual_wait(tries), &self.stop)?;
            task = self.query(&task)?;
        }
        unreachable!("the last try returns")
    }

    /// Gives up a task. If that fails, it goes on for nobody.
    pub fn cancel(&self, id: &str) {
        let url = format!("{}/cancel", self.task_url(id));
        let result = self.ask("POST", &url, &[], Send::Nothing);
        if let Err(e) = result.map(|answer| answer.status) {
            LOG.warning(&format!("the task {id} may go on: {e}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(origin("HTTPS://A.b/c"), Some(("https".into(), "a.b".into(), 443)));
        assert_eq!(origin("http://a:b@c/"), None);
        assert_eq!(origin("ftp://a/"), None);
        assert!(is_near("http://127.0.0.1:8000") && is_near("http://192.168.0.1") && !is_near("https://mineru.net"));
        let limits = Limits { connect: Duration::ZERO, answer: Duration::ZERO, transfer: Duration::ZERO };
        let api = Api::new("https://a.b/api/", None, limits).unwrap();
        assert_eq!(api.resolve("v1/x", None).unwrap(), "https://a.b/api/v1/x");
        assert_eq!(api.resolve("/v1/x", None).unwrap(), "https://a.b/v1/x");
        assert_eq!(api.task_url("a/b"), "https://a.b/api/v1/tasks/a%2Fb");
    }

    #[test]
    fn errors_of_servers() {
        let detail = |status, text: &str| {
            let value = serde_json::from_str(text).ok();
            read_error(status, value.as_ref(), value.as_ref().and_then(login_message), text.as_bytes())
        };
        assert_eq!(detail(400, r#"{"error": {"code": "a", "message": "b", "param": null}}"#), Detail::new("a", "b"));
        assert_eq!(detail(200, r#"{"msgCode": "A0202"}"#).code, "invalid_api_key");
        assert_eq!(detail(502, "<html>").code, "http_error");
    }
}
