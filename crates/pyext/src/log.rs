//! Messages on standard error or in files, as Python's `logging` writes them.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

/// The levels of Python's `logging`.
const LEVELS: [(&str, u8); 5] = [("DEBUG", 10), ("INFO", 20), ("WARNING", 30), ("ERROR", 40), ("CRITICAL", 50)];

/// The rank from which messages are written.
static LEAST: AtomicU8 = AtomicU8::new(20);

/// Only writes messages of this level, such as `INFO`, and above.
pub fn set_level(name: &str) {
    let rank = LEVELS.iter().find(|l| l.0 == name).map_or(0, |l| l.1);
    LEAST.store(rank, Ordering::Relaxed);
}

/// How large a file gets before the next one is begun.
const MOST: u64 = 5 << 20;

/// How many old files are kept.
const KEPT: u32 = 3;

/// A file for messages. If it is long, it gets `.1` at its end, and so on.
struct LogFile {
    path: PathBuf,
    file: File,
    length: u64,
}

impl LogFile {
    fn open(path: &Path) -> io::Result<Self> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let file = OpenOptions::new().append(true).create(true).open(path)?;
        Ok(Self { path: path.into(), length: file.metadata()?.len(), file })
    }

    fn write(&mut self, line: &str) -> io::Result<()> {
        if self.length > 0 && self.length + line.len() as u64 >= MOST {
            let old = |number: u32| {
                let mut path = self.path.clone().into_os_string();
                path.push(format!(".{number}"));
                path
            };
            for number in (1..KEPT).rev() {
                let _ = fs::rename(old(number), old(number + 1));
            }
            fs::rename(&self.path, old(1))?;
            *self = Self::open(&self.path)?;
        }
        self.length += line.len() as u64;
        self.file.write_all(line.as_bytes())
    }
}

/// The files that get the messages, if they do not go to standard error.
static FILES: OnceLock<(Mutex<LogFile>, Mutex<LogFile>)> = OnceLock::new();

/// Writes all messages into files from now on, with the requests to a server
/// in their own one.
pub fn write_to(messages: &Path, requests: &Path) -> io::Result<()> {
    let files = (Mutex::new(LogFile::open(messages)?), Mutex::new(LogFile::open(requests)?));
    FILES.set(files).map_err(|_| io::Error::other("messages already go to files"))
}

/// Gets the source, the level and the text of each message.
pub type Taker = Box<dyn Fn(&str, &str, &str) + Send + Sync>;

static TAKER: OnceLock<Taker> = OnceLock::new();

/// Hands all messages to `taker` from now on, instead of writing them.
pub fn hand_to(taker: Taker) {
    let _ = TAKER.set(taker);
}

/// The rank from which messages are written, for [`set_rank`].
pub fn rank() -> u8 {
    LEAST.load(Ordering::Relaxed)
}

pub fn set_rank(rank: u8) {
    LEAST.store(rank, Ordering::Relaxed);
}

/// Who writes about requests.
pub const REQUESTS: Logger = Logger("uvicorn.access");

/// A named source of messages.
pub struct Logger(pub &'static str);

impl Logger {
    pub fn write(&self, level: &str, message: &str) {
        let rank = |name: &str| LEVELS.iter().find(|l| l.0 == name).map(|l| l.1);
        if rank(level).is_some_and(|r| r >= LEAST.load(Ordering::Relaxed)) {
            if let Some(taker) = TAKER.get() {
                return taker(self.0, level, message);
            }
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
            let (time, ms) = (local_time(now.as_secs()), now.subsec_millis());
            let line = format!("{time},{ms:03} [{level}] {}: {message}\n", self.0);
            let Some((messages, requests)) = FILES.get() else {
                eprint!("{line}");
                return;
            };
            let file = if self.0 == REQUESTS.0 { requests } else { messages };
            // There is no place to tell that a message cannot be written.
            let _ = file.lock().unwrap_or_else(PoisonError::into_inner).write(&line);
        }
    }

    pub fn debug(&self, message: &str) {
        self.write("DEBUG", message);
    }

    pub fn info(&self, message: &str) {
        self.write("INFO", message);
    }

    pub fn warning(&self, message: &str) {
        self.write("WARNING", message);
    }

    pub fn error(&self, message: &str) {
        self.write("ERROR", message);
    }
}

/// Seconds since 1970 as a local date and time.
pub fn local_time(seconds: u64) -> String {
    let time = seconds as libc::time_t;
    let mut tm = std::mem::MaybeUninit::<libc::tm>::zeroed();
    // SAFETY: both pointers are valid, and a zeroed `tm` is a valid value.
    let tm = unsafe {
        #[cfg(windows)]
        libc::localtime_s(tm.as_mut_ptr(), &time);
        #[cfg(not(windows))]
        libc::localtime_r(&time, tm.as_mut_ptr());
        tm.assume_init()
    };
    let (year, month) = (tm.tm_year + 1900, tm.tm_mon + 1);
    format!("{year:04}-{month:02}-{:02} {:02}:{:02}:{:02}", tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec)
}
