//! Copies of the library for more than one instance. Nobody else can change
//! them before they are loaded.

#[cfg(windows)]
#[path = "copy/windows.rs"]
mod system;

#[cfg(not(windows))]
#[path = "copy/unix.rs"]
mod system;

pub use system::{Copy, clean_up};
