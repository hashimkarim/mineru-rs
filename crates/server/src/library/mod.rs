//! The server of the document library: the port of `doclib/server.py` and
//! `doclib/app.py`.

mod form;
mod status;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use ::library::Library;
use ::library::batches::Batches;
use ::library::endpoint::{Address, Endpoint, own_home, owned_message};
use ::library::fault::{Fault, Result as Outcome};
use ::library::lists::{self, Page};
use ::library::names::{FileStatus, Local, ParseStatus, PictureFormat, ScanKind, ScanSource, ScanStatus};
use ::library::queue::Order;
use ::library::read::{LIMIT, Looking, Reading};
use ::library::servers::{Servers, Setup};
use ::library::settings::{MODE, REMOTE_URL, Setting, TIER};
use ::library::store::Store;
use ::library::work::{Plan, Work};
use ::library::{kinds, scan, search};
use axum::body::Body;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use blocks::document::Tier;
use mineru::models::Models;
use mineru::pdf::Options;
use pyext::log::{self, Logger};
use render::Delimiters;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value, json};
use tokio::sync::Notify;

use self::form::{Query, Refusal, Result, needed_body, number, optional_body, unknown_word};
use self::status::Logs;
use crate::http::{self, Call, Service, is_same, json_response, not_found};
use crate::{asked_to_end, docs};

const LOG: Logger = Logger("mineru.doclib.app");

/// How long the last requests may take at the end.
const FAREWELL: Duration = Duration::from_secs(5);

/// Says why this computer cannot read documents with a tier, if so.
pub type CheckTier = Box<dyn Fn(Tier) -> Option<String> + Send + Sync>;

/// What the library needs beside its settings.
pub struct Tools {
    pub models: Models,
    pub options: Options,
    pub delimiters: Delimiters,
    /// The program that has the parse server.
    pub kit: PathBuf,
    pub check_tier: CheckTier,
}

/// Answers all requests.
struct Desk {
    library: Arc<Library>,
    work: Arc<Work>,
    check_tier: CheckTier,
    id: String,
    started: Instant,
    socket: PathBuf,
    host: String,
    /// The port, if it is reached over one.
    tcp: Option<u16>,
    logs: Logs,
    /// Rung to end the server.
    end: Arc<Notify>,
}

fn tier<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<Option<Tier>, D::Error> {
    let name = Option::<String>::deserialize(from)?;
    let unknown = |name: &String| serde::de::Error::custom(format!("unknown tier {name:?}"));
    name.map(|name| Tier::named(&name).ok_or_else(|| unknown(&name))).transpose()
}

fn needed_tier<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<Tier, D::Error> {
    tier(from)?.ok_or_else(|| serde::de::Error::custom("a tier is needed"))
}

fn yes() -> bool {
    true
}

#[derive(Deserialize)]
struct ParseAsk {
    path: String,
    #[serde(default, deserialize_with = "tier")]
    tier: Option<Tier>,
    page_range: Option<String>,
    coordinate_page_count: Option<std::num::NonZeroU32>,
    #[serde(default)]
    force: bool,
    #[serde(default)]
    remote: bool,
}

#[derive(Deserialize)]
struct InvalidateAsk {
    target: Option<String>,
    path: Option<String>,
    doc_ref: Option<String>,
    #[serde(default, deserialize_with = "tier")]
    tier: Option<Tier>,
}

#[derive(Deserialize)]
struct ForgetAsk {
    path: String,
    #[serde(default = "yes")]
    dry_run: bool,
}

#[derive(Deserialize)]
struct ScanAsk {
    path: String,
    kind: Option<ScanKind>,
    source: Option<ScanSource>,
    watch_id: Option<i64>,
}

#[derive(Deserialize)]
struct ExportAsk {
    #[serde(deserialize_with = "needed_tier")]
    tier: Tier,
    page_range: Option<String>,
    format: Option<String>,
    output: String,
    #[serde(default)]
    no_marker: bool,
}

#[derive(Deserialize)]
struct ValueAsk {
    value: String,
}

#[derive(Deserialize)]
struct WatchAsk {
    path: String,
    #[serde(default)]
    removable: bool,
    label: Option<String>,
}

