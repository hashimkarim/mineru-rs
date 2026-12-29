//! Asking for documents to be read: the port of
//! `services/parse_queue_svc.py`.

use blocks::document::Tier;
use rusqlite::types::Value;
use rusqlite::{params, params_from_iter};
use serde::Serialize;

use crate::Library;
use crate::fault::{Fault, Result};
use crate::files::{Seen, usual_pages};
use crate::kinds;
use crate::names::ParseStatus;
use crate::pages::{Pages, normalized};
use crate::place::normal;
use crate::rows::{Batch, Doc, File};
use crate::store::{Store, marks, now};

/// What somebody wants to have read.
#[derive(Clone, Debug, Default)]
pub struct Order {
    pub tier: Option<Tier>,
    pub pages: Option<String>,
    /// How many pages the document had when the pages were chosen.
    pub page_count: Option<i64>,
    /// Whether to read again what was read.
    pub again: bool,
    pub remote: bool,
}

/// What was done about it.
#[derive(Clone, Debug, Serialize)]
pub struct Receipt {
    pub coordinate_page_count: Option<i64>,
    pub sha256: String,
    pub short_id: String,
    pub tier: Tier,
    pub page_range: String,
    /// `pending` or `done`.
    pub status: ParseStatus,
    pub cache_hit: bool,
    pub wait_parse_ids: Vec<i64>,
    pub created_parse_ids: Vec<i64>,
    pub reused_parse_ids: Vec<i64>,
    pub tip: Option<&'static str>,
}

/// Which batches somebody wants to see.
#[derive(Default)]
pub struct Filter {
    pub sha256: Option<String>,
    pub tier: Option<Tier>,
    pub statuses: Vec<ParseStatus>,
    pub with_superseded: bool,
}

impl Filter {
    /// The conditions and their values.
    pub fn sql(&self, table: &str) -> (Vec<String>, Vec<Value>) {
        let (mut clauses, mut values) = (Vec::new(), Vec::new());
        let word = |name: &str| Value::Text(name.into());
        if let Some(sha256) = &self.sha256 {
            clauses.push(format!("{table}sha256=?"));
            values.push(word(sha256));
        }
        if let Some(tier) = self.tier {
            clauses.push(format!("{table}tier=?"));
            values.push(word(tier.name()));
        }
        if !self.statuses.is_empty() {
            clauses.push(format!("{table}status IN ({})", marks(self.statuses.len())));
            values.extend(self.statuses.iter().map(|status| word(status.name())));
        } else if !self.with_superseded {
            clauses.push(format!("{table}status!=?"));
            values.push(word(ParseStatus::Superseded.name()));
        }
        (clauses, values)
    }
}

impl Store {
    pub fn batches(&self, filter: &Filter) -> Result<Vec<Batch>> {
        let (clauses, values) = filter.sql("");
        let clauses = if clauses.is_empty() { "1".into() } else { clauses.join(" AND ") };
        let sql = format!("SELECT * FROM parses WHERE {clauses} ORDER BY created_at DESC");
        self.rows(&sql, params_from_iter(values), Batch::read)
    }

    /// Those with these numbers, in this order.
    pub fn batches_with(&self, ids: &[i64]) -> Result<Vec<Batch>> {
        let sql = format!("SELECT * FROM parses WHERE id IN ({})", marks(ids.len()));
        let found = self.rows(&sql, params_from_iter(ids), Batch::read)?;
        Ok(ids.iter().filter_map(|id| found.iter().find(|batch| batch.id == *id).cloned()).collect())
    }

    /// The batches that wait for a worker.
    pub fn queue_length(&self, timeout: i64) -> Result<i64> {
        let sql = "SELECT COUNT(*) FROM parses WHERE status=? AND (locked_at IS NULL OR locked_at < ?)";
        self.number(sql, params![ParseStatus::Pending, now() - timeout])
    }

    /// Takes the next batch from the queue.
    pub fn take_batch(&self, timeout: i64) -> Result<Option<Batch>> {
        let sql = "UPDATE parses SET locked_at=?1, status=?2 WHERE id=(SELECT id FROM parses WHERE status=?3 \
                   AND (locked_at IS NULL OR locked_at < ?4) ORDER BY priority DESC, created_at LIMIT 1) RETURNING *, \
                   (SELECT page_count FROM docs WHERE docs.sha256=parses.sha256) AS coordinate_page_count";
        let now = now();
        self.run_for(sql, params![now, ParseStatus::Parsing, ParseStatus::Pending, now - timeout], Batch::read)
    }
}

