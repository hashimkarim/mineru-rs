//! The search index: the port of `core/fts.py`, where words are not cut, and
//! of `core/fts_content.py`.

use std::collections::HashSet;
use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use blocks::block::Block;
use blocks::document::{Document, Tier};
use pyext::log::Logger;
use render::Delimiters;
use rusqlite::{Transaction, params, params_from_iter};

use crate::batches::Batches;
use crate::fault::{Fault, Result};
use crate::names::ParseStatus;
use crate::pages::Pages;
use crate::rows::Batch;
use crate::store::{Stop, Store, marks};
use crate::words;

const LOG: Logger = Logger("mineru.doclib.search_index");

/// The longest text in the index, in characters.
const MOST: usize = 30_000;

/// The start and the end of a long text.
pub fn shortened(text: &str) -> String {
    if pyext::len(text) <= MOST { text.into() } else { joined(text, text) }
}

/// The start of one text and the end of another.
fn joined(start: &str, end: &str) -> String {
    let (half, length) = (MOST / 2, pyext::len(end));
    format!("{}\n...\n{}", pyext::slice(start, 0, half), pyext::slice(end, length - half, length))
}

/// The text in a file, shortened. Of a long file only both ends are read.
pub fn text_in(path: &Path) -> io::Result<String> {
    // Enough for all that is kept, as no character has more than four bytes.
    const END: u64 = 1 << 17;
    let read = |data: &[u8]| String::from_utf8_lossy(data).replace("\r\n", "\n").replace('\r', "\n");
    let mut file = fs::File::open(path)?;
    let size = file.metadata()?.len();
    let mut start = Vec::new();
    if size <= 4 * END {
        file.read_to_end(&mut start)?;
        return Ok(shortened(&read(&start)));
    }
    file.by_ref().take(END).read_to_end(&mut start)?;
    let mut end = Vec::new();
    file.seek(SeekFrom::Start(size - END))?;
    file.take(END).read_to_end(&mut end)?;
    // A character may be cut there.
    let from = end.iter().take(3).take_while(|byte| *byte & 0xc0 == 0x80).count();
    Ok(joined(&read(&start), &read(&end[from..])))
}

/// The text by which a document is found.
pub fn text_of(document: &mut Document, delimiters: &Delimiters) -> String {
    fn forget_pictures(block: &mut Block) {
        block.image = blocks::block::Image::default();
        block.children_mut().iter_mut().for_each(forget_pictures);
    }
    document.pages.iter_mut().flat_map(|page| &mut page.blocks).for_each(forget_pictures);
    shortened(&render::output::markdown(document, delimiters))
}

/// What the index says of a document.
#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub sha256: String,
    /// `None` for files of plain text.
    pub tier: Option<Tier>,
    text: String,
    title: String,
    author: String,
}

impl Entry {
    pub fn new(sha256: &str, tier: Option<Tier>, text: &str, title: Option<&str>, author: Option<&str>) -> Self {
        let words = |text: Option<&str>| words::for_index(text.unwrap_or_default());
        Self { sha256: sha256.into(), tier, text: words(Some(text)), title: words(title), author: words(author) }
    }

    /// Puts it in the place of what is there, unless that is from as good a
    /// tier and `keeps_better`.
    pub fn put(&self, change: &Transaction, keeps_better: bool) -> rusqlite::Result<()> {
        let kept = |tier: &&Tier| self.tier.is_some_and(|own| keeps_better && rank(**tier) >= rank(own));
        let kept: Vec<&str> = Tier::ALL.iter().filter(kept).map(|tier| tier.name()).collect();
        let sql = format!(
            "DELETE FROM fts_contents WHERE sha256=? AND (tier IS NULL OR tier NOT IN ({}))",
            marks(kept.len())
        );
        change.prepare_cached(&sql)?.execute(params_from_iter([self.sha256.as_str()].into_iter().chain(kept)))?;
        let sql = "INSERT INTO fts_contents (sha256, tier, text, title, author) SELECT ?1, ?2, ?3, ?4, ?5 \
                   WHERE NOT EXISTS (SELECT 1 FROM fts_contents WHERE sha256=?1)";
        let tier = self.tier.map(Tier::name);
        let added =
            change.prepare_cached(sql)?.execute(params![self.sha256, tier, self.text, self.title, self.author])?;
        if added > 0 {
            change.execute("DELETE FROM fts_rebuild_queue WHERE sha256=?", [&self.sha256])?;
        }
        Ok(())
    }
}

