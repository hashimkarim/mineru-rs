//! Files on the disk and what the library knows of them: the port of
//! `services/ingest_svc.py` and `core/file_io.py`.

use std::fs;
use std::io;
use std::path::Path;
use std::time::UNIX_EPOCH;

use blocks::document::{Properties, Tier};
use pyext::log::Logger;
use rusqlite::{OptionalExtension, Transaction, params};
use sha2::{Digest, Sha256};

use crate::Library;
use crate::fault::{Fault, Result, caught};
use crate::index::{self, Entry};
use crate::kinds;
use crate::names::{FileStatus, ParseStatus, WatchStatus};
use crate::pages::Pages;
use crate::place::normal;
use crate::rows::File;
use crate::servers::rule_tier;
use crate::store::{Stop, Store, now};

const LOG: Logger = Logger("mineru.ingest");

/// What a look at a file showed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Known,
    New,
    Changed,
    /// It is not there, and never was.
    Missing,
    Deleted,
    /// The disk that it is on was taken away.
    Unreachable,
    Unsupported,
    Error,
}

pub struct Refreshed {
    pub file: Option<File>,
    pub seen: Seen,
    fault: Option<Fault>,
}

impl Refreshed {
    /// Why the file cannot be read.
    pub fn fault(&self) -> Fault {
        let known = self.file.as_ref().and_then(|file| {
            let code = file.error_code.as_deref()?;
            Some(Fault::new(code, file.error_msg.clone().unwrap_or_default()))
        });
        let fault = known.or_else(|| self.fault.clone());
        fault.unwrap_or_else(|| Fault::new("ingest_failed", "File could not be ingested.")).at("path")
    }
}

/// The size of a file and when it was changed, in milliseconds.
fn stat(path: &str) -> io::Result<(i64, i64)> {
    let data = fs::metadata(path)?;
    let time = data.modified()?;
    let seconds = match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_secs() as f64 + 1e-9 * f64::from(after.subsec_nanos()),
        Err(before) => -before.duration().as_secs_f64(),
    };
    Ok((data.len() as i64, (seconds * 1000.0) as i64))
}

/// What went wrong with a file.
fn of_io(e: &io::Error) -> Fault {
    let code = match e.kind() {
        io::ErrorKind::PermissionDenied => "file_permission_denied",
        io::ErrorKind::NotFound => "file_not_found",
        _ => "stat_failed",
    };
    Fault::new(code, e.to_string()).at("path")
}

fn digest(path: &str) -> io::Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut fs::File::open(path)?, &mut hash)?;
    Ok(paginate::plan::hex(&hash.finalize()))
}

/// What a document says about itself, as the library keeps it.
#[derive(Default)]
pub struct About {
    pub pages: Option<i64>,
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<String>,
    pub language: Option<String>,
    fault: Option<Fault>,
}

impl About {
    pub fn new(kind: &str, own: &Properties) -> Self {
        let cut = |text: &Option<String>, most| text.as_ref().map(|text| pyext::slice(text, 0, most).to_string());
        let joined = |all: &[String], by| Some(all.join(by)).filter(|text| !text.is_empty());
        let count = own.page_count.map(|count| count as i64);
        Self {
            pages: match kind {
                "doc" | "docx" | "rtf" => Some(1),
                "odt" | "ods" | "odp" => count.filter(|count| *count > 0).or(Some(1)),
                _ => count,
            },
            title: cut(&own.title, 500),
            author: cut(&joined(&own.authors, "; "), 200),
            subject: cut(&own.subject, 1000),
            keywords: cut(&joined(&own.keywords, ", "), 1000),
            language: own.languages.first().cloned(),
            fault: (!own.damage.is_empty()).then(|| Fault::new("read_metadata_failed", own.damage.join("; "))),
        }
    }
}

/// The parts that say where a file is and what it is.
struct Found<'a> {
    path: &'a str,
    name: String,
    extension: String,
    size: i64,
    time: i64,
    watch: Option<i64>,
}

impl<'a> Found<'a> {
    fn new(path: &'a str, watch: Option<i64>) -> io::Result<Self> {
        let (size, time) = stat(path)?;
        let name = Path::new(path).file_name().unwrap_or_default().to_string_lossy().into_owned();
        Ok(Self { path, name, extension: kinds::extension(path), size, time, watch })
    }

    fn add(&self, change: &Transaction, sha256: Option<&str>) -> rusqlite::Result<usize> {
        let sql = "INSERT OR IGNORE INTO files (path, filename, ext, size_bytes, mtime_ms, sha256, watch_id, \
                   first_seen_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)";
        change.execute(
            sql,
            params![self.path, self.name, self.extension, self.size, self.time, sha256, self.watch, now()],
        )
    }

