//! Temporary folders that only this user can look into, as those of Python's
//! `tempfile` are. All documents and results on their way are in such folders.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::protect;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows::create;
#[cfg(windows)]
pub use windows::protect;

/// The folders of this process that may still be there.
static MADE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn made() -> MutexGuard<'static, Vec<PathBuf>> {
    MADE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Removes a folder that [`folder`] made, with everything in it.
pub fn remove(path: &Path) {
    let _ = fs::remove_dir_all(path);
    made().retain(|made| made != path);
}

/// Removes all of them, before this process ends in the middle of its work.
pub fn remove_all() {
    for path in made().drain(..) {
        let _ = fs::remove_dir_all(path);
    }
}

/// Makes a folder in the system's one for temporary files. Its name begins
/// with `prefix` and cannot be guessed.
pub fn folder(prefix: &str) -> io::Result<PathBuf> {
    folder_in(&std::env::temp_dir(), prefix)
}

#[cfg(not(windows))]
fn create(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
}

fn folder_in(place: &Path, prefix: &str) -> io::Result<PathBuf> {
    loop {
        let mut name = [0; 8];
        getrandom::fill(&mut name).map_err(io::Error::other)?;
        let path = place.join(format!("{prefix}{:016x}", u64::from_le_bytes(name)));
        match create(&path) {
            Ok(()) => {
                made().push(path.clone());
                return Ok(path);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
}

/// Such a folder, which is removed with everything in it when this is dropped.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new(prefix: &str) -> io::Result<Self> {
        folder(prefix).map(Self)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        remove(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_user_can_look_into_them() {
        let folder = Folder::new("private-test-").unwrap();
        let path = folder.path().to_path_buf();
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&fs::metadata(&path).unwrap().permissions()) & 0o777, 0o700);
        fs::write(path.join("file"), "x").unwrap();
        drop(folder);
        assert!(!path.exists());
        assert!(folder_in(&path, "x").is_err());
    }
}
