//! What is in the library: the port of the queries in `server.py`.

use blocks::document::Tier;
use rusqlite::types::Value;
use rusqlite::{Row, params, params_from_iter};
use serde::Serialize;
use serde_json::json;

use crate::Library;
use crate::batches::Coverage;
use crate::fault::{Fault, Result};
use crate::names::{FileStatus, ParseStatus, WatchStatus};
use crate::pages::Pages;
use crate::rows::{Batch, Doc, File, Watch};
use crate::store::{Store, marks};

/// Files with the short name of what is in them.
const FILES: &str = "SELECT f.*, d.short_id AS short_id FROM files f LEFT JOIN docs d ON d.sha256=f.sha256";

/// Some of a list.
#[derive(Clone, Copy, Debug)]
pub struct Page {
    pub limit: i64,
    pub offset: i64,
}

impl Page {
    /// Not more than can be given at once.
    pub fn new(limit: i64, offset: i64) -> Self {
        Self { limit: limit.clamp(1, 200), offset: offset.max(0) }
    }
}

/// A batch with what else is known about the pages that were asked for.
#[derive(Debug)]
pub struct Job {
    pub batch: Batch,
    pub coverage: Option<Coverage>,
}

/// With the coverage where the interface has it.
impl Serialize for Job {
    fn serialize<S: serde::Serializer>(&self, to: S) -> std::result::Result<S::Ok, S::Error> {
        let batch = serde_json::to_value(&self.batch).map_err(serde::ser::Error::custom)?;
        to.collect_map(batch.as_object().into_iter().flatten().flat_map(|(name, value)| {
            let coverage = (name == "via").then(|| ("coverage", json!(self.coverage)));
            [Some((name.as_str(), value.clone())), coverage].into_iter().flatten()
        }))
    }
}

/// Which batches are meant.
#[derive(Clone, Copy, Default)]
pub struct Which<'a> {
    pub ids: &'a [i64],
    pub document: Option<&'a str>,
    pub tier: Option<Tier>,
    pub status: Option<ParseStatus>,
    pub pages: Option<&'a str>,
    /// With those whose result is no longer valid.
    pub with_replaced: bool,
}

#[derive(Debug, Serialize)]
pub struct Jobs {
    /// The page of the file that each page is from, if long ones were
    /// divided.
    pagination_source_pages: Option<Vec<i64>>,
    parses: Vec<Job>,
    coverage: Option<Coverage>,
    total: i64,
    limit: i64,
    offset: i64,
}

/// What was read of a document.
#[derive(Debug, Serialize)]
pub struct Done {
    tier: Tier,
    status: ParseStatus,
    page_range: String,
    done_at: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct About {
    file: File,
    doc: Option<DocWithFiles>,
    parsed_tiers: Vec<Done>,
    active_parses: Vec<Job>,
}

#[derive(Debug, Serialize)]
pub struct DocWithFiles {
    #[serde(flatten)]
    pub doc: Doc,
    pub files: Option<Vec<File>>,
}

impl From<Doc> for DocWithFiles {
    fn from(doc: Doc) -> Self {
        Self { doc, files: None }
    }
}

/// What became of the files of a folder.
#[derive(Debug, Serialize)]
pub struct WatchStats {
    watch_id: i64,
    path: String,
    label: Option<String>,
    removable: bool,
    status: WatchStatus,
    total_files: i64,
    active_files: i64,
    deleted_files: i64,
    unreachable_files: i64,
    pending_ingest_files: i64,
    file_error_count: i64,
    doc_count: i64,
    parse_pending_count: i64,
    parse_parsing_count: i64,
    parse_failed_count: i64,
    parse_done_count: i64,
    last_scan_at: Option<i64>,
    last_scan_files: i64,
}

#[derive(Debug, Serialize)]
pub struct FaultCount {
    code: String,
    count: i64,
}

#[derive(Debug, Serialize)]
pub struct Faults {
    file_errors: Vec<FaultCount>,
    doc_errors: Vec<FaultCount>,
    parse_errors: Vec<FaultCount>,
}

impl Store {
    pub fn files(
        &self,
        status: FileStatus,
        extension: Option<&str>,
        watch: Option<i64>,
        page: Page,
    ) -> Result<(Vec<File>, i64)> {
        let mut filter = "f.status=?".to_string();
        let mut values: Vec<Value> = vec![status.name().to_string().into()];
        if let Some(extension) = extension.filter(|extension| !extension.is_empty()) {
            filter += " AND f.ext=?";
            values.push(extension.trim_start_matches('.').to_lowercase().into());
        }
        if let Some(watch) = watch {
            filter += " AND f.watch_id=?";
            values.push(watch.into());
        }
        let count = format!("SELECT COUNT(*) FROM files f WHERE {filter}");
        let total = self.number(&count, params_from_iter(values.clone()))?;
        values.extend([page.limit.into(), page.offset.into()]);
        let sql = format!("{FILES} WHERE {filter} ORDER BY f.updated_at DESC LIMIT ? OFFSET ?");
        Ok((self.rows(&sql, params_from_iter(values), File::read)?, total))
    }

