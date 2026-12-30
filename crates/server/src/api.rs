//! The routes of the parse server: the port of `tasks/http.py` and of those
//! in `parser/api_server.py`.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use blocks::document::Tier;
use client::{Detail, Parsed, Status};
use render::output::Format;
use serde::Serialize;
use serde_json::{Value, json};

use crate::files::Files;
use crate::http::{self, Call, Service, json_response, not_found, ok, text};
use crate::local::Local;
use crate::problem::{Problem, Result};
use crate::request::{self, MAX_FILES};
use crate::tasks::{Entry, Task, Tasks, UPLOAD_SECONDS};
use crate::{VERSION, docs};

/// The header by which a caller keeps results from being deleted.
const LEASE: &str = "x-mineru-task-lease-seconds";

#[derive(Serialize)]
struct UploadLink {
    url: String,
    headers: Value,
    expires_at: u64,
}

fn upload_link(call: &Call, task: &Task, entry: &Entry) -> Option<UploadLink> {
    task.takes_upload(entry).then(|| UploadLink {
        url: format!("{}/v1/tasks/{}/uploads/{}", call.base, task.id, entry.id),
        headers: json!({"Content-Type": "application/octet-stream"}),
        expires_at: task.uploads_end,
    })
}

#[derive(Serialize)]
struct FileAnswer<'a> {
    file_id: &'a str,
    file_name: &'a str,
    status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    upload: Option<UploadLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse: Option<&'a Parsed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<&'a Detail>,
}

impl<'a> FileAnswer<'a> {
    /// What the answer to a new task says of a file.
    fn new(call: &Call, task: &Task, entry: &'a Entry) -> Self {
        Self {
            file_id: &entry.id,
            file_name: &entry.input.name,
            status: entry.progress.status,
            bytes: None,
            url: None,
            upload: upload_link(call, task, entry),
            parse: None,
            result_url: None,
            error: None,
        }
    }

    /// What became of a file.
    fn outcome(call: &Call, entry: &'a Entry) -> Self {
        let progress = &entry.progress;
        let is_done = progress.status == Status::Completed;
        Self {
            file_id: &entry.id,
            file_name: &entry.input.name,
            status: progress.status,
            bytes: None,
            url: None,
            upload: None,
            parse: progress.parsed.as_ref().filter(|_| is_done),
            result_url: is_done.then(|| format!("{}/v1/files/{}/content", call.base, entry.id)),
            error: progress.error.as_ref(),
        }
    }

    fn full(call: &Call, task: &Task, entry: &'a Entry) -> Self {
        Self {
            bytes: entry.progress.bytes.or(entry.input.bytes),
            url: entry.input.url.as_deref(),
            upload: upload_link(call, task, entry),
            ..Self::outcome(call, entry)
        }
    }
}

#[derive(Serialize)]
struct TaskAnswer<'a> {
    task_id: &'a str,
    status: Status,
    created_at: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    started_at: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    finished_at: Option<&'a str>,
    output_formats: Vec<&'static str>,
    progress: Value,
    files: Vec<FileAnswer<'a>>,
}

fn describe(call: &Call, task: &Task) -> Response {
    let count = |status| task.entries.iter().filter(|entry| entry.progress.status == status).count();
    let (completed, failed) = (count(Status::Completed), count(Status::Failed));
    ok(&TaskAnswer {
        task_id: &task.id,
        status: task.status,
        created_at: &task.created,
        started_at: task.entries.iter().filter_map(|entry| entry.progress.started.as_deref()).min(),
        finished_at: task.finished.as_deref(),
        output_formats: task.options.formats.iter().map(|format| format.name()).collect(),
        progress: json!({"completed": completed, "failed": failed, "total": task.entries.len()}),
        files: task.entries.iter().map(|entry| FileAnswer::full(call, task, entry)).collect(),
    })
}

/// For how long the caller wants to keep the results.
fn lease(call: &Call) -> Result<Option<u64>> {
    let Some(said) = call.headers.get(LEASE) else { return Ok(None) };
    let seconds = said.to_str().ok().and_then(|said| said.trim().parse().ok());
    let is_known = |seconds: &u64| *seconds <= UPLOAD_SECONDS;
    let wrong = || Problem::invalid("Task result lease must be between 0 and 3600 seconds");
    Ok(Some(seconds.filter(is_known).ok_or_else(wrong)?))
}

