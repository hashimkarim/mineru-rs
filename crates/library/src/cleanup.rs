//! Forgets what is no longer needed: the port of `services/cleanup_svc.py`.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use rusqlite::{Row, params_from_iter};
use serde::Serialize;

use crate::Library;
use crate::batches::Batches;
use crate::fault::{Fault, Result};
use crate::names::{FileStatus, WatchStatus};
use crate::place::normal;
use crate::store::{Store, marks};

const ROOT: &str = "Path is a configured watch root and may be rediscovered on the next scan.";
const WATCHED: &str = "Path is under an active watch and may be rediscovered on the next scan.";

/// So many rows are named in one statement.
const TOGETHER: usize = 500;

/// What was forgotten, or would be.
#[derive(Debug, Serialize)]
pub struct Forgotten {
    path: String,
    /// `file`, `directory` or `none`.
    matched_as: &'static str,
    forgotten_files: usize,
    dry_run: bool,
    warnings: Vec<&'static str>,
}

/// With a separator at its end.
fn as_folder(path: &str) -> String {
    let separator = std::path::MAIN_SEPARATOR;
    if path.ends_with(separator) { path.into() } else { format!("{path}{separator}") }
}

impl Store {
    /// Counts the files that were deleted, and forgets them unless it `is_dry`.
    pub fn forget_deleted(&self, is_dry: bool) -> Result<i64> {
        let count = self.number("SELECT COUNT(*) FROM files WHERE status=?", [FileStatus::Deleted])?;
        if !is_dry && count > 0 {
            self.change(|change| {
                let sql = "DELETE FROM fts_filenames WHERE file_id IN (SELECT id FROM files WHERE status=?)";
                change.execute(sql, [FileStatus::Deleted])?;
                change.execute("DELETE FROM files WHERE status=?", [FileStatus::Deleted])?;
                Ok(())
            })?;
        }
        Ok(count)
    }

    /// Counts the documents without files, and forgets them unless it
    /// `is_dry`.
    pub fn forget_orphans(&self, batches: &Batches, is_dry: bool) -> Result<usize> {
        let sql = "SELECT d.sha256 FROM docs d WHERE NOT EXISTS (SELECT 1 FROM files f WHERE f.sha256 = d.sha256)";
        let orphans: Vec<String> = self.rows(sql, [], |row| row.get(0))?;
        if !is_dry {
            for sha256 in &orphans {
                self.change(|change| {
                    for table in ["fts_contents", "parses", "docs"] {
                        change.execute(&format!("DELETE FROM {table} WHERE sha256=?"), [sha256])?;
                    }
                    Ok(())
                })?;
                let _ = fs::remove_dir_all(batches.document_folder(sha256));
            }
        }
        Ok(orphans.len())
    }

    /// Forgets a file or the files of a folder, which stay on the disk.
    pub fn forget_path(&self, path: &str, is_dry: bool) -> Result<Forgotten> {
        let path = normal(path);
        if path.is_empty() {
            return Err(Fault::invalid("Path is required.").at("path"));
        }
        let watches = self.watches()?;
        let folder = as_folder(&path);
        let end = format!("{folder}{}", char::MAX);
        let sql = "SELECT id, path FROM files WHERE path=? OR (path>=? AND path<?) ORDER BY path";
        let read = |row: &Row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?));
        let files = self.rows(sql, [&path, &folder, &end], read)?;
        if !files.is_empty() && watches.iter().any(|watch| normal(&watch.path) == path) {
            let message = "Cannot forget a configured watch root while it contains tracked files. Remove the watch \
                           first or forget a child path.";
            return Err(Fault::invalid(message).at("path"));
        }
        let is_folder = || Path::new(&path).is_dir() || files.iter().any(|(_, file)| *file != path);
        let matched_as = match files.is_empty() {
            true => "none",
            false if is_folder() => "directory",
            false => "file",
        };
        let is_below = |folder: &str| path != folder && path.starts_with(&as_folder(folder));
        let warning = if watches.iter().any(|watch| watch.path == path) {
            Some(ROOT)
        } else {
            let mut active = watches.iter().filter(|watch| watch.status == WatchStatus::Active);
            active.any(|watch| is_below(&watch.path)).then_some(WATCHED)
        };
        if !is_dry && !files.is_empty() {
            self.change(|change| {
                for some in files.chunks(TOGETHER) {
                    for (table, key) in [("fts_filenames", "file_id"), ("files", "id")] {
                        let sql = format!("DELETE FROM {table} WHERE {key} IN ({})", marks(some.len()));
                        change.execute(&sql, params_from_iter(some.iter().map(|(id, _)| id)))?;
                    }
                }
                Ok(())
            })?;
        }
        let warnings = warning.into_iter().collect();
        Ok(Forgotten { matched_as, forgotten_files: files.len(), dry_run: is_dry, warnings, path })
    }
}

/// Removes files that were last changed before some time, and then folders
/// without files. What cannot be removed stays.
fn remove_old(folder: &Path, before: SystemTime) -> usize {
    let Ok(entries) = fs::read_dir(folder) else { return 0 };
    let mut count = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        // Links to folders stay as they are.
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            count += remove_old(&path, before);
            let _ = fs::remove_dir(&path);
        } else if !path.is_dir() && fs::metadata(&path).and_then(|about| about.modified()).is_ok_and(|t| t < before) {
            count += usize::from(fs::remove_file(&path).is_ok());
        }
    }
    count
}

impl Library {
    /// Removes temporary files that are older than some days.
    pub fn remove_temporary(&self, days: i64) -> Result<usize> {
        let Ok(days) = u64::try_from(days) else {
            return Err(Fault::invalid("older_than_days must be non-negative.").at("older_than_days"));
        };
        let age = Duration::from_secs(days.saturating_mul(24 * 60 * 60));
        let before = SystemTime::now().checked_sub(age);
        Ok(before.map_or(0, |before| remove_old(&self.batches.0.join("temp"), before)))
    }
}