    /// Documents that have a file.
    pub fn docs(&self, kind: Option<&str>, page: Page) -> Result<(Vec<Doc>, i64)> {
        let mut filter = "EXISTS (SELECT 1 FROM files f WHERE f.sha256=d.sha256 AND f.status='active')".to_string();
        let mut values: Vec<Value> = Vec::new();
        if let Some(kind) = kind.filter(|kind| !kind.is_empty()) {
            filter += " AND d.file_type=?";
            values.push(kind.trim_start_matches('.').to_lowercase().into());
        }
        let count = format!("SELECT COUNT(*) FROM docs d WHERE {filter}");
        let total = self.number(&count, params_from_iter(values.clone()))?;
        values.extend([page.limit.into(), page.offset.into()]);
        let sql = format!("SELECT d.* FROM docs d WHERE {filter} ORDER BY d.updated_at DESC LIMIT ? OFFSET ?");
        Ok((self.rows(&sql, params_from_iter(values), Doc::read)?, total))
    }

    pub fn doc_with_files(&self, name: &str, has_files: bool) -> Result<DocWithFiles> {
        let doc = self.doc(name, "doc_ref")?;
        let sql = format!("{FILES} WHERE f.sha256=? AND f.status=?");
        let files = || self.rows(&sql, params![doc.sha256, FileStatus::Active], File::read);
        let files = has_files.then(files).transpose()?;
        Ok(DocWithFiles { doc, files })
    }

    pub fn batch(&self, id: i64) -> Result<Job> {
        let sql = "SELECT p.*, d.short_id AS short_id FROM parses p JOIN docs d ON d.sha256=p.sha256 WHERE p.id=?";
        let batch = self.row(sql, [id], Batch::read)?;
        let missing = || Fault::new("job_not_found", format!("Parse {id} not found.")).at("parse_id");
        Ok(Job { batch: batch.ok_or_else(missing)?, coverage: None })
    }