#[derive(Deserialize)]
struct RuleAsk {
    pattern: String,
    name: Option<String>,
    #[serde(default, deserialize_with = "tier")]
    tier: Option<Tier>,
    page_range: Option<String>,
    #[serde(default)]
    remote: bool,
    #[serde(default)]
    priority: i64,
}

#[derive(Deserialize)]
struct DryAsk {
    #[serde(default = "yes")]
    dry_run: bool,
}

#[derive(Deserialize)]
struct AgeAsk {
    older_than_days: Option<i64>,
}

#[derive(Deserialize)]
struct ObservationsAsk {
    #[serde(default)]
    observations: Vec<Observation>,
}

/// What a program noticed, which is not kept.
#[derive(Deserialize)]
struct Observation {
    #[serde(rename = "metric_name")]
    _name: String,
}

/// What the remote server counted.
#[derive(Deserialize, Serialize)]
struct RemoteUsage {
    #[serde(default = "usage_word")]
    object: String,
    access_level: String,
    billing_period: Period,
    current: Counted,
    limits: Limits,
}

fn usage_word() -> String {
    "usage".into()
}

#[derive(Deserialize, Serialize)]
struct Period {
    start: String,
    end: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(default)]
#[derive(Default)]
struct Counted {
    pages_processed: i64,
    files_processed: i64,
    jobs_created: i64,
}

#[derive(Deserialize, Serialize)]
struct Limits {
    max_pages_per_file: Value,
    max_file_size_bytes: Value,
    max_files_per_job: i64,
    max_concurrent_jobs: Value,
    max_file_retention_days: Option<i64>,
}

impl RemoteUsage {
    fn is_right(&self) -> bool {
        let limits =
            [&self.limits.max_pages_per_file, &self.limits.max_file_size_bytes, &self.limits.max_concurrent_jobs];
        self.object == "usage"
            && ["anonymous", "registered"].contains(&&*self.access_level)
            && limits.iter().all(|limit| limit.is_null() || limit.is_i64())
    }
}

/// An answer, whatever it is made of.
fn give(value: &impl Serialize) -> Result<Response> {
    Ok(http::ok(value))
}

fn missing_rule(what: &str, id: i64) -> Fault {
    Fault::new("rule_not_found", format!("{what} rule {id} not found.")).at("rule_id")
}

impl Desk {
    fn parse(&self, ask: ParseAsk) -> Result<Response> {
        let order = Order {
            tier: ask.tier,
            pages: ask.page_range,
            page_count: ask.coordinate_page_count.map(|count| count.get().into()),
            again: ask.force,
            remote: ask.remote,
        };
        give(&self.library.order(&ask.path, &order)?)
    }

    fn invalidate(&self, ask: InvalidateAsk) -> Result<Response> {
        let target = ask.target.unwrap_or_else(|| "parses".into());
        if target != "parses" {
            return Err(form::Refusal::Form(vec![json!({"type": "literal_error", "loc": ["body", "target"],
                "msg": "Input should be 'parses'", "input": target})]));
        }
        let store = &self.library.store;
        let named = |text: &Option<String>| text.clone().filter(|text| !text.is_empty());
        let (doc, is_text, param) = if let Some(name) = named(&ask.doc_ref) {
            let doc = store.doc(&name, "doc_ref")?;
            let is_text = kinds::is_text_kind(doc.file_type.as_deref());
            (doc, is_text, "doc_ref")
        } else {
            let missing = || Fault::new("file_not_found", "Document not found.").at("path");
            let path = named(&ask.path).ok_or_else(missing)?;
            let file = self.library.known_file(&path, false)?;
            let sha256 = file.as_ref().and_then(|file| file.sha256.clone()).ok_or_else(missing)?;
            let is_text = file.is_some_and(|file| kinds::is_text(&file.ext));
            (store.doc(&sha256, "sha256")?, is_text, "path")
        };
        if is_text {
            let message = "Text files do not require MinerU parsing. Read the file directly.";
            return Err(Fault::new("parse_not_required", message).at(param).into());
        }
        let count = self.library.invalidate(&doc.sha256, ask.tier)?;
        give(&json!({
            "target": target,
            "sha256": doc.sha256,
            "short_id": doc.short_id,
            "tier": ask.tier.map(Tier::name),
            "invalidated_count": count,
        }))
    }

