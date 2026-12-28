//! Folders that are watched and rules for paths: the port of the rest of
//! `services/config_svc.py`.

use std::path::Path;

use blake2::digest::{Update, VariableOutput};
use blocks::document::Tier;
use rusqlite::params;

use crate::fault::{Fault, Result};
use crate::names::{FileStatus, WatchStatus};
use crate::pages::normalized;
use crate::place::{is_like, normal};
use crate::rows::{ExcludeRule, ParsingRule, Watch};
use crate::store::{Store, now};

/// The number of a folder, which only depends on its path.
fn number_of(path: &str) -> i64 {
    let mut hash = blake2::Blake2bVar::new(8).expect("a digest of 8 bytes");
    hash.update(path.as_bytes());
    let mut digest = [0; 8];
    hash.finalize_variable(&mut digest).expect("the length is right");
    i64::from_be_bytes(digest) & i64::MAX
}

impl Store {
    pub fn watches(&self) -> Result<Vec<Watch>> {
        self.rows("SELECT * FROM watches WHERE enabled=1 ORDER BY path", [], Watch::read)
    }

    pub fn watch(&self, id: i64) -> Result<Option<Watch>> {
        self.row("SELECT * FROM watches WHERE id=?", [id], Watch::read)
    }

    pub fn add_watch(&self, path: &str, removable: bool, label: Option<&str>) -> Result<Watch> {
        let path = normal(path);
        let wrong = |what: &str| Fault::invalid(format!("Watch path {what}: {path}")).at("path");
        if !Path::new(&path).is_absolute() {
            return Err(wrong("must be absolute"));
        }
        if !Path::new(&path).is_dir() {
            return Err(wrong("does not exist or is not a directory"));
        }
        for other in self.watches()? {
            let (own, other_path) = (Path::new(&path), Path::new(&other.path));
            if own != other_path && (own.starts_with(other_path) || other_path.starts_with(own)) {
                return Err(wrong(&format!("overlaps existing watch target id={} path={}", other.id, other.path)));
            }
        }
        let sql = "INSERT INTO watches (id, path, label, removable, created_at, updated_at) \
                   VALUES (?1, ?2, ?3, ?4, ?5, ?5) ON CONFLICT(path) DO UPDATE SET label=excluded.label, \
                   removable=excluded.removable, updated_at=excluded.updated_at RETURNING *";
        let watch = self.run_for(sql, params![number_of(&path), path, label, removable, now()], Watch::read)?;
        watch.ok_or_else(|| Fault::internal("the watch was not added"))
    }

    /// Forgets the folder. Its files stay, but for those that are out of
    /// reach.
    pub fn remove_watch(&self, id: i64) -> Result<()> {
        self.change(|change| {
            let now = now();
            change.execute(
                "UPDATE files SET watch_id=NULL, updated_at=? WHERE watch_id=? AND status IN (?, ?)",
                params![now, id, FileStatus::Active, FileStatus::Deleted],
            )?;
            change.execute(
                "UPDATE files SET watch_id=NULL, status=?1, deleted_at=?2, updated_at=?2 WHERE watch_id=?3 AND status=?4",
                params![FileStatus::Deleted, now, id, FileStatus::Unreachable],
            )?;
            change.execute("UPDATE scans SET watch_id=NULL, updated_at=? WHERE watch_id=?", [now, id])?;
            change.execute("DELETE FROM watches WHERE id=?", [id])?;
            Ok(())
        })
    }

    pub fn set_watch_status(&self, id: i64, status: WatchStatus) -> Result<()> {
        let since = (status == WatchStatus::Unreachable).then(now);
        let sql = "UPDATE watches SET status=?, unreachable_at=?, updated_at=? WHERE id=?";
        self.run(sql, params![status, since, now(), id]).map(|_| ())
    }

    pub fn note_scan(&self, id: i64, files: i64) -> Result<()> {
        let sql = "UPDATE watches SET last_scan_at=?1, last_scan_files=?2, updated_at=?1 WHERE id=?3";
        self.run(sql, [now(), files, id]).map(|_| ())
    }

    pub fn exclude_rules(&self) -> Result<Vec<ExcludeRule>> {
        self.rows("SELECT * FROM exclude_rules WHERE enabled=1 ORDER BY priority DESC", [], ExcludeRule::read)
    }

    pub fn parsing_rules(&self) -> Result<Vec<ParsingRule>> {
        self.rows("SELECT * FROM parsing_rules WHERE enabled=1 ORDER BY priority DESC", [], ParsingRule::read)
    }

    pub fn add_exclude_rule(&self, pattern: &str, name: &str, priority: i64) -> Result<Option<ExcludeRule>> {
        let sql = "INSERT INTO exclude_rules (name, pattern, priority, created_at, updated_at) \
                   VALUES (?1, ?2, ?3, ?4, ?4) RETURNING *";
        self.run_for(sql, params![name, pattern, priority, now()], ExcludeRule::read)
    }

    pub fn add_parsing_rule(
        &self,
        (pattern, name): (&str, &str),
        tier: Option<Tier>,
        pages: Option<&str>,
        remote: bool,
        priority: i64,
    ) -> Result<Option<ParsingRule>> {
        let pages = normalized(pages)?;
        let sql = "INSERT INTO parsing_rules (name, pattern, tier, page_range, remote, priority, created_at, updated_at) \
                   VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7) RETURNING *";
        let values = params![name, pattern, tier.map(Tier::name), pages, remote, priority, now()];
        self.run_for(sql, values, ParsingRule::read)
    }

    pub fn remove_exclude_rule(&self, id: i64) -> Result<bool> {
        Ok(self.run("DELETE FROM exclude_rules WHERE id=?", [id])? > 0)
    }

    pub fn remove_parsing_rule(&self, id: i64) -> Result<bool> {
        Ok(self.run("DELETE FROM parsing_rules WHERE id=?", [id])? > 0)
    }

    /// Whether files with this path are left out. Each rule that says so is
    /// counted.
    pub fn is_excluded(&self, path: &str) -> Result<bool> {
        let mut is_out = false;
        for rule in self.exclude_rules()?.iter().filter(|rule| is_like(path, &rule.pattern)) {
            is_out = true;
            let sql = "UPDATE exclude_rules SET hit_count=hit_count+1, updated_at=? WHERE id=?";
            self.run(sql, [now(), rule.id])?;
        }
        Ok(is_out)
    }

    /// How a file is read at first, if there is a rule for its path.
    pub fn rule_for(&self, path: &str) -> Result<Option<ParsingRule>> {
        let mut rules = self.parsing_rules()?;
        rules.retain(|rule| is_like(path, &rule.pattern));
        for rule in &rules {
            let sql = "UPDATE parsing_rules SET hit_count=hit_count+1, updated_at=? WHERE id=?";
            self.run(sql, [now(), rule.id])?;
        }
        Ok(rules.into_iter().next())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_of_folders() {
        // From Python: int.from_bytes(blake2b(path, digest_size=8), "big") without the sign.
        assert_eq!(number_of("/tmp/a"), 3_225_581_028_726_619_640);
    }
}
