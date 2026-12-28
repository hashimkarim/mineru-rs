//! One request for one file, with the result as the answer: the port of
//! `kit/file_parse/app.py`. Another parse server does the work.

mod gate;
mod record;

use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, StatusCode, header};
use axum::response::Response;
use blocks::document::Tier;
use client::{Api, Limits, Status};
use mineru::pdf::Ocr;
use render::output::Format;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use self::gate::{Entry, Gate, Temporary};
use self::record::{Fault, Options, Record, Stage, Store, fingerprint};
use crate::docs;
use crate::http::{self, Call, Service, json_response, not_found, ok, text};
use crate::problem::Problem;
use crate::request::check_name;
use crate::time::token;

/// How long the next part of a file may take.
const RECEIVE: Duration = Duration::from_secs(600);
const MOST_FIELDS: usize = 32;
const LONGEST_FIELD: usize = 1 << 16;
/// The longest time for which callers can wait, in seconds.
const LONGEST_WAIT: u64 = 3600;

/// Why a request came to nothing.
#[derive(Clone, Debug)]
pub struct Refusal {
    status: u16,
    code: String,
    message: String,
    /// What the parse server answered.
    upstream: Option<u16>,
}

impl Refusal {
    fn new(status: u16, code: &str, message: &str) -> Self {
        Self { status, code: code.into(), message: message.into(), upstream: None }
    }

    fn invalid(message: &str) -> Self {
        Self::new(400, "invalid_request", message)
    }
}

#[derive(Serialize)]
struct Shown<'a> {
    code: &'a str,
    message: &'a str,
    upstream_status: Option<u16>,
}

/// What is told about a request.
#[derive(Serialize)]
struct State {
    request_id: String,
    task_id: Option<String>,
    status: Stage,
    status_url: String,
    result_url: Option<String>,
    output_formats: Vec<String>,
}

#[derive(Serialize)]
struct Answer<E> {
    #[serde(flatten)]
    state: Option<State>,
    error: E,
}

fn describe(call: &Call, record: Record) -> Answer<Option<Fault>> {
    let url = format!("{}/v1/file_parse/{}", call.base, record.request_id);
    let is_done = record.status == Stage::Sent(Status::Completed);
    let state = State {
        request_id: record.request_id,
        task_id: record.remote.map(|remote| remote.task.task_id),
        status: record.status,
        result_url: is_done.then(|| format!("{url}/result")),
        status_url: url,
        output_formats: record.options.output_formats,
    };
    Answer { state: Some(state), error: record.error }
}

/// What came with a request, and the file on disk.
struct Received {
    record: Record,
    wait: u64,
    source: Temporary,
}

/// The fields that are texts.
#[derive(Default)]
struct Fields(Vec<(String, String)>);

impl Fields {
    fn get(&self, name: &str) -> Option<&str> {
        self.0.iter().find(|(known, _)| known == name).map(|(_, text)| text.as_str())
    }

    fn check(&self) -> Result<(), Refusal> {
        const KNOWN: [&str; 5] = ["request_id", "wait_timeout", "tier", "ocr_mode", "page_range"];
        for (at, (name, _)) in self.0.iter().enumerate() {
            let is_repeated = self.0[..at].iter().any(|(known, _)| known == name);
            if name != "output_formats" && (is_repeated || !KNOWN.contains(&name.as_str())) {
                return Err(Refusal::invalid("Unknown or repeated scalar multipart fields"));
            }
        }
        Ok(())
    }

    fn wait(&self) -> Option<u64> {
        let Some(text) = self.get("wait_timeout") else { return Some(LONGEST_WAIT) };
        text.trim().parse().ok().filter(|seconds| *seconds <= LONGEST_WAIT)
    }

    fn options(&self) -> Option<Options> {
        let tier = match self.get("tier") {
            Some(name) => Some(Tier::named(name)?.name().into()),
            None => None,
        };
        let ocr = self.get("ocr_mode").map_or(Some(Ocr::default()), Ocr::named)?;
        let pages = self.get("page_range").unwrap_or_default().trim();
        let mut formats = Vec::new();
        for (_, name) in self.0.iter().filter(|(name, _)| name == "output_formats") {
            let name = Format::named(name)?.name().to_string();
            if !formats.contains(&name) {
                formats.push(name);
            }
        }
        if formats.is_empty() {
            formats.push(Format::Default.name().into());
        }
        Some(Options {
            tier,
            ocr_mode: ocr.name().into(),
            page_range: if pages.eq_ignore_ascii_case("all") { String::new() } else { pages.into() },
            output_formats: formats,
        })
    }
}

fn is_request_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

