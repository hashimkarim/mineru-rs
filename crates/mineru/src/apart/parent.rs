//! Gives a file to a process, answers its questions, and finds out why it
//! ended if it gave no result.

use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError, mpsc};
use std::time::Duration;
use std::{io, thread};

use blocks::document::Tier;
use pyext::log::{self, Logger};
use wire::{Frame, Wire, bytes_of, value_of};

use super::places::Place;
use super::{COMMAND, Means, TIMED_OUT, Task, answers, child, kind};
use crate::error::{Code, Error, Result};
use crate::models::Models;
use crate::pdf::Stop;

const LOG: Logger = Logger("mineru");

/// How a process ended without a result.
enum End {
    /// It was stopped because nobody wants the result any more.
    Stopped,
    TimedOut,
    /// By a signal or an exit status, with the most memory that it had, in
    /// bytes.
    Broken {
        how: String,
        memory: u64,
    },
}

/// Has a new process do something with a file. The models are only for a task
/// that needs some.
pub fn ask<T: Wire>(task: &Task, data: &[u8], models: Option<&Models>, stop: &Stop) -> Result<T> {
    let tier = if let Task::Convert { options, .. } = task { options.tier } else { Tier::Flash };
    stop.check()?;
    let mut place = Place::take(tier, false);
    let worker = idle().pop();
    // Files before this one may have left something behind.
    let is_clean = worker.is_none();
    let mut end = attempt(worker, task, data, models, stop, &place)?;
    if matches!(end, Err(End::Broken { .. })) && !(is_clean && place.is_all) {
        let is_alone = !place.is_all;
        drop(place);
        LOG.warning("a file ended the process that read it, and is read again in a new one");
        place = Place::take(tier, is_alone);
        end = attempt(None, task, data, models, stop, &place)?;
    }
    let why = match end {
        Ok(result) => return value_of::<Result<T>>(&result).map_err(Error::failed)?,
        Err(End::Stopped) => return Err(Error::failed("the conversion was stopped")),
        Err(End::TimedOut) => {
            let most = child::longest_time().as_secs();
            Error::failed(format!("the PDF cannot be read: a page took longer than {most} seconds"))
        }
        // Not all that was allowed is ever used when a request for more fails.
        Err(End::Broken { memory, .. }) if memory > place.limit / 2 => Error::new(
            Code::ResourceLimit,
            format!("the file needs more memory than there is ({} MB)", place.limit >> 20),
        ),
        Err(End::Broken { how, .. }) => {
            Error::failed(format!("the file cannot be read: it ended the process that read it ({how})"))
        }
    };
    Err(Error { is_fatal: true, ..why })
}

/// More memory than this is not kept for the next file.
const MOST_KEPT: u64 = 1 << 30;

/// A process that reads files. It ends when its connection does.
struct Worker {
    process: u32,
    line: UnixStream,
}

/// Those that wait for a file.
static IDLE: Mutex<Vec<Worker>> = Mutex::new(Vec::new());

fn idle() -> MutexGuard<'static, Vec<Worker>> {
    IDLE.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Worker {
    /// Ends it, if it has not ended: how it ended and the most memory that it
    /// had, in bytes.
    fn end(&self) -> (i32, u64) {
        kill(self.process);
        wait(self.process)
    }

    /// Keeps it for the next file.
    fn keep(self) {
        if cores::memory::used_by(self.process).is_some_and(|used| used <= MOST_KEPT) {
            idle().push(self);
        } else {
            self.end();
        }
    }
}

fn start() -> io::Result<Worker> {
    let (own, other) = UnixStream::pair()?;
    let program = std::env::current_exe()?;
    // This also works after the program was replaced by a newer one.
    let same = if cfg!(target_os = "linux") { "/proc/self/exe".into() } else { program.clone() };
    let mut command = Command::new(same);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::arg0(&mut command, program);
    let process = command.arg(COMMAND).stdin(OwnedFd::from(other)).stdout(Stdio::null()).spawn()?;
    Ok(Worker { process: process.id(), line: own })
}

