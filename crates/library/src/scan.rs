//! Looking for files in folders: the port of `services/scan_svc.py` and
//! `background/scan_worker.py`.

use std::fs;
use std::path::Path;

use rusqlite::types::Value;
use rusqlite::{params, params_from_iter};

use crate::Library;
use crate::fault::{Fault, Result};
use crate::files::Seen;
use crate::kinds;
use crate::names::{FileStatus, ScanKind, ScanSource, ScanStatus, WatchStatus};
use crate::place::{bounds, normal};
use crate::rows::{Scan, Watch};
use crate::store::{Store, now};

/// So many finished scans are remembered.
const KEPT: i64 = 1000;

/// Which scans somebody wants to see.
#[derive(Default)]
pub struct Filter {
    pub status: Option<ScanStatus>,
    pub kind: Option<ScanKind>,
    pub watch: Option<i64>,
}

impl Filter {
    fn sql(&self) -> (String, Vec<Value>) {
        let word = |name: &'static str| Value::Text(name.into());
        let all = [
            ("status", self.status.map(|status| word(status.name()))),
            ("kind", self.kind.map(|kind| word(kind.name()))),
            ("watch_id", self.watch.map(Value::Integer)),
        ];
        let used: Vec<(&str, Value)> = all.into_iter().filter_map(|(name, value)| Some((name, value?))).collect();
        let clauses: Vec<String> = used.iter().map(|(name, _)| format!("{name}=?")).collect();
        let sql = if used.is_empty() { String::new() } else { format!("WHERE {}", clauses.join(" AND ")) };
        (sql, used.into_iter().map(|(_, value)| value).collect())
    }
}

#[derive(Default)]
struct Counts {
    seen: i64,
    refreshed: i64,
    new: i64,
    changed: i64,
    deleted: i64,
    unreachable: i64,
    error: i64,
    unsupported: i64,
    excluded: i64,
}

impl Store {
    pub fn scans(&self, filter: &Filter, most: i64, first: i64) -> Result<Vec<Scan>> {
        let (sql, mut values) = filter.sql();
        values.extend([most.clamp(1, 200).into(), first.max(0).into()]);
        let sql = format!("SELECT * FROM scans {sql} ORDER BY created_at DESC LIMIT ? OFFSET ?");
        self.rows(&sql, params_from_iter(values), Scan::read)
    }

    pub fn count_scans(&self, filter: &Filter) -> Result<i64> {
        let (sql, values) = filter.sql();
        self.number(&format!("SELECT COUNT(*) FROM scans {sql}"), params_from_iter(values))
    }

    pub fn scan(&self, id: i64) -> Result<Scan> {
        let scan = self.row("SELECT * FROM scans WHERE id=?", [id], Scan::read)?;
        scan.ok_or_else(|| Fault::new("scan_not_found", format!("Scan {id} not found.")).at("scan_id"))
    }

    fn watch_of(&self, path: &str, id: Option<i64>) -> Result<Watch> {
        let watch = match id {
            Some(id) => self.watch(id)?,
            None => self.row("SELECT * FROM watches WHERE path=?", [path], Watch::read)?,
        };
        watch.ok_or_else(|| Fault::new("watch_not_found", "Watch target not found.").at("watch_id"))
    }

    /// Notes that a path is to be looked at, unless that is already noted.
    pub fn add_scan(
        &self,
        path: &str,
        kind: ScanKind,
        source: ScanSource,
        mut watch: Option<i64>,
        timeout: i64,
    ) -> Result<Scan> {
        let mut path = normal(path);
        if kind == ScanKind::Watch {
            let found = self.watch_of(&path, watch)?;
            (path, watch) = (found.path, Some(found.id));
        } else if watch.is_some() {
            return Err(Fault::invalid("watch_id is only valid for watch scans.").at("watch_id"));
        }
        let sql = "UPDATE scans SET status=?1, locked_at=NULL, error_code=COALESCE(error_code, 'scan_interrupted'), \
                   error_msg=COALESCE(error_msg, 'Scan lock expired before completion.'), \
                   finished_at=COALESCE(finished_at, ?2), updated_at=?2 \
                   WHERE kind=?3 AND path=?4 AND status=?5 AND locked_at IS NOT NULL AND locked_at < ?6";
        self.run(sql, params![ScanStatus::Failed, now(), kind, path, ScanStatus::Running, now() - timeout])?;
        let sql = "SELECT * FROM scans WHERE kind=? AND path=? AND status IN (?, ?) ORDER BY created_at LIMIT 1";
        let values = params![kind, path, ScanStatus::Pending, ScanStatus::Running];
        if let Some(scan) = self.row(sql, values, Scan::read)? {
            return Ok(scan);
        }
        let sql = "INSERT INTO scans (path, kind, source, watch_id, status, created_at, updated_at) \
                   VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6) RETURNING *";
        let scan = self.run_for(sql, params![path, kind, source, watch, ScanStatus::Pending, now()], Scan::read)?;
        scan.ok_or_else(|| Fault::internal("the scan was not added"))
    }

    fn take_scan(&self, timeout: i64) -> Result<Option<Scan>> {
        let sql = "UPDATE scans SET locked_at=?1, status=?2, started_at=COALESCE(started_at, ?1), updated_at=?1 \
                   WHERE id=(SELECT id FROM scans WHERE status=?3 AND (locked_at IS NULL OR locked_at < ?4) \
                   ORDER BY created_at LIMIT 1) RETURNING *";
        let now = now();
        self.run_for(sql, params![now, ScanStatus::Running, ScanStatus::Pending, now - timeout], Scan::read)
    }