    fn setting(&self, setting: &Setting) -> Map<String, Value> {
        let mut out = Map::new();
        out.insert("key".into(), setting.key.clone().into());
        out.insert("value".into(), setting.shown().into());
        out.insert("source".into(), json!(setting.source));
        out
    }

    fn settings(&self) -> Result<Response> {
        let all = self.library.store.all_settings()?;
        let values: Map<String, Value> = all.iter().map(|item| (item.key.clone(), item.shown().into())).collect();
        let sources: Map<String, Value> = all.iter().map(|item| (item.key.clone(), json!(item.source))).collect();
        give(&json!({"config": values, "sources": sources}))
    }

    fn set(&self, key: &str, value: &str) -> Outcome<()> {
        let store = &self.library.store;
        ::library::settings::check(key, value)?;
        let tier = match key {
            MODE if value == Local::Managed.name() => Some(store.managed_tier()?),
            TIER => Tier::named(value),
            _ => None,
        };
        if let Some(why) = tier.and_then(|tier| (self.check_tier)(tier)) {
            return Err(Fault::new("parse_server_model_not_ready", why).at(key));
        }
        store.set(key, value)?;
        self.tell_servers(key)
    }

    fn tell_servers(&self, key: &str) -> Outcome<()> {
        if [MODE, TIER].contains(&key) {
            let store = &self.library.store;
            self.library.servers.settings_changed(store.mode()?, store.managed_tier()?);
        }
        Ok(())
    }

    fn remote_usage(&self) -> Outcome<RemoteUsage> {
        let store = &self.library.store;
        let refused = |failure: client::Failure| {
            let is_late = failure.message.to_lowercase().contains("timeout");
            let code = match failure.code.as_str() {
                "remote_unavailable" if is_late => "remote_timeout",
                "remote_unavailable" => "remote_unreachable",
                code => code,
            };
            let fault = Fault::new(code, failure.message);
            failure.param.iter().fold(fault, |fault, param| fault.at(param))
        };
        let (url, key) = (store.value(REMOTE_URL)?, store.remote_key()?);
        let remote = client::Remote::new(Some(&url), Some(key.as_deref().unwrap_or_default()));
        let usage = remote.map_err(refused)?.usage().map_err(refused)?;
        let usage = RemoteUsage::deserialize(usage).ok().filter(RemoteUsage::is_right);
        usage.ok_or_else(|| Fault::new("api_error", "Remote API returned an invalid usage response."))
    }

    fn add_watch(&self, ask: &WatchAsk) -> Outcome<::library::rows::Watch> {
        let store = &self.library.store;
        let watch = store.add_watch(&ask.path, ask.removable, ask.label.as_deref())?;
        let (kind, source) = (ScanKind::Watch, ScanSource::Watch);
        store.add_scan(&watch.path, kind, source, Some(watch.id), self.library.scan_timeout)?;
        self.work.ring();
        Ok(watch)
    }

    /// Reads content by a place or by a document.
    fn content(&self, call: &Call, name: Option<&str>) -> Result<Response> {
        let mut query = Query::new(call);
        let (pages, after) = (query.text("page_range"), query.text("after"));
        let limit = query.number("limit").unwrap_or(LIMIT);
        let is_plain = query.flag("no_marker");
        if let Some(name) = name {
            let tier = query.needed_tier();
            query.check()?;
            let format = query.text("format").unwrap_or_else(|| "markdown".into());
            let (pages, after) = (pages.as_deref(), after.as_deref());
            let reading = Reading { tier, pages, after, limit, format: &format, is_plain };
            return give(&self.library.read_document(name, reading)?);
        }
        let locator = query.needed("locator");
        let context = query.number("context").unwrap_or(0);
        let is_picture = query.word("format", |word| match word {
            "markdown" => Some(false),
            "image" => Some(true),
            _ => None,
        });
        let picture = query.word("image_format", PictureFormat::named).unwrap_or(PictureFormat::Jpeg);
        query.check()?;
        let picture = is_picture.unwrap_or(false).then_some(picture);
        let looking = Looking { after: after.as_deref(), context, limit, picture, is_plain };
        give(&self.library.read_place(&locator, looking)?)
    }

