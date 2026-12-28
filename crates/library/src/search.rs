//! Finds documents by their text and files by their names: the port of
//! `services/search_svc.py`.

use std::collections::HashMap;

use blocks::document::Tier;
use rusqlite::{Row, params_from_iter};
use serde::Serialize;

use crate::Library;
use crate::fault::{Fault, Result};
use crate::files::Seen;
use crate::index::{NameMatch, rank};
use crate::names::FileStatus;
use crate::rows::{Doc, File};
use crate::store::marks;
use crate::words::without_breaks;

/// So many documents are looked at for a query.
const MOST: i64 = 200;

/// So many files are looked at together.
const TOGETHER: usize = 256;

#[derive(Debug, Serialize)]
pub struct Place {
    path: String,
    filename: String,
    ext: String,
    status: FileStatus,
}

/// A document that has the words.
#[derive(Debug, Serialize)]
pub struct Hit {
    sha256: String,
    short_id: String,
    title: Option<String>,
    author: Option<String>,
    size_bytes: i64,
    page_count: Option<i64>,
    tier: Option<Tier>,
    snippet: String,
    files: Vec<Place>,
}

/// A file with the words in its name.
#[derive(Debug, Serialize)]
pub struct NameHit {
    filename: String,
    ext: String,
    size_bytes: i64,
    page_count: Option<i64>,
    paths: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Hits<T> {
    pub results: Vec<T>,
    /// With those that are not given here.
    pub total: usize,
    pub query: String,
}

/// Which documents are looked for.
#[derive(Clone, Copy, Default)]
pub struct Which<'a> {
    pub kind: Option<&'a str>,
    pub tier: Option<Tier>,
    pub least_tier: Option<Tier>,
}

/// `items[start:start + count]`, where numbers below zero count from the end.
fn part<T>(items: Vec<T>, start: i64, count: i64) -> Vec<T> {
    let length = items.len() as i64;
    let at = |place: i64| (if place < 0 { place + length } else { place }).clamp(0, length) as usize;
    let (from, to) = (at(start), at(start.saturating_add(count)));
    items.into_iter().take(to).skip(from).collect()
}

fn named(file: File, pages: Option<i64>) -> NameHit {
    let File { filename, ext, size_bytes, path, .. } = file;
    NameHit { filename, ext, size_bytes, page_count: pages, paths: vec![path] }
}

impl Library {
    pub fn search(&self, query: &str, which: Which, limit: i64, offset: i64) -> Result<Hits<Hit>> {
        let query = without_separators(query);
        let is_meant = |tier: &Tier| {
            which.tier.is_none_or(|wanted| wanted == *tier) && which.least_tier.is_none_or(|l| rank(*tier) >= rank(l))
        };
        let tiers: Option<Vec<Tier>> = (which.tier.is_some() || which.least_tier.is_some())
            .then(|| Tier::ALL.iter().copied().filter(is_meant).collect());
        let found = self.store.find_text(&query, MOST, which.kind, tiers.as_deref())?;
        let keys: Vec<&str> = found.iter().map(|hit| &*hit.sha256).collect();
        let marks = marks(keys.len());
        let mut docs: HashMap<String, Doc> = HashMap::new();
        let mut files: HashMap<String, Vec<Place>> = HashMap::new();
        if !keys.is_empty() {
            let sql = format!("SELECT * FROM docs WHERE sha256 IN ({marks})");
            let rows = self.store.rows(&sql, params_from_iter(keys.iter()), Doc::read)?;
            docs.extend(rows.into_iter().map(|doc| (doc.sha256.clone(), doc)));
            let sql = format!("SELECT * FROM files WHERE sha256 IN ({marks}) ORDER BY id DESC");
            for file in self.store.rows(&sql, params_from_iter(keys.iter()), File::read)? {
                let File { path, filename, ext, status, sha256: Some(sha256), .. } = file else { continue };
                files.entry(sha256).or_default().push(Place { path, filename, ext, status });
            }
        }
        let own = |text: &str| Some(without_breaks(text)).filter(|text| !text.is_empty());
        let hits: Vec<Hit> = found
            .into_iter()
            .filter_map(|hit| {
                let doc = docs.get(&hit.sha256)?;
                Some(Hit {
                    short_id: doc.short_id.clone(),
                    title: own(&hit.title).or_else(|| doc.title.clone()),
                    author: own(&hit.author).or_else(|| doc.author.clone()),
                    size_bytes: doc.size_bytes,
                    page_count: doc.page_count,
                    tier: hit.tier,
                    snippet: without_breaks(&hit.snippet),
                    files: files.remove(&hit.sha256).unwrap_or_default(),
                    sha256: hit.sha256,
                })
            })
            .collect();
        Ok(Hits { total: hits.len(), results: part(hits, offset, limit), query })
    }

    /// Finds files whose names have the words, if they are still there.
    pub fn find(&self, query: &str, extension: Option<&str>, limit: i64, offset: i64) -> Result<Hits<NameHit>> {
        let query = without_separators(query);
        if limit < 1 {
            return Err(Fault::invalid("limit must be a positive integer.").at("limit"));
        }
        if offset < 0 {
            return Err(Fault::invalid("offset must be a non-negative integer.").at("offset"));
        }
        let extension = extension.map(|ext| ext.to_lowercase().trim_start_matches('.').to_string());
        let extension = extension.filter(|ext| !ext.is_empty());
        let mut hits = Vec::new();
        for some in self.store.find_names(&query, None)?.chunks(TOGETHER) {
            let marks = marks(some.len());
            let sql = format!("SELECT * FROM files WHERE id IN ({marks})");
            let mut files: HashMap<i64, NameHit> = HashMap::new();
            for file in self.store.rows(&sql, params_from_iter(some.iter().map(|hit| hit.file)), File::read)? {
                if extension.as_ref().is_some_and(|extension| file.ext != *extension) {
                    continue;
                }
                let refreshed = self.refresh(&file.path, None, false)?;
                let is_gone = matches!(refreshed.seen, Seen::Missing | Seen::Deleted | Seen::Unreachable);
                if is_gone || refreshed.file.is_some_and(|file| file.status != FileStatus::Active) {
                    continue;
                }
                let sql = "SELECT f.*, d.page_count FROM files f LEFT JOIN docs d ON f.sha256 = d.sha256 \
                           WHERE f.id = ? AND f.status = ?";
                let read = |row: &Row| Ok((File::read(row)?, row.get("page_count")?));
                if let Some((now, pages)) = self.store.row(sql, (file.id, FileStatus::Active), read)?
                    && extension.as_ref().is_none_or(|extension| now.ext == *extension)
                {
                    files.insert(file.id, named(now, pages));
                }
            }
            hits.extend(some.iter().filter_map(|NameMatch { file }| files.remove(file)));
        }
        Ok(Hits { total: hits.len(), results: part(hits, offset, limit), query })
    }
}

/// A query must not have the sign that divides words in the index.
fn without_separators(query: &str) -> String {
    query.replace(crate::words::BREAK, " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_of_a_list() {
        let part = |start, count| super::part((0..5).collect(), start, count);
        assert_eq!(part(1, 2), [1, 2]);
        assert_eq!(part(4, 9), [4]);
        assert_eq!(part(-2, 1), [3]);
        assert_eq!(part(0, -1), [0, 1, 2, 3]);
        assert!(part(9, 2).is_empty());
    }
}
