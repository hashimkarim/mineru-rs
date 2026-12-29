//! One address for several parse servers: the port of
//! `kit/router/{app,admin}.py`.

mod pool;
mod process;
mod work;

use std::collections::BTreeSet;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

pub use self::pool::normalize_url;
use self::pool::{Pool, Worker};
pub use self::process::Setup as WorkerSetup;
use self::work::Router;
use crate::api::{answer_files, answer_tasks};
use crate::files::Files;
use crate::http::{Call, Service, is_same, json_response, not_found, ok, text, whole_body};
use crate::problem::{Problem, Result};
use crate::request::MAX_FILES;
use crate::tasks::Tasks;
use crate::{VERSION, docs, time};

/// How long workers are told about the end.
const FAREWELL: Duration = Duration::from_secs(5);

struct Server {
    tasks: Arc<Tasks>,
    router: Arc<Router>,
    /// Who has it may change the list of workers. Empty if nobody may.
    key: String,
    started: String,
}

fn no_worker() -> Problem {
    Problem::new(503, "upstream_unavailable", "No healthy MinerU V1 upstream is available")
}

fn describe(worker: &Worker) -> Value {
    let tiers: BTreeSet<&str> = worker.offer().tiers.iter().map(|(tier, _)| tier.name()).collect();
    let jobs = worker.jobs();
    json!({
        "worker_id": worker.id,
        "url": worker.url,
        "state": if worker.is_draining() { "draining" } else { "active" },
        "healthy": worker.is_healthy(),
        "tiers": tiers,
        "active_jobs": jobs,
        "retained_routes": jobs,
    })
}

/// The address in the body of a request to add a worker.
fn read_worker(body: &[u8]) -> Option<String> {
    let body: Value = serde_json::from_slice(body).ok()?;
    let fields = body.as_object().filter(|fields| fields.len() == 1)?;
    normalize_url(fields.get("url")?.as_str()?)
}

impl Server {
    fn health(&self) -> Result<Value> {
        let workers = self.router.pool.healthy();
        if workers.is_empty() {
            let is_lost = self.router.pool.has_given_up();
            let lost = || Problem::new(503, "recovery_failed", "Parse service recovery failed");
            return Err(if is_lost { lost() } else { no_worker() });
        }
        let offers: Vec<_> = workers.iter().map(|worker| worker.offer()).collect();
        let sources: BTreeSet<&String> = offers.iter().flat_map(|offer| &offer.sources).collect();
        let formats: BTreeSet<&String> = offers.iter().flat_map(|offer| &offer.formats).collect();
        let features = json!({"task_output_formats": formats, "sources": sources});
        Ok(json!({"status": "ok", "version": VERSION, "features": features}))
    }

    fn models(&self, path: &[&str]) -> Result<Value> {
        let workers = self.router.pool.healthy();
        let mut models: Vec<Value> = Vec::new();
        for model in workers.iter().flat_map(|worker| worker.offer().models) {
            if model["id"].is_string() && !models.iter().any(|known| known["id"] == model["id"]) {
                models.push(model);
            }
        }
        match *path {
            [] if workers.is_empty() => Err(no_worker()),
            [] => Ok(json!({"object": "list", "data": models})),
            [id] => {
                let missing = || Problem::new(404, "model_not_found", format!("Model '{id}' not found"));
                models.into_iter().find(|model| model["id"] == id).ok_or_else(missing)
            }
            _ => Err(not_found()),
        }
    }

    fn tiers(&self) -> Result<Value> {
        let workers = self.router.pool.healthy();
        let offers: Vec<_> = workers.iter().flat_map(|worker| worker.offer().tiers).collect();
        let first = |tier| offers.iter().find(|(known, _)| *known == tier).map(|(_, said)| said.clone());
        let data: Vec<Value> = self.router.pool.tiers().into_iter().filter_map(first).collect();
        if data.is_empty() { Err(no_worker()) } else { Ok(json!({"object": "list", "data": data})) }
    }

    fn usage(&self, owner: &str) -> Value {
        let usage = self.router.usage(owner);
        json!({
            "object": "usage",
            "access_level": if owner.is_empty() { "anonymous" } else { "registered" },
            "billing_period": {"start": self.started, "end": null},
            "current": {"pages_processed": 0, "jobs_created": usage.jobs, "files_processed": usage.files},
            "limits": {
                "max_pages_per_file": null,
                "max_file_size_bytes": null,
                "max_files_per_job": MAX_FILES,
                "max_concurrent_jobs": self.router.pool.concurrency(),
                "max_file_retention_days": null,
            },
        })
    }