    fn answer_now(&self, call: &Call, body: &[u8]) -> Result<Response> {
        let store = &self.library.store;
        let library = &self.library;
        let path: Vec<&str> = call.path.iter().map(String::as_str).collect();
        let ["api", "v1", path @ ..] = &path[..] else { return Err(Refusal::Nothing) };
        let mut query = Query::new(call);
        let page = |query: &mut Query, usual: i64| {
            Page::new(query.number("limit").unwrap_or(usual), query.number("offset").unwrap_or(0))
        };
        let list = |name: &str, items: Value, total: i64, page: Page| {
            give(&json!({name: items, "total": total, "limit": page.limit, "offset": page.offset}))
        };
        match (call.method.as_str(), path) {
            ("GET", ["server", "status"]) => give(&self.status()?),
            ("POST", ["server", "shutdown"]) => {
                self.end.notify_one();
                give(&json!({"accepted": true, "message": "Server shutting down..."}))
            }
            ("POST", ["parses"]) => self.parse(needed_body(call, body)?),
            ("GET", ["parses"]) => {
                // The interface has them in the body, by an oversight that
                // callers know.
                let ids: Option<Option<Vec<i64>>> = optional_body(call, body)?;
                let ids = ids.flatten().unwrap_or_default();
                let (document, pages) = (query.text("doc_ref"), query.text("page_range"));
                let which = lists::Which {
                    ids: &ids,
                    document: document.as_deref(),
                    tier: query.tier("tier"),
                    status: query.word("status", ParseStatus::named),
                    pages: pages.as_deref(),
                    with_replaced: query.flag("include_superseded"),
                };
                let page = page(&mut query, 50);
                query.check()?;
                give(&library.jobs(which, page)?)
            }
            ("GET", ["parses", id]) => give(&store.batch(number("parse_id", id)?)?),
            ("POST", ["invalidate"]) => self.invalidate(needed_body(call, body)?),
            ("POST", ["forget"]) => {
                let ask: ForgetAsk = needed_body(call, body)?;
                give(&store.forget_path(&ask.path, ask.dry_run)?)
            }
            ("POST", ["scans"]) => {
                let ask: ScanAsk = needed_body(call, body)?;
                let (kind, source) = (ask.kind.unwrap_or(ScanKind::Manual), ask.source.unwrap_or(ScanSource::Unknown));
                give(&store.add_scan(&ask.path, kind, source, ask.watch_id, library.scan_timeout)?)
            }
            ("GET", ["scans"]) => {
                let filter = scan::Filter {
                    status: query.word("status", ScanStatus::named),
                    kind: query.word("kind", ScanKind::named),
                    watch: query.number("watch_id"),
                };
                let page = page(&mut query, 50);
                query.check()?;
                let scans = store.scans(&filter, page.limit, page.offset)?;
                list("scans", json!(scans), store.count_scans(&filter)?, page)
            }
            ("GET", ["scans", id]) => give(&store.scan(number("scan_id", id)?)?),
            ("GET", ["files"]) => {
                let status = query.word("status", FileStatus::named).unwrap_or(FileStatus::Active);
                let (extension, watch) = (query.text("ext"), query.number("watch_id"));
                let page = page(&mut query, 200);
                query.check()?;
                let (files, total) = store.files(status, extension.as_deref(), watch, page)?;
                list("files", json!(files), total, page)
            }
            ("GET", ["files", "by-path"]) => {
                let path = query.needed("path");
                query.check()?;
                give(&library.about(&path)?)
            }
            ("GET", ["docs"]) => {
                let kind = query.text("file_type");
                let page = page(&mut query, 200);
                query.check()?;
                let (docs, total) = store.docs(kind.as_deref(), page)?;
                let docs: Vec<lists::DocWithFiles> = docs.into_iter().map(Into::into).collect();
                list("docs", json!(docs), total, page)
            }
            ("GET", ["docs", "by-path"]) => {
                let path = query.needed("path");
                query.check()?;
                give(&lists::DocWithFiles::from(library.doc_at(&path)?))
            }
            ("GET", ["docs", name]) => {
                let has_files = query.flag("expand_files");
                query.check()?;
                give(&store.doc_with_files(name, has_files)?)
            }
            ("GET", ["docs", name, "content"]) => self.content(call, Some(name)),
            ("GET", ["content"]) => self.content(call, None),
            ("POST", ["docs", name, "exports"]) => {
                let ask: ExportAsk = needed_body(call, body)?;
                store.doc(name, "doc_ref")?;
                if ask.format.is_some_and(|format| format != "markdown") {
                    return Err(Fault::invalid("Only markdown is currently implemented.").at("format").into());
                }
                give(&library.export(name, ask.tier, ask.page_range.as_deref(), &ask.output, ask.no_marker)?)
            }
            ("GET", ["search"]) => {
                let (words, kind) = (query.needed("query"), query.text("file_type"));
                let which = search::Which {
                    kind: kind.as_deref().filter(|kind| !kind.is_empty()),
                    tier: query.tier("tier"),
                    least_tier: query.tier("min_tier"),
                };
                let (limit, offset) = (query.number("limit").unwrap_or(20), query.number("offset").unwrap_or(0));
                query.check()?;
                give(&library.search(&words, which, limit, offset)?)
            }
            ("GET", ["find"]) => {
                let (words, extension) = (query.needed("query"), query.text("ext"));
                let (limit, offset) = (query.number("limit").unwrap_or(50), query.number("offset").unwrap_or(0));
                query.check()?;
                give(&library.find(&words, extension.as_deref(), limit, offset)?)
            }
            ("GET", ["remote-usage"]) => give(&self.remote_usage()?),
            ("GET", ["configs"]) => self.settings(),
            ("GET", ["configs", key]) => give(&self.setting(&store.effective(key)?)),
            ("PUT", ["configs", key]) => {
                let ask: ValueAsk = needed_body(call, body)?;
                self.set(key, &ask.value)?;
                give(&self.setting(&store.effective(key)?))
            }
            ("DELETE", ["configs", key]) => {
                let is_removed = store.unset(key)?;
                self.tell_servers(key)?;
                let mut setting = self.setting(&store.effective(key)?);
                setting.insert("removed".into(), is_removed.into());
                give(&setting)
            }
            ("POST", ["watches"]) => give(&self.add_watch(&needed_body(call, body)?)?),
            ("GET", ["watches"]) => give(&json!({"watches": store.watches()?})),
            ("DELETE", ["watches", id]) => {
                let id = number("watch_id", id)?;
                let missing = || Fault::new("watch_not_found", format!("Watch target {id} not found.")).at("watch_id");
                store.watch(id)?.ok_or_else(missing)?;
                store.remove_watch(id)?;
                self.work.ring();
                give(&json!({"watch_id": id, "removed": true}))
            }
            ("POST", ["exclude-rules"]) => {
                let ask: RuleAsk = needed_body(call, body)?;
                give(&store.add_exclude_rule(&ask.pattern, &ask.name.unwrap_or_default(), ask.priority)?)
            }
            ("GET", ["exclude-rules"]) => give(&json!({"rules": store.exclude_rules()?})),
            ("DELETE", ["exclude-rules", id]) => {
                let id = number("rule_id", id)?;
                if !store.remove_exclude_rule(id)? {
                    return Err(missing_rule("Exclude", id).into());
                }
                give(&json!({"rule_id": id, "removed": true}))
            }
            ("POST", ["parsing-rules"]) => {
                let ask: RuleAsk = needed_body(call, body)?;
                let (name, pages) = (ask.name.unwrap_or_default(), ask.page_range);
                let rule = (&*ask.pattern, &*name);
                give(&store.add_parsing_rule(rule, ask.tier, pages.as_deref(), ask.remote, ask.priority)?)
            }
            ("GET", ["parsing-rules"]) => give(&json!({"rules": store.parsing_rules()?})),
            ("DELETE", ["parsing-rules", id]) => {
                let id = number("rule_id", id)?;
                if !store.remove_parsing_rule(id)? {
                    return Err(missing_rule("Parsing", id).into());
                }
                give(&json!({"rule_id": id, "removed": true}))
            }
            ("POST", ["cleanup", "deleted-files"]) => {
                let DryAsk { dry_run } = needed_body(call, body)?;
                give(&json!({"deleted_files": store.forget_deleted(dry_run)?, "dry_run": dry_run}))
            }
            ("POST", ["cleanup", "orphan-docs"]) => {
                let DryAsk { dry_run } = needed_body(call, body)?;
                give(&json!({"orphan_docs": store.forget_orphans(&library.batches, dry_run)?, "dry_run": dry_run}))
            }
            ("POST", ["cleanup", "temp"]) => {
                let ask: AgeAsk = needed_body(call, body)?;
                let count = library.remove_temporary(ask.older_than_days.unwrap_or(7))?;
                give(&json!({"temp_files_removed": count}))
            }
            ("GET", ["telemetry", "status"]) => give(&store.usage()?),
            ("GET", ["telemetry", "preview"]) => give(&store.usage_body()?),
            ("POST", ["telemetry", "actions", action]) => {
                give(&store.act_on_usage(action)?.ok_or_else(|| unknown_word("action", action))?)
            }
            ("POST", ["observations"]) => {
                let ask: ObservationsAsk = needed_body(call, body)?;
                give(&json!({"accepted": ask.observations.len()}))
            }
            (_, path) => Err(if is_known(path) { Refusal::Method } else { Refusal::Nothing }),
        }
    }
}

