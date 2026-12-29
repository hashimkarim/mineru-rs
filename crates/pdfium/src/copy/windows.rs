//! Copies on Windows, which can neither load a library from memory nor delete
//! one that is loaded.
//!
//! They are in a folder of this process and are used again once their thread
//! has unloaded them, as each new file is also searched for viruses. The folder
//! goes when the process ends. If that failed, whoever started the process
//! removes it, or the next one that needs a folder.

use std::io::Result;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

const PREFIX: &str = "mineru-rs-pdfium-";

struct Copies {
    folder: PathBuf,
    count: usize,
    /// Those that are not loaded.
    spare: Vec<PathBuf>,
}

static COPIES: Mutex<Option<Copies>> = Mutex::new(None);

/// Deletes the folders whose process fits.
fn sweep(fits: impl Fn(u32) -> bool) {
    for entry in std::fs::read_dir(std::env::temp_dir()).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let owner = name.to_str().and_then(|n| n.strip_prefix(PREFIX)?.split('-').next()?.parse().ok());
        if owner.is_some_and(&fits) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Removes what a process that was ended left behind.
pub fn clean_up(process: u32) {
    sweep(|owner| owner == process);
}

extern "C" fn remove() {
    if let Some(copies) = COPIES.lock().unwrap_or_else(PoisonError::into_inner).take() {
        private::remove(&copies.folder);
    }
}

/// A copy that nothing else has loaded. It is free again when this is dropped.
pub struct Copy(PathBuf);

impl Copy {
    pub fn of(library: &Path) -> Result<Copy> {
        let mut copies = COPIES.lock().unwrap_or_else(PoisonError::into_inner);
        if copies.is_none() {
            sweep(|owner| cores::memory::used_by(owner).is_none());
            let folder = private::folder(&format!("{PREFIX}{}-", std::process::id()))?;
            // SAFETY: the handler only uses what lives until the end.
            unsafe { libc::atexit(remove) };
            *copies = Some(Copies { folder, count: 0, spare: Vec::new() });
        }
        let copies = copies.as_mut().expect("just made");
        if let Some(path) = copies.spare.pop() {
            return Ok(Copy(path));
        }
        copies.count += 1;
        let path = copies.folder.join(format!("pdfium{}.dll", copies.count));
        std::fs::copy(library, &path)?;
        Ok(Copy(path))
    }

    /// It has to stay as long as the library is in use.
    pub fn once_loaded(self) -> Option<Self> {
        Some(self)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        if let Some(copies) = &mut *COPIES.lock().unwrap_or_else(PoisonError::into_inner) {
            copies.spare.push(std::mem::take(&mut self.0));
        }
    }
}

/// Held by each test that makes copies, as all of a process are in one folder.
#[cfg(test)]
pub static TESTED: Mutex<()> = Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_are_used_again_and_go_away() {
        let _alone = TESTED.lock().unwrap_or_else(PoisonError::into_inner);
        let source = std::env::current_exe().unwrap();
        let first = Copy::of(&source).unwrap();
        let (path, second) = (first.path().to_path_buf(), Copy::of(&source).unwrap());
        assert_ne!(path, second.path());
        drop(first);
        assert_eq!(Copy::of(&source).unwrap().path(), path);
        clean_up(std::process::id());
        assert!(!path.exists());
        // The next test starts with a new folder.
        *COPIES.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}