async fn create(tasks: &Arc<Tasks>, owner: &str, call: &Call, body: Body) -> Result<Response> {
    if call.query.as_ref().is_some_and(|query| !query.is_empty()) {
        return Err(Problem::invalid("POST parameters must be supplied in the JSON body, not the URL"));
    }
    let kind = text(&call.headers, header::CONTENT_TYPE).unwrap_or_default();
    if !kind.split(';').next().unwrap_or_default().trim().eq_ignore_ascii_case("application/json") {
        return Err(Problem::new(415, "invalid_request", "Use application/json"));
    }
    let (options, inputs) = request::read(&http::whole_body(body).await?)?;
    let lease = lease(call)?;
    // This may ask other servers.
    let (id, works) = tokio::task::block_in_place(|| tasks.create(owner, options, inputs, lease))?;
    // This says how the task began, however fast it is.
    let answer = tasks.with(owner, &id, |task| {
        let files: Vec<_> = task.entries.iter().map(|entry| FileAnswer::new(call, task, entry)).collect();
        Ok(json_response(StatusCode::ACCEPTED, &json!({"task_id": id, "status": task.status, "files": files})))
    });
    tasks.begin(works);
    answer
}

async fn upload(
    tasks: &Arc<Tasks>,
    owner: &str,
    call: &Call,
    id: &str,
    file: &str,
    mut body: Body,
) -> Result<Response> {
    tasks.with(owner, id, |_| Ok(()))?;
    let lease = lease(call)?;
    tasks.set_lease(owner, id, lease)?;
    let (mut is_unread, mut work) = (false, None);
    match tasks.receive(owner, id, file, text(&call.headers, header::CONTENT_LENGTH)).await? {
        Some(mut receiving) => {
            while let Some(data) = http::next_piece(&mut body).await? {
                receiving.write(&data)?;
            }
            work = receiving.finish()?;
        }
        None => {
            let expects = text(&call.headers, header::EXPECT).unwrap_or_default();
            is_unread = expects.eq_ignore_ascii_case("100-continue");
            while !is_unread && http::next_piece(&mut body).await?.is_some() {}
        }
    }
    let status = tasks.set_lease(owner, id, lease).and_then(|()| {
        tasks.with(owner, id, |task| {
            Ok(task.entries.iter().find(|entry| entry.id == file).map(|entry| entry.progress.status))
        })
    });
    // Only now, so that the answer is the same however fast it is.
    tasks.begin(work.into_iter().collect());
    let status = status?;
    let mut answer = ok(&json!({"task_id": id, "file_id": file, "status": status}));
    if is_unread {
        answer.headers_mut().insert(header::CONNECTION, header::HeaderValue::from_static("close"));
    }
    Ok(answer)
}

/// Answers calls below `/v1/tasks`. `path` is what follows that.
pub async fn answer_tasks(tasks: &Arc<Tasks>, owner: &str, call: &Call, path: &[&str], body: Body) -> Result<Response> {
    match *path {
        [] => {
            call.only(Method::POST)?;
            create(tasks, owner, call, body).await
        }
        [id] => {
            call.only(Method::GET)?;
            tasks.with(owner, id, |_| Ok(()))?;
            tasks.set_lease(owner, id, lease(call)?)?;
            tasks.with(owner, id, |task| Ok(describe(call, task)))
        }
        [id, "cancel"] => {
            call.only(Method::POST)?;
            tasks.cancel(owner, id)?;
            tasks.with(owner, id, |task| {
                let files: Vec<_> = task.entries.iter().map(|entry| FileAnswer::outcome(call, entry)).collect();
                let end = &task.finished;
                Ok(ok(&json!({"task_id": id, "status": task.status, "finished_at": end, "files": files})))
            })
        }
        [id, "uploads", file] => {
            call.only(Method::PUT)?;
            upload(tasks, owner, call, id, file, body).await
        }
        _ => Err(not_found()),
    }
}

/// Answers calls below `/v1/files`.
pub fn answer_files(files: &Arc<Files>, owner: &str, call: &Call, path: &[&str]) -> Result<Response> {
    let (id, is_content) = match *path {
        [id] => (id, false),
        [id, "content"] => (id, true),
        _ => return Err(not_found()),
    };
    call.only(Method::GET)?;
    let missing = || Problem::new(404, "file_not_found", format!("File {id} not found"));
    let view = files.view(id).ok().filter(|view| view.is_result && view.owner == owner).ok_or_else(missing)?;
    if is_content {
        let blob = files.content(&view)?;
        let (path, bytes, tag) = (blob.path.clone(), blob.bytes, blob.sha256[..32].into());
        let sent = http::Sent { name: view.name, path, bytes, tag, keeps: Box::new(blob) };
        return http::download(sent, &call.headers);
    }
    Ok(ok(&json!({
        "id": id,
        "object": "file",
        "bytes": view.bytes,
        "created_at": view.created,
        "expires_at": view.expires.map(|expires| expires.ceil() as u64),
        "file_name": view.name,
        "purpose": "parse_output",
        "sha256sum": view.sha256,
    })))
}

