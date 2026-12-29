//! How processes are started, connected and ended on each system.

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::*;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

/// How a process ends that worked too long on something with PDFium.
pub const TIMED_OUT: i32 = 75;
