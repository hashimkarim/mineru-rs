//! Reading the documents of the queue: the port of
//! `services/parse_execution_svc.py`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use blocks::block::{Block, Content, Kind};
use blocks::document::{Divided, Document, Properties, Tier};
use blocks::post::Page;
use blocks::span::Span;
use mineru::input;
use pyext::log::Logger;
use rusqlite::{OptionalExtension, Transaction, params};

use crate::Library;
use crate::batches::{read_plan, remove, write_division, write_result};
use crate::fault::{Fault, Result, caught};
use crate::files::About;
use crate::index::{Entry, rank, text_of};
use crate::kinds;
use crate::names::{Local, ParseStatus};
use crate::pages::Pages;
use crate::plan::Plan;
use crate::rows::{Batch, File};
use crate::servers::refused;
use crate::settings::{OWN_KEY, REMOTE_KEY, REMOTE_URL};
use crate::store::{Stop, Store, now};
use crate::words;

const LOG: Logger = Logger("mineru.parse");

fn fault<T>(code: &str, message: impl Into<String>) -> Result<T> {
    Err(Fault::new(code, message))
}

fn stale<T>(message: &str) -> Result<T> {
    fault("stale_cache", message)
}

/// What is read for a batch.
struct Input {
    /// The file, or the divided one that stands for it.
    data: Arc<[u8]>,
    /// How it is called, with the extension of what it is.
    path: PathBuf,
    is_own_file: bool,
    pages: Pages,
    /// The plan of the divided file.
    plan: Option<String>,
    /// Whether it was found out that no page is to be divided.
    is_undividable: bool,
}

/// A folder that is deleted at the end.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Result<Self> {
        let mut name = [0; 8];
        getrandom::fill(&mut name).map_err(Fault::internal)?;
        let path = std::env::temp_dir().join(format!("mineru-library-{:016x}", u64::from_le_bytes(name)));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// What a batch is about.
struct Task<'a> {
    batch: &'a Batch,
    file: File,
    kind: String,
    /// The pages to read; empty for all.
    pages: Pages,
    /// Whether it is a PDF under another name, whose pages nobody counted.
    is_uncounted: bool,
}

impl Task<'_> {
    fn is_pdf(&self) -> bool {
        self.kind == "pdf"
    }

    fn is_picture(&self) -> bool {
        input::is_picture(&self.kind)
    }
}

/// What was read.
struct Outcome {
    document: Document,
    plan: Option<Plan>,
    via: &'static str,
}

/// Gives a page its number in the file. The links to pictures on it name it
/// too.
fn renumber(page: &mut Page, index: usize) {
    let mark = |index: usize| format!("mineru-inline-p{}-img-", index + 1);
    let (old, new) = (mark(page.index), mark(index));
    page.index = index;
    let is_number = |text: &&str| !text.is_empty() && text.chars().all(pyext::is_decimal);
    let label = |anchor: &str| anchor.strip_prefix(&old).filter(is_number).map(String::from);
    let is_label = |spans: &[Span], number: &str| matches!(spans, [Span::Text { content, .. }] if *content == format!("[IMG-{number}]"));
    let mut known: Vec<String> = Vec::new();
    let links: Vec<String> = page
        .blocks
        .iter()
        .filter(|block| block.kind == Kind::Text)
        .flat_map(Block::spans)
        .filter_map(|span| match span {
            Span::Link { url, content } => {
                let number = label(url.strip_prefix('#')?)?;
                is_label(content, &number).then_some(number)
            }
            _ => None,
        })
        .collect();
    for block in page.blocks.iter_mut().filter(|block| block.kind == Kind::Image) {
        for caption in block.children_mut().iter_mut().filter(|child| child.kind == Kind::ImageCaption) {
            let Some(number) = caption.anchor.as_deref().and_then(label) else { continue };
            if links.contains(&number) && is_label(caption.spans(), &number) {
                caption.anchor = Some(format!("{new}{number}"));
                known.push(number);
            }
        }
    }
    for block in page.blocks.iter_mut().filter(|block| block.kind == Kind::Text) {
        let Content::Spans(spans) = &mut block.content else { continue };
        for span in spans {
            if let Span::Link { url, .. } = span
                && let Some(number) = url.strip_prefix('#').and_then(label)
                && known.contains(&number)
            {
                *url = format!("#{new}{number}");
            }
        }
    }
}