/// What a server says of its version.
pub struct Model {
    pub created: u64,
}

impl Model {
    fn describe(&self) -> Value {
        json!({
            "id": format!("mineru-{VERSION}"),
            "object": "model",
            "created": self.created,
            "owned_by": "mineru",
            "description": "MinerU virtual model. PDF/image quality is selected per request via tier; native \
                documents always use flash. this id identifies the server version, not a specific engine.",
        })
    }

    /// Answers calls below `/v1/models`.
    pub fn answer(&self, path: &[&str]) -> Result<Response> {
        match *path {
            [] => Ok(ok(&json!({"object": "list", "data": [self.describe()]}))),
            [id] if self.describe()["id"] == id => Ok(ok(&self.describe())),
            [id] => Err(Problem::new(404, "model_not_found", format!("Model '{id}' not found"))),
            _ => Err(not_found()),
        }
    }
}

pub fn describe_tiers(tiers: &[Tier]) -> Value {
    let describe = |tier: &Tier| {
        let description = match tier {
            Tier::Flash => "Fast local text extraction.",
            Tier::Basic => "Basic parsing with local lightweight models.",
            Tier::Standard => "Standard parsing for most documents.",
            Tier::Advanced => "Advanced parsing for difficult documents.",
            Tier::PaddleOcrVl => "Parsing as PaddleOCR-VL does it.",
        };
        json!({"id": tier.name(), "description": description, "current_model": format!("mineru-{VERSION}")})
    };
    json!({"object": "list", "data": tiers.iter().map(describe).collect::<Vec<_>>()})
}

/// Whether anybody may ask for this, even if there is a key.
pub fn is_public(path: &[&str]) -> bool {
    match path {
        ["v1", "health" | "models" | "tiers"] | ["v1", "models", _, ..] => true,
        ["v1", ..] => false,
        [first, ..] => ["openapi", "docs", "redoc"].iter().any(|start| first.starts_with(start)),
        [] => false,
    }
}

/// The parse server.
pub struct Server {
    pub tasks: Arc<Tasks>,
    pub local: Arc<Local>,
    pub key: String,
    pub model: Model,
    /// When the server was started.
    pub started: String,
    pub has_docs: bool,
}

impl Server {
    fn usage(&self) -> Value {
        let usage = self.local.usage();
        let days = self.tasks.files.retention.div_ceil(86400);
        json!({
            "object": "usage",
            "access_level": if self.key.is_empty() { "anonymous" } else { "registered" },
            "billing_period": {"start": self.started, "end": null},
            "current": {
                "pages_processed": usage.pages,
                "files_processed": usage.files,
                "jobs_created": usage.jobs,
            },
            "limits": {
                "max_pages_per_file": null,
                "max_file_size_bytes": null,
                "max_files_per_job": MAX_FILES,
                "max_concurrent_jobs": self.local.settings.concurrency,
                "max_file_retention_days": (days > 0).then_some(days),
            },
        })
    }

    fn health(&self) -> Value {
        let formats: Vec<&str> = Format::ALL.iter().map(|format| format.name()).collect();
        let mut out = json!({
            "status": "ok",
            "version": VERSION,
            "features": {"task_output_formats": formats, "sources": ["upload", "url"]},
        });
        if let Some(device) = self.local.device() {
            out["runtime"] = json!({"device": device});
        }
        out
    }
}

impl Service for Server {
    async fn answer(&self, call: Call, body: Body) -> Result<Response> {
        let path: Vec<&str> = call.path.iter().map(String::as_str).collect();
        if !is_public(&path) && !call.is_authorized(&self.key) {
            return Err(http::invalid_key());
        }
        const OWNER: &str = "local";
        match &path[..] {
            ["v1", "tasks", rest @ ..] => answer_tasks(&self.tasks, OWNER, &call, rest, body).await,
            ["v1", "files", rest @ ..] => answer_files(&self.tasks.files, OWNER, &call, rest),
            ["v1", "health"] => {
                call.only(Method::GET)?;
                self.local.check_ready()?;
                Ok(ok(&self.health()))
            }
            ["v1", "tiers"] => {
                call.only(Method::GET)?;
                self.local.check_ready()?;
                Ok(ok(&describe_tiers(&self.local.settings.tiers)))
            }
            ["v1", "models", rest @ ..] => {
                call.only(Method::GET)?;
                self.local.check_ready()?;
                self.model.answer(rest)
            }
            ["v1", "usage"] => {
                call.only(Method::GET)?;
                Ok(ok(&self.usage()))
            }
            _ if self.has_docs => docs::answer(&call, &path, docs::API_SERVER, "").unwrap_or_else(|| Err(not_found())),
            _ => Err(not_found()),
        }
        .map(IntoResponse::into_response)
    }
}
