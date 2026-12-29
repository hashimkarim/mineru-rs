//! What is in a file, without holding a large one in memory.

use std::fs::File;
use std::io::{self, Read};
use std::ops::Deref;
use std::path::Path;
use std::sync::Arc;

/// Files up to this size are read at once.
const SMALL: u64 = 1 << 20;

/// Bytes in memory, or in a file that the system reads where they are looked
/// at. That is not counted as memory of the process, and can be larger than
/// all of it. Copies share it.
#[derive(Clone, Debug)]
pub enum Content {
    Bytes(Arc<[u8]>),
    File(Arc<Mapped>),
}

/// A file in the address space.
#[derive(Debug)]
pub struct Mapped {
    start: *const u8,
    length: usize,
}

// SAFETY: nothing is ever written there.
unsafe impl Send for Mapped {}
// SAFETY: as above.
unsafe impl Sync for Mapped {}

impl Mapped {
    #[cfg(not(windows))]
    fn new(file: &File, length: usize) -> io::Result<Self> {
        use std::os::fd::AsRawFd;
        // SAFETY: the system chooses a place that nothing else uses.
        let start = unsafe {
            libc::mmap(std::ptr::null_mut(), length, libc::PROT_READ, libc::MAP_PRIVATE, file.as_raw_fd(), 0)
        };
        if start == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { start: start.cast(), length })
    }

    #[cfg(windows)]
    fn new(file: &File, length: usize) -> io::Result<Self> {
        Ok(Self { start: crate::windows::map(file, length)?, length })
    }
}

impl Drop for Mapped {
    fn drop(&mut self) {
        #[cfg(not(windows))]
        // SAFETY: it was mapped with this length, and nothing refers to it any more.
        unsafe {
            libc::munmap(self.start.cast_mut().cast(), self.length)
        };
        #[cfg(windows)]
        crate::windows::unmap(self.start);
    }
}

impl Content {
    /// The content of a file. If somebody shortens a large one while it is
    /// used, this process ends. So this is for files that belong to the
    /// program, and for processes that may end.
    pub fn of(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let data = file.metadata()?;
        // Some files of the system say that they are empty.
        if data.len() > SMALL && data.is_file() {
            let length = usize::try_from(data.len()).map_err(io::Error::other)?;
            return Ok(Self::File(Mapped::new(&file, length)?.into()));
        }
        let mut out = Vec::new();
        file.read_to_end(&mut out)?;
        Ok(out.into())
    }
}

impl Deref for Content {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Self::Bytes(data) => data,
            // SAFETY: it is mapped with this length as long as `file` is there.
            Self::File(file) => unsafe { std::slice::from_raw_parts(file.start, file.length) },
        }
    }
}

impl AsRef<[u8]> for Content {
    fn as_ref(&self) -> &[u8] {
        self
    }
}

impl From<Vec<u8>> for Content {
    fn from(data: Vec<u8>) -> Self {
        Self::Bytes(data.into())
    }
}

impl From<Arc<[u8]>> for Content {
    fn from(data: Arc<[u8]>) -> Self {
        Self::Bytes(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_of_all_sizes() {
        let path = std::env::temp_dir().join(format!("cores-content-{}", std::process::id()));
        for size in [0, 5, SMALL as usize, SMALL as usize + 3] {
            let data: Vec<u8> = (0..size).map(|at| at as u8).collect();
            std::fs::write(&path, &data).unwrap();
            let found = Content::of(&path).unwrap();
            assert_eq!(matches!(found, Content::File(_)), size > SMALL as usize);
            assert!(found[..] == data[..]);
        }
        std::fs::remove_file(&path).unwrap();
        assert!(Content::of(&path).is_err());
    }
}