    fn select_batches(&self, which: Which, sha256: Option<&str>, page: Page) -> Result<(Vec<Batch>, i64)> {
        let from = "FROM parses p JOIN docs d ON d.sha256=p.sha256";
        if !which.ids.is_empty() {
            let sql = format!("SELECT p.*, d.short_id AS short_id {from} WHERE p.id IN ({})", marks(which.ids.len()));
            let found = self.rows(&sql, params_from_iter(which.ids), Batch::read)?;
            let found: Vec<Batch> =
                which.ids.iter().filter_map(|id| found.iter().find(|batch| batch.id == *id)).cloned().collect();
            let total = found.len() as i64;
            let some = found.into_iter().skip(page.offset as usize).take(page.limit as usize);
            return Ok((some.collect(), total));
        }
        let mut filters = Vec::new();
        let mut values: Vec<Value> = Vec::new();
        let mut filter = |sql: &'static str, value: &str| {
            filters.push(sql);
            values.push(value.to_string().into());
        };
        if let Some(sha256) = sha256 {
            filter("p.sha256=?", sha256);
        }
        if let Some(tier) = which.tier {
            filter("p.tier=?", tier.name());
        }
        match which.status {
            Some(status) => filter("p.status=?", status.name()),
            None if !which.with_replaced => filter("p.status!=?", ParseStatus::Superseded.name()),
            None => {}
        }
        let filter = if filters.is_empty() { String::new() } else { format!("WHERE {}", filters.join(" AND ")) };
        let total = self.number(&format!("SELECT COUNT(*) {from} {filter}"), params_from_iter(values.clone()))?;
        values.extend([page.limit.into(), page.offset.into()]);
        let sql =
            format!("SELECT p.*, d.short_id AS short_id {from} {filter} ORDER BY p.created_at DESC LIMIT ? OFFSET ?");
        Ok((self.rows(&sql, params_from_iter(values), Batch::read)?, total))
    }

    pub fn watch_stats(&self) -> Result<Vec<WatchStats>> {
        let sql = "SELECT COUNT(*), TOTAL(status='active'), TOTAL(status='deleted'), TOTAL(status='unreachable'), \
                   TOTAL(status='active' AND sha256 IS NULL AND error_code IS NULL), TOTAL(error_code IS NOT NULL), \
                   COUNT(DISTINCT sha256) FROM files WHERE watch_id=?";
        let batches = "SELECT COUNT(*) FROM parses WHERE status=?2 AND sha256 IN (SELECT sha256 FROM files WHERE \
                       watch_id=?1)";
        let stats = |watch: Watch| {
            let read = |row: &Row| {
                let mut counts = [0; 7];
                for (at, count) in counts.iter_mut().enumerate() {
                    *count = row.get::<_, f64>(at).or_else(|_| row.get::<_, i64>(at).map(|count| count as f64))? as i64;
                }
                Ok(counts)
            };
            let [total, active, deleted, unreachable, pending, faulty, docs] =
                self.row(sql, [watch.id], read)?.unwrap_or_default();
            let count = |status: ParseStatus| self.number(batches, params![watch.id, status]);
            Ok(WatchStats {
                watch_id: watch.id,
                path: watch.path,
                label: watch.label,
                removable: watch.removable,
                status: watch.status,
                total_files: total,
                active_files: active,
                deleted_files: deleted,
                unreachable_files: unreachable,
                pending_ingest_files: pending,
                file_error_count: faulty,
                doc_count: docs,
                parse_pending_count: count(ParseStatus::Pending)?,
                parse_parsing_count: count(ParseStatus::Parsing)?,
                parse_failed_count: count(ParseStatus::Failed)?,
                parse_done_count: count(ParseStatus::Done)?,
                last_scan_at: watch.last_scan_at,
                last_scan_files: watch.last_scan_files,
            })
        };
        self.watches()?.into_iter().map(stats).collect()
    }

    /// What went wrong, the most frequent first.
    pub fn faults(&self) -> Result<Faults> {
        let count = |table: &str| {
            let sql = format!(
                "SELECT error_code, COUNT(*) AS cnt FROM {table} WHERE error_code IS NOT NULL GROUP BY error_code \
                 ORDER BY cnt DESC, error_code"
            );
            self.rows(&sql, [], |row| Ok(FaultCount { code: row.get(0)?, count: row.get(1)? }))
        };
        Ok(Faults { file_errors: count("files")?, doc_errors: count("docs")?, parse_errors: count("parses")? })
    }
}