/// Gives the pages that a server read their numbers in the file.
fn place_pages(document: &mut Document, pages: &Pages) -> Result<()> {
    let wanted: Vec<usize> = pages.iter().map(|page| page as usize - 1).collect();
    let found: Vec<usize> = document.pages.iter().map(|page| page.index).collect();
    if found.is_empty() || found == wanted {
        return Ok(());
    }
    let wrong = || Fault::new("parse_page_remap_failed", format!("The server returned other pages than {pages}."));
    if found.len() != wanted.len() {
        return Err(wrong());
    }
    let layouts = document.layout.iter_mut().flatten().map(|page| &mut page.index);
    for index in layouts.chain(document.transforms.iter_mut().map(|(index, _)| index)) {
        *index = *wanted.get(*index).ok_or_else(wrong)?;
    }
    for (page, index) in document.pages.iter_mut().zip(wanted) {
        renumber(page, index);
    }
    Ok(())
}

impl Store {
    fn fail(&self, batch: i64, fault: &Fault) -> Result<()> {
        let sql = "UPDATE parses SET status=?, error_code=?, error_msg=?, locked_at=NULL, updated_at=? WHERE id=?";
        self.run(sql, params![ParseStatus::Failed, fault.code, fault.short(), now(), batch]).map(|_| ())
    }

    /// The batches that have results, also those that were replaced.
    fn with_results(&self, sha256: &str) -> Result<Vec<Batch>> {
        let sql = "SELECT * FROM parses WHERE sha256=? AND status IN (?, ?) ORDER BY done_at DESC, id DESC";
        self.rows(sql, params![sha256, ParseStatus::Done, ParseStatus::Superseded], Batch::read)
    }

    /// Adds what the document says about itself to what is known.
    fn add_about(&self, sha256: &str, about: &About) -> Result<(String, String)> {
        self.change(|change| {
            let sql = "UPDATE docs SET title=COALESCE(?,title), author=COALESCE(?,author), \
                       subject=COALESCE(?,subject), keywords=COALESCE(?,keywords), language=COALESCE(?,language), \
                       updated_at=? WHERE sha256=? RETURNING COALESCE(title, ''), COALESCE(author, '')";
            let About { title, author, subject, keywords, language, .. } = about;
            let values = params![title, author, subject, keywords, language, now(), sha256];
            let known = change.query_row(sql, values, |row| Ok((row.get(0)?, row.get(1)?))).optional()?;
            let Some((title, author)): Option<(String, String)> = known else { return Ok(Default::default()) };
            let sql = "UPDATE fts_contents SET title=?, author=? WHERE sha256=?";
            change.execute(sql, params![words::for_index(&title), words::for_index(&author), sha256])?;
            Ok((title, author))
        })
    }

    fn set_meta_tier(&self, sha256: &str, tier: Tier) -> Result<()> {
        let Some(doc) = self.find_doc(sha256)? else { return Ok(()) };
        let tier = doc.meta_tier.filter(|known| rank(*known) >= rank(tier)).unwrap_or(tier);
        let sql = "UPDATE docs SET meta_tier=?, error_code=NULL, error_msg=NULL, updated_at=? WHERE sha256=?";
        self.run(sql, params![tier.name(), now(), sha256]).map(|_| ())
    }
}

impl Library {
    /// Reads the next batch of the queue, and says whether there was one.
    pub fn read_next(&self) -> Result<bool> {
        let Some(batch) = self.store.take_batch(self.parse_timeout)? else { return Ok(false) };
        if let Err(fault) = caught(|| self.read_batch(&batch)) {
            if self.stop.is_asked() {
                // The next server finds it as it is.
                return Ok(true);
            }
            LOG.error(&format!("batch {} of {} was not read: {fault}", batch.id, batch.sha256));
            self.store.fail(batch.id, &fault)?;
        }
        Ok(true)
    }

    fn read_batch(&self, batch: &Batch) -> Result<()> {
        let sql = "SELECT COUNT(*) FROM parses WHERE id=? AND status=?";
        if self.store.number(sql, params![batch.id, ParseStatus::Parsing])? == 0 {
            return Ok(());
        }
        let Some(file) = self.store.file_with(&batch.sha256)? else {
            return fault("no_accessible_file", "No active file found for this document");
        };
        if kinds::is_lock(&file.path) {
            return fault("file_type_unsupported", "Office temporary lock files are not supported");
        }
        let failed = |e: String| Fault::new("parse_failed", e);
        let path = PathBuf::from(&file.path);
        let data: Arc<[u8]> = fs::read(&path).map_err(|e| failed(e.to_string()))?.into();
        let kind = input::kind(&data, &path, &self.models).map_err(|e| failed(e.message))?;
        let is_uncounted = kind == "pdf" && file.ext != "pdf" && batch.coordinate_page_count.is_none();
        let pages = if is_uncounted { Pages::default() } else { Pages::read(&batch.page_range)? };
        let task = Task { batch, file, kind, pages, is_uncounted };
        let outcome = self.read_file(&task, data)?;
        self.publish(&task, outcome)
    }