    fn update(&self, change: &Transaction, id: i64, sha256: Option<&str>) -> rusqlite::Result<usize> {
        let sql = "UPDATE files SET filename=?, ext=?, size_bytes=?, mtime_ms=?, sha256=?, \
                   watch_id=COALESCE(?, watch_id), status=?, locked_at=NULL, error_code=NULL, error_msg=NULL, \
                   deleted_at=NULL, updated_at=? WHERE id=?";
        change.execute(
            sql,
            params![self.name, self.extension, self.size, self.time, sha256, self.watch, FileStatus::Active, now(), id],
        )
    }
}

/// Whether files with such a path belong to the library.
fn is_wanted(path: &str, takes_pictures: bool) -> bool {
    let extension = kinds::extension(path);
    kinds::is_known(&extension) && (takes_pictures || !kinds::is_picture(&extension)) && !kinds::is_lock(path)
}

fn file_at(change: &rusqlite::Connection, path: &str) -> rusqlite::Result<Option<File>> {
    change.prepare_cached("SELECT * FROM files WHERE path=?")?.query_row([path], File::read).optional()
}

/// Notes a document, under the shortest name that no other has.
fn add_doc(
    change: &Transaction,
    (sha256, size, kind): (&str, i64, &str),
    about: &About,
) -> std::result::Result<(), Stop> {
    let is_there = |column: &str, value: &str| {
        let sql = format!("SELECT COUNT(*) FROM docs WHERE {column}=?");
        change.query_row(&sql, [value], |row| row.get::<_, i64>(0)).map(|count| count > 0)
    };
    if is_there("sha256", sha256)? {
        return Ok(());
    }
    let mut short = 7;
    while is_there("short_id", &sha256[..short])? {
        short += 1;
        if short > sha256.len() {
            return Err(Fault::internal("a document has no short name").into());
        }
    }
    let sql = "INSERT INTO docs (sha256, short_id, size_bytes, file_type, page_count, title, author, subject, keywords, \
               is_image_based, error_code, error_msg, first_seen_at, updated_at, language) \
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, ?10, ?11, ?12, ?12, ?13)";
    let fault = about.fault.as_ref();
    change.execute(
        sql,
        params![
            sha256,
            &sha256[..short],
            size,
            kind,
            about.pages,
            about.title,
            about.author,
            about.subject,
            about.keywords,
            fault.map(|fault| &fault.code),
            fault.map(Fault::short),
            now(),
            about.language,
        ],
    )?;
    Ok(())
}

impl Store {
    pub fn file(&self, path: &str) -> Result<Option<File>> {
        self.read(|connection| file_at(connection, path))
    }

    /// Notes why a file cannot be read.
    pub fn set_file_fault(&self, path: &str, code: &str, message: &str) -> Result<()> {
        let sql = "UPDATE files SET sha256=NULL, locked_at=NULL, error_code=?, error_msg=?, updated_at=? WHERE path=?";
        self.run(sql, params![code, pyext::slice(message, 0, 500), now(), path]).map(|_| ())
    }

    /// Other places of a document from which it was moved.
    fn forget_moved(&self, sha256: &str, path: &str) -> Result<()> {
        let sql = "SELECT * FROM files WHERE sha256=? AND status=? AND path<>?";
        for file in self.rows(sql, params![sha256, FileStatus::Active, path], File::read)? {
            if !Path::new(&file.path).exists() {
                let sql = "UPDATE files SET status=?1, deleted_at=?2, updated_at=?2 WHERE id=?3";
                self.run(sql, params![FileStatus::Deleted, now(), file.id])?;
            }
        }
        Ok(())
    }
}

impl Library {
    /// Looks at a file, and notes if it is new, was changed or is gone.
    /// Pictures only belong to the library if somebody names them.
    pub fn refresh(&self, path: &str, watch: Option<i64>, takes_pictures: bool) -> Result<Refreshed> {
        let path = &*normal(path);
        let known = self.store.file(path)?;
        if !is_wanted(path, takes_pictures) {
            return Ok(Refreshed { file: known, seen: Seen::Unsupported, fault: None });
        }
        let found = match Found::new(path, watch) {
            Ok(found) => found,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return self.refresh_missing(known),
            Err(e) => {
                let fault = of_io(&e);
                if known.is_some() {
                    self.store.set_file_fault(path, &fault.code, &fault.message)?;
                }
                return Ok(Refreshed { file: self.store.file(path)?, seen: Seen::Error, fault: Some(fault) });
            }
        };
        let (file, seen) = self.store.change(|change| {
            let seen = match file_at(change, path)? {
                None => {
                    found.add(change, None)?;
                    Seen::New
                }
                Some(file)
                    if file.status == FileStatus::Active
                        && (file.size_bytes, file.mtime_ms) == (found.size, found.time) =>
                {
                    if watch.is_some() && file.watch_id.is_none() {
                        let sql = "UPDATE files SET watch_id=?, updated_at=? WHERE id=?";
                        change.execute(sql, params![watch, now(), file.id])?;
                    }
                    Seen::Known
                }
                Some(file) => {
                    found.update(change, file.id, None)?;
                    Seen::Changed
                }
            };
            Ok((file_at(change, path)?, seen))
        })?;
        Ok(Refreshed { file, seen, fault: None })
    }

