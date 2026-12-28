//! Joins the results for some pages into one: the port of
//! `background/compaction.py`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use blocks::document::{Document, PageLayout, Tier};
use blocks::post::Page;
use rusqlite::params;
use serde_json::Value;

use crate::batches::{Batches, pdf_path, plan_path, read_result, remove, write_result};
use crate::fault::{Fault, Result};
use crate::names::ParseStatus;
use crate::pages::Pages;
use crate::rows::Batch;
use crate::store::{Store, now};

/// Another one changed the batches meanwhile.
const CHANGED: &str = "batches_changed";

/// What a result says beside its pages and where they are.
fn head(document: &Document) -> serde_json::Result<Value> {
    let head = Document { pages: Vec::new(), layout: None, transforms: Vec::new(), ..document.clone() };
    serde_json::to_value(head)
}

/// Joins results of the same file, of which the first is the oldest. `None`
/// if they do not fit together.
fn joined(results: Vec<Document>) -> Option<Document> {
    let mut results = results.into_iter();
    let mut out = results.next().filter(|first| !first.pages.is_empty())?;
    let mut pages: BTreeMap<usize, Page> = out.pages.drain(..).map(|page| (page.index, page)).collect();
    for next in results {
        if next.pages.is_empty() || head(&out).ok()? != head(&next).ok()? {
            return None;
        }
        let new: BTreeSet<usize> = next.pages.iter().map(|page| page.index).collect();
        if out.layout.is_some() || next.layout.is_some() {
            let old = out.layout.take().unwrap_or_default().into_iter().filter(|page| !new.contains(&page.index));
            let now = next.layout.unwrap_or_default().into_iter().filter(|page| new.contains(&page.index));
            let mut layout: Vec<PageLayout> = old.chain(now).collect();
            layout.sort_by_key(|page| page.index);
            out.layout = Some(layout);
        }
        out.transforms.retain(|(index, _)| !new.contains(index));
        out.transforms.extend(next.transforms.into_iter().filter(|(index, _)| new.contains(index)));
        pages.extend(next.pages.into_iter().map(|page| (page.index, page)));
    }
    out.pages = pages.into_values().collect();
    Some(out)
}

impl Store {
    /// Joins what was read in parts. Says how many batches there are less.
    pub fn compact(&self, batches: &Batches) -> Result<usize> {
        let sql = "SELECT sha256, tier FROM parses WHERE status IN (?1, ?2) GROUP BY sha256, tier \
                   HAVING COUNT(*) > 1 OR SUM(status=?2)>0";
        let read = |row: &rusqlite::Row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?));
        let mut count = 0;
        for (sha256, tier) in self.rows(sql, [ParseStatus::Done, ParseStatus::Superseded], read)? {
            if let Some(tier) = Tier::named(&tier) {
                count += self.compact_one(batches, &sha256, tier)?;
            }
        }
        Ok(count)
    }

    fn compact_one(&self, batches: &Batches, sha256: &str, tier: Tier) -> Result<usize> {
        self.remove_replaced(batches, sha256, tier)?;
        let sql = "SELECT * FROM parses WHERE sha256=? AND tier=? AND status=? ORDER BY done_at DESC, id DESC";
        let old = self.rows(sql, params![sha256, tier.name(), ParseStatus::Done], Batch::read)?;
        if old.len() < 2 {
            return Ok(0);
        }
        let read = |batch: &Batch| {
            let path = batches.path_of(batch);
            let is_divided =
                batch.pagination_plan_sha256.is_some() || pdf_path(&path).is_file() || plan_path(&path).is_file();
            if is_divided { None } else { read_result(&path).ok() }
        };
        let results: Option<Vec<Document>> = old.iter().rev().map(read).collect();
        let Some(document) = results.and_then(joined) else { return Ok(0) };
        let mut all = Pages::of(document.pages.iter().map(|page| page.index as i64 + 1));
        for batch in &old {
            all = all.with(&Pages::read(&batch.page_range)?);
        }
        let parts = all.parts();
        if parts.len() >= old.len() {
            return Ok(0);
        }
        let time = old.iter().filter_map(|batch| batch.done_at).max().unwrap_or(0);
        let mut new: Vec<(String, PathBuf, i64)> = Vec::new();
        let forget = |new: &[(String, PathBuf, i64)]| {
            new.iter().for_each(|(_, path, _)| {
                let _ = remove(path);
            });
        };
        for pages in &parts {
            let has = |index: usize| pages.has(index as i64 + 1);
            let mut own = document.clone();
            own.pages.retain(|page| has(page.index));
            own.transforms.retain(|(index, _)| has(*index));
            let range = pages.to_string();
            let written = if own.pages.is_empty() {
                None
            } else {
                batches.publish((sha256, tier), &range, time, |path| write_result(path, &own)).ok()
            };
            let Some((path, time)) = written else {
                forget(&new);
                return Ok(0);
            };
            new.push((range, path, time));
        }
        let last = document.pages.last().map_or(0, |page| page.index as i64 + 1);
        let changed = self.change(|change| {
            for batch in &old {
                let sql = "DELETE FROM parses WHERE id=? AND status=? AND done_at IS ? AND page_range=?";
                let values = params![batch.id, ParseStatus::Done, batch.done_at, batch.page_range];
                if change.execute(sql, values)? != 1 {
                    return Err(Fault::new(CHANGED, "").into());
                }
            }
            let now = now();
            for (range, _, time) in &new {
                let sql = "INSERT INTO parses (sha256, tier, page_range, status, done_at, priority, created_at, \
                           updated_at) VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?6)";
                change.execute(sql, params![sha256, tier.name(), range, ParseStatus::Done, time, now])?;
            }
            let sql = "UPDATE docs SET page_count=?, updated_at=? WHERE sha256=? AND (file_type IS NULL OR \
                       file_type<>'pdf')";
            change.execute(sql, params![last, now, sha256])?;
            Ok(())
        });
        if let Err(fault) = changed {
            forget(&new);
            return if fault.code == CHANGED { Ok(0) } else { Err(fault) };
        }
        for batch in &old {
            let _ = remove(&batches.path_of(batch));
        }
        Ok(old.len() - new.len())
    }

    /// Forgets results that were replaced, but for the one that has the plan
    /// by which the pages are counted.
    fn remove_replaced(&self, batches: &Batches, sha256: &str, tier: Tier) -> Result<()> {
        let sql = "SELECT * FROM parses WHERE sha256=? AND tier=? AND status=?";
        let old = self.rows(sql, params![sha256, tier.name(), ParseStatus::Superseded], Batch::read)?;
        if old.is_empty() {
            return Ok(());
        }
        let kept = self.current_plan(batches, sha256)?.map(|(id, _)| id);
        for batch in old.iter().filter(|batch| Some(batch.id) != kept) {
            let sql = "DELETE FROM parses WHERE id=? AND status=? AND page_range=? AND done_at IS ?";
            let values = params![batch.id, ParseStatus::Superseded, batch.page_range, batch.done_at];
            let is_removed = self.run(sql, values)? > 0;
            let sql = "SELECT COUNT(*) FROM parses WHERE sha256=? AND tier=? AND page_range=? AND done_at IS ?";
            let values = params![sha256, tier.name(), batch.page_range, batch.done_at];
            if is_removed && self.number(sql, values)? == 0 {
                let _ = remove(&batches.path_of(batch));
            }
        }
        Ok(())
    }
}