    fn read_file(&self, task: &Task, data: Arc<[u8]>) -> Result<Outcome> {
        let input = self.input_of(task, data.clone())?;
        let tier = task.batch.tier;
        let has_pages = input::split_name(&input.path).1.to_lowercase() == "pdf" || task.is_pdf();
        let pages = if has_pages { input.pages.clone() } else { Pages::default() };
        let (mut document, via) = if tier == Tier::Flash {
            let mut options = self.options.clone();
            options.tier = tier;
            options.stop = self.stop.clone();
            if !pages.is_empty() {
                options.pages = mineru::selection::Selection::parse(&pages.to_string())?;
            }
            if input.is_undividable {
                options.long_pages = None;
            }
            let data = input.data.to_vec();
            let document = input::convert(data, &input.path, &self.models, &options);
            (document.map_err(|e| Fault::new("parse_failed", e.message))?, "local")
        } else {
            self.read_elsewhere(task, &input, &pages)?
        };
        if let Some(plan) = &input.plan {
            if document.divided.is_some() {
                return fault("invalid_pagination_sidecar", "Parser split an already frozen PDF");
            }
            document.divided = Some(Divided { pdf: input.data.clone(), plan: plan.clone() });
            document.properties = Properties::default();
            if !task.is_picture() {
                let source =
                    pdfdoc::Document::open(data.clone()).map_err(|e| Fault::new("parse_failed", e.to_string()))?;
                document.properties = mineru::properties::read(&source);
            }
        }
        let plan = check(task, &input, &document, &data)?;
        if document.pages.is_empty() {
            return fault("parse_empty", "Parse completed but returned no pages");
        }
        Ok(Outcome { document, plan, via })
    }

    /// Finds out what to read: a file whose pages were divided before is read
    /// as it was divided then.
    fn input_of(&self, task: &Task, data: Arc<[u8]>) -> Result<Input> {
        let sha256 = &task.batch.sha256;
        let path = PathBuf::from(&task.file.path);
        let mut out =
            Input { data, path, is_own_file: true, pages: task.pages.clone(), plan: None, is_undividable: false };
        let is_picture = task.is_picture();
        let count = self.store.find_doc(sha256)?.and_then(|doc| doc.page_count).filter(|count| *count > 0);
        let Some(count) = count.filter(|_| is_picture || task.is_pdf()) else { return Ok(out) };
        if is_picture && count == 1 {
            return Ok(out);
        }
        let earlier = self.store.with_results(sha256)?;
        let mut is_damaged = false;
        for batch in &earlier {
            let path = self.batches.path_of(batch);
            let plan = match read_plan(&path, sha256, batch.pagination_plan_sha256.as_deref()) {
                Ok(Some(plan)) if plan.is_picture == is_picture => plan,
                Ok(None) => continue,
                Ok(Some(_)) | Err(_) => {
                    is_damaged = true;
                    continue;
                }
            };
            if plan.output_count != count {
                continue;
            }
            let pdf = fs::read(crate::batches::pdf_path(&path)).map_err(|e| e.to_string());
            let Ok(pdf) = pdf.and_then(|pdf| plan.check_file(&pdf).map(|()| pdf)) else {
                is_damaged = true;
                continue;
            };
            if is_picture {
                out.pages = Pages::default();
            } else if task.pages.is_empty() {
                out.pages = Pages::range(1, plan.output_count);
            } else if task.batch.coordinate_page_count == Some(plan.source_count) {
                out.pages = plan.translate(&task.pages);
            }
            out.data = pdf.into();
            out.path.set_extension("pdf");
            out.is_own_file = false;
            out.plan = Some(plan.json);
            return Ok(out);
        }
        if is_damaged {
            return stale("Cached pagination attachments are invalid");
        }
        if is_picture {
            return stale("Multi-page image requires the missing frozen PDF");
        }
        let source = || pdfdoc::Document::open(out.data.clone()).map_err(|e| Fault::new("parse_failed", e.to_string()));
        if !earlier.is_empty() && (source()?.page_count() as i64) < count {
            return stale("Derived page range requires the missing frozen PDF");
        }
        if out.pages.is_empty() {
            out.pages = Pages::range(1, count);
        }
        let Some(long) = input::long_pages()?.filter(|_| out.pages != Pages::range(1, count)) else { return Ok(out) };
        // Pages are divided in the same way whichever of them are read.
        let division = paginate::divide_long_pages(&source()?, None, &long).map_err(mineru::error::Error::from)?;
        let Some(division) = division else {
            out.is_undividable = true;
            return Ok(out);
        };
        let plan = Plan::read(&division.plan.to_string()).map_err(|e| Fault::new("parse_failed", e))?;
        out.pages = plan.translate(&out.pages);
        if out.pages.is_empty() {
            return fault("page_range_invalid", format!("No source pages matched {}", task.pages));
        }
        out.data = division.pdf.into();
        out.path.set_extension("pdf");
        out.is_own_file = false;
        out.plan = Some(plan.json);
        Ok(out)
    }