impl Library {
    /// Batches and how far they have the pages that are asked for.
    pub fn jobs(&self, which: Which, page: Page) -> Result<Jobs> {
        let doc = which.document.map(|name| self.store.find_doc(name)).transpose()?;
        // No document has an empty digest.
        let sha256 = doc.as_ref().map(|doc| doc.as_ref().map_or("", |doc| &doc.sha256));
        let (batches, total) = self.store.select_batches(which, sha256, page)?;
        let pages = crate::pages::normalized(which.pages)?;
        let wanted = match (&doc, which.tier, pages) {
            (Some(None), Some(_), Some(_)) => {
                let message = "Document __mineru_no_matching_doc__ not found.";
                return Err(Fault::new("doc_not_found", message).at("doc_ref"));
            }
            (Some(Some(doc)), Some(_), Some(pages)) => {
                Some(Pages::resolve(&pages, doc.page_count.filter(|count| *count != 0).unwrap_or(1))?)
            }
            _ => None,
        };
        let is_whole = |batch: &&Batch| batch.status != ParseStatus::Done || self.batches.is_readable(batch);
        let mut source_pages = None;
        let mut coverage = None;
        let is_one = |batches: &[Batch]| {
            batches.iter().all(|batch| batch.status == ParseStatus::Done && batch.sha256 == batches[0].sha256)
        };
        let asks_source = !which.ids.is_empty() && !batches.is_empty() && is_one(&batches);
        if wanted.is_some() || asks_source {
            let whole: Vec<&Batch> = batches.iter().filter(is_whole).collect();
            if let Some(wanted) = wanted {
                coverage = Some(Coverage::new(&wanted.to_string(), whole.iter().copied())?);
            }
            for batch in whole.iter().filter(|_| asks_source) {
                let plan = self
                    .batches
                    .plan_of(batch)
                    .map_err(|_| Fault::new("stale_cache", "Pagination attachments changed while reading the batch"))?;
                if let Some(plan) = plan.filter(|plan| !plan.is_picture) {
                    source_pages = Some(plan.source_pages);
                    break;
                }
            }
        }
        let job = |batch| Job { batch, coverage: coverage.clone() };
        Ok(Jobs {
            pagination_source_pages: source_pages,
            parses: batches.into_iter().map(job).collect(),
            coverage,
            total,
            limit: page.limit,
            offset: page.offset,
        })
    }

    /// The document that is in a file, which is read if that was not done.
    pub fn doc_at(&self, path: &str) -> Result<Doc> {
        self.known_file(path, false)?;
        let sql = "SELECT d.* FROM docs d JOIN files f ON f.sha256=d.sha256 WHERE f.path=? AND f.status=?";
        let missing = || Fault::new("doc_not_found", format!("Document for file {path} not found.")).at("path");
        self.store.row(sql, params![path, FileStatus::Active], Doc::read)?.ok_or_else(missing)
    }

    /// All about a file, which is read if that was not done.
    pub fn about(&self, path: &str) -> Result<About> {
        self.known_file(path, false)?;
        let sql = format!("{FILES} WHERE f.path=? AND f.status=?");
        let file = self.store.row(&sql, params![path, FileStatus::Active], File::read)?;
        let message = format!("File record {path} not found in doclib.");
        let file = file.ok_or_else(|| Fault::new("file_not_found", message).at("path"))?;
        let mut out = About { file, doc: None, parsed_tiers: Vec::new(), active_parses: Vec::new() };
        let Some(sha256) = &out.file.sha256 else { return Ok(out) };
        out.doc = self.store.row("SELECT * FROM docs WHERE sha256=?", [sha256], Doc::read)?.map(Into::into);
        let sql = "SELECT p.*, d.short_id AS short_id FROM parses p JOIN docs d ON d.sha256=p.sha256 WHERE p.sha256=? \
                   ORDER BY p.tier, p.created_at DESC";
        for batch in self.store.rows(sql, [sha256], Batch::read)? {
            match batch.status {
                ParseStatus::Done if self.batches.is_readable(&batch) => out.parsed_tiers.push(Done {
                    tier: batch.tier,
                    status: batch.status,
                    page_range: Pages::read(&batch.page_range)?.to_string(),
                    done_at: batch.done_at,
                }),
                ParseStatus::Pending | ParseStatus::Parsing => out.active_parses.push(Job { batch, coverage: None }),
                _ => {}
            }
        }
        Ok(out)
    }
}