    /// The same, and reads the file if that was not done.
    pub fn refresh_and_read(&self, path: &str, takes_pictures: bool) -> Result<Refreshed> {
        let mut refreshed = self.refresh(path, None, takes_pictures)?;
        if refreshed.file.as_ref().is_some_and(|file| file.sha256.is_none())
            && [Seen::Known, Seen::New, Seen::Changed].contains(&refreshed.seen)
        {
            refreshed.file = self.ingest(path, None, takes_pictures)?;
        }
        Ok(refreshed)
    }

    /// The file as it is known after that. `None` if it is not there or is of
    /// a wrong kind.
    pub fn known_file(&self, path: &str, takes_pictures: bool) -> Result<Option<File>> {
        let refreshed = self.refresh_and_read(path, takes_pictures)?;
        match refreshed.seen {
            Seen::Error => Err(refreshed.fault()),
            Seen::Unsupported => Ok(None),
            _ if refreshed.file.is_none() => Ok(None),
            _ => self.store.file(&normal(path)),
        }
    }

    fn refresh_missing(&self, known: Option<File>) -> Result<Refreshed> {
        let Some(file) = known else { return Ok(Refreshed { file: None, seen: Seen::Missing, fault: None }) };
        let is_away = file.status != FileStatus::Deleted && self.is_away(&file)?;
        let (status, seen) =
            if is_away { (FileStatus::Unreachable, Seen::Unreachable) } else { (FileStatus::Deleted, Seen::Deleted) };
        let sql = "UPDATE files SET status=?, locked_at=NULL, error_code=NULL, error_msg=NULL, deleted_at=?, \
                   updated_at=? WHERE id=?";
        self.store.run(sql, params![status, (!is_away).then(now), now(), file.id])?;
        Ok(Refreshed { file: self.store.file(&file.path)?, seen, fault: None })
    }

    /// Whether the disk of a watched folder is away.
    fn is_away(&self, file: &File) -> Result<bool> {
        let watch = file.watch_id.map(|id| self.store.watch(id)).transpose()?.flatten();
        let Some(watch) = watch.filter(|watch| watch.removable) else { return Ok(false) };
        if watch.status == WatchStatus::Unreachable {
            return Ok(true);
        }
        if fs::metadata(&watch.path).is_ok() {
            return Ok(false);
        }
        self.store.set_watch_status(watch.id, WatchStatus::Unreachable)?;
        Ok(true)
    }

    /// Reads a file: what it is, what it says about itself and, for text, its
    /// words. A document that is new is also put into the queue.
    pub fn ingest(&self, path: &str, watch: Option<i64>, takes_pictures: bool) -> Result<Option<File>> {
        let path = &*normal(path);
        if !is_wanted(path, takes_pictures) {
            return Ok(None);
        }
        let read = || Ok((Found::new(path, watch)?, digest(path)?));
        let (found, sha256) = match read() {
            Ok(read) => read,
            Err(e) => {
                let fault = of_io(&e);
                if e.kind() == io::ErrorKind::PermissionDenied {
                    self.store.set_file_fault(path, &fault.code, &fault.message)?;
                }
                return Err(fault);
            }
        };
        let stem = kinds::split_name(Path::new(path)).0;
        let is_known = "SELECT COUNT(*) FROM files WHERE sha256=?";
        if self.store.number(is_known, [&sha256])? > 0 {
            let file = self.store.change(|change| {
                let file = file_at(change, path)?;
                match &file {
                    Some(file) if file.status == FileStatus::Active && file.sha256.as_ref() == Some(&sha256) => {
                        return Ok(file_at(change, path)?);
                    }
                    Some(file) => found.update(change, file.id, Some(&sha256))?,
                    None => found.add(change, Some(&sha256))?,
                };
                let file = file_at(change, path)?;
                if let Some(file) = &file {
                    index::put_name(change, file.id, &stem, &found.extension)?;
                }
                Ok(file)
            })?;
            self.store.forget_moved(&sha256, path)?;
            return Ok(file);
        }
        let about = self.describe(path, &found.extension);
        let kind = kinds::kind(&found.extension);
        self.store.change(|change| {
            found.add(change, None)?;
            add_doc(change, (&sha256, found.size, kind), &about)?;
            if let Some(file) = file_at(change, path)? {
                index::put_name(change, file.id, &stem, &found.extension)?;
            }
            Ok(())
        })?;
        let bind = "UPDATE files SET sha256=?1, locked_at=NULL, updated_at=?2 WHERE path=?3 AND sha256 IS NOT ?1";
        if kinds::is_text(&found.extension) {
            let text = fs::read(path).map_err(|e| of_io(&e))?;
            let text = String::from_utf8_lossy(&text).replace("\r\n", "\n").replace('\r', "\n");
            let text = index::shortened(&text);
            let entry = Entry::new(&sha256, None, &text, about.title.as_deref(), about.author.as_deref());
            self.store.run(bind, params![sha256, now(), path])?;
            self.store.put_entry(&entry)?;
            return self.store.file(path);
        }
        let (tier, is_remote, pages) = self.first_order(path, &found.extension, about.pages)?;
        self.store.change(|change| {
            // Only who names the content first puts it into the queue.
            if change.execute(bind, params![sha256, now(), path])? > 0 {
                let sql = "INSERT INTO parses (sha256, tier, page_range, status, privacy, priority, created_at, \
                           updated_at) VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?6)";
                let privacy = if is_remote { "remote" } else { "local" };
                let pages = pages.to_string();
                change.execute(sql, params![sha256, tier.name(), pages, ParseStatus::Pending, privacy, now()])?;
            }
            Ok(())
        })?;
        self.store.file(path)
    }