/// Waits for the end of a process that this one started: its status and the
/// most memory that it had, in bytes.
fn wait(process: u32) -> (i32, u64) {
    let mut status = 0;
    // SAFETY: fills the two values. The process is a child that nobody else
    // waits for.
    unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        while libc::wait4(process as libc::pid_t, &mut status, 0, &mut usage) < 0
            && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted
        {}
        let unit = if cfg!(target_os = "macos") { 1 } else { 1024 };
        (status, usage.ru_maxrss as u64 * unit)
    }
}

fn kill(process: u32) {
    // SAFETY: the process is a child that nobody has waited for yet.
    unsafe { libc::kill(process as libc::pid_t, libc::SIGKILL) };
}

fn attempt(
    worker: Option<Worker>,
    task: &Task,
    data: &[u8],
    models: Option<&Models>,
    stop: &Stop,
    place: &Place,
) -> Result<std::result::Result<Vec<u8>, End>> {
    let failed = |e| Error::failed(format!("no process can be started: {e}"));
    let worker = worker.map_or_else(start, Ok).map_err(failed)?;
    place.give(worker.process);
    let means = Means { cores: place.cores, most: place.limit, level: log::rank() };
    let mut question = bytes_of(&means);
    task.put(&mut question);
    let result = talk(&worker, &question, data, models, stop);
    if let Some(result) = result {
        // Who stopped it may just have killed the process.
        if stop.is_asked() {
            worker.end();
        } else {
            worker.keep();
        }
        return Ok(Ok(result));
    }
    let (status, memory) = worker.end();
    let how = match (libc::WIFSIGNALED(status), libc::WEXITSTATUS(status)) {
        (true, _) => format!("signal {}", libc::WTERMSIG(status)),
        (false, status) => format!("status {status}"),
    };
    let is_late = libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == TIMED_OUT;
    Ok(Err(match () {
        () if stop.is_asked() => End::Stopped,
        () if is_late => End::TimedOut,
        () => End::Broken { how, memory },
    }))
}

/// Everything that is said between the processes, up to the result.
fn talk(
    Worker { process, line }: &Worker,
    task: &[u8],
    data: &[u8],
    models: Option<&Models>,
    stop: &Stop,
) -> Option<Vec<u8>> {
    // If it has ended by now, that is noticed below.
    let _ = wire::send(&mut &*line, 0, kind::TASK, task).and_then(|()| wire::send(&mut &*line, 0, kind::FILE, data));
    let to = Mutex::new(line);
    let (done, is_done) = mpsc::channel::<()>();
    thread::scope(|scope| {
        scope.spawn(move || {
            while let Err(mpsc::RecvTimeoutError::Timeout) = is_done.recv_timeout(Duration::from_millis(50)) {
                if stop.is_asked() {
                    kill(*process);
                    return;
                }
            }
        });
        let _done = done;
        loop {
            let Frame { number, kind, value } = wire::receive(&mut &*line).ok().flatten()?;
            match kind {
                kind::DONE => return Some(value),
                kind::LOG => {
                    let (source, level, message): (&'static str, String, String) = value_of(&value).ok()?;
                    Logger(source).write(&level, &message);
                }
                _ => {
                    let to = &to;
                    scope.spawn(move || {
                        let (kind, answer) = answer(models, kind, value);
                        let mut to = to.lock().unwrap_or_else(PoisonError::into_inner);
                        let _ = wire::send(&mut *to, number, kind, &answer);
                    });
                }
            }
        }
    })
}

/// The kind of an answer and the answer.
fn answer(models: Option<&Models>, kind: u8, question: Vec<u8>) -> (u8, Vec<u8>) {
    let answer = || match models {
        Some(models) => answers::answer(models, kind, question),
        None => Err("no models are there for this task".into()),
    };
    let crashed = |_| Err("a model led to an internal error".into());
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(answer)).unwrap_or_else(crashed) {
        Ok(answer) => (kind::ANSWER, answer),
        Err(why) => {
            let kind = if why.is::<vlm::Unavailable>() { kind::UNAVAILABLE } else { kind::FAILURE };
            (kind, why.to_string().into_bytes())
        }
    }
}