    /// The server for a batch: its address, its key and whether it is the
    /// remote one.
    fn server_for(&self, batch: &Batch) -> Result<(String, Option<String>, &'static str)> {
        let mode = self.store.mode()?;
        let own_key = Some(self.store.value(OWN_KEY)?).filter(|key| !key.is_empty());
        let (url, remote_key) = (self.store.value(REMOTE_URL)?, self.store.remote_key()?);
        let state = self.servers.state();
        let local_url = match mode {
            Local::Disabled => None,
            Local::Managed => Some(state.managed_url.clone()),
            Local::SelfHosted => state.own_url.clone(),
        };
        let refusal = |probe: &crate::servers::Probe, what, param| {
            let fault = probe.fault.as_ref().filter(|fault| fault.code == "invalid_api_key")?;
            Some(Fault::new("invalid_api_key", refused(what, &fault.message)).at(param))
        };
        let (local, remote) = (&state.local.probe, &state.remote.probe);
        let server = if batch.privacy == "remote" {
            if remote.is_healthy {
                (url, remote_key, "remote")
            } else if let Some(fault) = refusal(remote, "Remote parse-server", REMOTE_KEY) {
                return Err(fault);
            } else if let Some(url) = local_url.filter(|_| local.is_healthy) {
                (url, own_key, "local")
            } else {
                return fault("parse_server_unavailable", "Remote parse-server unavailable and no local fallback");
            }
        } else if mode == Local::Disabled {
            return fault("no_engine", "Local parse-server is disabled. Use --tier flash or --remote.");
        } else {
            let url =
                local_url.ok_or_else(|| Fault::new("engine_unavailable", "Local parse-server URL not configured."))?;
            if !local.is_healthy {
                let refusal = refusal(local, "Local self-hosted parse-server", OWN_KEY);
                if let Some(fault) = refusal.filter(|_| mode == Local::SelfHosted) {
                    return Err(fault);
                }
                let message = "Local parse-server is not ready. Please wait or check server status.";
                return fault("engine_unavailable", message);
            }
            (url, own_key, "local")
        };
        let tiers = if server.2 == "remote" { &remote.tiers } else { &local.tiers };
        if tiers.is_empty() {
            return fault("engine_unavailable", "Parse-server health status unknown, cannot validate tier");
        }
        if !tiers.contains(&batch.tier) {
            let names: Vec<&str> = tiers.iter().map(|tier| tier.name()).collect();
            let message =
                format!("Tier '{}' not supported by parse-server. Available: {}", batch.tier.name(), names.join(", "));
            return fault("tier_mismatch", message);
        }
        Ok(server)
    }

    fn read_elsewhere(&self, task: &Task, input: &Input, pages: &Pages) -> Result<(Document, &'static str)> {
        let (url, key, via) = self.server_for(task.batch)?;
        let mut remote = client::Remote::new(Some(&url), Some(key.as_deref().unwrap_or_default()))?;
        remote = remote.stopped_by(self.stop.clone());
        remote.with_pictures = false;
        let order = client::Order { tier: Some(task.batch.tier), ocr: None, pages: pages.to_string() };
        let folder;
        let path = if input.is_own_file {
            input.path.clone()
        } else {
            folder = Folder::new()?;
            let path = folder.0.join(input.path.file_name().unwrap_or_default());
            fs::write(&path, &input.data)?;
            path
        };
        let outcome = remote.convert(&path, &order, |_| {}).map_err(|failure| {
            let mut fault = Fault::from(failure);
            if fault.code == "remote_unavailable" {
                let is_late = fault.message.to_lowercase().contains("timeout");
                fault.code = match via {
                    "remote" if is_late => "remote_timeout",
                    "remote" => "remote_unreachable",
                    _ => "parse_server_unavailable",
                }
                .into();
            }
            fault
        })?;
        let mut document = outcome.document;
        if document.divided.is_none() && !pages.is_empty() {
            place_pages(&mut document, pages)?;
        }
        Ok((document, via))
    }

