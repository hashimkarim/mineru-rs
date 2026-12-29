//! Follows what changes in a folder: the port of `background/watch.py` and
//! of what it uses of `watchfiles` (MIT), which is over the same crate.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

use notify::event::{ModifyKind, RenameMode};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher, recommended_watcher};
use pyext::log::Logger;
use pyext::re;
use rusqlite::params;

use crate::Library;
use crate::fault::Result;
use crate::kinds;
use crate::names::FileStatus;
use crate::place::{below, bounds, each_file, normal};
use crate::rows::Watch;

const LOG: Logger = Logger("mineru.doclib.watch");

/// Changes that come so soon after each other are handled together.
const TOGETHER: Duration = Duration::from_millis(50);

/// But not for longer than this.
const LONGEST: Duration = Duration::from_millis(500);

/// Folders whose files nobody wants to find.
const IGNORED: &[&str] = &[
    "__pycache__",
    ".git",
    ".hg",
    ".svn",
    ".tox",
    ".venv",
    ".idea",
    "node_modules",
    ".mypy_cache",
    ".pytest_cache",
    ".hypothesis",
];

/// Something that changed.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Change {
    path: String,
    /// It came or went, and was not only written.
    is_place: bool,
}

impl Change {
    fn new(event: Event) -> Option<Self> {
        let is_place = match event.kind {
            EventKind::Create(_) | EventKind::Remove(_) => true,
            // Both ends of it are told by themselves.
            EventKind::Modify(ModifyKind::Name(RenameMode::Both)) => return None,
            EventKind::Modify(ModifyKind::Name(_)) => true,
            EventKind::Modify(_) => false,
            _ => return None,
        };
        let path = event.paths.into_iter().next()?.to_string_lossy().into_owned();
        (!is_ignored(&path)).then_some(Self { path, is_place })
    }
}

fn is_ignored(path: &str) -> bool {
    let name = Path::new(path).file_name().unwrap_or_default().to_string_lossy();
    path.split(std::path::MAIN_SEPARATOR).any(|part| IGNORED.contains(&part))
        || re!(r"\.py[cod]$|\.___jb_...___$|\.sw.$|~$|^\.#|^\.DS_Store$|^flycheck_").is_match(&name)
}

/// Whether a file is in a hidden folder below the followed one.
fn is_hidden(path: &str, root: &str) -> bool {
    let folder = Path::new(path).strip_prefix(normal(root)).ok().and_then(Path::parent);
    folder.is_some_and(|folder| folder.iter().any(|part| part.to_string_lossy().starts_with('.')))
}

/// A folder is followed until this is dropped.
pub struct Follower {
    watcher: Option<RecommendedWatcher>,
    thread: Option<JoinHandle<()>>,
}

impl Follower {
    pub fn is_alive(&self) -> bool {
        self.thread.as_ref().is_some_and(|thread| !thread.is_finished())
    }
}

impl Drop for Follower {
    fn drop(&mut self) {
        // Without it no more changes are told, and the thread ends.
        drop(self.watcher.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Follows a folder and all below it.
pub fn follow(library: Arc<Library>, watch: &Watch) -> std::result::Result<Follower, notify::Error> {
    let (tell, told) = channel();
    let mut watcher = recommended_watcher(move |event| {
        // Nobody listens any more after the end.
        let _ = tell.send(event);
    })?;
    watcher.watch(Path::new(&watch.path), RecursiveMode::Recursive)?;
    let (id, path) = (watch.id, watch.path.clone());
    let act = move || library.listen(id, &path, &told);
    let thread = Builder::new().name("follow".into()).spawn(act).map_err(notify::Error::io)?;
    Ok(Follower { watcher: Some(watcher), thread: Some(thread) })
}

/// The next changes that belong together, or `None` at the end.
fn next(told: &Receiver<notify::Result<Event>>) -> Option<BTreeSet<Change>> {
    let mut out = BTreeSet::new();
    let mut add = |event: notify::Result<Event>| match event {
        Ok(event) => out.extend(Change::new(event)),
        Err(e) => LOG.warning(&format!("a change is not known: {e}")),
    };
    add(told.recv().ok()?);
    let end = Instant::now() + LONGEST;
    while Instant::now() < end
        && let Ok(event) = told.recv_timeout(TOGETHER)
    {
        add(event);
    }
    Some(out)
}

impl Library {
    fn listen(&self, watch: i64, root: &str, told: &Receiver<notify::Result<Event>>) {
        while let Some(changes) = next(told) {
            let mut paths: BTreeSet<String> = changes.iter().map(|change| change.path.clone()).collect();
            for change in changes.iter().filter(|change| change.is_place) {
                match self.moved_with(&change.path, root) {
                    Ok(more) => paths.extend(more),
                    Err(fault) => LOG.error(&format!("{} cannot be looked at: {fault}", change.path)),
                }
            }
            for path in paths {
                if self.stop.is_asked() {
                    return;
                }
                if let Err(fault) = self.file_changed(&path, watch, root) {
                    LOG.error(&format!("{path} cannot be looked at: {fault}"));
                }
            }
        }
    }

    /// The files in a folder that came or went, as only the folder is told.
    fn moved_with(&self, path: &str, root: &str) -> Result<Vec<String>> {
        let path = below(path, root);
        if path == normal(root) {
            return Ok(Vec::new());
        }
        let Ok(about) = Path::new(&path).symlink_metadata() else {
            let (first, end) = bounds(&path);
            let sql = "SELECT path FROM files WHERE path>=? AND path<? AND status=?";
            return self.store.rows(sql, params![first, end, FileStatus::Active], |row| row.get(0));
        };
        let mut out = Vec::new();
        if about.is_dir() {
            each_file(Path::new(&path), &mut |file| {
                out.extend(file.to_str().map(String::from));
                Ok(())
            })?;
        }
        Ok(out)
    }

    fn file_changed(&self, path: &str, watch: i64, root: &str) -> Result<()> {
        let path = below(path, root);
        if !kinds::is_looked_for(&kinds::extension(&path)) || kinds::is_lock(&path) {
            return Ok(());
        }
        if is_hidden(&path, root) {
            let sql = "SELECT COUNT(*) FROM files WHERE path=? AND status=?";
            if self.store.number(sql, params![path, FileStatus::Active])? == 0 {
                return Ok(());
            }
        }
        if !self.store.is_excluded(&path)? {
            self.refresh(&path, Some(watch), false)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::place::here;

    #[test]
    fn names_that_are_ignored() {
        for path in ["/a/.git/b.pdf", "/a/x.pyc", "/a/b.docx~", "/a/.#b.pdf", "/a/.b.pdf.swp"] {
            assert!(is_ignored(&here(path)), "{path}");
        }
        assert!(!is_ignored(&here("/a/.b/c.pdf")) && !is_ignored(&here("/a/git/x.py")));
        let is_hidden = |path, root| is_hidden(&here(path), &here(root));
        assert!(is_hidden("/a/.b/c.pdf", "/a") && !is_hidden("/a/.c.pdf", "/a/") && !is_hidden("/.a/c.pdf", "/.a"));
    }
}