/// The place of a tier among all, the worst first.
pub fn rank(tier: Tier) -> usize {
    Tier::ALL.iter().position(|known| *known == tier).unwrap_or(0)
}

/// Writes the name by which a file is found.
pub fn put_name(change: &Transaction, file: i64, name: &str, extension: &str) -> rusqlite::Result<()> {
    change.execute("DELETE FROM fts_filenames WHERE file_id=?", [file])?;
    let sql = "INSERT INTO fts_filenames (file_id, filename, ext) VALUES (?, ?, ?)";
    change.execute(sql, params![file, words::for_index(name), extension]).map(|_| ())
}

/// A document whose text has the words.
pub struct TextMatch {
    pub sha256: String,
    pub tier: Option<Tier>,
    /// All of these are still divided into words.
    pub title: String,
    pub author: String,
    /// The words with their surroundings.
    pub snippet: String,
}

/// A file whose name has the words.
pub struct NameMatch {
    pub file: i64,
}

impl Store {
    pub fn put_entry(&self, entry: &Entry) -> Result<()> {
        self.change(|change| Ok(entry.put(change, false)?))
    }

    pub fn find_text(
        &self,
        query: &str,
        most: i64,
        kind: Option<&str>,
        tiers: Option<&[Tier]>,
    ) -> Result<Vec<TextMatch>> {
        let words = words::query(query);
        if words.is_empty() || tiers.is_some_and(<[Tier]>::is_empty) {
            return Ok(Vec::new());
        }
        let mut sql =
            "SELECT sha256, tier, title, author, snippet(fts_contents, 2, '<mark>', '</mark>', '...', 40) FROM fts_contents \
                       WHERE fts_contents MATCH ? AND sha256 NOT IN (SELECT sha256 FROM fts_rebuild_queue)"
                .to_string();
        let mut values: Vec<rusqlite::types::Value> = vec![words.join(" ").into()];
        if let Some(kind) = kind {
            sql += " AND EXISTS (SELECT 1 FROM docs WHERE docs.sha256=fts_contents.sha256 AND docs.file_type=?)";
            values.push(kind.to_lowercase().into());
        }
        if let Some(tiers) = tiers {
            sql += &format!(" AND tier IN ({})", marks(tiers.len()));
            values.extend(tiers.iter().map(|tier| tier.name().to_string().into()));
        }
        sql += " ORDER BY rank LIMIT ?";
        values.push(most.into());
        let read = |row: &rusqlite::Row| {
            let tier: Option<String> = row.get(1)?;
            let text = |at| Ok::<_, rusqlite::Error>(row.get::<_, Option<String>>(at)?.unwrap_or_default());
            let tier = tier.and_then(|tier| Tier::named(&tier));
            Ok(TextMatch { sha256: row.get(0)?, tier, title: text(2)?, author: text(3)?, snippet: text(4)? })
        };
        self.rows(&sql, params_from_iter(values), read)
    }

    /// Files by their names, where the last word need not be whole.
    pub fn find_names(&self, query: &str, most: Option<i64>) -> Result<Vec<NameMatch>> {
        let mut words = words::query(query);
        let Some(last) = words.last_mut() else { return Ok(Vec::new()) };
        if !last.ends_with('*') {
            last.push('*');
        }
        let sql = "SELECT file_id FROM fts_filenames WHERE fts_filenames MATCH ? ORDER BY rank, file_id LIMIT ?";
        let read = |row: &rusqlite::Row| Ok(NameMatch { file: row.get(0)? });
        self.rows(sql, params![words.join(" "), most.unwrap_or(-1)], read)
    }

    /// Takes a document out of the index.
    pub fn forget_entry(&self, sha256: &str) -> Result<()> {
        self.change(|change| {
            change.execute("DELETE FROM fts_contents WHERE sha256=?", [sha256])?;
            change.execute("DELETE FROM fts_rebuild_queue WHERE sha256=?", [sha256])?;
            Ok(())
        })
    }