impl Library {
    /// Lets a file be read, as far as that was not done and is not under way.
    pub fn order(&self, path: &str, order: &Order) -> Result<Receipt> {
        let path = &*normal(path);
        let pages = normalized(order.pages.as_deref())?;
        let refreshed = self.refresh_and_read(path, true)?;
        match refreshed.seen {
            Seen::Unsupported => {
                let (name, extension) = kinds::split_name(std::path::Path::new(path));
                let shown = if extension.is_empty() { name } else { format!(".{}", extension.to_lowercase()) };
                let message = format!("File type is not supported for parsing: {shown}");
                return Err(Fault::new("file_type_unsupported", message).at("path"));
            }
            Seen::Missing | Seen::Deleted | Seen::Unreachable => {
                return Err(Fault::new("file_not_found", format!("File {path} not found.")).at("path"));
            }
            Seen::Error => return Err(refreshed.fault()),
            Seen::Known | Seen::New | Seen::Changed => {}
        }
        let file = self.store.file(path)?;
        let Some((file, sha256)) = file.and_then(|file| Some((file.clone(), file.sha256?))) else {
            return Err(refreshed.fault());
        };
        // The pages may be divided while this is decided, and then it is
        // decided again.
        loop {
            let doc = self.store.find_doc(&sha256)?.ok_or_else(|| {
                Fault::new("doc_not_found", "The document was removed while queuing the parse.").at("path")
            })?;
            let Some(receipt) = self.try_order(&file, &doc, pages.as_deref(), order)? else { continue };
            let is_same = || -> Result<bool> {
                let doc = self.store.find_doc(&sha256)?;
                Ok(doc.is_some_and(|doc| doc.page_count == receipt.coordinate_page_count))
            };
            if !receipt.created_parse_ids.is_empty() || is_same()? {
                return Ok(receipt);
            }
        }
    }

