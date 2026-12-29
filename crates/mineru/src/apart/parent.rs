//! Gives a file to a process, answers its questions, and finds out why it
//! ended if it gave no result.

use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError, mpsc};
use std::time::Duration;
use std::{fmt, io, thread};

use blocks::document::Tier;
use cores::memory;
use pyext::log::{self, Logger};
use wire::{Frame, Wire, bytes_of, value_of};

use super::places::Place;
use super::{COMMAND, Held, Means, TIMED_OUT, Task, answers, child, kind};
use crate::error::{Code, Error, Result};
use crate::models::Models;
use crate::pdf::Stop;

const LOG: Logger = Logger("mineru");

/// How a process ended without a result.
enum End {
    /// It was stopped because nobody wants the result any more.
    Stopped,
    TimedOut,
    /// It did not say anything for so long that it cannot be at work.
    Silent,
    /// What it gave is larger than the memory that is left.
    TooMuch,
    /// By a signal or an exit status, with the most memory that it had, in
    /// bytes.
    Broken {
        how: How,
        memory: u64,
    },
}

/// The status of a process that ended.
#[derive(Clone, Copy)]
struct How(i32);

impl How {
    /// Whether it used memory that is not its own, which more would not help.
    fn is_fault(self) -> bool {
        libc::WIFSIGNALED(self.0) && matches!(libc::WTERMSIG(self.0), libc::SIGSEGV | libc::SIGBUS)
    }

