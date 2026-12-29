//! One connection for both directions is the standard input of the process.

use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::{fmt, io};

use super::TIMED_OUT;

/// What is said between the processes goes over this.
pub type Line = UnixStream;

/// A process that this one started.
pub struct Process(u32);

/// The status of a process that ended.
#[derive(Clone, Copy)]
pub struct How(i32);

impl How {
    /// Whether it used memory that is not its own, which more would not help.
    pub fn is_fault(self) -> bool {
        libc::WIFSIGNALED(self.0) && matches!(libc::WTERMSIG(self.0), libc::SIGSEGV | libc::SIGBUS)
    }

    pub fn is_late(self) -> bool {
        libc::WIFEXITED(self.0) && libc::WEXITSTATUS(self.0) == TIMED_OUT
    }
}

impl fmt::Display for How {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match libc::WIFSIGNALED(self.0) {
            true => write!(f, "signal {}", libc::WTERMSIG(self.0)),
            false => write!(f, "status {}", libc::WEXITSTATUS(self.0)),
        }
    }
}

/// Starts this program again with one argument.
pub fn start(argument: &str) -> io::Result<(Process, Line)> {
    let (own, other) = UnixStream::pair()?;
    let program = std::env::current_exe()?;
    // This also works after the program was replaced by a newer one.
    let same = if cfg!(target_os = "linux") { "/proc/self/exe".into() } else { program.clone() };
    let mut command = Command::new(same);
    let command = command.arg0(program).arg(argument).stdin(OwnedFd::from(other)).stdout(Stdio::null());
    Ok((Process(command.spawn()?.id()), own))
}

impl Process {
    pub fn id(&self) -> u32 {
        self.0
    }

    pub fn kill(&self) {
        // SAFETY: the process is a child that nobody has waited for yet.
        unsafe { libc::kill(self.0 as libc::pid_t, libc::SIGKILL) };
    }

    /// Waits for its end: how it ended and the most memory that it had, in
    /// bytes. Only once.
    pub fn wait(&self) -> (How, u64) {
        let mut status = 0;
        // SAFETY: fills the two values. The process is a child that nobody else
        // waits for.
        unsafe {
            let mut usage: libc::rusage = std::mem::zeroed();
            while libc::wait4(self.0 as libc::pid_t, &mut status, 0, &mut usage) < 0
                && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted
            {}
            let unit = if cfg!(target_os = "macos") { 1 } else { 1024 };
            (How(status), usage.ru_maxrss as u64 * unit)
        }
    }
}

/// The connection to the process that started this one. An error if there is
/// none. Only once, and before anything else uses the standard input.
pub fn line() -> io::Result<Line> {
    // SAFETY: standard input belongs to nobody else yet. If it is no
    // connection, the next call fails.
    let line = unsafe { UnixStream::from_raw_fd(libc::STDIN_FILENO) };
    line.peer_addr()?;
    Ok(line)
}

/// Ends this process at once. The exit handlers of PDFium would wait for
/// threads that are still at work.
pub fn end(status: i32) -> ! {
    // SAFETY: nothing here has to be written or removed at the end.
    unsafe { libc::_exit(status) }
}

/// Has the system treat this process as one that may end at any time.
pub fn settle() {
    // Where memory ends all the same, Linux is to end this process and not the
    // one that waits for it.
    #[cfg(target_os = "linux")]
    let _ = std::fs::write("/proc/self/oom_score_adj", "800");
    // A crash is expected and not worth a copy of the memory on the disk. Who
    // stops a server or presses Ctrl-C means the process that started this one,
    // which may want to finish this file.
    // SAFETY: this only changes how the system treats this process.
    unsafe {
        let none = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        libc::setrlimit(libc::RLIMIT_CORE, &none);
        libc::signal(libc::SIGINT, libc::SIG_IGN);
        libc::signal(libc::SIGTERM, libc::SIG_IGN);
        libc::signal(libc::SIGHUP, libc::SIG_IGN);
    }
}
