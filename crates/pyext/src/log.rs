//! Messages on standard error, as Python's `logging` writes them.

use std::sync::atomic::{AtomicU8, Ordering};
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

/// A named source of messages.
pub struct Logger(pub &'static str);

impl Logger {
    fn write(&self, level: &str, message: &str) {
        let rank = |name: &str| LEVELS.iter().find(|l| l.0 == name).map(|l| l.1);
        if rank(level).is_some_and(|r| r >= LEAST.load(Ordering::Relaxed)) {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
            let (time, ms) = (local_time(now.as_secs()), now.subsec_millis());
            eprintln!("{time},{ms:03} [{level}] {}: {message}", self.0);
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
fn local_time(seconds: u64) -> String {
    let time = seconds as libc::time_t;
    let mut tm = std::mem::MaybeUninit::<libc::tm>::zeroed();
    // SAFETY: both pointers are valid, and a zeroed `tm` is a valid value.
    let tm = unsafe {
        libc::localtime_r(&time, tm.as_mut_ptr());
        tm.assume_init()
    };
    let (year, month) = (tm.tm_year + 1900, tm.tm_mon + 1);
    format!("{year:04}-{month:02}-{:02} {:02}:{:02}:{:02}", tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec)
}