    /// Keeps the result, and makes it known.
    fn publish(&self, task: &Task, outcome: Outcome) -> Result<()> {
        let Outcome { mut document, plan, via } = outcome;
        let (sha256, tier) = (&*task.batch.sha256, task.batch.tier);
        let mut range = task.batch.page_range.clone();
        let mut count = None;
        if task.is_uncounted || !task.is_pdf() || document.divided.is_some() {
            let pages = Pages::of(document.pages.iter().map(|page| page.index as i64 + 1));
            count = plan.as_ref().map(|plan| plan.output_count).or(pages.last());
            range = pages.to_string();
        }
        let failed = |e: std::io::Error| Fault::new("parse_json_write_failed", e.to_string());
        let write = |path: &Path| {
            if let Some(Divided { pdf, plan }) = &document.divided {
                write_division(path, pdf, plan)?;
            }
            write_result(path, &document)
        };
        let (path, time) = self.batches.publish((sha256, tier), &range, now(), write).map_err(failed)?;
        let digest = document.divided.as_ref().map(|divided| paginate::plan::sha256(divided.plan.as_bytes()));
        let about = About::new(document.suffix, &document.properties);
        let text = text_of(&mut document, &self.delimiters);
        let store = || -> Result<()> {
            let (title, author) = self.store.add_about(sha256, &about)?;
            self.store.set_meta_tier(sha256, tier)?;
            let entry = Entry::new(sha256, Some(tier), &text, Some(&title), Some(&author));
            let is_counted = task.is_pdf() && task.batch.coordinate_page_count.is_some();
            let has_coordinates = plan.is_some() || task.is_picture() || task.is_uncounted || is_counted;
            self.store.change(|change| {
                if has_coordinates {
                    self.check_coordinates(change, task, plan.as_ref(), &range)?;
                }
                if let Some(count) = count {
                    let sql = "UPDATE docs SET page_count=?, updated_at=? WHERE sha256=?";
                    change.execute(sql, params![count, time, sha256])?;
                }
                if let Some(count) = about.pages.filter(|_| task.is_pdf() && plan.is_none()) {
                    let sql =
                        "UPDATE docs SET page_count=?1 WHERE sha256=?2 AND (page_count IS NULL OR page_count < ?1)";
                    change.execute(sql, params![count, sha256])?;
                }
                let sql = "UPDATE parses SET status=?1, page_range=?2, done_at=?3, locked_at=NULL, via=?4, \
                           updated_at=?3, pagination_plan_sha256=?5 WHERE id=?6";
                change.execute(sql, params![ParseStatus::Done, range, time, via, digest, task.batch.id])?;
                entry.put(change, true)?;
                Ok(())
            })
        };
        store().map_err(|mut fault| {
            let _ = remove(&path);
            if fault.code != "stale_cache" {
                fault.code = "parse_json_write_failed".into();
            }
            fault
        })
    }