    /// `None` if the pages of the document were counted anew meanwhile.
    fn try_order(&self, file: &File, doc: &Doc, pages: Option<&str>, order: &Order) -> Result<Option<Receipt>> {
        let extension = &*file.ext;
        let (has_pages, has_tiers) = (extension == "pdf", kinds::has_tiers(extension));
        let wrong = |code: &str, message: String, param: &str| Err(Fault::new(code, message).at(param));
        if kinds::is_text(extension) {
            let message = "Text files do not require MinerU parsing. Read the file directly.";
            return wrong("parse_not_required", message.into(), "path");
        }
        if pages.is_some() && !has_pages {
            let message =
                format!("Page range is only supported for PDF files; '{extension}' uses full-document parsing.");
            return wrong("page_range_invalid", message, "page_range");
        }
        if order.remote && !has_tiers {
            let message = format!(
                "Remote parsing is only supported for PDF and image files; '{extension}' files use local flash parsing."
            );
            return wrong("remote_unsupported_for_file_type", message, "remote");
        }
        if order.remote && order.tier == Some(Tier::Flash) {
            let message =
                "--remote does not support tier 'flash'; use --tier basic, --tier standard, or --tier advanced.";
            return wrong("tier_unsupported_for_remote", message.into(), "tier");
        }
        if let Some(tier) = order.tier.filter(|tier| *tier != Tier::Flash && !has_tiers) {
            let message = format!(
                "Tier '{}' is only supported for PDF and image files; '{extension}' files use --tier flash.",
                tier.name()
            );
            return wrong("tier_unsupported_for_file_type", message, "tier");
        }
        let tier = match order.tier {
            _ if !has_tiers => Tier::Flash,
            Some(tier) => tier,
            None => {
                if order.remote {
                    self.servers.need_remote(&self.store)?;
                }
                self.servers.choose_tier(order.remote)?
            }
        };
        let mut count = doc.page_count;
        let mut plan = None;
        if has_pages && order.page_count.is_some() && order.page_count != count {
            plan = self.store.current_plan(&self.batches, &doc.sha256)?.map(|(_, plan)| plan);
            plan = plan.filter(|plan| !plan.is_picture && Some(plan.source_count) == order.page_count);
            count = order.page_count;
            if plan.is_none() {
                let message = "Cannot map the requested PDF pages to the current pagination.";
                return wrong("stale_cache", message.into(), "page_range");
            }
        }
        let count = count.filter(|count| *count > 0);
        let mut wanted = match pages {
            Some(pages) => Pages::resolve(pages, count.unwrap_or(1))?,
            None if has_pages => usual_pages(count),
            None => Pages::resolve("", count.unwrap_or(1))?,
        };
        if let Some(plan) = plan {
            wanted = plan.translate(&wanted);
        }
        let mut receipt = Receipt {
            coordinate_page_count: doc.page_count,
            sha256: doc.sha256.clone(),
            short_id: doc.short_id.clone(),
            tier,
            page_range: wanted.to_string(),
            status: ParseStatus::Pending,
            cache_hit: false,
            wait_parse_ids: Vec::new(),
            created_parse_ids: Vec::new(),
            reused_parse_ids: Vec::new(),
            tip: None,
        };
        let mut left = wanted.clone();
        if !order.again {
            let mut done = Vec::new();
            for batch in self.store.done(&doc.sha256, tier)? {
                if self.batches.is_readable(&batch) {
                    done.push(Pages::read(&batch.page_range)?);
                }
            }
            if has_pages {
                left = done.iter().fold(left, |left, pages| left.without(pages));
            }
            if left.is_empty() || (!has_pages && done.iter().any(|pages| pages.covers(&wanted))) {
                receipt.status = ParseStatus::Done;
                receipt.cache_hit = true;
                receipt.tip = Some("Cached. Use --force to re-parse.");
                return Ok(Some(receipt));
            }
        }
        let statuses = vec![ParseStatus::Pending, ParseStatus::Parsing];
        let filter = Filter { sha256: Some(doc.sha256.clone()), tier: Some(tier), statuses, with_superseded: false };
        let (clauses, values) = filter.sql("");
        let sql = format!("SELECT * FROM parses WHERE {}", clauses.join(" AND "));
        let active = self.store.rows(&sql, params_from_iter(values), Batch::read)?;
        let needed = left.clone();
        for batch in &active {
            let pages = Pages::read(&batch.page_range)?;
            if has_pages && needed.common(&pages).is_empty() {
                continue;
            }
            left = if has_pages { left.without(&pages) } else { Pages::default() };
            receipt.reused_parse_ids.push(batch.id);
            if batch.priority < 1 {
                self.store.run("UPDATE parses SET priority=1, updated_at=? WHERE id=?", [now(), batch.id])?;
            }
        }
        receipt.wait_parse_ids.clone_from(&receipt.reused_parse_ids);
        if left.is_empty() {
            receipt.tip = Some("Pages already queued. Priority bumped.");
            return Ok(Some(receipt));
        }
        let sql = "INSERT INTO parses (sha256, tier, page_range, status, privacy, priority, created_at, updated_at) \
                   SELECT ?1, ?2, ?3, ?4, ?5, 1, ?6, ?6 FROM docs WHERE sha256=?1 AND page_count IS ?7 RETURNING id";
        let privacy = if order.remote { "remote" } else { "local" };
        let left = left.to_string();
        let values = params![doc.sha256, tier.name(), left, ParseStatus::Pending, privacy, now(), doc.page_count];
        let id: Option<i64> = self.store.run_for(sql, values, |row| row.get(0))?;
        Ok(id.map(|id| {
            receipt.wait_parse_ids.push(id);
            receipt.created_parse_ids.push(id);
            receipt
        }))
    }

    /// Declares the results of a document invalid, and says how many.
    pub fn invalidate(&self, sha256: &str, tier: Option<Tier>) -> Result<i64> {
        let sql =
            "UPDATE parses SET status=?1, updated_at=?2 WHERE sha256=?3 AND status=?4 AND (?5 IS NULL OR tier=?5)";
        let values = params![ParseStatus::Superseded, now(), sha256, ParseStatus::Done, tier.map(Tier::name)];
        let count = self.store.run(sql, values)?;
        if count > 0 {
            self.store.index_again(&self.batches, &self.delimiters, sha256, false)?;
        }
        Ok(count as i64)
    }
}
