//! The work that goes on beside requests: the port of `background`.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

use mineru::pdf::Stop;
use pyext::log::Logger;
use rusqlite::params;

use crate::Library;
use crate::fault::Result;
use crate::names::{FileStatus, ScanKind, ScanSource, ScanStatus, WatchStatus};
use crate::store::{Store, lock, now};
use crate::watch::{self, Follower};

const LOG: Logger = Logger("mineru.doclib.work");

/// How long nothing is done if there is no work.
const REST: Duration = Duration::from_millis(500);

/// A scan of a folder that is still going on is looked at so often.
const AGAIN: Duration = Duration::from_secs(5);

/// How much is done at once, and how often is looked for what changed.
#[derive(Clone, Debug)]
pub struct Plan {
    pub readers: usize,
    pub parsers: usize,
    pub watch: Duration,
    pub disks: Duration,
    pub compact: Duration,
}

/// Which threads are there.
#[derive(Default)]
pub struct Running {
    pub scan: AtomicUsize,
    pub ingest: AtomicUsize,
    pub parse: AtomicUsize,
    pub watch: AtomicUsize,
    pub disks: AtomicUsize,
    pub compact: AtomicUsize,
    pub servers: AtomicUsize,
}

/// The folders that are followed, and those to look at in whole.
#[derive(Default)]
struct Folders {
    followed: std::collections::HashMap<i64, Option<Follower>>,
    late: HashSet<i64>,
}

pub struct Work {
    library: Arc<Library>,
    pub plan: Plan,
    pub running: Running,
    folders: Mutex<Folders>,
    /// Whether the folders are to be looked at now.
    bell: Mutex<bool>,
    ringer: Condvar,
    threads: Mutex<Vec<JoinHandle<()>>>,
}

/// Counts a thread for as long as it lives.
struct Alive<'a>(&'a AtomicUsize);

impl<'a> Alive<'a> {
    fn new(count: &'a AtomicUsize) -> Self {
        count.fetch_add(1, Ordering::Relaxed);
        Self(count)
    }
}

impl Drop for Alive<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Waits, unless all work is to end.
fn rest(time: Duration, stop: &Stop) {
    let end = Instant::now() + time;
    while !stop.is_asked() {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        std::thread::sleep(left.min(REST));
    }
}

impl Store {
    /// Gives back what a server before this one had taken.
    pub fn release_all(&self) -> Result<()> {
        self.change(|change| {
            change.execute("UPDATE files SET locked_at=NULL WHERE locked_at IS NOT NULL", [])?;
            change.execute("UPDATE parses SET locked_at=NULL, status='failed' WHERE status='parsing'", [])?;
            let sql = "UPDATE scans SET locked_at=NULL, status=?1, \
                       error_code=COALESCE(error_code, 'scan_interrupted'), \
                       error_msg=COALESCE(error_msg, 'Scan was interrupted by server shutdown or crash.'), \
                       finished_at=COALESCE(finished_at, ?2), updated_at=?2 WHERE status=?3";
            change.execute(sql, params![ScanStatus::Failed, now(), ScanStatus::Running])?;
            Ok(())
        })
    }
}

impl Work {
    /// Starts all threads.
    pub fn start(library: Arc<Library>, plan: Plan) -> io::Result<Arc<Self>> {
        let work = Arc::new(Self {
            library,
            running: Running::default(),
            folders: Mutex::default(),
            bell: Mutex::new(false),
            ringer: Condvar::new(),
            threads: Mutex::default(),
            plan: plan.clone(),
        });
        work.spawn("watch", |work| work.follow_folders())?;
        work.spawn("scan", |work| work.repeat(&work.running.scan, &Library::scan_next))?;
        for _ in 0..plan.readers {
            work.spawn("ingest", |work| work.repeat(&work.running.ingest, &Library::ingest_next))?;
        }
        for _ in 0..plan.parsers {
            work.spawn("parse", |work| work.repeat(&work.running.parse, &Library::read_next))?;
        }
        work.spawn("disks", |work| work.watch_disks())?;
        work.spawn("compact", |work| work.compact())?;
        work.spawn("servers", |work| {
            let _alive = Alive::new(&work.running.servers);
            let library = &work.library;
            library.servers.watch(&library.store, &|| library.stop.is_asked());
        })?;
        Ok(work)
    }

    fn spawn(self: &Arc<Self>, name: &str, act: fn(&Self)) -> io::Result<()> {
        let own = self.clone();
        let thread = Builder::new().name(name.into()).spawn(move || act(&own))?;
        lock(&self.threads).push(thread);
        Ok(())
    }

    /// Asks all threads to end, and waits for them.
    pub fn end(&self) {
        self.library.stop.ask();
        self.library.servers.look_now();
        self.ring();
        for thread in std::mem::take(&mut *lock(&self.threads)) {
            if thread.join().is_err() {
                LOG.error("a thread ended with a panic");
            }
        }
        lock(&self.folders).followed.clear();
        self.library.servers.end();
    }