    /// Writes the entry of a document from the results of its best tier. If
    /// it `needs_all`, damage there is an error.
    pub fn index_again(&self, batches: &Batches, delimiters: &Delimiters, sha256: &str, needs_all: bool) -> Result<()> {
        let stale = || Fault::new("stale_cache", "The search index needs results that can be read.");
        let doc = self.find_doc(sha256)?;
        let sql = "SELECT * FROM parses WHERE sha256=? AND status=? ORDER BY done_at DESC, id DESC";
        let all = self.rows(sql, params![sha256, ParseStatus::Done], Batch::read)?;
        for tier in Tier::ALL.iter().rev() {
            let own: Vec<Batch> = all.iter().filter(|batch| batch.tier == *tier).cloned().collect();
            if own.is_empty() {
                continue;
            }
            let whole: Vec<Batch> = own.iter().filter(|batch| batches.is_readable(batch)).cloned().collect();
            let mut loaded = batches.load(&whole, None)?;
            if needs_all {
                let mut wanted = Pages::default();
                for batch in &own {
                    wanted = wanted.with(&Pages::read(&batch.page_range)?);
                }
                if loaded.pages.is_empty() || !loaded.numbers().covers(&wanted) {
                    return Err(stale());
                }
            }
            if loaded.pages.is_empty() {
                continue;
            }
            // The newest one says what kind of document it is.
            let Some(mut document) = loaded.documents.first_mut().and_then(Option::take) else { continue };
            document.pages = loaded.pages.into_values().map(|found| found.page).collect();
            let text = text_of(&mut document, delimiters);
            let (title, author) = doc.map_or((None, None), |doc| (doc.title, doc.author));
            return self.put_entry(&Entry::new(sha256, Some(*tier), &text, title.as_deref(), author.as_deref()));
        }
        if needs_all { Err(stale()) } else { self.forget_entry(sha256) }
    }

    /// Divides text into words again that an older version divided.
    fn divide_again(&self, table: &str, key: &str, count: i64) -> Result<()> {
        let old = format!("{table}_migration_v5");
        let is_texts = table == "fts_contents";
        let again = |row: &rusqlite::Row, name: &str| -> rusqlite::Result<String> {
            Ok(words::for_index(&words::without_breaks(&row.get::<_, String>(name)?)))
        };
        let step =
            |change: &Transaction| -> std::result::Result<bool, Stop> {
                // Another server may have done it meanwhile.
                let sql = "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?";
                if change.query_row(sql, [&old], |row| row.get::<_, i64>(0))? == 0 {
                    return Ok(false);
                }
                let sql = format!("SELECT * FROM {old} ORDER BY {key} LIMIT ?");
                let mut select = change.prepare(&sql)?;
                let mut rows = select.query([count])?;
                let mut keys: Vec<rusqlite::types::Value> = Vec::new();
                while let Some(row) = rows.next()? {
                    let id: rusqlite::types::Value = row.get(key)?;
                    let sql = format!("SELECT COUNT(*) FROM {table} WHERE {key}=?");
                    if change.query_row(&sql, [&id], |row| row.get::<_, i64>(0))? == 0 {
                        if is_texts {
                            change.prepare_cached(
                            "INSERT INTO fts_contents (sha256, tier, text, title, author) VALUES (?, ?, ?, ?, ?)",
                        )?.execute(params![
                            id,
                            row.get::<_, Option<String>>("tier")?,
                            again(row, "text")?,
                            again(row, "title")?,
                            again(row, "author")?
                        ])?;
                        } else {
                            change
                                .prepare_cached("INSERT INTO fts_filenames (file_id, filename, ext) VALUES (?, ?, ?)")?
                                .execute(params![id, again(row, "filename")?, row.get::<_, String>("ext")?])?;
                        }
                    }
                    keys.push(id);
                }
                drop(rows);
                drop(select);
                for id in &keys {
                    change.prepare_cached(&format!("DELETE FROM {old} WHERE {key}=?"))?.execute([id])?;
                }
                if keys.is_empty() {
                    change.execute_batch(&format!("DROP TABLE {old}"))?;
                }
                Ok(!keys.is_empty())
            };
        while self.change(step)? {}
        Ok(())
    }

    /// Brings the index of an older version to this one, before the server
    /// takes requests. What fails is tried again at the next start.
    pub fn renew_index(&self, batches: &Batches, delimiters: &Delimiters) -> Result<()> {
        self.divide_again("fts_contents", "sha256", 100)?;
        self.divide_again("fts_filenames", "file_id", 500)?;
        let all: HashSet<String> =
            self.rows("SELECT sha256 FROM fts_rebuild_queue", [], |row| row.get(0))?.into_iter().collect();
        for sha256 in all {
            if let Err(fault) = self.index_again(batches, delimiters, &sha256, true) {
                self.run("UPDATE fts_rebuild_queue SET error=? WHERE sha256=?", params![fault.short(), sha256])?;
                LOG.warning(&format!("{sha256} cannot be found until its results are read again: {fault}"));
            }
        }
        Ok(())
    }
}
