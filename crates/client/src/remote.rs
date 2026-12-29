//! Has files converted by a server and reads what it made of them.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use blocks::block::{Block, Content, Kind, Picture};
use blocks::document::{Divided, Document, Tier};
use blocks::read;
use mineru::pdf::Stop;
use pack::Zip;
use pyext::url::Url;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::api::{Api, Error, Limits, Uploads};
use crate::wire::{Status, TaskState};

/// The parse server of MinerU's makers.
pub const OFFICIAL: &str = "https://mineru.net/api";
const POLL: Duration = Duration::from_secs(1);

/// Why a file was not converted, as programs report it.
#[derive(Clone, Debug)]
pub struct Failure {
    pub code: String,
    pub message: String,
    pub param: Option<String>,
}

impl Failure {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self { code: code.into(), message: message.into(), param: None }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Failure {}

impl From<Error> for Failure {
    fn from(e: Error) -> Self {
        let code = match e {
            Error::Refused { detail, .. } => {
                return Self { code: detail.code, message: detail.message, param: detail.param };
            }
            Error::Transport(..) => "remote_unavailable",
            Error::Protocol(_) => "invalid_response",
            Error::Damaged(_) => "invalid_zip_output",
            Error::Local(_) => "parse_failed",
            Error::Stopped => "canceled",
        };
        Self::new(code, e.to_string())
    }
}

impl From<mineru::error::Error> for Failure {
    fn from(e: mineru::error::Error) -> Self {
        Self::new(e.code.name(), e.message)
    }
}

/// What a file is converted with.
#[derive(Clone, Debug, Default)]
pub struct Order {
    /// `None` lets the server choose.
    pub tier: Option<Tier>,
    pub ocr: Option<&'static str>,
    /// Empty for all.
    pub pages: String,
}

/// A server that converts files.
pub struct Remote {
    pub api: Api,
    /// The longest time for a file. `None` for ever.
    pub most: Option<Duration>,
    /// Whether the pictures are part of the result.
    pub with_pictures: bool,
}

fn hash(path: &Path) -> std::io::Result<String> {
    let mut hash = Sha256::new();
    std::io::copy(&mut fs::File::open(path)?, &mut hash)?;
    Ok(hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Reads all files in an archive and gives their names.
pub fn check_archive(path: &Path) -> Result<Vec<String>, String> {
    // It is a file that only this program uses.
    let data = cores::Content::of(path).map_err(|e| e.to_string())?;
    let archive = Zip::open(&data).map_err(|e| e.to_string())?;
    let names: Vec<String> = archive.entries.iter().map(|entry| entry.name.clone()).collect();
    for (name, entry) in names.iter().zip(&archive.entries) {
        cores::memory::check(usize::try_from(entry.size).unwrap_or(usize::MAX))?;
        archive.read(name).map_err(|e| e.to_string())?;
    }
    Ok(names)
}

impl Remote {
    /// `url` and `key` may also come from the environment.
    pub fn new(url: Option<&str>, key: Option<&str>) -> Result<Self, Failure> {
        let variable = |name: &str| pyext::env::var(name).filter(|value| !value.is_empty());
        let url = url.map(String::from).or_else(|| variable("MINERU_API_URL")).unwrap_or_else(|| OFFICIAL.into());
        let key = key.map(String::from).or_else(|| variable("MINERU_API_KEY"));
        let limit = Duration::from_secs(120);
        let limits = Limits { connect: Duration::from_secs(30), answer: limit, transfer: limit };
        Ok(Self { api: Api::new(&url, key, limits)?, most: Some(Duration::from_secs(3600)), with_pictures: true })
    }

    pub fn stopped_by(mut self, stop: Stop) -> Self {
        self.api.stop = stop;
        self
    }

    /// What the server counted for the caller, and what it allows.
    pub fn usage(&self) -> Result<serde_json::Value, Failure> {
        Ok(self.api.get(&format!("{}/v1/usage", self.api.base))?)
    }

    /// Converts a file. `report` is told how it is getting on.
    pub fn convert(&self, path: &Path, order: &Order, mut report: impl FnMut(Status)) -> Result<Outcome, Failure> {
        let local = |e: std::io::Error| Failure::new("parse_failed", format!("{}: {e}", path.display()));
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let size = fs::metadata(path).map_err(local)?.len();
        let mut file = json!({"file_name": name, "bytes": size, "sha256sum": hash(path).map_err(local)?});
        if !order.pages.is_empty() {
            file["page_range"] = order.pages.as_str().into();
        }
        let mut body = json!({"files": [file], "output_formats": ["default"]});
        if let Some(tier) = order.tier {
            body["tier"] = tier.name().into();
        }
        if let Some(ocr) = order.ocr {
            body["ocr_mode"] = ocr.into();
        }
        let created = self.api.create(&body)?;
        report(created.status);
        let id = created.task_id.clone();
        let result = self.follow(created, path, &mut report);
        if matches!(&result, Err(failure) if failure.code == "canceled") && self.api.stop.is_asked() {
            self.api.cancel(&id);
        }
        result
    }

    fn follow(&self, task: TaskState, path: &Path, report: &mut dyn FnMut(Status)) -> Result<Outcome, Failure> {
        let (mut task, mut uploads, start) = (self.api.query(&task)?, Uploads::default(), Instant::now());
        loop {
            report(task.status);
            task = self.api.upload(task, path, &mut uploads)?;
            if task.status.is_final() {
                break;
            }
            if self.most.is_some_and(|most| start.elapsed() >= most) {
                let message = format!("Task {} did not complete within timeout", task.task_id);
                return Err(Failure::new("timeout", message));
            }
            let end = Instant::now() + POLL;
            while Instant::now() < end {
                if self.api.stop.is_asked() {
                    return Err(Error::Stopped.into());
                }
                std::thread::sleep(POLL / 10);
            }
            task = self.api.query(&task)?;
        }
        if let Some(error) = task.error.as_ref().or(task.file().error.as_ref()) {
            let (code, message) = (error.code.clone(), error.message.clone());
            return Err(Failure { code, message, param: error.param.clone() });
        }
        if task.file().status != Status::Completed {
            return Err(Failure::new(task.status.name(), format!("Task {} ended without a result", task.task_id)));
        }
        let local = |e: std::io::Error| Failure::new("parse_failed", e.to_string());
        let folder = private::Folder::new("mineru-client-").map_err(local)?;
        let place = folder.path().join("result.zip");
        let task = self.api.download(&task, &place, |path| check_archive(path).map(drop))?;
        let document = read_archive(&cores::Content::of(&place).map_err(local)?, self.with_pictures)?;
        Ok(Outcome { document, milliseconds: task.file().parse.as_ref().and_then(|parsed| parsed.duration_ms) })
    }
}

/// A converted file.
pub struct Outcome {
    pub document: Document,
    /// The time that the server needed.
    pub milliseconds: Option<u64>,
}

/// Reads an archive of the format `default`.
pub fn read_archive(data: &[u8], with_pictures: bool) -> Result<Document, Failure> {
    let archive = Zip::open(data).map_err(|e| Failure::new("invalid_zip_output", e.to_string()))?;
    // What is in it is in memory as a whole.
    let size = archive.entries.iter().fold(0u64, |all, entry| all.saturating_add(entry.size));
    let room = cores::memory::check(usize::try_from(size).unwrap_or(usize::MAX));
    room.map_err(|why| Failure::new("resource_limit", why))?;
    let name = ["middle_json.json", "layout.json"].into_iter().find(|name| archive.has(name));
    let name = name.ok_or_else(|| Failure::new("missing_middle_json_output", "the archive has no middle JSON"))?;
    let wrong = |why: String| Failure::new("invalid_middle_json_output", why);
    let text = archive.read(name).map_err(|e| wrong(e.to_string()))?;
    let text = String::from_utf8(text).map_err(|e| wrong(e.to_string()))?;
    let mut document = read::document(&text).map_err(|e| wrong(e.to_string()))?;
    let blocks = document.pages.iter_mut().flat_map(|page| &mut page.blocks);
    for block in blocks.filter(|_| with_pictures) {
        put_pictures(block, &archive).map_err(|why| Failure::new("invalid_image_sidecar", why))?;
    }
    document.divided = read_divided(&archive).map_err(|why| Failure::new("invalid_pagination_sidecar", why))?;
    Ok(document)
}

fn read_picture(path: &str, archive: &Zip) -> Result<Picture, String> {
    if !read::is_safe_path(path) {
        return Err(format!("not a path in the archive: {path}"));
    }
    let known = [path.to_string(), format!("images/{path}")];
    let name = known.iter().find(|name| archive.has(name)).ok_or_else(|| format!("no picture {path}"))?;
    let data = archive.read(name).map_err(|e| e.to_string())?;
    let extension = path.rsplit('.').next().unwrap_or_default().to_lowercase();
    let format = match extension.as_str() {
        "jpg" | "jpeg" => "jpeg",
        "svg" => "svg+xml",
        "png" | "gif" | "webp" | "bmp" | "tiff" => &extension,
        _ => return Err(format!("not a picture: {path}")),
    };
    if !media::is_valid(&data, &extension) {
        return Err(format!("not a picture: {path}"));
    }
    Ok(Picture { format: format.into(), data: data.into() })
}

/// Puts pictures that are files of the archive into the block.
fn put_pictures(block: &mut Block, archive: &Zip) -> Result<(), String> {
    if let Some(path) = block.image.path.take_if(|path| !path.is_empty()) {
        block.image.inline = Some(read_picture(&path, archive)?);
    }
    if matches!(block.kind, Kind::ImageBody | Kind::TableBody | Kind::ChartBody)
        && let Content::Plain(html) = &mut block.content
        && html.to_lowercase().contains("<img")
    {
        let read = |source: &str, _| {
            let is_far = |url: Url| matches!(url.scheme.as_str(), "data" | "http" | "https");
            if source.is_empty() || source.starts_with('#') || Url::split(source).is_some_and(is_far) {
                return Ok(None);
            }
            Ok(Some(read_picture(&pyext::unquote(source), archive)?.uri()))
        };
        *html = render::files::change_sources(html, read)?;
    }
    block.children_mut().iter_mut().try_for_each(|child| put_pictures(child, archive))
}

/// The pages that a long picture was divided into.
fn read_divided(archive: &Zip) -> Result<Option<Divided>, String> {
    const NAMES: [&str; 2] = ["pagination/plan.json", "pagination/source.pdf"];
    const MOST: [u64; 2] = [16 << 20, 256 << 20];
    if !NAMES.iter().any(|name| archive.has(name)) {
        return Ok(None);
    }
    let read = |name: &str, most: u64| {
        let entry = archive.entry(name).ok_or_else(|| format!("{name} is missing"))?;
        if entry.size > most {
            return Err(format!("{name} is too large"));
        }
        archive.read(name).map_err(|e| e.to_string())
    };
    let plan = String::from_utf8(read(NAMES[0], MOST[0])?).map_err(|e| e.to_string())?;
    let known: serde_json::Value = serde_json::from_str(&plan).map_err(|e| e.to_string())?;
    if !known.is_object() {
        return Err("the plan is no object".into());
    }
    Ok(Some(Divided { pdf: read(NAMES[1], MOST[1])?.into(), plan }))
}
