//! Results in files: the port of `core/parse_artifacts.py` and
//! `core/middle_json.py`.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use blocks::document::{Document, Tier};
use blocks::post::Page;
use rusqlite::params;
use serde::Serialize;

use crate::fault::{Fault, Result};
use crate::names::{FileStatus, ParseStatus};
use crate::pages::Pages;
use crate::plan::Plan;
use crate::rows::{Batch, Doc, File};
use crate::store::Store;

/// The folder with the results.
#[derive(Clone)]
pub struct Batches(pub PathBuf);

/// The divided file of a batch.
pub fn pdf_path(path: &Path) -> PathBuf {
    path.with_extension("source.pdf")
}

/// The plan by which it was divided.
pub fn plan_path(path: &Path) -> PathBuf {
    path.with_extension("pagination.json")
}

/// Writes a file that is only seen when it is whole.
pub fn write_whole(path: &Path, data: &[u8]) -> io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let part = path.with_file_name(format!(".{name}.{}.part", std::process::id()));
    let done = fs::write(&part, data).and_then(|()| fs::rename(&part, path));
    if done.is_err() {
        let _ = fs::remove_file(part);
    }
    done
}

pub fn remove(path: &Path) -> io::Result<()> {
    for path in [pdf_path(path), plan_path(path), path.into()] {
        match fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

/// Reads the plan of a batch, if its pages were divided. `digest` is what the
/// database knows of it.
pub fn read_plan(path: &Path, sha256: &str, digest: Option<&str>) -> std::result::Result<Option<Plan>, String> {
    let (plan, pdf) = (plan_path(path), pdf_path(path));
    if digest.is_none() && !plan.is_file() && !pdf.is_file() {
        return Ok(None);
    }
    if !plan.is_file() || !pdf.is_file() {
        return Err("a file of the divided pages is missing".into());
    }
    let data = fs::read(plan).map_err(|e| e.to_string())?;
    if digest.is_some_and(|digest| paginate::plan::sha256(&data) != digest) {
        return Err("the plan is not the one of the batch".into());
    }
    let plan = Plan::read(&String::from_utf8(data).map_err(|e| e.to_string())?)?;
    if !plan.is_whole || plan.source_sha256 != sha256 {
        return Err("the plan is for something else".into());
    }
    Ok(Some(plan))
}

pub fn read_result(path: &Path) -> std::result::Result<Document, String> {
    blocks::read::document(&fs::read_to_string(path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/// A page and what the document says about it.
pub struct Found {
    pub page: Page,
    /// The batch that it is from.
    pub batch: usize,
}

/// The pages of some batches.
pub struct Loaded {
    pub pages: BTreeMap<usize, Found>,
    /// What each batch says beside its pages. Those that cannot be read have
    /// nothing.
    pub documents: Vec<Option<Document>>,
}

impl Loaded {
    pub fn numbers(&self) -> Pages {
        Pages::of(self.pages.keys().map(|index| *index as i64 + 1))
    }
}

impl Batches {
    pub fn folder(&self, sha256: &str, tier: Tier) -> PathBuf {
        self.document_folder(sha256).join(tier.name())
    }

    pub fn document_folder(&self, sha256: &str) -> PathBuf {
        self.0.join("parsed").join(sha256.get(..2).unwrap_or_default()).join(sha256)
    }

    pub fn path(&self, sha256: &str, tier: Tier, range: &str, done: Option<i64>) -> PathBuf {
        let name = done.filter(|done| *done != 0).map_or(range.into(), |done| format!("{range}_{done}.json"));
        self.folder(sha256, tier).join(name)
    }

    pub fn path_of(&self, batch: &Batch) -> PathBuf {
        self.path(&batch.sha256, batch.tier, &batch.page_range, batch.done_at)
    }

    pub fn plan_of(&self, batch: &Batch) -> std::result::Result<Option<Plan>, String> {
        read_plan(&self.path_of(batch), &batch.sha256, batch.pagination_plan_sha256.as_deref())
    }

    /// Writes a result under a name with a time that no other has. Without
    /// success nothing of it stays.
    pub fn publish(
        &self,
        (sha256, tier): (&str, Tier),
        range: &str,
        mut time: i64,
        write: impl Fn(&Path) -> io::Result<()>,
    ) -> io::Result<(PathBuf, i64)> {
        fs::create_dir_all(self.folder(sha256, tier))?;
        loop {
            let path = self.path(sha256, tier, range, Some(time));
            let mark = path.with_extension("pending");
            match OpenOptions::new().write(true).create_new(true).open(&mark) {
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => time += 1,
                Err(e) => return Err(e),
                Ok(_) => {
                    let is_free = ![path.clone(), plan_path(&path), pdf_path(&path)].iter().any(|path| path.exists());
                    let done = is_free.then(|| write(&path));
                    if let Some(Err(_)) = done {
                        let _ = remove(&path);
                    }
                    fs::remove_file(mark)?;
                    match done {
                        Some(done) => return done.map(|()| (path, time)),
                        None => time += 1,
                    }
                }
            }
        }
    }

    /// Whether a batch still has all of its pages.
    pub fn is_readable(&self, batch: &Batch) -> bool {
        let Ok(wanted) = Pages::read(&batch.page_range) else { return false };
        let Ok(document) = self.plan_of(batch).and_then(|_| read_result(&self.path_of(batch))) else { return false };
        let pages = Pages::of(document.pages.iter().map(|page| page.index as i64 + 1));
        !pages.is_empty() && pages.covers(&wanted)
    }

    /// Reads batches, the newest first. Its pages go before those of the
    /// others.
    pub fn load(&self, batches: &[Batch], wanted: Option<&Pages>) -> Result<Loaded> {
        let mut out = Loaded { pages: BTreeMap::new(), documents: Vec::new() };
        out.documents.resize_with(batches.len(), || None);
        let mut damaged = Pages::default();
        for (number, batch) in batches.iter().enumerate().rev() {
            let path = self.path_of(batch);
            if !path.is_file() {
                continue;
            }
            match self.plan_of(batch).and_then(|_| read_result(&path)) {
                Ok(mut document) => {
                    for page in document.pages.drain(..) {
                        out.pages.insert(page.index, Found { page, batch: number });
                    }
                    out.documents[number] = Some(document);
                }
                Err(_) => damaged = damaged.with(&Pages::read(&batch.page_range)?),
            }
        }
        let mut lost = damaged.without(&out.numbers());
        if let Some(wanted) = wanted {
            lost = lost.common(wanted);
        }
        if !lost.is_empty() {
            let message = "Cached document protocol is outdated or invalid; reparse the source document.";
            return Err(Fault::new("stale_cache", message).at("page_range"));
        }
        Ok(out)
    }
}

/// Which pages are there, are on their way, and are neither.
#[derive(Clone, Debug, Serialize)]
pub struct Coverage {
    done_page_range: String,
    active_page_range: String,
    missing_page_range: String,
}

impl Coverage {
    pub fn new<'a>(wanted: &str, batches: impl IntoIterator<Item = &'a Batch>) -> Result<Self> {
        let wanted = Pages::read(wanted)?;
        let (mut done, mut active) = (Pages::default(), Pages::default());
        for batch in batches {
            let pages = Pages::read(&batch.page_range)?.common(&wanted);
            match batch.status {
                ParseStatus::Done => done = done.with(&pages),
                ParseStatus::Pending | ParseStatus::Parsing => active = active.with(&pages),
                _ => {}
            }
        }
        let active = active.without(&done);
        Ok(Self {
            missing_page_range: wanted.without(&done).without(&active).to_string(),
            active_page_range: active.to_string(),
            done_page_range: done.to_string(),
        })
    }
}

/// Writes a result as Python writes it.
pub fn write_result(path: &Path, document: &Document) -> io::Result<()> {
    let text = render::output::python_json(document)?;
    write_whole(path, text.as_bytes())
}

/// Writes a divided file with its plan.
pub fn write_division(path: &Path, pdf: &[u8], plan: &str) -> io::Result<()> {
    write_whole(&pdf_path(path), pdf)?;
    write_whole(&plan_path(path), plan.as_bytes())
}

impl Store {
    /// The document with this digest, or its short form.
    pub fn find_doc(&self, name: &str) -> Result<Option<Doc>> {
        let long = self.row("SELECT * FROM docs WHERE sha256=?", [name], Doc::read)?;
        if long.is_some() { Ok(long) } else { self.row("SELECT * FROM docs WHERE short_id=?", [name], Doc::read) }
    }

    pub fn doc(&self, name: &str, param: &str) -> Result<Doc> {
        self.find_doc(name)?.ok_or_else(|| Fault::new("doc_not_found", format!("Document {name} not found.")).at(param))
    }

    /// A file with this content that is still there.
    pub fn file_with(&self, sha256: &str) -> Result<Option<File>> {
        let sql = "SELECT * FROM files WHERE sha256=? AND status=? ORDER BY updated_at DESC";
        let files = self.rows(sql, params![sha256, FileStatus::Active], File::read)?;
        Ok(files.into_iter().find(|file| Path::new(&file.path).exists()))
    }

    /// The batches of a document that are done, the newest first.
    pub fn done(&self, sha256: &str, tier: Tier) -> Result<Vec<Batch>> {
        let sql = "SELECT * FROM parses WHERE sha256=? AND tier=? AND status=? ORDER BY done_at DESC";
        self.rows(sql, params![sha256, tier.name(), ParseStatus::Done], Batch::read)
    }

    /// The plan by which the pages of a document are counted now, and the
    /// batch that has it. One that was replaced is used if no other is left.
    pub fn current_plan(&self, batches: &Batches, sha256: &str) -> Result<Option<(i64, Plan)>> {
        let sql = "SELECT p.*, d.page_count AS coordinate_page_count FROM parses p JOIN docs d ON d.sha256=p.sha256 \
                   WHERE p.sha256=?1 AND p.status IN (?2, ?3) AND (p.pagination_plan_sha256 IS NOT NULL OR d.file_type \
                   IN ('pdf', 'image')) ORDER BY (p.status=?2) DESC, p.done_at DESC, p.id DESC";
        let found = self.rows(sql, params![sha256, ParseStatus::Done, ParseStatus::Superseded], Batch::read)?;
        Ok(found.into_iter().find_map(|batch| {
            let plan = batches.plan_of(&batch).ok().flatten()?;
            (Some(plan.output_count) == batch.coordinate_page_count).then_some((batch.id, plan))
        }))
    }
}
