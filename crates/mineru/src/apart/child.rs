//! The process that reads files, one after another.

use std::collections::HashMap;
use std::io;
use std::os::fd::FromRawFd;
use std::os::unix::net::UnixStream;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use cores::Content;
use pdfium::watch;
use pyext::log::{self, Logger};
use vision::elsewhere;
use wire::{Broken, Frame, Wire, bytes_of};

use super::pdf::here;
use super::{COMMAND, From, Held, IS_POSSIBLE, Means, TIMED_OUT, Task, kind};
use crate::error::{Error, Result};
use crate::input::{self, Origin};
use crate::models::Models;
use crate::shots;

const LOG: Logger = Logger("mineru");

fn held<T>(place: &Mutex<T>) -> MutexGuard<'_, T> {
    place.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Ends this process at once. The exit handlers of PDFium would wait for
/// threads that are still at work.
fn end(status: i32) -> ! {
    // SAFETY: nothing here has to be written or removed at the end.
    unsafe { libc::_exit(status) }
}

/// Does the work of a process that was started to read files, if this is one.
/// Every program that converts calls this first, while there is one thread.
pub fn work() -> Option<ExitCode> {
    if std::env::args_os().nth(1).is_none_or(|word| word != COMMAND) {
        IS_POSSIBLE.store(true, Ordering::Relaxed);
        return None;
    }
    // SAFETY: standard input belongs to nobody else yet. If it is no
    // connection, reading from it fails.
    let line = unsafe { UnixStream::from_raw_fd(libc::STDIN_FILENO) };
    match begin(line) {
        Ok(never) => match never {},
        Err(e) => {
            eprintln!("{COMMAND} is not for use by hand: {e}");
            Some(ExitCode::from(2))
        }
    }
}

/// Whether there is something to do now.
static IS_AT_WORK: AtomicBool = AtomicBool::new(false);

/// A question that waits for its answer.
type Waiting = Arc<Mutex<HashMap<u32, mpsc::Sender<Frame>>>>;

fn begin(line: UnixStream) -> io::Result<std::convert::Infallible> {
    let mut from = line.try_clone()?;
    // Fails if this is no connection.
    line.peer_addr()?;
    settle();
    let (to, waiting) = (Arc::new(Mutex::new(line)), Waiting::default());
    let answers = waiting.clone();
    let (give, tasks) = mpsc::channel();
    thread::spawn(move || {
        while let Ok(Some(frame)) = wire::receive(&mut from, |_| Ok(())) {
            if matches!(frame.kind, kind::TASK | kind::FILE | kind::BYTES) {
                let _ = give.send(frame);
            } else if let Some(asker) = held(&answers).remove(&frame.number) {
                let _ = asker.send(frame);
            }
        }
        // The process that waits for the result is gone.
        end(1);
    });
    thread::spawn(end_in_time);
    let log = to.clone();
    log::hand_to(Box::new(move |source, level, message| {
        let message = (String::from(source), String::from(level), String::from(message));
        let _ = wire::send(&mut *held(&log), 0, kind::LOG, &bytes_of(&message));
    }));
    let asking = to.clone();
    let number = AtomicU32::new(1);
    elsewhere::set(Box::new(move |kind, question| {
        let number = number.fetch_add(1, Ordering::Relaxed);
        let (give, take) = mpsc::channel();
        held(&waiting).insert(number, give);
        wire::send(&mut *held(&asking), number, kind, &question)?;
        drop(question);
        give_back();
        let answer = take.recv()?;
        let why = || String::from_utf8_lossy(&answer.value).into_owned();
        match answer.kind {
            kind::ANSWER => Ok(answer.value),
            kind::UNAVAILABLE => Err(vlm::Unavailable(why()).into()),
            _ => Err(why().into()),
        }
    }));
    let alive = to.clone();
    thread::spawn(move || {
        loop {
            thread::sleep(ALIVE);
            if !IS_AT_WORK.load(Ordering::Relaxed) {
                continue;
            }
            let _ = wire::send(&mut *held(&alive), 0, kind::ALIVE, &[]);
        }
    });
    while let (Ok(task), Ok(file)) = (tasks.recv(), tasks.recv()) {
        let Ok((means, task)) = wire::value_of::<(Means, Task)>(&task.value) else { end(1) };
        log::set_rank(means.level);
        cores::give(means.cores);
        cores::memory::limit(means.most);
        IS_AT_WORK.store(true, Ordering::Relaxed);
        let done = run(task, file);
        IS_AT_WORK.store(false, Ordering::Relaxed);
        let _ = wire::send(&mut *held(&to), 0, kind::DONE, &done);
    }
    end(0)
}