    /// Reads the next file that is not read yet, and says whether there was
    /// one.
    pub fn ingest_next(&self) -> Result<bool> {
        let sql = "UPDATE files SET locked_at=?1 WHERE id=(SELECT id FROM files WHERE sha256 IS NULL AND status=?2 \
                   AND error_code IS NULL AND (locked_at IS NULL OR locked_at < ?3) ORDER BY first_seen_at LIMIT 1) \
                   RETURNING *";
        let values = params![now(), FileStatus::Active, now() - self.ingest_timeout];
        let Some(file) = self.store.run_for(sql, values, File::read)? else { return Ok(false) };
        if let Err(fault) = caught(|| self.ingest(&file.path, file.watch_id, false)) {
            LOG.error(&format!("{} was not read: {fault}", file.path));
            if fault.code == "file_not_found" {
                self.refresh(&file.path, file.watch_id, false)?;
            } else {
                let code = if fault.code == "internal_error" { "ingest_failed" } else { &fault.code };
                self.store.set_file_fault(&file.path, code, &fault.message)?;
            }
        }
        Ok(true)
    }

    /// How a new document is read: with which tier, whether by the remote
    /// server, and which pages.
    fn first_order(&self, path: &str, extension: &str, count: Option<i64>) -> Result<(Tier, bool, Pages)> {
        let has_pages = extension == "pdf";
        let count = count.filter(|count| *count > 0);
        let usual = if has_pages { usual_pages(count) } else { Pages::resolve("", count.unwrap_or(1))? };
        let Some(rule) = self.store.rule_for(path)? else { return Ok((Tier::Flash, false, usual)) };
        let mut tier = Tier::Flash;
        if kinds::has_tiers(extension) {
            if rule.remote && rule.tier.is_none() {
                self.servers.need_remote(&self.store)?;
            }
            tier = rule.tier.unwrap_or_else(|| rule_tier(&self.servers.tiers(rule.remote)));
        }
        let pages = match rule.page_range.filter(|pages| has_pages && !pages.is_empty()) {
            Some(pages) => Pages::resolve(&pages, count.unwrap_or(1))?,
            None => usual,
        };
        Ok((tier, rule.remote && tier != Tier::Flash, pages))
    }

    fn describe(&self, path: &str, extension: &str) -> About {
        let mut about = About::default();
        if kinds::is_text(extension) || kinds::is_picture(extension) {
            return about;
        }
        let read = fs::read(path).map_err(|e| Fault::new("open_failed", e.to_string())).and_then(|data| {
            mineru::input::describe(data, Path::new(path), &self.models).map_err(|e| {
                let is_known = [mineru::error::Code::ResourceLimit, mineru::error::Code::FileTypeUnsupported];
                let code = if is_known.contains(&e.code) { e.code.name() } else { "open_failed" };
                Fault::new(code, e.message)
            })
        });
        match read {
            Err(fault) => about.fault = Some(fault),
            Ok((kind, own)) => about = About::new(&kind, &own),
        }
        let is_one = ["doc", "docx", "rtf", "ppt", "pptx", "xls", "xlsx", "csv", "tsv"].contains(&extension);
        if is_one {
            about.pages.get_or_insert(1);
        }
        about
    }
}

/// The pages of a PDF that are read if nobody asks for others.
pub fn usual_pages(count: Option<i64>) -> Pages {
    Pages::range(1, count.filter(|count| *count > 0).map_or(1, |count| count.min(10)))
}