    fn is_over(&self) -> bool {
        self.library.stop.is_asked()
    }

    /// Does one piece of work after the other.
    fn repeat(&self, count: &AtomicUsize, act: &dyn Fn(&Library) -> Result<bool>) {
        let _alive = Alive::new(count);
        while !self.is_over() {
            match act(&self.library) {
                Ok(true) => continue,
                Ok(false) => {}
                Err(fault) => LOG.error(&format!("no work can be taken: {fault}")),
            }
            rest(REST, &self.library.stop);
        }
    }

    fn compact(&self) {
        let _alive = Alive::new(&self.running.compact);
        loop {
            rest(self.plan.compact, &self.library.stop);
            if self.is_over() {
                return;
            }
            match self.library.store.compact(&self.library.batches) {
                Ok(0) => {}
                Ok(count) => LOG.info(&format!("{count} results were joined to others")),
                Err(fault) => LOG.error(&format!("results cannot be joined: {fault}")),
            }
        }
    }

    /// Looks at the folders now, and not only after some time.
    pub fn ring(&self) {
        *lock(&self.bell) = true;
        self.ringer.notify_all();
    }

    fn follow_folders(&self) {
        let _alive = Alive::new(&self.running.watch);
        while !self.is_over() {
            if let Err(fault) = self.renew_followers() {
                LOG.error(&format!("folders cannot be followed: {fault}"));
            }
            let is_late = !lock(&self.folders).late.is_empty();
            let limit = if is_late { self.plan.watch.min(AGAIN) } else { self.plan.watch };
            let bell = lock(&self.bell);
            let waited = self.ringer.wait_timeout_while(bell, limit, |rung| !*rung);
            *waited.unwrap_or_else(PoisonError::into_inner).0 = false;
        }
    }

    /// Follows all folders whose disk is there, and scans those that were not
    /// followed before.
    fn renew_followers(&self) -> Result<()> {
        let library = &self.library;
        let active: Vec<_> =
            library.store.watches()?.into_iter().filter(|watch| watch.status == WatchStatus::Active).collect();
        for watch in &active {
            let mut folders = lock(&self.folders);
            let old = folders.followed.get(&watch.id);
            let is_followed = old.is_some_and(|old| old.as_ref().is_some_and(Follower::is_alive));
            if !is_followed {
                if old.is_some() {
                    folders.late.insert(watch.id);
                }
                let new = watch::follow(library.clone(), watch).inspect_err(|e| {
                    LOG.error(&format!("{} cannot be followed: {e}", watch.path));
                });
                folders.followed.insert(watch.id, new.ok());
            } else if !folders.late.contains(&watch.id) {
                continue;
            }
            drop(folders);
            let (kind, source) = (ScanKind::Watch, ScanSource::Watch);
            match library.store.add_scan(&watch.path, kind, source, Some(watch.id), library.scan_timeout) {
                Ok(scan) if scan.status != ScanStatus::Running => {
                    lock(&self.folders).late.remove(&watch.id);
                }
                Ok(_) => {}
                Err(fault) => {
                    LOG.error(&format!("{} cannot be scanned: {fault}", watch.path));
                    lock(&self.folders).late.insert(watch.id);
                }
            }
        }
        let is_active = |id: &i64| active.iter().any(|watch| watch.id == *id);
        let mut folders = lock(&self.folders);
        folders.late.retain(is_active);
        folders.followed.retain(|id, _| is_active(id));
        Ok(())
    }

    /// Follows a folder anew, as its disk was away.
    fn disk_changed(&self, watch: i64) {
        let mut folders = lock(&self.folders);
        folders.followed.remove(&watch);
        folders.late.insert(watch);
        drop(folders);
        self.ring();
    }

    fn watch_disks(&self) {
        let _alive = Alive::new(&self.running.disks);
        while !self.is_over() {
            if let Err(fault) = self.look_for_disks() {
                LOG.error(&format!("disks cannot be looked for: {fault}"));
            }
            rest(self.plan.disks, &self.library.stop);
        }
    }

    fn look_for_disks(&self) -> Result<()> {
        let store = &self.library.store;
        for watch in store.watches()? {
            let is_there = fs::metadata(&watch.path).is_ok();
            let (now_is, files, were) = match watch.status {
                WatchStatus::Active if watch.removable && !is_there => {
                    (WatchStatus::Unreachable, FileStatus::Unreachable, FileStatus::Active)
                }
                WatchStatus::Unreachable if is_there => {
                    (WatchStatus::Active, FileStatus::Active, FileStatus::Unreachable)
                }
                _ => continue,
            };
            store.set_watch_status(watch.id, now_is)?;
            let forget =
                if is_there { "" } else { "locked_at=NULL, error_code=NULL, error_msg=NULL, deleted_at=NULL, " };
            let sql = format!("UPDATE files SET status=?, {forget}updated_at=? WHERE watch_id=? AND status=?");
            store.run(&sql, params![files, now(), watch.id, were])?;
            self.disk_changed(watch.id);
        }
        Ok(())
    }
}