/// Gives memory that is free back to the system, for the models that are at work
/// now. The allocator would keep it.
fn give_back() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        static LAST: Mutex<Option<Instant>> = Mutex::new(None);
        // It takes a moment, so not for each of many short questions.
        let mut last = held(&LAST);
        if last.is_none_or(|last| last.elapsed() > Duration::from_secs(1)) {
            // SAFETY: only takes what the allocator holds and nobody uses.
            unsafe { libc::malloc_trim(0) };
            *last = Some(Instant::now());
        }
    }
}

/// Has the system treat this process as one that may end at any time.
fn settle() {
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

/// How often this process says that it is still there.
const ALIVE: Duration = Duration::from_secs(5);

/// The longest time that PDFium may take for a page, as Python has it for
/// drawing them.
pub fn longest_time() -> Duration {
    let given = |name: &str| pyext::env::number::<u64>(name).ok().flatten().filter(|seconds| *seconds > 0);
    let seconds = given("MINERU_PDF_RENDER_TIMEOUT").or_else(|| given("DOCVORTEX_PDF_RENDER_TIMEOUT"));
    Duration::from_secs(seconds.unwrap_or(300))
}

fn end_in_time() {
    let most = longest_time();
    loop {
        if watch::longest().is_some_and(|time| time >= most) {
            end(TIMED_OUT);
        }
        thread::sleep(Duration::from_millis(200));
    }
}

/// The content of what is to be read.
fn content(file: Frame) -> Result<Content> {
    if file.kind == kind::BYTES {
        return Ok(file.value.into());
    }
    let path: std::path::PathBuf = wire::value_of(&file.value).map_err(Error::failed)?;
    Held::File(&path).content()
}

/// The result of a task as bytes.
fn run(task: Task, file: Frame) -> Vec<u8> {
    fn bytes<T: Wire>(result: Result<T>) -> Vec<u8> {
        bytes_of(&result)
    }
    let work = || {
        let data = match content(file) {
            Ok(data) => data,
            Err(e) => return bytes_of(&Err::<(), _>(e)),
        };
        match task {
            Task::Convert { from, options, to } => {
                let origin = match &from {
                    From::Path(path) => Origin::Path(path),
                    From::Sent { extension, page } => Origin::Sent { extension, page },
                };
                let document = input::convert_here(data, origin, &Models::elsewhere(), &options);
                match to {
                    Some(to) => bytes(document.map(|document| to.write(document))),
                    None => bytes(document),
                }
            }
            Task::Kind { path } => bytes(input::kind_here(&data, &path, &Models::elsewhere())),
            Task::Describe { path } => bytes(input::describe_here(data, &path, &Models::elsewhere())),
            Task::Properties => bytes(here::properties(data)),
            Task::Count => bytes(here::count(data)),
            Task::Divide(long) => bytes(here::divide(data, &long)),
            Task::Draw(spot) => bytes(shots::draw_here(data, &spot)),
            Task::Encode(format) => bytes(shots::encode_here(&data, format)),
        }
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|_| {
        LOG.error("a file led to an internal error");
        bytes_of(&Err::<(), _>(Error::failed("the file led to an internal error")))
    })
}

impl Wire for Error {
    fn put(&self, out: &mut Vec<u8>) {
        (self.code, self.message.clone()).put(out);
    }

    fn get(from: &mut wire::Bytes) -> Result<Self, Broken> {
        let (code, message): (_, String) = from.get()?;
        Ok(Self::new(code, message))
    }
}