    /// Answers those who look after the workers.
    async fn manage(&self, call: &Call, path: &[&str], body: Body) -> Result<Response> {
        match path {
            [] | [_] => {}
            _ => return Err(not_found()),
        }
        if !matches!((path, &call.method), ([], &Method::GET | &Method::POST) | ([_], &Method::DELETE)) {
            return Err(Problem::unknown(405, "Method Not Allowed"));
        }
        let login = text(&call.headers, header::AUTHORIZATION).and_then(|said| said.split_once(' '));
        if !login.is_some_and(|(kind, key)| kind.eq_ignore_ascii_case("bearer") && is_same(key.trim(), &self.key)) {
            return Err(Problem::new(401, "invalid_api_key", "Invalid Router management API key"));
        }
        let pool = &self.router.pool;
        if let [id] = path {
            let missing = || Problem::new(404, "worker_not_found", "Remote worker not found").at("worker_id");
            let worker = pool.drain(id).ok_or_else(missing)?;
            pool.clear_away();
            let is_known = pool.workers().iter().any(|known| known.id == worker.id);
            return Ok(if is_known {
                json_response(StatusCode::ACCEPTED, &describe(&worker))
            } else {
                StatusCode::NO_CONTENT.into_response()
            });
        }
        if call.method == Method::GET {
            let workers: Vec<Value> =
                pool.workers().iter().filter(|worker| worker.is_remote()).map(|worker| describe(worker)).collect();
            return Ok(ok(&json!({"object": "list", "data": workers})));
        }
        let body = whole_body(body).await?;
        let wrong = || Problem::invalid("The body has to be {\"url\": the address of a parse server}");
        let url = read_worker(&body).ok_or_else(wrong)?;
        let (worker, is_new) = tokio::task::block_in_place(|| pool.register(&url));
        Ok(json_response(if is_new { StatusCode::CREATED } else { StatusCode::OK }, &describe(&worker)))
    }
}

impl Service for Server {
    async fn answer(&self, call: Call, body: Body) -> Result<Response> {
        let path: Vec<&str> = call.path.iter().map(String::as_str).collect();
        // Callers only see what was asked for with the same login. The
        // workers check whether it is a good one.
        let owner = text(&call.headers, header::AUTHORIZATION).unwrap_or_default();
        let get = || call.only(Method::GET);
        match &path[..] {
            ["v1", "tasks", rest @ ..] => answer_tasks(&self.tasks, owner, &call, rest, body).await,
            ["v1", "files", rest @ ..] => answer_files(&self.tasks.files, owner, &call, rest),
            ["v1", "health"] => get().and_then(|()| Ok(ok(&self.health()?))),
            ["v1", "tiers"] => get().and_then(|()| Ok(ok(&self.tiers()?))),
            ["v1", "models", rest @ ..] => get().and_then(|()| Ok(ok(&self.models(rest)?))),
            ["v1", "usage"] => get().map(|()| ok(&self.usage(owner))),
            ["v1", "router", "workers", rest @ ..] if !self.key.is_empty() => self.manage(&call, rest, body).await,
            _ => {
                let interface = if self.key.is_empty() { docs::ROUTER } else { docs::MANAGED_ROUTER };
                docs::answer(&call, &path, interface, "").unwrap_or_else(|| Err(not_found()))
            }
        }
    }
}

/// What the router needs to know.
pub struct Setup {
    pub host: String,
    pub port: u16,
    /// The parse servers that run already.
    pub urls: Vec<String>,
    /// The parse servers to start, with their names.
    pub workers: Vec<(String, WorkerSetup)>,
    pub retention: u64,
    pub folder: Option<PathBuf>,
    /// For those who may add and remove workers.
    pub key: String,
}

pub fn run(setup: Setup) -> io::Result<()> {
    let files = Files::open(setup.folder.as_deref(), setup.retention)?;
    let pool = Pool::start(&setup.urls, setup.workers);
    let router = Router::new(pool.clone(), files.clone());
    let tasks = Tasks::new(files.clone(), Box::new(router.clone()));
    let own = pool.clone();
    crate::clear_away(tasks.clone(), move || own.clear_away());
    let server = Server { tasks: tasks.clone(), router: router.clone(), key: setup.key, started: time::stamp() };
    crate::answer_all(
        &setup.host,
        setup.port,
        Arc::new(server),
        move || tasks.close(),
        || {
            router.finish(FAREWELL);
            pool.close();
            files.close();
        },
    )
}