/// The next part of something that is received.
async fn in_time<T>(next: impl Future<Output = std::result::Result<T, multer::Error>>) -> Result<T, Refusal> {
    let late = |_| Refusal::new(408, "upload_receive_timeout", "Receiving the file timed out");
    tokio::time::timeout(RECEIVE, next).await.map_err(late)?.map_err(|e| match e {
        multer::Error::StreamReadFailed(_) => {
            Refusal::new(400, "upload_interrupted", "Client disconnected before the file was accepted")
        }
        _ => Refusal::invalid("Invalid multipart upload"),
    })
}

/// Answers the requests of callers.
pub struct Server {
    gate: Arc<Gate>,
}

impl Server {
    async fn receive(&self, call: &Call, body: Body) -> Result<Received, Refusal> {
        if call.query.as_ref().is_some_and(|query| !query.is_empty()) {
            return Err(Refusal::invalid("Parameters must be supplied as multipart fields"));
        }
        let kind = text(&call.headers, header::CONTENT_TYPE).unwrap_or_default();
        if !kind.split(';').next().unwrap_or_default().trim().eq_ignore_ascii_case("multipart/form-data") {
            return Err(Refusal::new(415, "unsupported_media_type", "Expected multipart/form-data"));
        }
        let border = multer::parse_boundary(kind).map_err(|_| Refusal::invalid("Invalid multipart upload"))?;
        let mut parts = multer::Multipart::new(body.into_data_stream(), border);
        let mut fields = Fields::default();
        let mut found = None;
        while let Some(mut part) = in_time(parts.next_field()).await? {
            let name = part.name().ok_or_else(|| Refusal::invalid("A field has no name"))?.to_string();
            if let Some(filename) = part.file_name().map(String::from) {
                if name != "file" || found.is_some() {
                    return Err(Refusal::invalid("Exactly one file and textual parameters are required"));
                }
                let source = Temporary(self.gate.store.sources.join(format!("source-{}", token(12))));
                let mut file = tokio::fs::File::create_new(&source.0).await?;
                let (mut size, mut hash) = (0, Sha256::new());
                while let Some(data) = in_time(part.chunk()).await? {
                    size += data.len() as u64;
                    hash.update(&data);
                    file.write_all(&data).await?;
                }
                file.sync_all().await?;
                let hash: String = hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
                found = Some((filename, source, size, hash));
                continue;
            }
            let mut data = Vec::new();
            while let Some(more) = in_time(part.chunk()).await? {
                data.extend_from_slice(&more);
                if data.len() > LONGEST_FIELD {
                    return Err(Refusal::invalid("A field is too long"));
                }
            }
            fields.0.push((name, String::from_utf8_lossy(&data).into_owned()));
            if fields.0.len() > MOST_FIELDS {
                return Err(Refusal::invalid("Too many fields"));
            }
        }
        fields.check()?;
        let missing = || Refusal::invalid("Exactly one file and textual parameters are required");
        let (filename, source, size, sha256sum) = found.ok_or_else(missing)?;
        let filename = filename.rsplit(['/', '\\']).next().unwrap_or_default().to_string();
        check_name(&filename).map_err(Refusal::invalid)?;
        let request_id = fields.get("request_id").map_or_else(|| token(16), String::from);
        if !is_request_id(&request_id) {
            return Err(Refusal::invalid("Invalid request_id"));
        }
        let wrong = || Refusal::invalid("Invalid parsing parameters or wait_timeout");
        let (wait, options) = (fields.wait().ok_or_else(wrong)?, fields.options().ok_or_else(wrong)?);
        if size == 0 {
            // The answer still tells of a request with this name.
            return Err(Refusal::invalid("The file must not be empty"));
        }
        let record = Record {
            fingerprint: fingerprint(&filename, size, &sha256sum, &options),
            request_id,
            filename,
            size,
            sha256sum,
            options,
            source_path: Some(source.0.clone()),
            status: Stage::Prepared,
            remote: None,
            error: None,
            terminal_at: None,
        };
        Ok(Received { record, wait, source })
    }

