//! Copies in memory, or in a folder that goes once they are loaded.

use std::fs;
#[cfg(target_os = "linux")]
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

pub enum Copy {
    /// A file in memory only. Its path is that of the open file, and goes to
    /// the next one that is opened once it is closed.
    #[cfg(target_os = "linux")]
    Memory { path: PathBuf, _file: File },
    /// A file in a folder of its own, which is removed with this. No other gets
    /// its name.
    Folder { path: PathBuf, folder: private::Folder },
}

impl Copy {
    pub fn of(library: &Path) -> io::Result<Self> {
        #[cfg(target_os = "linux")]
        if let Ok(copy) = Self::in_memory(library) {
            return Ok(copy);
        }
        Self::in_folder(library)
    }

    /// The temporary folder may forbid programs; memory does not.
    #[cfg(target_os = "linux")]
    fn in_memory(library: &Path) -> io::Result<Self> {
        use std::os::fd::{AsRawFd, FromRawFd};
        // SAFETY: the name ends with a zero, and the new file belongs to
        // nobody else.
        let mut file = unsafe {
            let file = libc::memfd_create(c"pdfium".as_ptr(), libc::MFD_CLOEXEC);
            if file < 0 {
                return Err(io::Error::last_os_error());
            }
            File::from_raw_fd(file)
        };
        io::copy(&mut File::open(library)?, &mut file)?;
        let path = format!("/proc/self/fd/{}", file.as_raw_fd()).into();
        Ok(Self::Memory { path, _file: file })
    }

    pub fn in_folder(library: &Path) -> io::Result<Self> {
        let folder = private::Folder::new("pdfium-")?;
        let path = folder.path().join("library");
        fs::copy(library, &path)?;
        Ok(Self::Folder { path, folder })
    }

    /// What has to stay as it is as long as the library is in use: the file. The
    /// folder can go.
    pub fn once_loaded(self) -> Option<Self> {
        match self {
            #[cfg(target_os = "linux")]
            Self::Memory { .. } => Some(self),
            Self::Folder { folder, .. } => {
                drop(folder);
                None
            }
        }
    }

    pub fn path(&self) -> &Path {
        match self {
            #[cfg(target_os = "linux")]
            Self::Memory { path, .. } => path,
            Self::Folder { path, .. } => path,
        }
    }
}

/// Removes what a process that was ended left behind: nothing here.
pub fn clean_up(_process: u32) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_go_away() {
        let source = std::env::current_exe().unwrap();
        let copy = Copy::in_folder(&source).unwrap();
        let folder = copy.path().parent().unwrap().to_path_buf();
        assert_eq!(fs::read(copy.path()).unwrap().len(), fs::read(&source).unwrap().len());
        drop(copy);
        assert!(!folder.exists());
        #[cfg(target_os = "linux")]
        assert!(Copy::in_memory(&source).is_ok());
    }
}