    fn forget_scans(&self) -> Result<()> {
        let sql = "DELETE FROM scans WHERE status IN (?1, ?2) AND id NOT IN (SELECT id FROM scans \
                   WHERE status IN (?1, ?2) ORDER BY created_at DESC, id DESC LIMIT ?3)";
        self.run(sql, params![ScanStatus::Done, ScanStatus::Failed, KEPT]).map(|_| ())
    }

    fn files_in(&self, folder: &str) -> Result<Vec<String>> {
        let (first, end) = bounds(folder);
        let sql = "SELECT path FROM files WHERE path>=? AND path<? AND status=? ORDER BY path";
        self.rows(sql, params![first, end, FileStatus::Active], |row| row.get(0))
    }
}

impl Library {
    /// Does the next scan, and says whether there was one.
    pub fn scan_next(&self) -> Result<bool> {
        let Some(scan) = self.store.take_scan(self.scan_timeout)? else { return Ok(false) };
        match self.do_scan(&scan) {
            Err(fault) => {
                let sql = "UPDATE scans SET status=?1, locked_at=NULL, error_code='scan_failed', error_msg=?2, \
                           finished_at=?3, updated_at=?3 WHERE id=?4";
                self.store.run(sql, params![ScanStatus::Failed, fault.short(), now(), scan.id])?;
            }
            Ok(counts) => {
                let Counts { seen, refreshed, new, changed, deleted, unreachable, error, unsupported, excluded } =
                    counts;
                let sql = "UPDATE scans SET status=?1, locked_at=NULL, files_seen=?2, files_refreshed=?3, \
                           files_new=?4, files_changed=?5, files_deleted=?6, files_unreachable=?7, files_error=?8, \
                           files_unsupported=?9, files_excluded=?10, finished_at=?11, updated_at=?11 WHERE id=?12";
                self.store.run(
                    sql,
                    params![
                        ScanStatus::Done,
                        seen,
                        refreshed,
                        new,
                        changed,
                        deleted,
                        unreachable,
                        error,
                        unsupported,
                        excluded,
                        now(),
                        scan.id,
                    ],
                )?;
                if let Some(watch) = scan.watch_id.filter(|_| scan.kind == ScanKind::Watch) {
                    self.store.note_scan(watch, refreshed)?;
                }
            }
        }
        self.store.forget_scans()?;
        Ok(true)
    }

    fn do_scan(&self, scan: &Scan) -> Result<Counts> {
        let mut counts = Counts::default();
        let mut watch = scan.watch_id;
        if scan.kind == ScanKind::Watch {
            let found = self.store.watch_of(&scan.path, watch)?;
            watch = Some(found.id);
            if !found.enabled {
                return Err(Fault::invalid("Watch target is disabled.").at("watch_id"));
            }
            if fs::metadata(&found.path).is_err() {
                self.store.set_watch_status(found.id, WatchStatus::Unreachable)?;
                return Ok(counts);
            }
            if found.status == WatchStatus::Unreachable {
                self.store.set_watch_status(found.id, WatchStatus::Active)?;
            }
        }
        let path = Path::new(&scan.path);
        if path.is_dir() {
            let known = match watch {
                Some(watch) => {
                    let sql = "SELECT path FROM files WHERE watch_id=? AND status=? ORDER BY path";
                    self.store.rows(sql, params![watch, FileStatus::Active], |row| row.get(0))?
                }
                None => self.store.files_in(&scan.path)?,
            };
            for path in known {
                self.look_at(&path, watch, &mut counts)?;
            }
            self.look_in(path, watch, &mut counts)?;
        } else if path.exists() {
            counts.seen += 1;
            self.look_at(&scan.path, watch, &mut counts)?;
        } else {
            let own = self.store.file(&scan.path)?.map(|file| file.path);
            for path in own.into_iter().chain(self.store.files_in(&scan.path)?) {
                self.look_at(&path, watch, &mut counts)?;
            }
        }
        Ok(counts)
    }

    fn look_at(&self, path: &str, watch: Option<i64>, counts: &mut Counts) -> Result<()> {
        counts.refreshed += 1;
        match self.refresh(path, watch, false)?.seen {
            Seen::New => counts.new += 1,
            Seen::Changed => counts.changed += 1,
            Seen::Deleted => counts.deleted += 1,
            Seen::Unreachable => counts.unreachable += 1,
            Seen::Unsupported => counts.unsupported += 1,
            Seen::Error => counts.error += 1,
            Seen::Known | Seen::Missing => {}
        }
        Ok(())
    }

    /// Looks at all files below a folder. Links to folders and folders that
    /// cannot be read are left out, as are hidden ones.
    fn look_in(&self, folder: &Path, watch: Option<i64>, counts: &mut Counts) -> Result<()> {
        let mut open = vec![folder.to_path_buf()];
        while let Some(folder) = open.pop() {
            let Ok(entries) = fs::read_dir(&folder) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let is_link = entry.file_type().is_ok_and(|kind| kind.is_symlink());
                    if !is_link && !entry.file_name().to_string_lossy().starts_with('.') {
                        open.push(path);
                    }
                    continue;
                }
                counts.seen += 1;
                let path = path.to_string_lossy();
                if !kinds::is_looked_for(&kinds::extension(&path)) || kinds::is_lock(&path) {
                    counts.unsupported += 1;
                } else if self.store.is_excluded(&path)? {
                    counts.excluded += 1;
                } else {
                    self.look_at(&path, watch, counts)?;
                }
            }
        }
        Ok(())
    }
}