    /// Does something that waits for the disk or the parse server.
    async fn apart<T: Send + 'static>(
        &self,
        entry: &Arc<Entry>,
        work: impl FnOnce(&Gate, &Arc<Entry>) -> Result<T, Refusal> + Send + 'static,
    ) -> Result<T, Refusal> {
        let (gate, entry) = (self.gate.clone(), entry.clone());
        let result = tokio::task::spawn_blocking(move || work(&gate, &entry)).await;
        result.unwrap_or_else(|e| Err(io::Error::other(e).into()))
    }

    /// Answers with the result.
    async fn attach(&self, call: &Call, entry: &Arc<Entry>) -> Result<Response, Refusal> {
        let place = self.apart(entry, |gate, entry| gate.load(entry)).await?;
        let record = entry.record();
        let extension = match &record.options.output_formats[..] {
            [only] if only == "docx" || only == "html" => only,
            _ => "zip",
        };
        let (stem, _) = mineru::input::split_name(record.filename.as_ref());
        let sent = http::Sent {
            name: format!("{stem}.{extension}"),
            path: place.0.clone(),
            bytes: std::fs::metadata(&place.0)?.len(),
            tag: token(16),
            keeps: Box::new(place),
        };
        let mut answer = http::download(sent, &call.headers).map_err(|e| io::Error::other(e.detail.message))?;
        name_request(&mut answer, &record);
        Ok(answer)
    }

    async fn take(&self, call: &Call, body: Body) -> Result<Response, (Refusal, Option<Arc<Entry>>)> {
        let alone = |refusal| (refusal, None);
        let Received { record, wait, source } = self.receive(call, body).await.map_err(alone)?;
        let (gate, id) = (self.gate.clone(), record.request_id.clone());
        // This goes on if the caller leaves.
        let accepted = tokio::task::spawn_blocking(move || {
            let result = gate.accept(record);
            if result.is_ok() {
                std::mem::forget(source);
            }
            result
        });
        let accepted = accepted.await.unwrap_or_else(|e| Err(io::Error::other(e).into()));
        let entry = accepted.map_err(|refusal| (refusal, self.gate.find(&id)))?;
        let answer = async {
            if self.gate.wait(&entry, wait).await? {
                return self.attach(call, &entry).await;
            }
            let record = entry.record();
            let state = describe(call, record.clone());
            let mut answer = json_response(StatusCode::ACCEPTED, &state);
            let place = state.state.map(|state| state.status_url).unwrap_or_default();
            name_request(&mut answer, &record);
            let headers = answer.headers_mut();
            headers.insert(header::RETRY_AFTER, header::HeaderValue::from_static("2"));
            if let Ok(place) = header::HeaderValue::from_str(&place) {
                headers.insert(header::LOCATION, place);
            }
            Ok(answer)
        };
        answer.await.map_err(|refusal| (refusal, Some(entry.clone())))
    }

    async fn show(&self, call: &Call, id: &str, is_result: bool) -> Result<Response, (Refusal, Option<Arc<Entry>>)> {
        let found = |refusal| (refusal, self.gate.find(id));
        let entry = self.gate.get(id).map_err(found)?;
        let has_task = entry.record().remote.is_some();
        if is_result {
            if !has_task {
                entry.record().check().map_err(found)?;
            }
            return self.attach(call, &entry).await.map_err(found);
        }
        if has_task {
            self.apart(&entry, |gate, entry| gate.refresh(entry)).await.map_err(found)?;
        }
        Ok(ok(&describe(call, entry.record())))
    }
}

/// Says which request and which task an answer is about.
fn name_request(answer: &mut Response, record: &Record) {
    let names = [
        ("x-request-id", Some(&record.request_id)),
        ("x-task-id", record.remote.as_ref().map(|remote| &remote.task.task_id)),
    ];
    for (name, value) in names {
        if let Some(Ok(value)) = value.map(|value| header::HeaderValue::from_str(value)) {
            answer.headers_mut().insert(name, value);
        }
    }
}

impl Service for Server {
    async fn answer(&self, call: Call, body: Body) -> crate::problem::Result<Response> {
        let path: Vec<&str> = call.path.iter().map(String::as_str).collect();
        let result = match path[..] {
            ["v1", "file_parse"] => {
                call.only(Method::POST)?;
                self.take(&call, body).await
            }
            ["v1", "file_parse", id] | ["v1", "file_parse", id, "result"] if !id.is_empty() => {
                call.only(Method::GET)?;
                self.show(&call, id, path.len() == 4).await
            }
            _ => return docs::answer(&call, &path, docs::FILE_PARSE).unwrap_or_else(|| Err(not_found())),
        };
        result.or_else(|(refusal, entry)| {
            let state = entry.and_then(|entry| describe(&call, entry.record()).state);
            let (code, message) = (refusal.code.as_str(), refusal.message.as_str());
            let answer = Answer { state, error: Shown { code, message, upstream_status: refusal.upstream } };
            let status = StatusCode::from_u16(refusal.status).map_err(Problem::internal)?;
            Ok(json_response(status, &answer))
        })
    }
}

/// What the server needs to know.
pub struct Setup {
    pub host: String,
    pub port: u16,
    /// The parse server that does the work.
    pub url: String,
    pub key: String,
    pub folder: PathBuf,
    pub retention: u64,
}

pub fn run(setup: &Setup) -> io::Result<()> {
    let limits = Limits {
        connect: Duration::from_secs(10),
        answer: Duration::from_secs(30),
        transfer: Duration::from_secs(600),
    };
    let api = Api::new(&setup.url, Some(setup.key.clone()), limits).map_err(io::Error::other)?;
    let (store, records) = Store::open(&setup.folder, &api.base, &setup.key)?;
    let gate = Gate::start(store, records, api, setup.retention)?;
    let end = gate.clone();
    crate::answer_all(&setup.host, setup.port, Arc::new(Server { gate }), move || end.close())
}