    /// Checks that the pages are still counted as they were when the batch
    /// was taken. The first batch whose pages were divided changes how they
    /// are counted for all.
    fn check_coordinates(
        &self,
        change: &Transaction,
        task: &Task,
        plan: Option<&Plan>,
        range: &str,
    ) -> std::result::Result<(), Stop> {
        let stale = |message: &str| Err(Stop::Other(Fault::new("stale_cache", message)));
        let sha256 = &task.batch.sha256;
        let sql = "SELECT p.page_range, d.page_count FROM parses p JOIN docs d ON p.sha256=d.sha256 \
                   WHERE p.id=? AND p.status=?";
        let read = |row: &rusqlite::Row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<i64>>(1)?));
        let current = change.query_row(sql, params![task.batch.id, ParseStatus::Parsing], read).optional()?;
        let Some((own_range, count)) = current else { return stale("Parse batch is no longer active") };
        let claimed = task.batch.coordinate_page_count;
        let Some(plan) = plan else {
            let is_divided = task.is_picture() && count.is_some_and(|count| count > 1);
            if is_divided || ((task.is_uncounted || claimed.is_some()) && claimed != count) {
                return stale("Document pagination changed during parsing");
            }
            return Ok(());
        };
        let is_whole =
            (task.is_uncounted && count.is_none()) || (plan.is_picture && count.is_none_or(|count| count == 1));
        if plan.output_count > plan.source_count && (is_whole || count == Some(plan.source_count)) {
            let sql = "SELECT * FROM parses WHERE sha256=? AND status IN (?, ?, ?) AND id<>?";
            let (pending, parsing, done) = (ParseStatus::Pending, ParseStatus::Parsing, ParseStatus::Done);
            let values = params![sha256, pending, parsing, done, task.batch.id];
            let others: Vec<Batch> =
                change.prepare(sql)?.query_map(values, Batch::read)?.collect::<rusqlite::Result<_>>()?;
            for batch in others {
                let mut pages = range.to_string();
                if !is_whole {
                    pages = plan.translate(&Pages::read(&batch.page_range)?).to_string();
                    if pages == batch.page_range {
                        continue;
                    }
                }
                if batch.status == ParseStatus::Done {
                    let sql = "UPDATE parses SET status=? WHERE id=?";
                    change.execute(sql, params![ParseStatus::Superseded, batch.id])?;
                    let sql = "DELETE FROM fts_contents WHERE sha256=? AND tier=?";
                    change.execute(sql, params![sha256, batch.tier.name()])?;
                } else {
                    change.execute("UPDATE parses SET page_range=? WHERE id=?", params![pages, batch.id])?;
                }
            }
            return Ok(());
        }
        if is_whole {
            return Ok(());
        }
        if count != Some(plan.output_count) || (!plan.is_picture && own_range != range) {
            return stale("Batch page coordinates changed during parsing");
        }
        if claimed == count {
            return Ok(());
        }
        let sql = "SELECT * FROM parses WHERE sha256=? AND status IN (?, ?) ORDER BY done_at DESC, id DESC";
        let values = params![sha256, ParseStatus::Done, ParseStatus::Superseded];
        let earlier: Vec<Batch> =
            change.prepare(sql)?.query_map(values, Batch::read)?.collect::<rusqlite::Result<_>>()?;
        for batch in earlier {
            match self.batches.plan_of(&batch) {
                Err(_) => return stale("Invalid frozen pagination plan"),
                Ok(Some(known)) if known.output_count == plan.output_count => {
                    if known.json != plan.json {
                        return stale("Concurrent parse used different pagination cuts");
                    }
                    return Ok(());
                }
                Ok(_) => {}
            }
        }
        stale("Document pagination binding is no longer available")
    }
}

/// Checks that a result has the pages that it should have, and that a plan
/// is for the file.
fn check(task: &Task, input: &Input, document: &Document, data: &Arc<[u8]>) -> Result<Option<Plan>> {
    let wrong = |why: String| Fault::new("invalid_pagination_sidecar", why);
    let is_bound = input.plan.is_some();
    let mut plan = None;
    if let Some(Divided { pdf, plan: text }) = &document.divided {
        let own = Plan::read(text).map_err(wrong)?;
        own.check_file(pdf).map_err(wrong)?;
        let is_right = if own.is_picture { task.is_picture() } else { task.is_pdf() };
        if !own.is_whole || own.source_sha256 != task.batch.sha256 || !is_right {
            return Err(wrong("the plan is not for the whole file".into()));
        }
        if !is_bound && task.is_pdf() {
            if !task.pages.is_empty() && task.pages != Pages::range(1, own.source_count) {
                return Err(wrong("the plan is only for some pages".into()));
            }
            let source = pdfdoc::Document::open(data.clone()).map_err(|e| wrong(e.to_string()))?;
            if source.page_count() as i64 != own.source_count {
                return Err(wrong("the plan is for another number of pages".into()));
            }
        }
        plan = Some(own);
    }
    let expected = match &plan {
        Some(plan) if !is_bound || plan.is_picture => Some(Pages::range(1, plan.output_count)),
        _ => Some(input.pages.clone()).filter(|pages| task.is_pdf() && !pages.is_empty()),
    };
    let found = document.pages.iter().map(|page| page.index as i64 + 1);
    if !document.pages.is_empty() && expected.is_some_and(|expected| !expected.iter().eq(found)) {
        let message = format!("Returned pages do not cover the requested range {}", input.pages);
        return fault("parse_page_remap_failed", message);
    }
    Ok(plan)
}