/// Whether there is something at a path, with whatever method.
fn is_known(path: &[&str]) -> bool {
    matches!(
        path,
        ["server", "status" | "shutdown"]
            | ["parses" | "scans" | "files" | "docs" | "configs" | "watches" | "exclude-rules" | "parsing-rules"]
            | ["parses" | "scans" | "docs" | "configs" | "watches" | "exclude-rules" | "parsing-rules", _]
            | ["invalidate" | "forget" | "content" | "search" | "find" | "remote-usage" | "observations"]
            | ["files", "by-path"]
            | ["docs", _, "content" | "exports"]
            | ["cleanup", "deleted-files" | "orphan-docs" | "temp"]
            | ["telemetry", "status" | "preview"]
            | ["telemetry", "actions", _]
    )
}

fn refuse(fault: &Fault) -> Response {
    let status = StatusCode::from_u16(fault.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let error = json!({"type": fault.kind(), "code": fault.code, "message": fault.message, "param": fault.param});
    json_response(status, &json!({"error": error}))
}

/// The server, as soon as it is ready.
struct Front {
    /// Asked for with every request.
    token: String,
    desk: OnceLock<Arc<Desk>>,
}

impl Front {
    fn is_authorized(&self, call: &Call) -> bool {
        let mut said = call.headers.get_all(header::AUTHORIZATION).iter();
        let (Some(only), None) = (said.next(), said.next()) else { return false };
        let Some((scheme, token)) = only.to_str().ok().and_then(|said| said.split_once(' ')) else { return false };
        scheme.eq_ignore_ascii_case("bearer") && is_same(token, &self.token)
    }
}

impl Service for Front {
    async fn answer(&self, call: Call, body: Body) -> crate::problem::Result<Response> {
        if !self.is_authorized(&call) {
            let fault = Fault::new("invalid_doclib_token", "A valid Doclib Bearer token is required.");
            return Ok(([(header::WWW_AUTHENTICATE, "Bearer")], refuse(&fault)).into_response());
        }
        let path: Vec<&str> = call.path.iter().map(String::as_str).collect();
        if let ["api", rest @ ..] = &path[..]
            && let Some(answer) = docs::answer(&call, rest, docs::LIBRARY, "/api")
        {
            return answer;
        }
        let Some(desk) = self.desk.get().cloned() else { return Err(not_found()) };
        let body = http::whole_body(body).await?;
        let work = tokio::task::spawn_blocking(move || {
            let answer = desk.answer_now(&call, &body);
            answer.unwrap_or_else(|refusal| match refusal {
                Refusal::Fault(fault) => refuse(&fault),
                Refusal::Form(faults) => json_response(StatusCode::UNPROCESSABLE_ENTITY, &json!({"detail": faults})),
                Refusal::Nothing => not_found().into_response(),
                Refusal::Method => {
                    json_response(StatusCode::METHOD_NOT_ALLOWED, &json!({"detail": "Method Not Allowed"}))
                }
            })
        });
        Ok(work.await.unwrap_or_else(|_| refuse(&Fault::internal("the request ended with a panic"))))
    }
}

fn seconds(count: i64) -> Duration {
    Duration::from_secs(count.max(0) as u64)
}

/// A name that no other server has.
fn new_id() -> io::Result<String> {
    let mut id = [0; 16];
    getrandom::fill(&mut id).map_err(io::Error::other)?;
    (id[6], id[8]) = (id[6] & 0x0f | 0x40, id[8] & 0x3f | 0x80);
    let hex: Vec<String> = id.iter().map(|byte| format!("{byte:02x}")).collect();
    let part = |from: usize, to: usize| hex[from..to].concat();
    Ok([part(0, 4), part(4, 6), part(6, 8), part(8, 10), part(10, 16)].join("-"))
}

/// Opens the library and starts its work.
fn open(settings: &config::Doclib, tools: Tools) -> Outcome<(Arc<Library>, Arc<Work>, CheckTier)> {
    let folder = config::expand(&settings.data_dir);
    std::fs::create_dir_all(&folder).map_err(Fault::internal)?;
    let (store, batches) = (Store::open(&settings.sqlite)?, Batches(folder));
    store.renew_index(&batches, &tools.delimiters)?;
    store.init_usage()?;
    store.release_all()?;
    let library = Arc::new(Library {
        servers: Servers::new(Setup::new(tools.kit, settings)),
        models: tools.models,
        delimiters: tools.delimiters,
        stop: tools.options.stop.clone(),
        options: tools.options,
        scan_timeout: settings.scan_lock_timeout_sec * 1000,
        ingest_timeout: settings.ingest_lock_timeout_sec * 1000,
        parse_timeout: settings.parse_lock_timeout_sec * 1000,
        store,
        batches,
    });
    library.servers.begin(&library.store)?;
    mineru::apart::expect(settings.parse_workers as usize);
    let plan = Plan {
        readers: settings.ingest_workers as usize,
        parsers: settings.parse_workers as usize,
        watch: seconds(settings.scan_interval_sec),
        disks: seconds(settings.device_check_interval_sec),
        compact: seconds(settings.compaction_interval_sec),
    };
    let work = Work::start(library.clone(), plan).map_err(Fault::internal)?;
    Ok((library, work, tools.check_tier))
}

fn bind(tcp: &config::Tcp) -> io::Result<std::net::TcpListener> {
    let first = u16::try_from(tcp.port).map_err(io::Error::other)?;
    let count = if tcp.strict_port { 1 } else { tcp.port_probe_count };
    for port in (first..=u16::MAX).take(count as usize) {
        match std::net::TcpListener::bind((&*tcp.host, port)) {
            Err(e) if !tcp.strict_port && e.kind() == io::ErrorKind::AddrInUse => {}
            result => {
                if result.is_ok() && port != first {
                    LOG.warning(&format!("Port {first} in use, using {port}"));
                }
                return result;
            }
        }
    }
    Err(io::Error::other(format!("No available TCP port in range {first}-{}.", u32::from(first) + count - 1)))
}

/// The socket for programs on this computer. It is removed at the end, unless
/// another server has put its own there.
#[cfg(unix)]
struct Socket {
    path: PathBuf,
    identity: Option<(u64, u64)>,
}

#[cfg(unix)]
impl Socket {
    fn identity(path: &Path) -> Option<(u64, u64)> {
        use std::os::unix::fs::MetadataExt;
        path.symlink_metadata().ok().map(|about| (about.dev(), about.ino()))
    }

    fn bind(path: &Path, permission: u32) -> io::Result<(Self, std::os::unix::net::UnixListener)> {
        use std::os::unix::fs::PermissionsExt;
        let listener = std::os::unix::net::UnixListener::bind(path)?;
        let own = Self { path: path.into(), identity: Self::identity(path) };
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(permission))?;
        listener.set_nonblocking(true)?;
        Ok((own, listener))
    }
}