    fn is_late(self) -> bool {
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

/// Has a new process do something with a file. The models are only for a task
/// that needs some.
pub fn ask<T: Wire>(task: &Task, file: Held, models: Option<&Models>, stop: &Stop) -> Result<T> {
    let tier = if let Task::Convert { options, .. } = task { options.tier } else { Tier::Flash };
    stop.check()?;
    let mut place = if task.is_small() { Place::small() } else { Place::take(tier, false) };
    let worker = kept_for(&place);
    // Files before this one may have left something behind.
    let is_clean = worker.is_none();
    let mut end = attempt(worker, task, file, models, stop, &place)?;
    let is_fault = match &end {
        Err(End::Broken { how, .. }) => Some(how.is_fault()),
        Err(End::TooMuch) => Some(false),
        _ => None,
    };
    if let Some(is_fault) = is_fault
        && !(is_clean && place.is_all)
    {
        // Others are only waited for if more memory may help.
        let is_alone = !place.is_all && !(task.is_small() && is_fault);
        drop(place);
        LOG.warning("a file ended the process that read it, and is read again in a new one");
        place = if task.is_small() && !is_alone { Place::small() } else { Place::take(tier, is_alone) };
        end = attempt(None, task, file, models, stop, &place)?;
    }
    let large = |need: &str| Error::new(Code::ResourceLimit, format!("{need} more memory than there is"));
    let why = match end {
        Ok(result) => return value_of::<Result<T>>(&result).map_err(Error::failed)?,
        Err(End::Stopped) => return Err(Error::failed("the conversion was stopped")),
        Err(End::TimedOut) => {
            let most = child::longest_time().as_secs();
            Error::failed(format!("the PDF cannot be read: a page took longer than {most} seconds"))
        }
        Err(End::Silent) => Error::failed("the file cannot be read: the process that read it does not answer"),
        Err(End::TooMuch) => large("the result needs"),
        // Not all that was allowed is ever used when a request for more fails.
        Err(End::Broken { memory, how }) if memory > place.limit / 2 && !how.is_fault() => {
            Error::new(large("the file needs").code, format!("{} ({} MB)", large("the file needs"), place.limit >> 20))
        }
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

/// One of them that uses little of what a file may take.
fn kept_for(place: &Place) -> Option<Worker> {
    let mut idle = idle();
    let fits = |worker: &Worker| memory::used_by(worker.process).is_some_and(|used| used <= place.limit / 4);
    let at = idle.iter().rposition(fits)?;
    Some(idle.remove(at))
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
        if memory::used_by(self.process).is_some_and(|used| used <= MOST_KEPT) {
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
    file: Held,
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
    let result = talk(&worker, &question, file, models, stop);
    if let Ok(result) = result {
        // Who stopped it may just have killed the process.
        if stop.is_asked() {
            worker.end();
        } else {
            worker.keep();
        }
        return Ok(Ok(result));
    }
    let (status, memory) = worker.end();
    let how = How(status);
    Ok(Err(match result {
        _ if stop.is_asked() => End::Stopped,
        Err(Some(end)) => end,
        _ if how.is_late() => End::TimedOut,
        _ => End::Broken { how, memory },
    }))
}

/// How often it is looked whether anything has to be stopped.
const LOOK: Duration = Duration::from_millis(50);
/// A process that works says so every few seconds. One that does not for this
/// time never will.
const SILENCE: Duration = Duration::from_secs(120);
/// More questions than a process has threads are not asked at once.
const MOST_QUESTIONS: usize = 1024;
/// From this length on it is checked whether there is room for a message.
const LONG: u64 = 16 << 20;
/// More messages for the log than this say nothing new.
const MOST_NOTES: usize = 10_000;

/// Everything that is said between the processes, up to the result. Without
/// one, why the process was given up, if it had not ended itself.
fn talk(
    Worker { process, line }: &Worker,
    task: &[u8],
    file: Held,
    models: Option<&Models>,
    stop: &Stop,
) -> std::result::Result<Vec<u8>, Option<End>> {
    let to = Mutex::new(line);
    let (done, is_done) = mpsc::channel::<()>();
    // Counted and not timed, so that a computer that sleeps, or a program that
    // is halted, does not make a process silent.
    let (silence, is_silent) = (AtomicU64::new(0), AtomicBool::new(false));
    let (questions, mut notes) = (AtomicUsize::new(0), 0);
    let result = thread::scope(|scope| {
        let (silence, is_silent, questions) = (&silence, &is_silent, &questions);
        scope.spawn(move || {
            while let Err(mpsc::RecvTimeoutError::Timeout) = is_done.recv_timeout(LOOK) {
                let looks = silence.fetch_add(1, Ordering::Relaxed);
                is_silent.store(looks as u128 * LOOK.as_millis() > SILENCE.as_millis(), Ordering::Relaxed);
                if stop.is_asked() || is_silent.load(Ordering::Relaxed) {
                    kill(*process);
                    return;
                }
            }
        });
        let _done = done;
        // If it has ended by now, that is noticed below.
        let _ = wire::send(&mut &*line, 0, kind::TASK, task).and_then(|()| match file {
            Held::File(path) => wire::send(&mut &*line, 0, kind::FILE, &bytes_of(&path.to_path_buf())),
            Held::Bytes(data) => wire::send(&mut &*line, 0, kind::BYTES, data),
        });
        let mut listen = || loop {
            let mut is_large = false;
            let fits = |length: u64| {
                // Its value takes as much again.
                is_large = length > LONG && length.saturating_mul(2) > memory::available();
                if is_large { Err(io::ErrorKind::OutOfMemory.into()) } else { Ok(()) }
            };
            let received = wire::receive(&mut &*line, fits);
            let Some(Frame { number, kind, value }) = received.ok().flatten() else {
                return Err(is_large.then_some(End::TooMuch));
            };
            silence.store(0, Ordering::Relaxed);
            match kind {
                kind::DONE => return Ok(value),
                kind::ALIVE => {}
                kind::LOG => {
                    let (source, level, message): (&'static str, String, String) =
                        value_of(&value).map_err(|_| None)?;
                    notes += 1;
                    if notes <= MOST_NOTES {
                        Logger(source).write(&level, &message);
                    }
                }
                _ if questions.fetch_add(1, Ordering::Relaxed) >= MOST_QUESTIONS => return Err(None),
                _ => {
                    let to = &to;
                    let work = move || {
                        let (kind, answer) = answer(models, kind, value);
                        let mut to = to.lock().unwrap_or_else(PoisonError::into_inner);
                        let _ = wire::send(&mut *to, number, kind, &answer);
                        questions.fetch_sub(1, Ordering::Relaxed);
                    };
                    // Without a thread the process would wait for ever.
                    thread::Builder::new().spawn_scoped(scope, work).map_err(|_| None)?;
                }
            }
        };
        // It may not take the answers that are still on the way to it.
        listen().inspect_err(|_| kill(*process))
    });
    let is_silent = is_silent.into_inner();
    result.map_err(|end| if is_silent { Some(End::Silent) } else { end })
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