#[cfg(unix)]
impl Drop for Socket {
    fn drop(&mut self) {
        if self.identity.is_some() && Self::identity(&self.path) == self.identity {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// The file by which programs find the server. It is removed at the end,
/// unless it is about another server.
struct Sign<'a> {
    path: &'a Path,
    id: &'a str,
}

impl Drop for Sign<'_> {
    fn drop(&mut self) {
        let owner = Endpoint::read(self.path).and_then(|endpoint| endpoint.server_id);
        if owner.as_deref() == Some(self.id) {
            let _ = std::fs::remove_file(self.path);
        }
    }
}

/// Runs the server of the library until it is ended.
pub fn run(config: &config::Config, tools: Tools) -> io::Result<()> {
    let settings = &config.doclib;
    let sign = config::expand(&settings.endpoint_path);
    // Kept until the end.
    let Some(_home) = own_home()? else { return Err(io::Error::other(owned_message(&sign))) };
    let logs = Logs::new(&settings.log);
    log::write_to(&logs.app, &logs.access)?;
    log::set_level(&settings.log.level.unwrap_or(config.log.level).name().to_uppercase());
    let (has_socket, has_tcp) = (settings.has_socket(), settings.has_port());
    if !has_socket && !has_tcp {
        return Err(io::Error::other("At least one doclib local transport must be enabled."));
    }
    if has_socket && !cfg!(unix) {
        let message = "Unix domain socket is enabled but is not available on this system. \
                       Enable doclib.tcp or disable doclib.uds.";
        return Err(io::Error::other(message));
    }
    let socket = config::expand(&settings.uds.path);
    let id = new_id()?;
    let _ = std::fs::remove_file(&sign);
    if has_socket {
        match std::fs::remove_file(&socket) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    let _sign = Sign { path: &sign, id: &id };
    Endpoint::new(&id, Vec::new()).write(&sign)?;
    let mut addresses = Vec::new();
    #[cfg(unix)]
    let near = has_socket.then(|| Socket::bind(&socket, settings.uds.permission as u32)).transpose()?;
    #[cfg(unix)]
    if near.is_some() {
        addresses.push(Address::Uds { path: socket.to_string_lossy().into() });
    }
    let far = has_tcp.then(|| bind(&settings.tcp)).transpose()?;
    let port = far.as_ref().map(|far| far.local_addr().map(|address| address.port())).transpose()?;
    if let Some(port) = port {
        addresses.push(Address::Tcp { base_url: format!("http://{}:{port}", settings.tcp.host) });
    }
    let places: Vec<&str> = addresses
        .iter()
        .map(|address| match address {
            Address::Uds { path } => path.as_str(),
            Address::Tcp { base_url } => base_url,
        })
        .collect();
    LOG.info(&format!("MinerU server listening on {}", places.join(" and ")));
    Endpoint::new(&id, addresses.clone()).write(&sign)?;

    let (library, work, check_tier) = open(settings, tools).map_err(|fault| io::Error::other(fault.to_string()))?;
    let end = Arc::new(Notify::new());
    let desk = Desk {
        library,
        work: work.clone(),
        check_tier,
        id: id.clone(),
        started: Instant::now(),
        socket,
        host: settings.tcp.host.clone(),
        tcp: port,
        logs,
        end: end.clone(),
    };
    let front = Arc::new(Front {
        token: settings.auth.token.clone().unwrap_or_default(),
        desk: OnceLock::from(Arc::new(desk)),
    });
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?;
    let result = runtime.block_on(async {
        let is_over = Arc::new(Notify::new());
        let mut servers = tokio::task::JoinSet::new();
        let over = |is_over: &Arc<Notify>| {
            let is_over = is_over.clone();
            async move { is_over.notified().await }
        };
        #[cfg(unix)]
        let _near = match near {
            Some((socket, listener)) => {
                let listener = tokio::net::UnixListener::from_std(listener)?;
                servers.spawn(http::serve_near(listener, front.clone(), over(&is_over)));
                Some(socket)
            }
            None => None,
        };
        if let Some(listener) = far {
            listener.set_nonblocking(true)?;
            let listener = tokio::net::TcpListener::from_std(listener)?;
            servers.spawn(http::serve(listener, front.clone(), over(&is_over)));
        }
        tokio::select! {
            () = asked_to_end() => {}
            () = end.notified() => {}
        }
        LOG.info("the server ends");
        tokio::spawn(crate::end_when_asked_again());
        for _ in 0..servers.len() {
            is_over.notify_one();
        }
        is_over.notify_waiters();
        let all = async { while servers.join_next().await.is_some() {} };
        let _ = tokio::time::timeout(FAREWELL, all).await;
        Ok(())
    });
    work.end();
    runtime.shutdown_background();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_servers() {
        let id = new_id().unwrap();
        assert!(id.len() == 36 && &id[14..15] == "4" && id != new_id().unwrap(), "{id}");
    }
}
